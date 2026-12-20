# Записи 322001–323000

[По модулям](README.md) · [Предыдущий том](symbols-0322.md) · [Следующий том](symbols-0324.md)

<a id="sym-322001"></a>

## UE::SemanticSearch::FHybridSearchIndex::SetVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 137 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::SetVectorIndex(TSharedPtr<IVectorIndex> NewIndex)
```

[Разбор связанной реализации](symbols-0322.md#sym-321509)

Комментарий исходника

```
Replace the vector index. Used during index type switching.
```

<a id="sym-322002"></a>

## UE::SemanticSearch::FHybridSearchIndex::ClearBM25

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 140 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ClearBM25()
```

[Разбор связанной реализации](symbols-0322.md#sym-321510)

Комментарий исходника

```
Clear the BM25 text index.
```

<a id="sym-322003"></a>

## UE::SemanticSearch::FHybridSearchIndex::Save

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 149 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::Save(FString FilePath,FString PreProcessorFailedPath,TMap<int64,FIoHash> PackageHashes)
```

[Разбор связанной реализации](symbols-0322.md#sym-321511)

Комментарий исходника

```
Save the full index (vector + BM25 + package hashes) to a file, and the pre-processor-failed
ID list to a sidecar file alongside it.
@param FilePath					Destination file path for the main index.
@param PreProcessorFailedPath	Sidecar file path for the pre-processor-failed IDs.
@param PackageHashes				Per-asset PackageSavedHash for staleness detection on next load.
```

<a id="sym-322004"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 164 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::SearchAsync(FString QueryText,TArray<float> QueryEmbedding,int32 K,TArray<int64> IDFilter,float DistanceCutoff,TFunction<void (TArray<FHybridSearchResult> &&)> Callback)
```

[Разбор связанной реализации](symbols-0322.md#sym-321512)

Комментарий исходника

```
Async search. Fuses vector + BM25 results via RRF.
@param QueryText			Text query for BM25 search.
@param QueryEmbedding	Embedding for vector search. Can be empty if not yet available.
@param K					Number of results to return.
@param IDFilter			If non-empty, only search among these IDs.
@param DistanceCutoff	Forwarded to the vector search; results with
						Distance >= cutoff are dropped before fusion.
						Pass TNumericLimits<float>::Max() for "no cutoff".
@param Callback			Receives results on the game thread.
```

<a id="sym-322005"></a>

## UE::SemanticSearch::FHybridSearchIndex::QuantizeAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 175 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::QuantizeAsync(TArray<float> Embedding,TFunction<void (TArray<uint8> &&,bool bSuccess)> Callback)
```

Комментарий исходника

```
Async quantize. Encodes a float embedding into quantized codes on the consumer thread,
avoiding races with concurrent index mutations.
@param Embedding		Float embedding to quantize.
@param Callback		Receives quantized codes on the consumer thread. bSuccess is false
					if no trained quantized index is available.
```

<a id="sym-322006"></a>

## UE::SemanticSearch::FHybridSearchIndex::ContainsAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 183 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ContainsAsync(TArray<int64> IDs,TFunction<void (TSet<int64> &&)> Callback)
```

[Разбор связанной реализации](symbols-0322.md#sym-321514)

Комментарий исходника

```
Async contains check. Tests which IDs are present in the index on the consumer thread.
@param IDs		IDs to check.
@param Callback	Receives the set of IDs that are present, on the game thread.
```

<a id="sym-322007"></a>

## UE::SemanticSearch::FHybridSearchIndex::ExtractEmbeddingsAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 191 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ExtractEmbeddingsAsync(TArray<int64> CandidateIDs,TFunction<void (TArray<int64> && IDs,TArray<float> && Vectors,int32 Dimension)> Callback)
```

Комментарий исходника

```
Async extraction of all stored vectors for training. Runs on the consumer thread.
@param CandidateIDs	IDs to try extracting embeddings for.
@param Callback		Receives matched IDs, concatenated vectors, and dimension on the game thread.
```

<a id="sym-322008"></a>

## UE::SemanticSearch::FHybridSearchIndex::IsHybridEnabled

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 197 · prototype

```
bool UE::SemanticSearch::FHybridSearchIndex::IsHybridEnabled() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321534)

Комментарий исходника

```
Whether BM25 hybrid search is enabled (from settings).
```

<a id="sym-322009"></a>

## UE::SemanticSearch::FHybridSearchIndex::ResetBM25AndFailedState

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 200 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ResetBM25AndFailedState()
```

[Разбор связанной реализации](symbols-0322.md#sym-321536)

Комментарий исходника

```
Reset BM25 and failed sets (enqueued to consumer thread). Used when re-indexing all assets from scratch.
```

<a id="sym-322010"></a>

## UE::SemanticSearch::FHybridSearchIndex::IsFailedAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 206 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::IsFailedAsync(TArray<int64> IDs,TFunction<void (TSet<int64> &&)> Callback)
```

[Разбор связанной реализации](symbols-0322.md#sym-321516)

Комментарий исходника

```
Async failed-set check. Returns the union of retryable and pre-processor failed IDs
on the game thread. Used by pre-index skip paths that treat any failure as "don't retry".
```

<a id="sym-322011"></a>

## UE::SemanticSearch::FHybridSearchIndex::IsRetryableFailedAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 214 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::IsRetryableFailedAsync(TArray<int64> IDs,TFunction<void (TSet<int64> &&)> Callback)
```

[Разбор связанной реализации](symbols-0322.md#sym-321517)

Комментарий исходника

```
Async retryable-failed check. Returns only the in-session retryable failed IDs
(NOT pre-processor failures). Used by the "Retry failed" button so permanent
failures are excluded from retries.
```

<a id="sym-322012"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetCachedIndexStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 221 · prototype

```
FSemanticSearchIndexStats UE::SemanticSearch::FHybridSearchIndex::GetCachedIndexStats() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321538)

Комментарий исходника

```
Get a snapshot of index stats. Updated atomically by the consumer thread
after each mutation batch — safe to call from any thread with no locking.
Fills IndexType and SupportedAssetCount are left to the caller.
```

<a id="sym-322013"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetCachedCodebookHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 224 · prototype

```
FIoHash UE::SemanticSearch::FHybridSearchIndex::GetCachedCodebookHash() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321539)

Комментарий исходника

```
Get the codebook hash from cached stats. Returns default FIoHash if not quantized/trained.
```

<a id="sym-322014"></a>

## UE::SemanticSearch::FHybridSearchIndex::LoadFromFile

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 231 · prototype

```
bool UE::SemanticSearch::FHybridSearchIndex::LoadFromFile(const FString & FilePath,TMap<int64,FIoHash> & OutPackageHashes)
```

[Разбор связанной реализации](symbols-0322.md#sym-321575)

Комментарий исходника

```
Load a previously saved index from a file. Replaces current index state.
Must be called before StartCommandQueue (not thread-safe with the consumer thread).
@param OutPackageHashes	Filled with per-asset PackageSavedHash from save time (for staleness checks).
```

<a id="sym-322015"></a>

## UE::SemanticSearch::FHybridSearchIndex::LoadPreProcessorFailedFromFile

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 238 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::LoadPreProcessorFailedFromFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0322.md#sym-321574)

Комментарий исходника

```
Load the pre-processor-failed ID list from a sidecar file. Missing file = empty set, no warning
(expected on first run and after user deletes the file to reset). Corrupt file logs one warning
and initializes empty. Must be called before StartCommandQueue.
```

<a id="sym-322016"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetCodebookPath

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 241 · prototype

```
FString UE::SemanticSearch::FHybridSearchIndex::GetCodebookPath(ESemanticSearchIndexType Type)
```

[Разбор связанной реализации](symbols-0322.md#sym-321570)

Комментарий исходника

```
Get the path to the shared codebook file for the given index type (in plugin Resources/).
```

<a id="sym-322017"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetIndexId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 244 · prototype

```
uint32 UE::SemanticSearch::FHybridSearchIndex::GetIndexId() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321532)

Комментарий исходника

```
Get the current index ID (changes on index swap/invalidation).
```

<a id="sym-322018"></a>

## UE::SemanticSearch::FHybridSearchIndex::InvalidateIndexId

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 247 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::InvalidateIndexId()
```

[Разбор связанной реализации](symbols-0322.md#sym-321533)

Комментарий исходника

```
Invalidate the current IndexId so stale callbacks are dropped.
```

<a id="sym-322019"></a>

## UE::SemanticSearch::FHybridSearchIndex::EnsureInitialized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 250 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::EnsureInitialized(int32 EmbeddingDimension)
```

[Разбор связанной реализации](symbols-0322.md#sym-321529)

Комментарий исходника

```
Ensure the index is initialized with a valid (possibly empty) vector index.
```

<a id="sym-322020"></a>

## UE::SemanticSearch::FHybridSearchIndex::OnIndexChanged

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 253 · function

```
FOnIndexChanged & UE::SemanticSearch::FHybridSearchIndex::OnIndexChanged()
```

Границы Ctags · строки 253–257

```
255 Вызывает check(IsInGameThread())
256 Возвращает OnIndexChangedDelegate
```

<a id="sym-322021"></a>

## UE::SemanticSearch::FHybridSearchIndex::FHybridSearchIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 260 · prototype

```
UE::SemanticSearch::FHybridSearchIndex::FHybridSearchIndex()
```

[Разбор связанной реализации](symbols-0322.md#sym-321495)

<a id="sym-322022"></a>

## UE::SemanticSearch::FHybridSearchIndex::~FHybridSearchIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 261 · prototype

```
UE::SemanticSearch::FHybridSearchIndex::~FHybridSearchIndex()
```

[Разбор связанной реализации](symbols-0322.md#sym-321496)

<a id="sym-322023"></a>

## UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 265 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ProcessCommandBatch()
```

[Разбор связанной реализации](symbols-0322.md#sym-321519)

<a id="sym-322024"></a>

## UE::SemanticSearch::FHybridSearchIndex::EnsureProcessingTask

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 266 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::EnsureProcessingTask(UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::BackgroundNormal)
```

[Разбор связанной реализации](symbols-0322.md#sym-321499)

<a id="sym-322025"></a>

## UE::SemanticSearch::FHybridSearchIndex::UpdateCachedStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 267 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::UpdateCachedStats()
```

[Разбор связанной реализации](symbols-0322.md#sym-321537)

<a id="sym-322026"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 271 · prototype

```
TSharedPtr<IVectorIndex> UE::SemanticSearch::FHybridSearchIndex::GetVectorIndex() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321530)

<a id="sym-322027"></a>

## UE::SemanticSearch::FHybridSearchIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 272 · prototype

```
bool UE::SemanticSearch::FHybridSearchIndex::Contains(const FAssetData & Asset) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321553)

<a id="sym-322028"></a>

## UE::SemanticSearch::FHybridSearchIndex::GetBM25Index

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 273 · prototype

```
FBM25Index & UE::SemanticSearch::FHybridSearchIndex::GetBM25Index()
```

[Разбор связанной реализации](symbols-0322.md#sym-321535)

<a id="sym-322029"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 277 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::AddDirect(const FAssetData & Asset,TConstArrayView<float> Embedding,FStringView Caption,TConstArrayView<FString> Keywords)
```

[Разбор связанной реализации](symbols-0322.md#sym-321545)

<a id="sym-322030"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 279 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::AddDirect(TConstArrayView<FAssetData> Assets,TConstArrayView<float> AllEmbeddings,TConstArrayView<FString> Captions,const TArray<TArray<FString>> & AllKeywords)
```

[Разбор связанной реализации](symbols-0322.md#sym-321546)

<a id="sym-322031"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 284 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect(const FAssetData & Asset,TConstArrayView<uint8> QuantizedCodes,FStringView Caption,TConstArrayView<FString> Keywords)
```

[Разбор связанной реализации](symbols-0322.md#sym-321547)

<a id="sym-322032"></a>

## UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 286 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::AddQuantizedDirect(TConstArrayView<FAssetData> Assets,const TArray<TArray<uint8>> & AllQuantizedCodes,TConstArrayView<FString> Captions,const TArray<TArray<FString>> & AllKeywords)
```

[Разбор связанной реализации](symbols-0322.md#sym-321548)

<a id="sym-322033"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 291 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-0322.md#sym-321549)

<a id="sym-322034"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 292 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(FStringView AssetPath)
```

[Разбор связанной реализации](symbols-0322.md#sym-321550)

<a id="sym-322035"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 293 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(int64 AssetID)
```

[Разбор связанной реализации](symbols-0322.md#sym-321551)

<a id="sym-322036"></a>

## UE::SemanticSearch::FHybridSearchIndex::RemoveDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 294 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::RemoveDirect(TConstArrayView<int64> IDs)
```

[Разбор связанной реализации](symbols-0322.md#sym-321552)

<a id="sym-322037"></a>

## UE::SemanticSearch::FHybridSearchIndex::SetVectorIndexDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 296 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::SetVectorIndexDirect(TSharedPtr<IVectorIndex> NewIndex)
```

[Разбор связанной реализации](symbols-0322.md#sym-321531)

<a id="sym-322038"></a>

## UE::SemanticSearch::FHybridSearchIndex::MarkFailedDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 298 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::MarkFailedDirect(int64 AssetID,EAssetIndexFailureReason Reason)
```

[Разбор связанной реализации](symbols-0322.md#sym-321540)

<a id="sym-322039"></a>

## UE::SemanticSearch::FHybridSearchIndex::ClearFailedStateDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 299 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::ClearFailedStateDirect(int64 AssetID)
```

[Разбор связанной реализации](symbols-0322.md#sym-321541)

<a id="sym-322040"></a>

## UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotInDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 300 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::PurgePreProcessorFailedNotInDirect(const TSet<int64> & ValidIDs)
```

[Разбор связанной реализации](symbols-0322.md#sym-321542)

<a id="sym-322041"></a>

## UE::SemanticSearch::FHybridSearchIndex::SearchDirect

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 302 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::SearchDirect(FString QueryText,TArray<float> QueryEmbedding,int32 K,TArray<int64> IDFilter,float DistanceCutoff,FGraphEventArray * OutIndexReadEvents,TFunction<void (TArray<FHybridSearchResult> &&)> Continuation) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321554)

<a id="sym-322042"></a>

## UE::SemanticSearch::FHybridSearchIndex::SerializeIndexForSave

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 311 · prototype

```
TArray64<uint8> UE::SemanticSearch::FHybridSearchIndex::SerializeIndexForSave(const TMap<int64,FIoHash> & PackageHashes) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321571)

<a id="sym-322043"></a>

## UE::SemanticSearch::FHybridSearchIndex::SerializePreProcessorFailedForSave

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 312 · prototype

```
TArray64<uint8> UE::SemanticSearch::FHybridSearchIndex::SerializePreProcessorFailedForSave() const
```

[Разбор связанной реализации](symbols-0322.md#sym-321572)

<a id="sym-322044"></a>

## UE::SemanticSearch::FHybridSearchIndex::WriteBytesToFile

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 314 · prototype

```
void UE::SemanticSearch::FHybridSearchIndex::WriteBytesToFile(const FString & FilePath,TArray64<uint8> Bytes)
```

[Разбор связанной реализации](symbols-0322.md#sym-321573)

<a id="sym-322045"></a>

## UE::SemanticSearch::GetAssetIndexID

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 332 · prototype

```
int64 UE::SemanticSearch::GetAssetIndexID(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-0322.md#sym-321544)

Комментарий исходника

```
Compute the stable int64 ID used for an asset in the indices.
```

<a id="sym-322046"></a>

## UE::SemanticSearch::GetAssetIndexID

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/HybridSearchIndex.h, строка 333 · prototype

```
int64 UE::SemanticSearch::GetAssetIndexID(FStringView AssetPath)
```

[Разбор связанной реализации](symbols-0322.md#sym-321543)

<a id="sym-322047"></a>

## UE::SemanticSearch::ISemanticSearchModule::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 19 · function

```
ISemanticSearchModule & UE::SemanticSearch::ISemanticSearchModule::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static const FName ModuleName = "SemanticSearch";
22 Возвращает FModuleManager::LoadModuleChecked<ISemanticSearchModule>(ModuleName)
```

<a id="sym-322048"></a>

## UE::SemanticSearch::ISemanticSearchModule::RegisterEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 25 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::RegisterEmbeddingProvider(TUniquePtr<IEmbeddingProvider> && EmbeddingProvider,bool bRebuildIndex)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322049"></a>

## UE::SemanticSearch::ISemanticSearchModule::GetEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 28 · prototype

```
TSharedPtr<IEmbeddingProvider> UE::SemanticSearch::ISemanticSearchModule::GetEmbeddingProvider() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322050"></a>

## UE::SemanticSearch::ISemanticSearchModule::Initialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 45 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::Initialize()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322051"></a>

## UE::SemanticSearch::ISemanticSearchModule::IsInitialized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 48 · prototype

```
bool UE::SemanticSearch::ISemanticSearchModule::IsInitialized() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322052"></a>

## UE::SemanticSearch::ISemanticSearchModule::IndexAsset

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 50 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::IndexAsset(const FAssetData & AssetData)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322053"></a>

## UE::SemanticSearch::ISemanticSearchModule::IndexAssets

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 53 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::IndexAssets(TConstArrayView<FAssetData> Assets)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322054"></a>

## UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 56 · prototype

```
bool UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0322.md#sym-321699)

Комментарий исходника

```
Returns true if the asset is in a folder configured for indexing.
```

<a id="sym-322055"></a>

## UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 59 · prototype

```
bool UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(FStringView PackagePath)
```

[Разбор связанной реализации](symbols-0322.md#sym-321698)

Комментарий исходника

```
Returns true if the given package path is in a folder configured for indexing.
```

<a id="sym-322056"></a>

## UE::SemanticSearch::ISemanticSearchModule::GetIndexStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 61 · prototype

```
FSemanticSearchIndexStats UE::SemanticSearch::ISemanticSearchModule::GetIndexStats() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322057"></a>

## UE::SemanticSearch::ISemanticSearchModule::SwitchIndexType

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 64 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::SwitchIndexType(ESemanticSearchIndexType NewType)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322058"></a>

## UE::SemanticSearch::ISemanticSearchModule::IndexAllAssets

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 67 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::IndexAllAssets(bool bForceBuild=false)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322059"></a>

## UE::SemanticSearch::ISemanticSearchModule::RetrainIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 70 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::RetrainIndex()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322060"></a>

## UE::SemanticSearch::ISemanticSearchModule::CancelIndexing

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 73 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::CancelIndexing()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322061"></a>

## UE::SemanticSearch::ISemanticSearchModule::IsIndexingInProgress

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 76 · prototype

```
bool UE::SemanticSearch::ISemanticSearchModule::IsIndexingInProgress() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322062"></a>

## UE::SemanticSearch::ISemanticSearchModule::SetIndexingPending

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 86 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::SetIndexingPending()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322063"></a>

## UE::SemanticSearch::ISemanticSearchModule::SearchAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/ISemanticSearchModule.h, строка 96 · prototype

```
void UE::SemanticSearch::ISemanticSearchModule::SearchAsync(const FString & QueryText,TConstArrayView<float> QueryEmbedding,int32 K,TConstArrayView<int64> IDFilter,float DistanceCutoff,TFunction<void (TArray<FHybridSearchResult> &&)> Callback)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322064"></a>

## UE::SemanticSearch::FThumbnailBaseAssetProcessor::GetMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Implementations/ThumbnailBaseProcessor.h, строка 29 · prototype

```
TSharedPtr<FJsonObject> UE::SemanticSearch::FThumbnailBaseAssetProcessor::GetMetadata(const TSharedRef<const FAssetData> & InAsset) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322065"></a>

## UE::SemanticSearch::FThumbnailBaseAssetProcessor::GetRevision

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Implementations/ThumbnailBaseProcessor.h, строка 32 · function

```
int32 UE::SemanticSearch::FThumbnailBaseAssetProcessor::GetRevision() const
```

AST · строки 32–32

```
32 Возвращает 1
```

<a id="sym-322066"></a>

## UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateAssetHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Implementations/ThumbnailBaseProcessor.h, строка 34 · prototype

```
bool UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateAssetHash(const FAssetData & Asset,FMemoryHasherBlake3 & InHasher) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321589)

<a id="sym-322067"></a>

## UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateCaptionRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Implementations/ThumbnailBaseProcessor.h, строка 35 · prototype

```
void UE::SemanticSearch::FThumbnailBaseAssetProcessor::GenerateCaptionRequest(const TSharedRef<const FAssetData> & InAsset,bool bCanDisruptUser,DerivedData::FRequestOwner & RequestOwner,FOnRequestComplete OnRequestComplete) const
```

[Разбор связанной реализации](symbols-0322.md#sym-321590)

<a id="sym-322068"></a>

## UE::SemanticSearch::IAssetProcessor::GetProcessSubBucketName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IAssetProcessor.h, строка 40 · prototype

```
FStringView UE::SemanticSearch::IAssetProcessor::GetProcessSubBucketName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322069"></a>

## UE::SemanticSearch::IAssetProcessor::GetSupportedClass

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IAssetProcessor.h, строка 42 · prototype

```
UClass & UE::SemanticSearch::IAssetProcessor::GetSupportedClass() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322070"></a>

## UE::SemanticSearch::IAssetProcessor::SupportDerivedClasses

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IAssetProcessor.h, строка 43 · prototype

```
bool UE::SemanticSearch::IAssetProcessor::SupportDerivedClasses() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322071"></a>

## UE::SemanticSearch::IAssetProcessor::GenerateAssetHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IAssetProcessor.h, строка 45 · prototype

```
bool UE::SemanticSearch::IAssetProcessor::GenerateAssetHash(const FAssetData & Asset,FMemoryHasherBlake3 & InHasher) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322072"></a>

## UE::SemanticSearch::IAssetProcessor::GenerateCaptionRequest

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IAssetProcessor.h, строка 46 · prototype

```
void UE::SemanticSearch::IAssetProcessor::GenerateCaptionRequest(const TSharedRef<const FAssetData> & InAsset,bool bCanDisruptUser,DerivedData::FRequestOwner & RequestOwner,FOnRequestComplete OnRequestComplete) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322073"></a>

## UE::SemanticSearch::IAssetProcessor::~IAssetProcessor

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IAssetProcessor.h, строка 48 · prototype

```
UE::SemanticSearch::IAssetProcessor::~IAssetProcessor()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-322074"></a>

## UE::SemanticSearch::IEmbeddingProvider::~IEmbeddingProvider

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IEmbeddingProvider.h, строка 90 · prototype

```
UE::SemanticSearch::IEmbeddingProvider::~IEmbeddingProvider()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-322075"></a>

## UE::SemanticSearch::IEmbeddingProvider::GetEmbeddingDimension

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IEmbeddingProvider.h, строка 93 · prototype

```
int32 UE::SemanticSearch::IEmbeddingProvider::GetEmbeddingDimension() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322076"></a>

## UE::SemanticSearch::IEmbeddingProvider::GenerateCaptionAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IEmbeddingProvider.h, строка 103 · prototype

```
void UE::SemanticSearch::IEmbeddingProvider::GenerateCaptionAsync(FCaptionRequest && Request,FOnCaptionComplete && OnComplete,DerivedData::FRequestOwner * RequestOwner)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322077"></a>

## UE::SemanticSearch::IEmbeddingProvider::GenerateEmbeddingAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IEmbeddingProvider.h, строка 116 · prototype

```
void UE::SemanticSearch::IEmbeddingProvider::GenerateEmbeddingAsync(const FStringView Text,FOnEmbeddingComplete && OnComplete,DerivedData::FRequestOwner * RequestOwner)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322078"></a>

## UE::SemanticSearch::IEmbeddingProvider::GetConfigHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IEmbeddingProvider.h, строка 124 · prototype

```
uint32 UE::SemanticSearch::IEmbeddingProvider::GetConfigHash() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322079"></a>

## UE::SemanticSearch::IEmbeddingProvider::CancelAllPendingRequests

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IEmbeddingProvider.h, строка 130 · function

```
void UE::SemanticSearch::IEmbeddingProvider::CancelAllPendingRequests()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-322080"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::SupportsQuantization

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 23 · function

```
bool UE::SemanticSearch::IQuantizedVectorIndex::SupportsQuantization() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-322081"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::Quantize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 28 · prototype

```
TArray<uint8> UE::SemanticSearch::IQuantizedVectorIndex::Quantize(TConstArrayView<float> Vectors,int64 NumVectors) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322082"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::Quantize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 30 · function

```
TArray<uint8> UE::SemanticSearch::IQuantizedVectorIndex::Quantize(TConstArrayView<float> Vector) const
```

Возвращает результат Quantize с аргументами Vector, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Quantize(Vector, 1)
```

<a id="sym-322083"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::AddQuantized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 38 · prototype

```
void UE::SemanticSearch::IQuantizedVectorIndex::AddQuantized(TConstArrayView<int64> IDs,TConstArrayView<uint8> Codes)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322084"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::AddQuantized

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 40 · function

```
void UE::SemanticSearch::IQuantizedVectorIndex::AddQuantized(int64 ID,TConstArrayView<uint8> Codes)
```

AST · строки 40–43

```
42 Вызывает AddQuantized(TConstArrayView<int64>(&ID, 1), Codes)
```

<a id="sym-322085"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::SerializeCodebook

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 46 · prototype

```
TArray<uint8> UE::SemanticSearch::IQuantizedVectorIndex::SerializeCodebook() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322086"></a>

## UE::SemanticSearch::IQuantizedVectorIndex::GetCodebookHash

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IQuantizedVectorIndex.h, строка 49 · prototype

```
FIoHash UE::SemanticSearch::IQuantizedVectorIndex::GetCodebookHash() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322087"></a>

## UE::SemanticSearch::IVectorIndex::~IVectorIndex

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 28 · prototype

```
UE::SemanticSearch::IVectorIndex::~IVectorIndex()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-322088"></a>

## UE::SemanticSearch::IVectorIndex::Train

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 33 · prototype

```
void UE::SemanticSearch::IVectorIndex::Train(TConstArrayView<float> Vectors,int64 NumVectors)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322089"></a>

## UE::SemanticSearch::IVectorIndex::IsTrained

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 36 · prototype

```
bool UE::SemanticSearch::IVectorIndex::IsTrained() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322090"></a>

## UE::SemanticSearch::IVectorIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 39 · prototype

```
void UE::SemanticSearch::IVectorIndex::Add(TConstArrayView<int64> IDs,TConstArrayView<float> Vectors)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322091"></a>

## UE::SemanticSearch::IVectorIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 42 · prototype

```
void UE::SemanticSearch::IVectorIndex::Remove(TConstArrayView<int64> IDs)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322092"></a>

## UE::SemanticSearch::IVectorIndex::Search

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 64 · prototype

```
void UE::SemanticSearch::IVectorIndex::Search(TConstArrayView<float> QueryVector,int32 K,const TSharedRef<const TArray<int64>> & IDFilter,float DistanceCutoff,TArray<uint32> & Scratch,FGraphEventRef IndexReadCompleteEvent,TFunction<void (TArray<FSearchResult> &&)> Continuation) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322093"></a>

## UE::SemanticSearch::IVectorIndex::GetCount

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 74 · prototype

```
int64 UE::SemanticSearch::IVectorIndex::GetCount() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322094"></a>

## UE::SemanticSearch::IVectorIndex::GetDimension

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 77 · prototype

```
int32 UE::SemanticSearch::IVectorIndex::GetDimension() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322095"></a>

## UE::SemanticSearch::IVectorIndex::Serialize

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 80 · prototype

```
TArray<uint8> UE::SemanticSearch::IVectorIndex::Serialize() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-322096"></a>

## UE::SemanticSearch::IVectorIndex::SupportsQuantization

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 83 · function

```
bool UE::SemanticSearch::IVectorIndex::SupportsQuantization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-322097"></a>

## UE::SemanticSearch::IVectorIndex::Add

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 87 · function

```
void UE::SemanticSearch::IVectorIndex::Add(int64 ID,TConstArrayView<float> Vector)
```

AST · строки 87–90

```
89 Вызывает Add(TConstArrayView<int64>(&ID, 1), Vector)
```

<a id="sym-322098"></a>

## UE::SemanticSearch::IVectorIndex::Remove

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 92 · function

```
bool UE::SemanticSearch::IVectorIndex::Remove(int64 ID)
```

AST · строки 92–97

```
94 Объявляет — const int64 CountBefore = GetCount();
95 Вызывает Remove(TConstArrayView<int64>(&ID, 1))
96 Возвращает GetCount() < CountBefore
```

<a id="sym-322099"></a>

## UE::SemanticSearch::IVectorIndex::Contains

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 101 · function

```
bool UE::SemanticSearch::IVectorIndex::Contains(int64 ID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-322100"></a>

## UE::SemanticSearch::IVectorIndex::TryGetEmbedding

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 104 · function

```
bool UE::SemanticSearch::IVectorIndex::TryGetEmbedding(int64 ID,TArray<float> & OutEmbedding) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-322101"></a>

## UE::SemanticSearch::IVectorIndex::EstimateMemoryBytes

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 107 · function

```
int64 UE::SemanticSearch::IVectorIndex::EstimateMemoryBytes() const
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-322102"></a>

## UE::SemanticSearch::IVectorIndex::Update

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Interfaces/IVectorIndex.h, строка 113 · function

```
bool UE::SemanticSearch::IVectorIndex::Update(int64 OldID,int64 NewID)
```

AST · строки 113–123

```
115 Объявляет — TArray<float> Embedding;
116 Если (!TryGetEmbedding(OldID, Embedding))
118   Возвращает false
120 Вызывает Remove(OldID)
121 Вызывает Add(NewID, Embedding)
122 Возвращает true
```

<a id="sym-322103"></a>

## USemanticSearchSettings::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Settings/SemanticSearchSettings.h, строка 27 · function

```
const USemanticSearchSettings * USemanticSearchSettings::Get()
```

AST · строки 27–30

```
29 Возвращает GetDefault<USemanticSearchSettings>()
```

<a id="sym-322104"></a>

## USemanticSearchSettings::GetContainerName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Settings/SemanticSearchSettings.h, строка 32 · function

```
FName USemanticSearchSettings::GetContainerName() const
```

Возвращает результат TEXT с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("Editor")
```

<a id="sym-322105"></a>

## USemanticSearchSettings::GetCategoryName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Settings/SemanticSearchSettings.h, строка 33 · function

```
FName USemanticSearchSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("Plugins")
```

<a id="sym-322106"></a>

## USemanticSearchSettings::GetSectionName

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Settings/SemanticSearchSettings.h, строка 34 · function

```
FName USemanticSearchSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Semantic Search". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("Semantic Search")
```

<a id="sym-322107"></a>

## USemanticSearchSettings::PostEditChangeProperty

Plugins/Experimental/SemanticSearch/Source/SemanticSearch/Public/Settings/SemanticSearchSettings.h, строка 36 · prototype

```
void USemanticSearchSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0322.md#sym-321697)

<a id="sym-322108"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 19 · function

```
FSearchResultScoreStore & UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FSearchResultScoreStore Instance;
22 Возвращает Instance
```

<a id="sym-322109"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Set

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 25 · function

```
void UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Set(TArray<int64> && InEntryIDs,TArray<FAssetScores> && InEntryScores,FHashTable && InIDHashTable)
```

AST · строки 25–32

```
27 Вызывает check(InEntryIDs.Num() == InEntryScores.Num())
29 Записывает в EntryIDs значение MoveTemp(InEntryIDs)
30 Записывает в EntryScores значение MoveTemp(InEntryScores)
31 Записывает в IDHashTable значение MoveTemp(InIDHashTable)
```

<a id="sym-322110"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Clear

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 34 · function

```
void UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Clear()
```

AST · строки 34–41

```
36 Вызывает EntryIDs.Reset()
37 Вызывает EntryScores.Reset()
40 Записывает в IDHashTable значение FHashTable()
```

<a id="sym-322111"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::UpdateMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 43 · function

```
void UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::UpdateMetadata(int64 AssetID,FString && Caption,TArray<FString> && Keywords)
```

AST · строки 43–55

```
45 Объявляет — const uint32 IDHash = (uint32)MurmurFinalize64((uint64)AssetID);
46 Цикл — for (uint32 idx = IDHashTable.First(IDHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx))
48   Если (EntryIDs[idx] == AssetID)
50     Записывает в EntryScores[idx].Caption значение MoveTemp(Caption)
51     Записывает в EntryScores[idx].Keywords значение MoveTemp(Keywords)
52     Завершает вызов без значения
```

<a id="sym-322112"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Find

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 57 · function

```
const FAssetScores * UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Find(int64 AssetID) const
```

AST · строки 57–68

```
59 Объявляет — const uint32 IDHash = (uint32)MurmurFinalize64((uint64)AssetID);
60 Цикл — for (uint32 idx = IDHashTable.First(IDHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx))
62   Если (EntryIDs[idx] == AssetID)
64     Возвращает &EntryScores[idx]
67 Возвращает nullptr
```

<a id="sym-322113"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::DistanceToSimilarity

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 80 · function

```
float UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::DistanceToSimilarity(float Distance)
```

Возвращает результат FMath::Clamp с аргументами 1.0f - Distance * 0.5f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FMath::Clamp(1.0f - Distance * 0.5f, 0.0f, 1.0f)
```

<a id="sym-322114"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::SimilarityToColor

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 85 · function

```
FLinearColor UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::SimilarityToColor(float Similarity)
```

AST · строки 85–111

```
88 Объявляет — constexpr float RedStop = 0.40f;
89 Объявляет — constexpr float AmberStop = 0.60f;
90 Объявляет — constexpr float GreenStop = 0.80f;
92 Объявляет — const FLinearColor Red = FLinearColor(0.90f, 0.25f, 0.20f);
93 Объявляет — const FLinearColor Amber = FLinearColor(0.95f, 0.70f, 0.15f);
94 Объявляет — const FLinearColor Green = FLinearColor(0.30f, 0.85f, 0.25f);
96 Если (Similarity <= RedStop)
98   Возвращает Red
100 Если (Similarity >= GreenStop)
102   Возвращает Green
104 Если (Similarity <= AmberStop)
106   Объявляет — const float T = (Similarity - RedStop) / (AmberStop - RedStop);
107   Возвращает FLinearColor::LerpUsingHSV(Red, Amber, T)
109 Объявляет — const float T = (Similarity - AmberStop) / (GreenStop - AmberStop);
110 Возвращает FLinearColor::LerpUsingHSV(Amber, Green, T)
```

<a id="sym-322115"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 113 · function

```
TSharedRef<SWidget> UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget(const FAssetData & AssetData)
```

AST · строки 113–193

```
115 Объявляет — const int64 AssetID = GetAssetIndexID(AssetData);
117 Объявляет — auto VectorVis = [AssetID]() -> EVisibility { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); return (Scores && Scores->VectorDistance >= 0.0f) ? EVisibility::Visible : EVisibility::Collapsed; };
123 Объявляет — auto VectorText = [AssetID]() -> FText { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); if (!Scores || Scores->VectorDistance < 0.0f) { return FText::GetEmpty(); } return FText::AsPercent(DistanceToSimilarity(Scores->VectorDistance)); };
133 Объявляет — auto VectorColor = [AssetID]() -> FSlateColor { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); if (!Scores || Scores->VectorDistance < 0.0f) { return FSlateColor::UseForeground(); } return FSlateColor(SimilarityToColor(DistanceToSimilarity(Scores->VectorDistance))); };
143 Объявляет — auto BM25Vis = [AssetID]() -> EVisibility { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); return (Scores && Scores->BM25Score > 0.0f) ? EVisibility::Visible : EVisibility::Collapsed; };
150 Объявляет — const FSlateBrush* PillBrush = FCoreStyle::Get().GetBrush("WhiteBrush");
152 Вызывает GLastIconWidget.Reset()
154 Объявляет — TSharedRef<SBorder> Badge = SNew(SBorder) .BorderImage(PillBrush) .BorderBackgroundColor(FLinearColor(0.f, 0.f, 0.f, 0.55f)) .Padding(FMargin(3.f, 1.f)) .Visibility_Lambda([AssetID]() -> EVisibility { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); const bool bAnyHit = Scores && (Scores->VectorDistance >= 0.0f || Scores->BM25Score > 0.0f); return bAnyHit ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TinyText") .Visibility_Lambda(VectorVis) .Text_Lambda(VectorText) .ColorAndOpacity_Lambda(VectorColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TinyText") .Visibility_Lambda(BM25Vis) .Text(NSLOCTEXT("SemanticSearch", "BM25Badge", "T")) .ColorAndOpacity(FSlateColor(FLinearColor(0.30f, 0.75f, 1.0f))) .ToolTipText(NSLOCTEXT("SemanticSearch", "BM25BadgeTooltip", "Keyword match (BM25)")) ] ];
191 Записывает в GLastIconWidget значение Badge
192 Возвращает Badge
```

<a id="sym-322116"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 118 · function

```
EVisibility UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0202()
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [AssetID]
119 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
120 Возвращает (Scores && Scores->VectorDistance >= 0.0f) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322117"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 124 · function

```
FText UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0302()
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — [AssetID]
125 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
126 Если (!Scores || Scores->VectorDistance < 0.0f)
128   Возвращает FText::GetEmpty()
130 Возвращает FText::AsPercent(DistanceToSimilarity(Scores->VectorDistance))
```

<a id="sym-322118"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 134 · function

```
FSlateColor UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0402()
```

Лямбда AST · строки 134–141

```
133 Захват лямбды — [AssetID]
135 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
136 Если (!Scores || Scores->VectorDistance < 0.0f)
138   Возвращает FSlateColor::UseForeground()
140 Возвращает FSlateColor(SimilarityToColor(DistanceToSimilarity(Scores->VectorDistance)))
```

<a id="sym-322119"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0502

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 144 · function

```
EVisibility UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0502()
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — [AssetID]
145 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
146 Возвращает (Scores && Scores->BM25Score > 0.0f) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322120"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0602

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 159 · function

```
EVisibility UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeIconWidget::__anon0b85c9ea0602()
```

Лямбда AST · строки 159–163

```
158 Захват лямбды — [AssetID]
160 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
161 Объявляет — const bool bAnyHit = Scores && (Scores->VectorDistance >= 0.0f || Scores->BM25Score > 0.0f);
162 Возвращает bAnyHit ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322121"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 195 · function

```
TSharedRef<SWidget> UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget(const FAssetData & AssetData)
```

AST · строки 195–297

```
198 Если (TSharedPtr<SWidget> PrevIcon = GLastIconWidget.Pin())
200   Вызывает PrevIcon->SetVisibility(EVisibility::Collapsed)
201   Вызывает GLastIconWidget.Reset()
204 Объявляет — const int64 AssetID = GetAssetIndexID(AssetData);
206 Объявляет — auto Vis = [AssetID]() -> EVisibility { return FSearchResultScoreStore::Get().Find(AssetID) ? EVisibility::Visible : EVisibility::Collapsed; };
211 Объявляет — auto MetricsText = [AssetID]() -> FText { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); if (!Scores) { return FText::GetEmpty(); } TArray<FString> Parts; if (Scores->VectorDistance >= 0.0f) { const float Sim = DistanceToSimilarity(Scores->VectorDistance); Parts.Add(FText::AsPercent(Sim).ToString()); Parts.Add(FString::Printf(TEXT("d² %.2f"), Scores->VectorDistance)); } if (Scores->BM25Score > 0.0f) { Parts.Add(FString::Printf(TEXT("BM25 %.2f"), Scores->BM25Score)); } return FText::FromString(FString::Join(Parts, TEXT("  ·  "))); };
232 Объявляет — auto CaptionVis = [AssetID]() -> EVisibility { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); return (Scores && !Scores->Caption.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed; };
238 Объявляет — auto CaptionText = [AssetID]() -> FText { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); return (Scores && !Scores->Caption.IsEmpty()) ? FText::FromString(Scores->Caption) : FText::GetEmpty(); };
246 Объявляет — auto KeywordsVis = [AssetID]() -> EVisibility { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); return (Scores && Scores->Keywords.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed; };
252 Объявляет — auto KeywordsText = [AssetID]() -> FText { const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID); if (!Scores || Scores->Keywords.Num() == 0) { return FText::GetEmpty(); } return FText::FromString(FString::Join(Scores->Keywords, TEXT(" · "))); };
262 Возвращает SNew(SVerticalBox) .Visibility_Lambda(Vis) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TinyText") .Text_Lambda(MetricsText) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 6.f, 0.f, 0.f)) [ SNew(STextBlock) .Visibility_Lambda(CaptionVis) .Text_Lambda(CaptionText) .AutoWrapText(true) .WrapTextAt(340.f) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 6.f, 0.f, 0.f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TinyText") .Visibility_Lambda(KeywordsVis) .Text_Lambda(KeywordsText) .AutoWrapText(true) .WrapTextAt(340.f) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-322122"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0702

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 207 · function

```
EVisibility UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0702()
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [AssetID]
208 Возвращает FSearchResultScoreStore::Get().Find(AssetID) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322123"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0802

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 212 · function

```
FText UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0802()
```

Лямбда AST · строки 212–230

```
211 Захват лямбды — [AssetID]
213 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
214 Если (!Scores)
216   Возвращает FText::GetEmpty()
218 Объявляет — TArray<FString> Parts;
219 Если (Scores->VectorDistance >= 0.0f)
221   Объявляет — const float Sim = DistanceToSimilarity(Scores->VectorDistance);
222   Вызывает Parts.Add(FText::AsPercent(Sim).ToString())
223   Вызывает Parts.Add(FString::Printf(TEXT("d² %.2f"), Scores->VectorDistance))
225 Если (Scores->BM25Score > 0.0f)
227   Вызывает Parts.Add(FString::Printf(TEXT("BM25 %.2f"), Scores->BM25Score))
229 Возвращает FText::FromString(FString::Join(Parts, TEXT("  ·  ")))
```

<a id="sym-322124"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0902

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 233 · function

```
EVisibility UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0902()
```

Лямбда AST · строки 233–236

```
232 Захват лямбды — [AssetID]
234 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
235 Возвращает (Scores && !Scores->Caption.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322125"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 239 · function

```
FText UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0a02()
```

Лямбда AST · строки 239–244

```
238 Захват лямбды — [AssetID]
240 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
241 Возвращает (Scores && !Scores->Caption.IsEmpty()) ? FText::FromString(Scores->Caption) : FText::GetEmpty()
```

<a id="sym-322126"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 247 · function

```
EVisibility UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0b02()
```

Лямбда AST · строки 247–250

```
246 Захват лямбды — [AssetID]
248 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
249 Возвращает (Scores && Scores->Keywords.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322127"></a>

## UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 253 · function

```
FText UE::SemanticSearch::ContentBrowser::__anon0b85c9ea0111::MakeTooltipWidget::__anon0b85c9ea0c02()
```

Лямбда AST · строки 253–260

```
252 Захват лямбды — [AssetID]
254 Объявляет — const FAssetScores* Scores = FSearchResultScoreStore::Get().Find(AssetID);
255 Если (!Scores || Scores->Keywords.Num() == 0)
257   Возвращает FText::GetEmpty()
259 Возвращает FText::FromString(FString::Join(Scores->Keywords, TEXT(" · ")))
```

<a id="sym-322128"></a>

## UE::SemanticSearch::ContentBrowser::RegisterScoreBadgeGenerator

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 300 · function

```
void UE::SemanticSearch::ContentBrowser::RegisterScoreBadgeGenerator()
```

AST · строки 300–314

```
302 Объявляет — FContentBrowserModule& CBModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
304 Если (GScoreBadgeHandle.IsValid())
306   Вызывает CBModule.RemoveAssetViewExtraStateGenerator(GScoreBadgeHandle)
307   Вызывает GScoreBadgeHandle.Reset()
310 Объявляет — FAssetViewExtraStateGenerator Generator( FOnGenerateAssetViewExtraStateIndicators::CreateStatic(&MakeIconWidget), FOnGenerateAssetViewExtraStateIndicators::CreateStatic(&MakeTooltipWidget));
313 Записывает в GScoreBadgeHandle значение CBModule.AddAssetViewExtraStateGenerator(Generator)
```

<a id="sym-322129"></a>

## UE::SemanticSearch::ContentBrowser::UnregisterScoreBadgeGenerator

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.cpp, строка 316 · function

```
void UE::SemanticSearch::ContentBrowser::UnregisterScoreBadgeGenerator()
```

AST · строки 316–327

```
318 Если (!GScoreBadgeHandle.IsValid())
320   Завершает вызов без значения
322 Если (FContentBrowserModule* CBModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
324   Вызывает CBModule->RemoveAssetViewExtraStateGenerator(GScoreBadgeHandle)
326 Вызывает GScoreBadgeHandle.Reset()
```

<a id="sym-322130"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 32 · prototype

```
FSearchResultScoreStore & UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Get()
```

[Разбор связанной реализации](symbols-0323.md#sym-322108)

<a id="sym-322131"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Set

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 34 · prototype

```
void UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Set(TArray<int64> && InEntryIDs,TArray<FAssetScores> && InEntryScores,FHashTable && InIDHashTable)
```

[Разбор связанной реализации](symbols-0323.md#sym-322109)

<a id="sym-322132"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Clear

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 35 · prototype

```
void UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Clear()
```

[Разбор связанной реализации](symbols-0323.md#sym-322110)

<a id="sym-322133"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::UpdateMetadata

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 45 · prototype

```
void UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::UpdateMetadata(int64 AssetID,FString && Caption,TArray<FString> && Keywords)
```

[Разбор связанной реализации](symbols-0323.md#sym-322111)

Комментарий исходника

```
Update the cached caption / keywords for an indexed asset. No-op if the
ID is absent (e.g. the store was cleared by a newer search mid-fetch).

@param AssetID   Asset identifier to update.
@param Caption   New caption text. Moved into the store.
@param Keywords  New keyword list. Moved into the store.
```

<a id="sym-322134"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Find

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 47 · prototype

```
const FAssetScores * UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Find(int64 AssetID) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322112)

<a id="sym-322135"></a>

## UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Num

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 48 · function

```
int32 UE::SemanticSearch::ContentBrowser::FSearchResultScoreStore::Num() const
```

Возвращает результат EntryIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает EntryIDs.Num()
```

<a id="sym-322136"></a>

## UE::SemanticSearch::ContentBrowser::RegisterScoreBadgeGenerator

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 56 · prototype

```
void UE::SemanticSearch::ContentBrowser::RegisterScoreBadgeGenerator()
```

[Разбор связанной реализации](symbols-0323.md#sym-322128)

<a id="sym-322137"></a>

## UE::SemanticSearch::ContentBrowser::UnregisterScoreBadgeGenerator

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SearchResultScoreStore.h, строка 57 · prototype

```
void UE::SemanticSearch::ContentBrowser::UnregisterScoreBadgeGenerator()
```

[Разбор связанной реализации](symbols-0323.md#sym-322129)

<a id="sym-322138"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSemanticSearchCB,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-322139"></a>

## UE::SemanticSearch::ContentBrowser::Private::ShouldForceSequentialContentBrowserSearch

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 60 · function

```
bool UE::SemanticSearch::ContentBrowser::Private::ShouldForceSequentialContentBrowserSearch()
```

AST · строки 60–63

```
62 Возвращает CVarForceSequentialContentBrowserSearch.GetValueOnAnyThread() != 0
```

<a id="sym-322140"></a>

## UE::SemanticSearch::ContentBrowser::Private::DispatchBackgroundOrInline

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 66 · function

```
void UE::SemanticSearch::ContentBrowser::Private::DispatchBackgroundOrInline(FuncType && Func)
```

AST · строки 66–76

```
68 Если (ShouldForceSequentialContentBrowserSearch())
70   Вызывает Func()
72 Иначе
74   Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, Forward<FuncType>(Func))
```

<a id="sym-322141"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 83 · prototype

```
TSharedRef<SWidget> UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget()
```

[Разбор связанной реализации](symbols-0323.md#sym-322172)

<a id="sym-322142"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::HasPendingResults

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 85 · function

```
bool UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::HasPendingResults() const
```

AST · строки 85–85

```
85 Возвращает bHasInFlightRequest
```

<a id="sym-322143"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnSearchTextChanged

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 87 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnSearchTextChanged(const FText & NewText)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-322144"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnSearchTextCommitted

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 89 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnSearchTextCommitted(const FText & NewText,ETextCommit::Type)
```

AST · строки 89–98

```
91 Если (NewText.EqualTo(ActiveQuery))
93   Завершает вызов без значения
96 Вызывает RequestQuickFrontendListRefresh()
97 Записывает в ActiveQuery значение NewText
```

<a id="sym-322145"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnItemsAvailable

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 100 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnItemsAvailable(TArrayView<const TSharedPtr<FAssetViewItem>> Items)
```

AST · строки 100–136

```
102 Вызывает CurrentItems.Append(Items)
107 Если (bHasActiveResults && bHasInFlightRequest)
109   Записывает в bHasInFlightRequest значение false
110   Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "OnItemsAvailable: finalizing in-flight request (Epoch=%u, Query='%ls', IncomingItems=%d, CurrentItems=%d, LastMatched=%d)", ActiveEpoch, *ActiveQuery.ToString(), Items.Num(), CurrentItems.Num(), LastMatchedItems.Num())
112   Вызывает PublishMatchingItems()
113   Завершает вызов без значения
116 Если (Items.IsEmpty())
118   Завершает вызов без значения
121 Если (ActiveQuery.IsEmpty())
123   Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "OnItemsAvailable: empty query passing items through unfiltered (Epoch=%u, IncomingItems=%d, CurrentItems=%d)", ActiveEpoch, Items.Num(), CurrentItems.Num())
127   Объявляет — TArray<TSharedPtr<FAssetViewItem>> Passthrough(Items.GetData(), Items.Num());
128   Вызывает PublishResults(Passthrough)
130 Иначе
130   Если (bHasActiveResults)
132     Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "OnItemsAvailable: re-publishing matching items for late-arriving batch (Epoch=%u, Query='%ls', IncomingItems=%d, LastMatched=%d)", ActiveEpoch, *ActiveQuery.ToString(), Items.Num(), LastMatchedItems.Num())
134     Вызывает PublishMatchingItems()
```

<a id="sym-322146"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::IsSortOverridden

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 138 · function

```
bool UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::IsSortOverridden() const
```

AST · строки 138–138

```
138 Возвращает !ActiveQuery.IsEmpty()
```

<a id="sym-322147"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SortItemList

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 140 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SortItemList(TArrayView<TSharedPtr<FAssetViewItem>> Items)
```

AST · строки 140–143

```
141 Пустое тело функции.
```

<a id="sym-322148"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnAllKnownItemsAvailableImplementation

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 150 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnAllKnownItemsAvailableImplementation()
```

AST · строки 150–165

```
152 Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "OnAllKnownItemsAvailable (Epoch=%u, Query='%ls', CurrentItems=%d, PendingEmbedding=%ls)", ActiveEpoch, *ActiveQuery.ToString(), CurrentItems.Num(), PendingQueryEmbedding.IsSet() ? TEXT("yes") : TEXT("no"))
154 Записывает в bAllKnownItemsAvailable значение true
156 Если (!PendingQueryEmbedding.IsSet())
158   Завершает вызов без значения
161 Объявляет — TArray<float> Embedding = MoveTemp(*PendingQueryEmbedding);
162 Объявляет — const uint32 Epoch = PendingQueryEmbeddingEpoch;
163 Вызывает PendingQueryEmbedding.Reset()
164 Вызывает DispatchHybridSearch(MoveTemp(Embedding), Epoch)
```

<a id="sym-322149"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnFilteringResetImplementation

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 173 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::OnFilteringResetImplementation()
```

AST · строки 173–197

```
175 Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "Filtering reset — invalidating in-flight async work (OldEpoch=%u, NewEpoch=%u, Query='%ls', CurrentItems=%d, LastMatched=%d, HadInFlight=%ls, HadActiveResults=%ls)", ActiveEpoch, ActiveEpoch + 1, *ActiveQuery.ToString(), CurrentItems.Num(), LastMatchedItems.Num(), bHasInFlightRequest ? TEXT("yes") : TEXT("no"), bHasActiveResults ? TEXT("yes") : TEXT("no"))
178 Операция — ++ActiveEpoch
179 Записывает в bHasInFlightRequest значение false
180 Вызывает CurrentItems.Reset()
181 Вызывает LastMatchedItems.Reset()
182 Записывает в bHasActiveResults значение false
183 Записывает в bAllKnownItemsAvailable значение false
184 Вызывает PendingQueryEmbedding.Reset()
185 Вызывает FSearchResultScoreStore::Get().Clear()
187 Если (ActiveQuery.IsEmpty())
189   Вызывает SetUserSearching(false)
190   Завершает вызов без значения
192 Иначе
194   Вызывает SetUserSearching(true)
195   Вызывает SubmitQueryAsync(ActiveQuery.ToString())
```

<a id="sym-322150"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::HandleFindSimilar

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 201 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::HandleFindSimilar(const FString & AssetPath)
```

AST · строки 201–252

```
203 Объявляет — FSemanticSearchIndexStats Stats = FHybridSearchIndex::Get().GetCachedIndexStats();
204 Если (Stats.VectorCount == 0)
206   Вызывает UE_LOGF(LogSemanticSearchCB, Warning, "Find Similar: index is empty, nothing to compare against (%ls)", *AssetPath)
207   Вызывает FinalizeEmptyResults()
208   Завершает вызов без значения
211 Объявляет — const int64 AssetID = GetAssetIndexID(AssetPath);
213 Операция — ++ActiveEpoch
214 Записывает в bHasInFlightRequest значение true
215 Записывает в bIsSimilaritySearch значение true
216 Объявляет — const uint32 Epoch = ActiveEpoch;
218 Объявляет — TWeakPtr<FSemanticSearchAssetViewOverride> WeakSelf = AsShared();
219 Вызывает FHybridSearchIndex::Get().ExtractEmbeddingsAsync({ AssetID }, [WeakSelf, Epoch, AssetPath](TArray<int64>&& IDs, TArray<float>&& Vectors, int32 Dimension) mutable { TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin(); if (!Self || Self->ActiveEpoch != Epoch) { return; } if (IDs.IsEmpty() || Vectors.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Warning, "Find Similar: '%ls' is not in the semantic index — returning no results", *AssetPath); Self->FinalizeEmptyResults(); return; } UE_LOGF(LogSemanticSearchCB, Verbose, "Find Similar: extracted embedding for '%ls' (Epoch=%u, Dim=%d, VectorCount=%d)", *AssetPath, Epoch, Dimension, IDs.Num()); TArray<float> Embedding(Vectors.GetData(), Dimension); // PQ reconstruction is lossy: renormalize so the find-similar query // matches the text-query path (which the provider returns at ||v||=1). float NormSq = 0.0f; for (float V : Embedding) { NormSq += V * V; } if (NormSq > UE_SMALL_NUMBER) { const float InvNorm = FMath::InvSqrt(NormSq); for (float& V : Embedding) { V *= InvNorm; } } Self->DispatchHybridSearch(MoveTemp(Embedding), Epoch); })
```

<a id="sym-322151"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::HandleFindSimilar::__anonc4ff361b0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 221 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::HandleFindSimilar::__anonc4ff361b0102(TArray<int64>&& IDs, TArray<float>&& Vectors, int32 Dimension)
```

Лямбда AST · строки 221–251

```
220 Захват лямбды — [WeakSelf, Epoch, AssetPath]
222 Объявляет — TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin();
223 Если (!Self || Self->ActiveEpoch != Epoch)
225   Завершает вызов без значения
228 Если (IDs.IsEmpty() || Vectors.IsEmpty())
230   Вызывает UE_LOGF(LogSemanticSearchCB, Warning, "Find Similar: '%ls' is not in the semantic index — returning no results", *AssetPath)
231   Вызывает Self->FinalizeEmptyResults()
232   Завершает вызов без значения
236 Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "Find Similar: extracted embedding for '%ls' (Epoch=%u, Dim=%d, VectorCount=%d)", *AssetPath, Epoch, Dimension, IDs.Num())
238 Объявляет — TArray<float> Embedding(Vectors.GetData(), Dimension);
242 Объявляет — float NormSq = 0.0f;
243 Перебор — for (float V : Embedding)
243   Обновляет NormSq операцией += с V * V
244 Если (NormSq > UE_SMALL_NUMBER)
246   Объявляет — const float InvNorm = FMath::InvSqrt(NormSq);
247   Перебор — for (float& V : Embedding)
247     Обновляет V операцией *= с InvNorm
250 Вызывает Self->DispatchHybridSearch(MoveTemp(Embedding), Epoch)
```

<a id="sym-322152"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::FinalizeEmptyResults

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 258 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::FinalizeEmptyResults()
```

AST · строки 258–264

```
260 Вызывает LastMatchedItems.Reset()
261 Записывает в bHasActiveResults значение true
262 Записывает в bHasInFlightRequest значение true
263 Вызывает FSearchResultScoreStore::Get().Clear()
```

<a id="sym-322153"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SubmitQueryAsync

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 266 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SubmitQueryAsync(FString QueryText)
```

AST · строки 266–322

```
269 Объявляет — static const FString FindSimilarPrefix = TEXT("/find-similar ");
270 Объявляет — const bool bIsFindSimilar = QueryText.StartsWith(FindSimilarPrefix);
272 Если (FEngineAnalytics::IsAvailable())
274   Объявляет — TArray<FAnalyticsEventAttribute> Attrs;
275   Вызывает Attrs.Emplace(TEXT("Type"), bIsFindSimilar ? TEXT("FindSimilar") : TEXT("Text"))
276   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.SemanticSearch.Query"), Attrs)
279 Если (bIsFindSimilar)
281   Вызывает HandleFindSimilar(QueryText.RightChop(FindSimilarPrefix.Len()))
282   Завершает вызов без значения
285 Записывает в bIsSimilaritySearch значение false
286 Объявляет — TSharedPtr<IEmbeddingProvider> Provider = ISemanticSearchModule::Get().GetEmbeddingProvider();
287 Если (!Provider)
289   Вызывает UE_LOGF(LogSemanticSearchCB, Warning, "No embedding provider registered.")
290   Завершает вызов без значения
293 Операция — ++ActiveEpoch
294 Записывает в bHasInFlightRequest значение true
295 Объявляет — const uint32 Epoch = ActiveEpoch;
297 Объявляет — TWeakPtr<FSemanticSearchAssetViewOverride> WeakSelf = AsShared();
298 Вызывает Provider->GenerateEmbeddingAsync(QueryText, [WeakSelf, Epoch](FEmbeddingResponse&& Response) mutable { // Provider callback may arrive on any thread; marshal to GT before // touching any shared state. AsyncTask(ENamedThreads::GameThread, [WeakSelf, Epoch, Response = MoveTemp(Response)]() mutable { TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin(); if (!Self || Self->ActiveEpoch != Epoch) { return; } if (Response.ErrorMessage.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Verbose, "Query embedding generated (Epoch=%u, Query='%ls', EmbeddingSize=%d)", Epoch, *Self->ActiveQuery.ToString(), Response.Embedding.Num()); Self->DispatchHybridSearch(MoveTemp(Response.Embedding), Epoch); } else { UE_LOGF(LogSemanticSearchCB, Warning, "Query embedding failed: %ls", *Response.ErrorMessage); Self->bHasInFlightRequest = false; } }); }, nullptr)
```

<a id="sym-322154"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SubmitQueryAsync::__anonc4ff361b0202

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 299 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SubmitQueryAsync::__anonc4ff361b0202(FEmbeddingResponse&& Response)
```

Лямбда AST · строки 299–321

```
298 Захват лямбды — [WeakSelf, Epoch]
302 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSelf, Epoch, Response = MoveTemp(Response)]() mutable { TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin(); if (!Self || Self->ActiveEpoch != Epoch) { return; } if (Response.ErrorMessage.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Verbose, "Query embedding generated (Epoch=%u, Query='%ls', EmbeddingSize=%d)", Epoch, *Self->ActiveQuery.ToString(), Response.Embedding.Num()); Self->DispatchHybridSearch(MoveTemp(Response.Embedding), Epoch); } else { UE_LOGF(LogSemanticSearchCB, Warning, "Query embedding failed: %ls", *Response.ErrorMessage); Self->bHasInFlightRequest = false; } })
```

<a id="sym-322155"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SubmitQueryAsync::__anonc4ff361b0202::__anonc4ff361b0302

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 303 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::SubmitQueryAsync::__anonc4ff361b0202::__anonc4ff361b0302()
```

Лямбда AST · строки 303–320

```
302 Захват лямбды — [WeakSelf, Epoch, Response = MoveTemp(Response)]
304 Объявляет — TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin();
305 Если (!Self || Self->ActiveEpoch != Epoch)
307   Завершает вызов без значения
309 Если (Response.ErrorMessage.IsEmpty())
311   Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "Query embedding generated (Epoch=%u, Query='%ls', EmbeddingSize=%d)", Epoch, *Self->ActiveQuery.ToString(), Response.Embedding.Num())
313   Вызывает Self->DispatchHybridSearch(MoveTemp(Response.Embedding), Epoch)
315 Иначе
317   Вызывает UE_LOGF(LogSemanticSearchCB, Warning, "Query embedding failed: %ls", *Response.ErrorMessage)
318   Записывает в Self->bHasInFlightRequest значение false
```

<a id="sym-322156"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 324 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch(TArray<float> && QueryEmbedding,uint32 Epoch)
```

AST · строки 324–604

```
326 Если (ActiveEpoch != Epoch)
328   Завершает вызов без значения
335 Если (!bAllKnownItemsAvailable)
337   Записывает в PendingQueryEmbedding значение MoveTemp(QueryEmbedding)
338   Записывает в PendingQueryEmbeddingEpoch значение Epoch
339   Завершает вызов без значения
342 Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "DispatchHybridSearch: running hybrid search (Epoch=%u, Query='%ls', CurrentItems=%d, Similarity=%ls)", Epoch, *ActiveQuery.ToString(), CurrentItems.Num(), bIsSimilaritySearch ? TEXT("yes") : TEXT("no"))
344 Если (CurrentItems.IsEmpty())
346   Записывает в bHasInFlightRequest значение false
347   Завершает вызов без значения
350 Объявляет — const double DispatchStartSeconds = FPlatformTime::Seconds();
353 Объявляет — const int32 NumItems = CurrentItems.Num();
354 Объявляет — TArray<FString> ItemPaths;
355 Вызывает ItemPaths.SetNum(NumItems)
356 Объявляет — TArray<TSharedPtr<FAssetViewItem>> ItemPtrs;
357 Вызывает ItemPtrs.SetNum(NumItems)
359 Объявляет — constexpr int32 MinBatchSize = 8192;
360 Вызывает ParallelFor(TEXT("SemanticSearchCB_BuildIDFilter"), NumItems, MinBatchSize, [this, &ItemPaths, &ItemPtrs](int32 Index) { const TSharedPtr<FAssetViewItem>& Item = CurrentItems[Index]; if (!Item.IsValid()) { return; } const FContentBrowserItem& CBItem = Item->GetItem(); if (!CBItem.IsFile()) { return; } FString Path; if (!CBItem.AppendItemObjectPath(Path)) { return; } ItemPaths[Index] = MoveTemp(Path); ItemPtrs[Index] = Item; })
384 Объявляет — FString QueryText = bIsSimilaritySearch ? FString() : ActiveQuery.ToString();
385 Объявляет — TWeakPtr<FSemanticSearchAssetViewOverride> WeakSelf = AsShared();
386 Объявляет — const bool bSimilarity = bIsSimilaritySearch;
387 Объявляет — const USemanticSearchSettings* Settings = USemanticSearchSettings::Get();
388 Объявляет — const float DistanceCutoff = bSimilarity ? (Settings ? Settings->SimilarityDistanceCutoff : 0.8f) : (Settings ? Settings->VectorDistanceCutoff : 1.25f);
392 Вызывает DispatchBackgroundOrInline( [WeakSelf, Epoch, bSimilarity, DistanceCutoff, NumItems, DispatchStartSeconds, QueryText = MoveTemp(QueryText), QueryEmbedding = MoveTemp(QueryEmbedding), ItemPaths = MoveTemp(ItemPaths), ItemPtrs = MoveTemp(ItemPtrs)]() mutable { constexpr int32 BuildMinBatchSize = 8192; TArray<int64> EntryIDs; TArray<TWeakPtr<FAssetViewItem>> EntryItems; EntryIDs.SetNumUninitialized(NumItems); EntryItems.SetNum(NumItems); const uint32 HashSize = NumItems > 0 ? FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo((uint32)NumItems)) : 32u; FHashTable IDHashTable(HashSize, (uint32)NumItems); std::atomic<int32> NextSlot{0}; ParallelFor(TEXT("SemanticSearchCB_BuildEntries"), NumItems, BuildMinBatchSize, [&ItemPaths, &ItemPtrs, &EntryIDs, &EntryItems, &IDHashTable, &NextSlot](int32 i) { if (ItemPaths[i].IsEmpty()) { return; } const int64 ID = GetAssetIndexID(ItemPaths[i]); const int32 Slot = NextSlot.fetch_add(1, std::memory_order_relaxed); EntryIDs[Slot] = ID; EntryItems[Slot] = ItemPtrs[i]; IDHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)Slot); }); const int32 NumEntries = NextSlot.load(std::memory_order_relaxed); EntryIDs.SetNum(NumEntries, EAllowShrinking::No); EntryItems.SetNum(NumEntries, EAllowShrinking::No); // Empty QueryText on similarity search forces vector-only ranking (skips BM25). const int32 K = EntryIDs.Num(); TConstArrayView<int64> IDFilterView(EntryIDs); const double SearchAsyncStartSeconds = FPlatformTime::Seconds(); ISemanticSearchModule::Get().SearchAsync( QueryText, QueryEmbedding, K, IDFilterView, DistanceCutoff, [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, SearchAsyncStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable)](TArray<FHybridSearchResult>&& Results) mutable { const double SearchAsyncElapsedMs = (FPlatformTime::Seconds() - SearchAsyncStartSeconds) * 1000.0; UE_LOGF(LogSemanticSearchCB, Verbose, "SearchAsync round-trip latency %.4f ms (Epoch=%u, Results=%d)", SearchAsyncElapsedMs, Epoch, Results.Num()); // Bail out if the search is cancel TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin(); if (!Self || Self->ActiveEpoch != Epoch) { return; } DispatchBackgroundOrInline( [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable), Results = MoveTemp(Results)]() mutable { struct FScoreEntry { TSharedPtr<FAssetViewItem> Item; int64 ID = -1; FAssetScores Scores; // Populated on the game thread after the parallel mapping pass — // Legacy_TryGetAssetData is GT-only. Default-constructed entries FAssetData AssetData; }; const int32 NumResults = Results.Num(); TArray<FScoreEntry> Scores; Scores.SetNum(NumResults); constexpr int32 ResultsMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_MapResults"), NumResults, ResultsMinBatchSize, [&Results, &EntryIDs, &EntryItems, &IDHashTable, &Scores, bSimilarity, DistanceCutoff](int32 i) { const FHybridSearchResult& Result = Results[i]; const bool bHasKeywordMatch = !bSimilarity && Result.BM25Score > 0.0f; const bool bHasSemanticMatch = Result.VectorDistance >= 0.0f; if (!bHasKeywordMatch && !bHasSemanticMatch) { return; } const uint32 ResultHash = (uint32)MurmurFinalize64((uint64)Result.ID); for (uint32 idx = IDHashTable.First(ResultHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx)) { if (EntryIDs[idx] == Result.ID) { if (TSharedPtr<FAssetViewItem> Item = EntryItems[idx].Pin()) { Scores[i] = FScoreEntry{ MoveTemp(Item), Result.ID, { Result.RRFScore, Result.VectorDistance, Result.BM25Score } }; } break; } } }); // Perserve the order of items Scores.RemoveAll([](const FScoreEntry& Entry) { return !Entry.Item.IsValid(); }); const int32 NumScoreEntries = Scores.Num(); TArray<int64> ScoreEntryIDs; TArray<FAssetScores> ScoreEntryValues; ScoreEntryIDs.SetNum(NumScoreEntries); ScoreEntryValues.SetNum(NumScoreEntries); const uint32 ScoreHashSize = NumScoreEntries > 0 ? FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo((uint32)NumScoreEntries)) : 32u; FHashTable ScoreHashTable(ScoreHashSize, (uint32)NumScoreEntries); constexpr int32 ScoreBuildMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_BuildScoreStore"), NumScoreEntries, ScoreBuildMinBatchSize, [&Scores, &ScoreEntryIDs, &ScoreEntryValues, &ScoreHashTable](int32 i) { const int64 ID = Scores[i].ID; ScoreEntryIDs[i] = ID; ScoreEntryValues[i] = MoveTemp(Scores[i].Scores); ScoreHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)i); }); AsyncTask(ENamedThreads::GameThread, [WeakSelf, Epoch, DispatchStartSeconds, Scores = MoveTemp(Scores), ScoreEntryIDs = MoveTemp(ScoreEntryIDs), ScoreEntryValues = MoveTemp(ScoreEntryValues), ScoreHashTable = MoveTemp(ScoreHashTable)]() mutable { // Bail if canceled TSharedPtr<FSemanticSearchAssetViewOverride> GTSelf = WeakSelf.Pin(); if (!GTSelf || GTSelf->ActiveEpoch != Epoch) { return; } const int32 NumScores = Scores.Num(); GTSelf->LastMatchedItems.Reset(NumScores); GTSelf->LastMatchedItems.SetNum(NumScores); constexpr int32 ExtractMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_ExtractAssetData"), NumScores, ExtractMinBatchSize, [&Scores, &GTSelf](int32 i) { FScoreEntry& Entry = Scores[i]; if (Entry.Item.IsValid()) { Entry.Item->GetItem().Legacy_TryGetAssetData(Entry.AssetData); } GTSelf->LastMatchedItems[i] = MoveTemp(Entry.Item); }); FSearchResultScoreStore::Get().Set(MoveTemp(ScoreEntryIDs), MoveTemp(ScoreEntryValues), MoveTemp(ScoreHashTable)); // Eager-fetch captions + keywords for the tooltip. DDC hits are cheap; // a miss triggers a rebuild but indexed assets should be cached. DispatchBackgroundOrInline( [Scores = MoveTemp(Scores)]() mutable { FAssetProcessorManager& Manager = FAssetProcessorManager::Get(); for (FScoreEntry& Entry : Scores) { if (!Entry.AssetData.IsValid()) { continue; } const int64 AssetID = Entry.ID; Manager.GetCaptionData(Entry.AssetData, [AssetID](FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty()) { return; } AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); }); }); } }); GTSelf->bHasActiveResults = true; if (!GTSelf->LastMatchedItems.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Verbose, "Publish: publishing %d matching items (Epoch=%u, Query='%ls', Similarity=%ls)", GTSelf->LastMatchedItems.Num(), GTSelf->ActiveEpoch, *GTSelf->ActiveQuery.ToString(), GTSelf->bIsSimilaritySearch ? TEXT("yes") : TEXT("no")); GTSelf->bHasInFlightRequest = false; GTSelf->PublishMatchingItems(); } const double ElapsedMs = (FPlatformTime::Seconds() - DispatchStartSeconds) * 1000.0; UE_LOGF(LogSemanticSearchCB, Verbose, "DispatchHybridSearch: end-to-end latency %.4f ms (Epoch=%u, Query='%ls', Published=%d)", ElapsedMs, Epoch, *GTSelf->ActiveQuery.ToString(), GTSelf->LastMatchedItems.Num()); }); }); }); })
```

<a id="sym-322157"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0402

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 362 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0402(int32 Index)
```

Лямбда AST · строки 362–380

```
361 Захват лямбды — [this, &ItemPaths, &ItemPtrs]
363 Объявляет — const TSharedPtr<FAssetViewItem>& Item = CurrentItems[Index];
364 Если (!Item.IsValid())
366   Завершает вызов без значения
368 Объявляет — const FContentBrowserItem& CBItem = Item->GetItem();
369 Если (!CBItem.IsFile())
371   Завершает вызов без значения
373 Объявляет — FString Path;
374 Если (!CBItem.AppendItemObjectPath(Path))
376   Завершает вызов без значения
378 Записывает в ItemPaths[Index] значение MoveTemp(Path)
379 Записывает в ItemPtrs[Index] значение Item
```

<a id="sym-322158"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 398 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502()
```

Лямбда AST · строки 398–603

```
393 Захват лямбды — [WeakSelf, Epoch, bSimilarity, DistanceCutoff, NumItems, DispatchStartSeconds, QueryText = MoveTemp(QueryText), QueryEmbedding = MoveTemp(QueryEmbedding), ItemPaths = MoveTemp(ItemPaths), ItemPtrs = MoveTemp(ItemPtrs)]
399 Объявляет — constexpr int32 BuildMinBatchSize = 8192;
401 Объявляет — TArray<int64> EntryIDs;
402 Объявляет — TArray<TWeakPtr<FAssetViewItem>> EntryItems;
403 Вызывает EntryIDs.SetNumUninitialized(NumItems)
404 Вызывает EntryItems.SetNum(NumItems)
406 Объявляет — const uint32 HashSize = NumItems > 0 ? FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo((uint32)NumItems)) : 32u;
409 Объявляет — FHashTable IDHashTable(HashSize, (uint32)NumItems);
411 Объявляет — std::atomic<int32> NextSlot{0};
412 Вызывает ParallelFor(TEXT("SemanticSearchCB_BuildEntries"), NumItems, BuildMinBatchSize, [&ItemPaths, &ItemPtrs, &EntryIDs, &EntryItems, &IDHashTable, &NextSlot](int32 i) { if (ItemPaths[i].IsEmpty()) { return; } const int64 ID = GetAssetIndexID(ItemPaths[i]); const int32 Slot = NextSlot.fetch_add(1, std::memory_order_relaxed); EntryIDs[Slot] = ID; EntryItems[Slot] = ItemPtrs[i]; IDHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)Slot); })
426 Объявляет — const int32 NumEntries = NextSlot.load(std::memory_order_relaxed);
427 Вызывает EntryIDs.SetNum(NumEntries, EAllowShrinking::No)
428 Вызывает EntryItems.SetNum(NumEntries, EAllowShrinking::No)
431 Объявляет — const int32 K = EntryIDs.Num();
432 Объявляет — TConstArrayView<int64> IDFilterView(EntryIDs);
433 Объявляет — const double SearchAsyncStartSeconds = FPlatformTime::Seconds();
434 Вызывает ISemanticSearchModule::Get().SearchAsync( QueryText, QueryEmbedding, K, IDFilterView, DistanceCutoff, [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, SearchAsyncStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable)](TArray<FHybridSearchResult>&& Results) mutable { const double SearchAsyncElapsedMs = (FPlatformTime::Seconds() - SearchAsyncStartSeconds) * 1000.0; UE_LOGF(LogSemanticSearchCB, Verbose, "SearchAsync round-trip latency %.4f ms (Epoch=%u, Results=%d)", SearchAsyncElapsedMs, Epoch, Results.Num()); // Bail out if the search is cancel TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin(); if (!Self || Self->ActiveEpoch != Epoch) { return; } DispatchBackgroundOrInline( [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable), Results = MoveTemp(Results)]() mutable { struct FScoreEntry { TSharedPtr<FAssetViewItem> Item; int64 ID = -1; FAssetScores Scores; // Populated on the game thread after the parallel mapping pass — // Legacy_TryGetAssetData is GT-only. Default-constructed entries FAssetData AssetData; }; const int32 NumResults = Results.Num(); TArray<FScoreEntry> Scores; Scores.SetNum(NumResults); constexpr int32 ResultsMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_MapResults"), NumResults, ResultsMinBatchSize, [&Results, &EntryIDs, &EntryItems, &IDHashTable, &Scores, bSimilarity, DistanceCutoff](int32 i) { const FHybridSearchResult& Result = Results[i]; const bool bHasKeywordMatch = !bSimilarity && Result.BM25Score > 0.0f; const bool bHasSemanticMatch = Result.VectorDistance >= 0.0f; if (!bHasKeywordMatch && !bHasSemanticMatch) { return; } const uint32 ResultHash = (uint32)MurmurFinalize64((uint64)Result.ID); for (uint32 idx = IDHashTable.First(ResultHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx)) { if (EntryIDs[idx] == Result.ID) { if (TSharedPtr<FAssetViewItem> Item = EntryItems[idx].Pin()) { Scores[i] = FScoreEntry{ MoveTemp(Item), Result.ID, { Result.RRFScore, Result.VectorDistance, Result.BM25Score } }; } break; } } }); // Perserve the order of items Scores.RemoveAll([](const FScoreEntry& Entry) { return !Entry.Item.IsValid(); }); const int32 NumScoreEntries = Scores.Num(); TArray<int64> ScoreEntryIDs; TArray<FAssetScores> ScoreEntryValues; ScoreEntryIDs.SetNum(NumScoreEntries); ScoreEntryValues.SetNum(NumScoreEntries); const uint32 ScoreHashSize = NumScoreEntries > 0 ? FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo((uint32)NumScoreEntries)) : 32u; FHashTable ScoreHashTable(ScoreHashSize, (uint32)NumScoreEntries); constexpr int32 ScoreBuildMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_BuildScoreStore"), NumScoreEntries, ScoreBuildMinBatchSize, [&Scores, &ScoreEntryIDs, &ScoreEntryValues, &ScoreHashTable](int32 i) { const int64 ID = Scores[i].ID; ScoreEntryIDs[i] = ID; ScoreEntryValues[i] = MoveTemp(Scores[i].Scores); ScoreHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)i); }); AsyncTask(ENamedThreads::GameThread, [WeakSelf, Epoch, DispatchStartSeconds, Scores = MoveTemp(Scores), ScoreEntryIDs = MoveTemp(ScoreEntryIDs), ScoreEntryValues = MoveTemp(ScoreEntryValues), ScoreHashTable = MoveTemp(ScoreHashTable)]() mutable { // Bail if canceled TSharedPtr<FSemanticSearchAssetViewOverride> GTSelf = WeakSelf.Pin(); if (!GTSelf || GTSelf->ActiveEpoch != Epoch) { return; } const int32 NumScores = Scores.Num(); GTSelf->LastMatchedItems.Reset(NumScores); GTSelf->LastMatchedItems.SetNum(NumScores); constexpr int32 ExtractMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_ExtractAssetData"), NumScores, ExtractMinBatchSize, [&Scores, &GTSelf](int32 i) { FScoreEntry& Entry = Scores[i]; if (Entry.Item.IsValid()) { Entry.Item->GetItem().Legacy_TryGetAssetData(Entry.AssetData); } GTSelf->LastMatchedItems[i] = MoveTemp(Entry.Item); }); FSearchResultScoreStore::Get().Set(MoveTemp(ScoreEntryIDs), MoveTemp(ScoreEntryValues), MoveTemp(ScoreHashTable)); // Eager-fetch captions + keywords for the tooltip. DDC hits are cheap; // a miss triggers a rebuild but indexed assets should be cached. DispatchBackgroundOrInline( [Scores = MoveTemp(Scores)]() mutable { FAssetProcessorManager& Manager = FAssetProcessorManager::Get(); for (FScoreEntry& Entry : Scores) { if (!Entry.AssetData.IsValid()) { continue; } const int64 AssetID = Entry.ID; Manager.GetCaptionData(Entry.AssetData, [AssetID](FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty()) { return; } AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); }); }); } }); GTSelf->bHasActiveResults = true; if (!GTSelf->LastMatchedItems.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Verbose, "Publish: publishing %d matching items (Epoch=%u, Query='%ls', Similarity=%ls)", GTSelf->LastMatchedItems.Num(), GTSelf->ActiveEpoch, *GTSelf->ActiveQuery.ToString(), GTSelf->bIsSimilaritySearch ? TEXT("yes") : TEXT("no")); GTSelf->bHasInFlightRequest = false; GTSelf->PublishMatchingItems(); } const double ElapsedMs = (FPlatformTime::Seconds() - DispatchStartSeconds) * 1000.0; UE_LOGF(LogSemanticSearchCB, Verbose, "DispatchHybridSearch: end-to-end latency %.4f ms (Epoch=%u, Query='%ls', Published=%d)", ElapsedMs, Epoch, *GTSelf->ActiveQuery.ToString(), GTSelf->LastMatchedItems.Num()); }); }); })
```

<a id="sym-322159"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0602

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 414 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0602(int32 i)
```

Лямбда AST · строки 414–424

```
413 Захват лямбды — [&ItemPaths, &ItemPtrs, &EntryIDs, &EntryItems, &IDHashTable, &NextSlot]
415 Если (ItemPaths[i].IsEmpty())
417   Завершает вызов без значения
419 Объявляет — const int64 ID = GetAssetIndexID(ItemPaths[i]);
420 Объявляет — const int32 Slot = NextSlot.fetch_add(1, std::memory_order_relaxed);
421 Записывает в EntryIDs[Slot] значение ID
422 Записывает в EntryItems[Slot] значение ItemPtrs[i]
423 Вызывает IDHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)Slot)
```

<a id="sym-322160"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 438 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702(TArray<FHybridSearchResult>&& Results)
```

Лямбда AST · строки 438–602

```
436 Захват лямбды — [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, SearchAsyncStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable)]
439 Объявляет — const double SearchAsyncElapsedMs = (FPlatformTime::Seconds() - SearchAsyncStartSeconds) * 1000.0;
440 Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "SearchAsync round-trip latency %.4f ms (Epoch=%u, Results=%d)", SearchAsyncElapsedMs, Epoch, Results.Num())
444 Объявляет — TSharedPtr<FSemanticSearchAssetViewOverride> Self = WeakSelf.Pin();
445 Если (!Self || Self->ActiveEpoch != Epoch)
447   Завершает вызов без значения
450 Вызывает DispatchBackgroundOrInline( [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable), Results = MoveTemp(Results)]() mutable { struct FScoreEntry { TSharedPtr<FAssetViewItem> Item; int64 ID = -1; FAssetScores Scores; // Populated on the game thread after the parallel mapping pass — // Legacy_TryGetAssetData is GT-only. Default-constructed entries FAssetData AssetData; }; const int32 NumResults = Results.Num(); TArray<FScoreEntry> Scores; Scores.SetNum(NumResults); constexpr int32 ResultsMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_MapResults"), NumResults, ResultsMinBatchSize, [&Results, &EntryIDs, &EntryItems, &IDHashTable, &Scores, bSimilarity, DistanceCutoff](int32 i) { const FHybridSearchResult& Result = Results[i]; const bool bHasKeywordMatch = !bSimilarity && Result.BM25Score > 0.0f; const bool bHasSemanticMatch = Result.VectorDistance >= 0.0f; if (!bHasKeywordMatch && !bHasSemanticMatch) { return; } const uint32 ResultHash = (uint32)MurmurFinalize64((uint64)Result.ID); for (uint32 idx = IDHashTable.First(ResultHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx)) { if (EntryIDs[idx] == Result.ID) { if (TSharedPtr<FAssetViewItem> Item = EntryItems[idx].Pin()) { Scores[i] = FScoreEntry{ MoveTemp(Item), Result.ID, { Result.RRFScore, Result.VectorDistance, Result.BM25Score } }; } break; } } }); // Perserve the order of items Scores.RemoveAll([](const FScoreEntry& Entry) { return !Entry.Item.IsValid(); }); const int32 NumScoreEntries = Scores.Num(); TArray<int64> ScoreEntryIDs; TArray<FAssetScores> ScoreEntryValues; ScoreEntryIDs.SetNum(NumScoreEntries); ScoreEntryValues.SetNum(NumScoreEntries); const uint32 ScoreHashSize = NumScoreEntries > 0 ? FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo((uint32)NumScoreEntries)) : 32u; FHashTable ScoreHashTable(ScoreHashSize, (uint32)NumScoreEntries); constexpr int32 ScoreBuildMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_BuildScoreStore"), NumScoreEntries, ScoreBuildMinBatchSize, [&Scores, &ScoreEntryIDs, &ScoreEntryValues, &ScoreHashTable](int32 i) { const int64 ID = Scores[i].ID; ScoreEntryIDs[i] = ID; ScoreEntryValues[i] = MoveTemp(Scores[i].Scores); ScoreHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)i); }); AsyncTask(ENamedThreads::GameThread, [WeakSelf, Epoch, DispatchStartSeconds, Scores = MoveTemp(Scores), ScoreEntryIDs = MoveTemp(ScoreEntryIDs), ScoreEntryValues = MoveTemp(ScoreEntryValues), ScoreHashTable = MoveTemp(ScoreHashTable)]() mutable { // Bail if canceled TSharedPtr<FSemanticSearchAssetViewOverride> GTSelf = WeakSelf.Pin(); if (!GTSelf || GTSelf->ActiveEpoch != Epoch) { return; } const int32 NumScores = Scores.Num(); GTSelf->LastMatchedItems.Reset(NumScores); GTSelf->LastMatchedItems.SetNum(NumScores); constexpr int32 ExtractMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_ExtractAssetData"), NumScores, ExtractMinBatchSize, [&Scores, &GTSelf](int32 i) { FScoreEntry& Entry = Scores[i]; if (Entry.Item.IsValid()) { Entry.Item->GetItem().Legacy_TryGetAssetData(Entry.AssetData); } GTSelf->LastMatchedItems[i] = MoveTemp(Entry.Item); }); FSearchResultScoreStore::Get().Set(MoveTemp(ScoreEntryIDs), MoveTemp(ScoreEntryValues), MoveTemp(ScoreHashTable)); // Eager-fetch captions + keywords for the tooltip. DDC hits are cheap; // a miss triggers a rebuild but indexed assets should be cached. DispatchBackgroundOrInline( [Scores = MoveTemp(Scores)]() mutable { FAssetProcessorManager& Manager = FAssetProcessorManager::Get(); for (FScoreEntry& Entry : Scores) { if (!Entry.AssetData.IsValid()) { continue; } const int64 AssetID = Entry.ID; Manager.GetCaptionData(Entry.AssetData, [AssetID](FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty()) { return; } AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); }); }); } }); GTSelf->bHasActiveResults = true; if (!GTSelf->LastMatchedItems.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Verbose, "Publish: publishing %d matching items (Epoch=%u, Query='%ls', Similarity=%ls)", GTSelf->LastMatchedItems.Num(), GTSelf->ActiveEpoch, *GTSelf->ActiveQuery.ToString(), GTSelf->bIsSimilaritySearch ? TEXT("yes") : TEXT("no")); GTSelf->bHasInFlightRequest = false; GTSelf->PublishMatchingItems(); } const double ElapsedMs = (FPlatformTime::Seconds() - DispatchStartSeconds) * 1000.0; UE_LOGF(LogSemanticSearchCB, Verbose, "DispatchHybridSearch: end-to-end latency %.4f ms (Epoch=%u, Query='%ls', Published=%d)", ElapsedMs, Epoch, *GTSelf->ActiveQuery.ToString(), GTSelf->LastMatchedItems.Num()); }); })
```

<a id="sym-322161"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 456 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802()
```

Лямбда AST · строки 456–601

```
451 Захват лямбды — [WeakSelf, Epoch, bSimilarity, DistanceCutoff, DispatchStartSeconds, EntryIDs = MoveTemp(EntryIDs), EntryItems = MoveTemp(EntryItems), IDHashTable = MoveTemp(IDHashTable), Results = MoveTemp(Results)]
457 Операция — struct FScoreEntry { TSharedPtr<FAssetViewItem> Item; int64 ID = -1; FAssetScores Scores; // Populated on the game thread after the parallel mapping pass — // Legacy_TryGetAssetData is GT-only. Default-constructed entries FAssetData AssetData; }
467 Объявляет — const int32 NumResults = Results.Num();
468 Объявляет — TArray<FScoreEntry> Scores;
469 Вызывает Scores.SetNum(NumResults)
471 Объявляет — constexpr int32 ResultsMinBatchSize = 8192;
472 Вызывает ParallelFor(TEXT("SemanticSearchCB_MapResults"), NumResults, ResultsMinBatchSize, [&Results, &EntryIDs, &EntryItems, &IDHashTable, &Scores, bSimilarity, DistanceCutoff](int32 i) { const FHybridSearchResult& Result = Results[i]; const bool bHasKeywordMatch = !bSimilarity && Result.BM25Score > 0.0f; const bool bHasSemanticMatch = Result.VectorDistance >= 0.0f; if (!bHasKeywordMatch && !bHasSemanticMatch) { return; } const uint32 ResultHash = (uint32)MurmurFinalize64((uint64)Result.ID); for (uint32 idx = IDHashTable.First(ResultHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx)) { if (EntryIDs[idx] == Result.ID) { if (TSharedPtr<FAssetViewItem> Item = EntryItems[idx].Pin()) { Scores[i] = FScoreEntry{ MoveTemp(Item), Result.ID, { Result.RRFScore, Result.VectorDistance, Result.BM25Score } }; } break; } } })
503 Вызывает Scores.RemoveAll([](const FScoreEntry& Entry) { return !Entry.Item.IsValid(); })
508 Объявляет — const int32 NumScoreEntries = Scores.Num();
509 Объявляет — TArray<int64> ScoreEntryIDs;
510 Объявляет — TArray<FAssetScores> ScoreEntryValues;
511 Вызывает ScoreEntryIDs.SetNum(NumScoreEntries)
512 Вызывает ScoreEntryValues.SetNum(NumScoreEntries)
514 Объявляет — const uint32 ScoreHashSize = NumScoreEntries > 0 ? FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo((uint32)NumScoreEntries)) : 32u;
517 Объявляет — FHashTable ScoreHashTable(ScoreHashSize, (uint32)NumScoreEntries);
519 Объявляет — constexpr int32 ScoreBuildMinBatchSize = 8192;
520 Вызывает ParallelFor(TEXT("SemanticSearchCB_BuildScoreStore"), NumScoreEntries, ScoreBuildMinBatchSize, [&Scores, &ScoreEntryIDs, &ScoreEntryValues, &ScoreHashTable](int32 i) { const int64 ID = Scores[i].ID; ScoreEntryIDs[i] = ID; ScoreEntryValues[i] = MoveTemp(Scores[i].Scores); ScoreHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)i); })
529 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakSelf, Epoch, DispatchStartSeconds, Scores = MoveTemp(Scores), ScoreEntryIDs = MoveTemp(ScoreEntryIDs), ScoreEntryValues = MoveTemp(ScoreEntryValues), ScoreHashTable = MoveTemp(ScoreHashTable)]() mutable { // Bail if canceled TSharedPtr<FSemanticSearchAssetViewOverride> GTSelf = WeakSelf.Pin(); if (!GTSelf || GTSelf->ActiveEpoch != Epoch) { return; } const int32 NumScores = Scores.Num(); GTSelf->LastMatchedItems.Reset(NumScores); GTSelf->LastMatchedItems.SetNum(NumScores); constexpr int32 ExtractMinBatchSize = 8192; ParallelFor(TEXT("SemanticSearchCB_ExtractAssetData"), NumScores, ExtractMinBatchSize, [&Scores, &GTSelf](int32 i) { FScoreEntry& Entry = Scores[i]; if (Entry.Item.IsValid()) { Entry.Item->GetItem().Legacy_TryGetAssetData(Entry.AssetData); } GTSelf->LastMatchedItems[i] = MoveTemp(Entry.Item); }); FSearchResultScoreStore::Get().Set(MoveTemp(ScoreEntryIDs), MoveTemp(ScoreEntryValues), MoveTemp(ScoreHashTable)); // Eager-fetch captions + keywords for the tooltip. DDC hits are cheap; // a miss triggers a rebuild but indexed assets should be cached. DispatchBackgroundOrInline( [Scores = MoveTemp(Scores)]() mutable { FAssetProcessorManager& Manager = FAssetProcessorManager::Get(); for (FScoreEntry& Entry : Scores) { if (!Entry.AssetData.IsValid()) { continue; } const int64 AssetID = Entry.ID; Manager.GetCaptionData(Entry.AssetData, [AssetID](FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty()) { return; } AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); }); }); } }); GTSelf->bHasActiveResults = true; if (!GTSelf->LastMatchedItems.IsEmpty()) { UE_LOGF(LogSemanticSearchCB, Verbose, "Publish: publishing %d matching items (Epoch=%u, Query='%ls', Similarity=%ls)", GTSelf->LastMatchedItems.Num(), GTSelf->ActiveEpoch, *GTSelf->ActiveQuery.ToString(), GTSelf->bIsSimilaritySearch ? TEXT("yes") : TEXT("no")); GTSelf->bHasInFlightRequest = false; GTSelf->PublishMatchingItems(); } const double ElapsedMs = (FPlatformTime::Seconds() - DispatchStartSeconds) * 1000.0; UE_LOGF(LogSemanticSearchCB, Verbose, "DispatchHybridSearch: end-to-end latency %.4f ms (Epoch=%u, Query='%ls', Published=%d)", ElapsedMs, Epoch, *GTSelf->ActiveQuery.ToString(), GTSelf->LastMatchedItems.Num()); })
```

<a id="sym-322162"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0902

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 474 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0902(int32 i)
```

Лямбда AST · строки 474–500

```
473 Захват лямбды — [&Results, &EntryIDs, &EntryItems, &IDHashTable, &Scores, bSimilarity, DistanceCutoff]
475 Объявляет — const FHybridSearchResult& Result = Results[i];
476 Объявляет — const bool bHasKeywordMatch = !bSimilarity && Result.BM25Score > 0.0f;
477 Объявляет — const bool bHasSemanticMatch = Result.VectorDistance >= 0.0f;
479 Если (!bHasKeywordMatch && !bHasSemanticMatch)
481   Завершает вызов без значения
484 Объявляет — const uint32 ResultHash = (uint32)MurmurFinalize64((uint64)Result.ID);
485 Цикл — for (uint32 idx = IDHashTable.First(ResultHash); IDHashTable.IsValid(idx); idx = IDHashTable.Next(idx))
487   Если (EntryIDs[idx] == Result.ID)
489     Если (TSharedPtr<FAssetViewItem> Item = EntryItems[idx].Pin())
491       Записывает в Scores[i] значение FScoreEntry{ MoveTemp(Item), Result.ID, { Result.RRFScore, Result.VectorDistance, Result.BM25Score } }
497     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-322163"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 504 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0a02(const FScoreEntry& Entry)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — []
505 Возвращает !Entry.Item.IsValid()
```

<a id="sym-322164"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 522 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0b02(int32 i)
```

Лямбда AST · строки 522–527

```
521 Захват лямбды — [&Scores, &ScoreEntryIDs, &ScoreEntryValues, &ScoreHashTable]
523 Объявляет — const int64 ID = Scores[i].ID;
524 Записывает в ScoreEntryIDs[i] значение ID
525 Записывает в ScoreEntryValues[i] значение MoveTemp(Scores[i].Scores)
526 Вызывает ScoreHashTable.Add_Concurrent((uint32)MurmurFinalize64((uint64)ID), (uint32)i)
```

<a id="sym-322165"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 534 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02()
```

Лямбда AST · строки 534–600

```
530 Захват лямбды — [WeakSelf, Epoch, DispatchStartSeconds, Scores = MoveTemp(Scores), ScoreEntryIDs = MoveTemp(ScoreEntryIDs), ScoreEntryValues = MoveTemp(ScoreEntryValues), ScoreHashTable = MoveTemp(ScoreHashTable)]
536 Объявляет — TSharedPtr<FSemanticSearchAssetViewOverride> GTSelf = WeakSelf.Pin();
537 Если (!GTSelf || GTSelf->ActiveEpoch != Epoch)
539   Завершает вызов без значения
542 Объявляет — const int32 NumScores = Scores.Num();
543 Вызывает GTSelf->LastMatchedItems.Reset(NumScores)
544 Вызывает GTSelf->LastMatchedItems.SetNum(NumScores)
545 Объявляет — constexpr int32 ExtractMinBatchSize = 8192;
546 Вызывает ParallelFor(TEXT("SemanticSearchCB_ExtractAssetData"), NumScores, ExtractMinBatchSize, [&Scores, &GTSelf](int32 i) { FScoreEntry& Entry = Scores[i]; if (Entry.Item.IsValid()) { Entry.Item->GetItem().Legacy_TryGetAssetData(Entry.AssetData); } GTSelf->LastMatchedItems[i] = MoveTemp(Entry.Item); })
556 Вызывает FSearchResultScoreStore::Get().Set(MoveTemp(ScoreEntryIDs), MoveTemp(ScoreEntryValues), MoveTemp(ScoreHashTable))
560 Вызывает DispatchBackgroundOrInline( [Scores = MoveTemp(Scores)]() mutable { FAssetProcessorManager& Manager = FAssetProcessorManager::Get(); for (FScoreEntry& Entry : Scores) { if (!Entry.AssetData.IsValid()) { continue; } const int64 AssetID = Entry.ID; Manager.GetCaptionData(Entry.AssetData, [AssetID](FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty()) { return; } AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); }); }); } })
587 Записывает в GTSelf->bHasActiveResults значение true
589 Если (!GTSelf->LastMatchedItems.IsEmpty())
591   Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "Publish: publishing %d matching items (Epoch=%u, Query='%ls', Similarity=%ls)", GTSelf->LastMatchedItems.Num(), GTSelf->ActiveEpoch, *GTSelf->ActiveQuery.ToString(), GTSelf->bIsSimilaritySearch ? TEXT("yes") : TEXT("no"))
593   Записывает в GTSelf->bHasInFlightRequest значение false
594   Вызывает GTSelf->PublishMatchingItems()
597 Объявляет — const double ElapsedMs = (FPlatformTime::Seconds() - DispatchStartSeconds) * 1000.0;
598 Вызывает UE_LOGF(LogSemanticSearchCB, Verbose, "DispatchHybridSearch: end-to-end latency %.4f ms (Epoch=%u, Query='%ls', Published=%d)", ElapsedMs, Epoch, *GTSelf->ActiveQuery.ToString(), GTSelf->LastMatchedItems.Num())
```

<a id="sym-322166"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 548 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0d02(int32 i)
```

Лямбда AST · строки 548–555

```
547 Захват лямбды — [&Scores, &GTSelf]
549 Объявляет — FScoreEntry& Entry = Scores[i];
550 Если (Entry.Item.IsValid())
552   Вызывает Entry.Item->GetItem().Legacy_TryGetAssetData(Entry.AssetData)
554 Записывает в GTSelf->LastMatchedItems[i] значение MoveTemp(Entry.Item)
```

<a id="sym-322167"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0e02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 562 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0e02()
```

Лямбда AST · строки 562–585

```
561 Захват лямбды — [Scores = MoveTemp(Scores)]
563 Объявляет — FAssetProcessorManager& Manager = FAssetProcessorManager::Get();
564 Перебор — for (FScoreEntry& Entry : Scores)
566   Если (!Entry.AssetData.IsValid())
568     Переходит к следующей итерации — continue;
570   Объявляет — const int64 AssetID = Entry.ID;
571   Вызывает Manager.GetCaptionData(Entry.AssetData, [AssetID](FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason) { if (!Error.IsEmpty()) { return; } AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); }); })
```

<a id="sym-322168"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0e02::__anonc4ff361b0f02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 573 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0e02::__anonc4ff361b0f02(FAssetCaptionResult&& Result, FString&& Error, EAssetIndexFailureReason Reason)
```

Лямбда AST · строки 573–583

```
572 Захват лямбды — [AssetID]
574 Если (!Error.IsEmpty())
576   Завершает вызов без значения
578 Вызывает AsyncTask(ENamedThreads::GameThread, [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]() mutable { FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords)); })
```

<a id="sym-322169"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0e02::__anonc4ff361b0f02::__anonc4ff361b1002

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 580 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::DispatchHybridSearch::__anonc4ff361b0502::__anonc4ff361b0702::__anonc4ff361b0802::__anonc4ff361b0c02::__anonc4ff361b0e02::__anonc4ff361b0f02::__anonc4ff361b1002()
```

Лямбда AST · строки 580–582

```
579 Захват лямбды — [AssetID, Caption = MoveTemp(Result.Caption), Keywords = MoveTemp(Result.Keywords)]
581 Вызывает FSearchResultScoreStore::Get().UpdateMetadata(AssetID, MoveTemp(Caption), MoveTemp(Keywords))
```

<a id="sym-322170"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::PublishMatchingItems

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 606 · function

```
void UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::PublishMatchingItems()
```

AST · строки 606–609

```
608 Вызывает PublishResults(MakeArrayView(LastMatchedItems))
```

<a id="sym-322171"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchCBOverride::MakePerViewOverride

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 628 · function

```
TSharedRef<ICBSearchOverrideInstance> UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchCBOverride::MakePerViewOverride() const
```

AST · строки 628–631

```
630 Возвращает MakeShared<FSemanticSearchAssetViewOverride>()
```

<a id="sym-322172"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 636 · function

```
TSharedRef<SWidget> UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget()
```

AST · строки 636–668

```
638 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(4.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "ToggleButtonTooltip", "Toggle semantic search")) .OnClicked_Lambda([this]() { ToggleOverride(); bIsAIActive = IsOverrideActive(); if (bIsAIActive) { RequestQuickFrontendListRefresh(); } else { // Tile badges visibility-poll the store; clearing it hides them on next paint. FSearchResultScoreStore::Get().Clear(); } return FReply::Handled(); }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(NSLOCTEXT("SemanticSearch", "ToggleButtonLabel", "AI")) .ColorAndOpacity_Lambda([this]() { return IsOverrideActive() ? FSlateColor(FLinearColor(0.f, 0.8f, 1.f)) : FSlateColor::UseForeground(); }) ]
```

<a id="sym-322173"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget::__anonc4ff361b1102

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 643 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget::__anonc4ff361b1102()
```

Лямбда AST · строки 643–656

```
642 Захват лямбды — [this]
644 Вызывает ToggleOverride()
645 Записывает в bIsAIActive значение IsOverrideActive()
646 Если (bIsAIActive)
648   Вызывает RequestQuickFrontendListRefresh()
650 Иначе
653   Вызывает FSearchResultScoreStore::Get().Clear()
655 Возвращает FReply::Handled()
```

<a id="sym-322174"></a>

## UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget::__anonc4ff361b1202

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 662 · function

```
UE::SemanticSearch::ContentBrowser::Private::FSemanticSearchAssetViewOverride::GetOverrideModeToggleWidget::__anonc4ff361b1202()
```

Лямбда AST · строки 662–666

```
661 Захват лямбды — [this]
663 Возвращает IsOverrideActive() ? FSlateColor(FLinearColor(0.f, 0.8f, 1.f)) : FSlateColor::UseForeground()
```

<a id="sym-322175"></a>

## UE::SemanticSearch::ContentBrowser::RegisterContentBrowserExtension

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 674 · function

```
void UE::SemanticSearch::ContentBrowser::RegisterContentBrowserExtension()
```

AST с фрагментами · строки 674–684

```
676 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
679 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const bool bRegistered = ContentBrowserModule.RegisterAssetSearchOverride(MakeUnique<Private::FSemanticSearchCBOverride>());
681 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS ensureMsgf(bRegistered, TEXT("SemanticSearch: failed to register asset search override — another override is already active."));
```

<a id="sym-322176"></a>

## UE::SemanticSearch::ContentBrowser::UnregisterContentBrowserExtension

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 686 · function

```
void UE::SemanticSearch::ContentBrowser::UnregisterContentBrowserExtension()
```

AST с фрагментами · строки 686–694

```
688 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
690   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS ContentBrowserModule->UnregisterAssetSearchOverride();
692   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-322177"></a>

## __anonc4ff361b1302

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 705 · function

```
__anonc4ff361b1302
```

Лямбда AST · строки 705–1031

```
704 Захват лямбды — []
706 Объявляет — static const FName NavigationBarName("ContentBrowser.NavigationBar");
707 Если (UToolMenu* NavBar = UToolMenus::Get()->ExtendMenu(NavigationBarName))
709   Объявляет — FToolMenuSection& StatsSection = NavBar->FindOrAddSection( "SemanticSearchStats", {}, FToolMenuInsert("AssetViewInfo", EToolMenuInsertType::After));
712   Записывает в StatsSection.Alignment значение EToolMenuSectionAlign::Last
714   Вызывает StatsSection.AddDynamicEntry( "SemanticSearchStatsEntry", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>(); if (!Context || !Context->AssetView.IsValid()) { return; } auto GetUnindexedCount = []() -> int32 { const UE::SemanticSearch::FSemanticSearchIndexStats Stats = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats(); return FMath::Max(0, Stats.SupportedAssetCount - Stats.VectorCount - Stats.FailedCount - Stats.PreProcessorFailedCount); }; auto IsNotIndexing = []() -> bool { return !UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().bIsIndexing; }; auto IndexingVisibility = []() -> EVisibility { return UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().bIsIndexing ? EVisibility::Visible : EVisibility::Collapsed; }; auto MakeRefreshButton = [](const FSlateBrush* Icon) -> TSharedRef<SWidget> { return SNew(SImage) .Image(Icon) .DesiredSizeOverride(FVector2D(12.f, 12.f)); }; const FSlateBrush* RefreshIcon = FAppStyle::GetBrush("SourceControl.Actions.Refresh"); FToolMenuEntry& Entry = InSection.AddEntry( FToolMenuEntry::InitWidget( "SemanticSearchStatsEntry", SNew(SBox) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) .Visibility_Lambda([]() { return UE::SemanticSearch::ContentBrowser::bIsAIActive ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) // "Semantic Search Index:" + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(NSLOCTEXT("SemanticSearch", "IndexLabel", "Semantic Search Index:")) ] // "{N} indexed" + reindex-all refresh icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text_Lambda([]() -> FText { const int32 Count = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().VectorCount; return FText::Format(NSLOCTEXT("SemanticSearch", "IndexedCount", "{0} indexed"), FText::AsNumber(Count)); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(2.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "ReindexAllTooltip", "Re-index all assets from scratch")) .IsEnabled_Lambda(IsNotIndexing) .OnClicked_Lambda([]() { // Flip the button to disabled immediately; async enumeration + DDC // setup in IndexAllAssets would otherwise leave it clickable. UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending(); UE::SemanticSearch::ISemanticSearchModule::Get().IndexAllAssets(/*bForceBuild=*/true); return FReply::Handled(); }) [ MakeRefreshButton(RefreshIcon) ] ] ] // " | {N} unindexed" + index-unindexed refresh icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SHorizontalBox) .Visibility_Lambda([GetUnindexedCount]() { return GetUnindexedCount() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text_Lambda([]() -> FText { const UE::SemanticSearch::FSemanticSearchIndexStats Stats = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats(); const int32 Unindexed = FMath::Max(0, Stats.SupportedAssetCount - Stats.VectorCount - Stats.FailedCount - Stats.PreProcessorFailedCount); return FText::Format(NSLOCTEXT("SemanticSearch", "UnindexedCount", "| {0} unindexed"), FText::AsNumber(Unindexed)); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(2.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "IndexUnindexedTooltip", "Index all unindexed assets")) .IsEnabled_Lambda(IsNotIndexing) .OnClicked_Lambda([]() { // Flip the button to disabled immediately — the async AR enumeration // + ContainsAsync/IsFailedAsync filter below would otherwise leave it // clickable until IndexAssets' OnBatchIndexingStarted fires later.
											UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending();
											IAssetRegistry& AR = IAssetRegistry::GetChecked();

											TArray<int64> CandidateIDs;
											TMap<int64, FAssetData> IDToAsset;
											AR.EnumerateAllAssets([&](const FAssetData& Asset)
											{
												if (!Asset.IsRedirector()
													&& UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset))
												{
													int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset);
													CandidateIDs.Add(ID);
													IDToAsset.Add(ID, Asset);
												}
												return true;
											});

											// Filter to IDs that are neither already indexed nor in the failed set
											// (failed assets have their own "Retry failed" button). Otherwise the progress
											// bar total gets inflated with assets that short-circuit via DDC hits,
											// desyncing it from the CB "unindexed" counter.
											TArray<int64> CandidateIDsCopy = CandidateIDs;
											UE::SemanticSearch::FHybridSearchIndex::Get().ContainsAsync(MoveTemp(CandidateIDsCopy),
												[CandidateIDs = MoveTemp(CandidateIDs), IDToAsset = MoveTemp(IDToAsset)]
												(TSet<int64>&& IndexedIDs) mutable
												{
													TArray<int64> RemainingIDs;
													RemainingIDs.Reserve(CandidateIDs.Num() - IndexedIDs.Num());
													for (int64 ID : CandidateIDs)
													{
														if (!IndexedIDs.Contains(ID))
														{
															RemainingIDs.Add(ID);
														}
													}

													UE::SemanticSearch::FHybridSearchIndex::Get().IsFailedAsync(RemainingIDs,
														[RemainingIDs, IDToAsset = MoveTemp(IDToAsset)]
														(TSet<int64>&& FailedIDs) mutable
														{
															TArray<FAssetData> AssetsToIndex;
															AssetsToIndex.Reserve(RemainingIDs.Num() - FailedIDs.Num());
															for (int64 ID : RemainingIDs)
															{
																if (FailedIDs.Contains(ID))
																{
																	continue;
																}
																if (const FAssetData* Asset = IDToAsset.Find(ID))
																{
																	AssetsToIndex.Add(*Asset);
																}
															}
															UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToIndex);
														});
												});
											return FReply::Handled();
										})
										[
											MakeRefreshButton(RefreshIcon)
										]
									]
								]

								// " | {N} failed" + retry-failed refresh icon
								+ SHorizontalBox::Slot()
								.AutoWidth()
								.VAlign(VAlign_Center)
								.Padding(4.f, 0.f, 0.f, 0.f)
								[
									SNew(SHorizontalBox)
									.Visibility_Lambda([]()
									{
										return UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().FailedCount > 0
											? EVisibility::Visible
											: EVisibility::Collapsed;
									})
									+ SHorizontalBox::Slot()
									.AutoWidth()
									.VAlign(VAlign_Center)
									[
										SNew(STextBlock)
										.TextStyle(FAppStyle::Get(), "SmallText")
										.Text_Lambda([]() -> FText
										{
											const int32 Failed = UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().FailedCount;
											return FText::Format(NSLOCTEXT("SemanticSearch", "FailedCount", "| {0} failed"), FText::AsNumber(Failed));
										})
									]
									+ SHorizontalBox::Slot()
									.AutoWidth()
									.VAlign(VAlign_Center)
									.Padding(2.f, 0.f, 0.f, 0.f)
									[
										SNew(SButton)
										.ButtonStyle(FAppStyle::Get(), "HoverOnlyButton")
										.ContentPadding(FMargin(2.f, 0.f))
										.ToolTipText(NSLOCTEXT("SemanticSearch", "RetryFailedTooltip", "Retry indexing all failed assets"))
										.IsEnabled_Lambda(IsNotIndexing)
										.OnClicked_Lambda([]()
										{
											// Flip the button to disabled immediately — IsRetryableFailedAsync
											// + IndexAssets below are async; without this the button stays
											// clickable during the spin-up window.
											UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending();
											IAssetRegistry& AR = IAssetRegistry::GetChecked();

											TArray<int64> CandidateIDs;
											TMap<int64, FAssetData> IDToAsset;
											AR.EnumerateAllAssets([&](const FAssetData& Asset)
											{
												if (!Asset.IsRedirector()
													&& UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset))
												{
													int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset);
													CandidateIDs.Add(ID);
													IDToAsset.Add(ID, Asset);
												}
												return true;
											});

											// Retryable only: pre-processor failures are permanent and must not be looped back
											// into indexing (they'd just fail the same way again). UE::SemanticSearch::FHybridSearchIndex::Get().IsRetryableFailedAsync(MoveTemp(CandidateIDs), [IDToAsset = MoveTemp(IDToAsset)](TSet<int64>&& FailedIDs) { TArray<FAssetData> AssetsToRetry; AssetsToRetry.Reserve(FailedIDs.Num()); for (int64 ID : FailedIDs) { if (const FAssetData* Asset = IDToAsset.Find(ID)) { AssetsToRetry.Add(*Asset); } } UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToRetry); }); return FReply::Handled(); }) [ MakeRefreshButton(RefreshIcon) ] ] ] // Cancel indexing button (only visible while indexing) — rightmost slot + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(2.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "CancelIndexingTooltip", "Cancel all in-flight indexing tasks and clear the queue")) .Visibility_Lambda(IndexingVisibility) .OnClicked_Lambda([]() { UE::SemanticSearch::ISemanticSearchModule::Get().CancelIndexing(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.f, 12.f)) ] ] ], FText::GetEmpty())); Entry.WidgetData.StyleParams.VerticalAlignment = VAlign_Center; }))
```

<a id="sym-322178"></a>

## __anonc4ff361b1302::__anonc4ff361b1402

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 717 · function

```
__anonc4ff361b1302::__anonc4ff361b1402(FToolMenuSection& InSection)
```

Лямбда AST · строки 717–1029

```
716 Захват лямбды — []
718 Объявляет — const UContentBrowserToolbarMenuContext* Context = InSection.FindContext<UContentBrowserToolbarMenuContext>();
720 Если (!Context || !Context->AssetView.IsValid())
722   Завершает вызов без значения
725 Объявляет — auto GetUnindexedCount = []() -> int32 { const UE::SemanticSearch::FSemanticSearchIndexStats Stats = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats(); return FMath::Max(0, Stats.SupportedAssetCount - Stats.VectorCount - Stats.FailedCount - Stats.PreProcessorFailedCount); };
731 Объявляет — auto IsNotIndexing = []() -> bool { return !UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().bIsIndexing; };
736 Объявляет — auto IndexingVisibility = []() -> EVisibility { return UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().bIsIndexing ? EVisibility::Visible : EVisibility::Collapsed; };
743 Объявляет — auto MakeRefreshButton = [](const FSlateBrush* Icon) -> TSharedRef<SWidget> { return SNew(SImage) .Image(Icon) .DesiredSizeOverride(FVector2D(12.f, 12.f)); };
750 Объявляет — const FSlateBrush* RefreshIcon = FAppStyle::GetBrush("SourceControl.Actions.Refresh");
752 Объявляет — FToolMenuEntry& Entry = InSection.AddEntry( FToolMenuEntry::InitWidget( "SemanticSearchStatsEntry", SNew(SBox) .Padding(FMargin(4.f, 0.f, 4.f, 0.f)) .Visibility_Lambda([]() { return UE::SemanticSearch::ContentBrowser::bIsAIActive ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) // "Semantic Search Index:" + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(NSLOCTEXT("SemanticSearch", "IndexLabel", "Semantic Search Index:")) ] // "{N} indexed" + reindex-all refresh icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text_Lambda([]() -> FText { const int32 Count = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().VectorCount; return FText::Format(NSLOCTEXT("SemanticSearch", "IndexedCount", "{0} indexed"), FText::AsNumber(Count)); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(2.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "ReindexAllTooltip", "Re-index all assets from scratch")) .IsEnabled_Lambda(IsNotIndexing) .OnClicked_Lambda([]() { // Flip the button to disabled immediately; async enumeration + DDC // setup in IndexAllAssets would otherwise leave it clickable. UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending(); UE::SemanticSearch::ISemanticSearchModule::Get().IndexAllAssets(/*bForceBuild=*/true); return FReply::Handled(); }) [ MakeRefreshButton(RefreshIcon) ] ] ] // " | {N} unindexed" + index-unindexed refresh icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SHorizontalBox) .Visibility_Lambda([GetUnindexedCount]() { return GetUnindexedCount() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text_Lambda([]() -> FText { const UE::SemanticSearch::FSemanticSearchIndexStats Stats = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats(); const int32 Unindexed = FMath::Max(0, Stats.SupportedAssetCount - Stats.VectorCount - Stats.FailedCount - Stats.PreProcessorFailedCount); return FText::Format(NSLOCTEXT("SemanticSearch", "UnindexedCount", "| {0} unindexed"), FText::AsNumber(Unindexed)); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(2.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "IndexUnindexedTooltip", "Index all unindexed assets")) .IsEnabled_Lambda(IsNotIndexing) .OnClicked_Lambda([]() { // Flip the button to disabled immediately — the async AR enumeration // + ContainsAsync/IsFailedAsync filter below would otherwise leave it // clickable until IndexAssets' OnBatchIndexingStarted fires later.
											UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending();
											IAssetRegistry& AR = IAssetRegistry::GetChecked();

											TArray<int64> CandidateIDs;
											TMap<int64, FAssetData> IDToAsset;
											AR.EnumerateAllAssets([&](const FAssetData& Asset)
											{
												if (!Asset.IsRedirector()
													&& UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset))
												{
													int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset);
													CandidateIDs.Add(ID);
													IDToAsset.Add(ID, Asset);
												}
												return true;
											});

											// Filter to IDs that are neither already indexed nor in the failed set
											// (failed assets have their own "Retry failed" button). Otherwise the progress
											// bar total gets inflated with assets that short-circuit via DDC hits,
											// desyncing it from the CB "unindexed" counter.
											TArray<int64> CandidateIDsCopy = CandidateIDs;
											UE::SemanticSearch::FHybridSearchIndex::Get().ContainsAsync(MoveTemp(CandidateIDsCopy),
												[CandidateIDs = MoveTemp(CandidateIDs), IDToAsset = MoveTemp(IDToAsset)]
												(TSet<int64>&& IndexedIDs) mutable
												{
													TArray<int64> RemainingIDs;
													RemainingIDs.Reserve(CandidateIDs.Num() - IndexedIDs.Num());
													for (int64 ID : CandidateIDs)
													{
														if (!IndexedIDs.Contains(ID))
														{
															RemainingIDs.Add(ID);
														}
													}

													UE::SemanticSearch::FHybridSearchIndex::Get().IsFailedAsync(RemainingIDs,
														[RemainingIDs, IDToAsset = MoveTemp(IDToAsset)]
														(TSet<int64>&& FailedIDs) mutable
														{
															TArray<FAssetData> AssetsToIndex;
															AssetsToIndex.Reserve(RemainingIDs.Num() - FailedIDs.Num());
															for (int64 ID : RemainingIDs)
															{
																if (FailedIDs.Contains(ID))
																{
																	continue;
																}
																if (const FAssetData* Asset = IDToAsset.Find(ID))
																{
																	AssetsToIndex.Add(*Asset);
																}
															}
															UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToIndex);
														});
												});
											return FReply::Handled();
										})
										[
											MakeRefreshButton(RefreshIcon)
										]
									]
								]

								// " | {N} failed" + retry-failed refresh icon
								+ SHorizontalBox::Slot()
								.AutoWidth()
								.VAlign(VAlign_Center)
								.Padding(4.f, 0.f, 0.f, 0.f)
								[
									SNew(SHorizontalBox)
									.Visibility_Lambda([]()
									{
										return UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().FailedCount > 0
											? EVisibility::Visible
											: EVisibility::Collapsed;
									})
									+ SHorizontalBox::Slot()
									.AutoWidth()
									.VAlign(VAlign_Center)
									[
										SNew(STextBlock)
										.TextStyle(FAppStyle::Get(), "SmallText")
										.Text_Lambda([]() -> FText
										{
											const int32 Failed = UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().FailedCount;
											return FText::Format(NSLOCTEXT("SemanticSearch", "FailedCount", "| {0} failed"), FText::AsNumber(Failed));
										})
									]
									+ SHorizontalBox::Slot()
									.AutoWidth()
									.VAlign(VAlign_Center)
									.Padding(2.f, 0.f, 0.f, 0.f)
									[
										SNew(SButton)
										.ButtonStyle(FAppStyle::Get(), "HoverOnlyButton")
										.ContentPadding(FMargin(2.f, 0.f))
										.ToolTipText(NSLOCTEXT("SemanticSearch", "RetryFailedTooltip", "Retry indexing all failed assets"))
										.IsEnabled_Lambda(IsNotIndexing)
										.OnClicked_Lambda([]()
										{
											// Flip the button to disabled immediately — IsRetryableFailedAsync
											// + IndexAssets below are async; without this the button stays
											// clickable during the spin-up window.
											UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending();
											IAssetRegistry& AR = IAssetRegistry::GetChecked();

											TArray<int64> CandidateIDs;
											TMap<int64, FAssetData> IDToAsset;
											AR.EnumerateAllAssets([&](const FAssetData& Asset)
											{
												if (!Asset.IsRedirector()
													&& UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset))
												{
													int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset);
													CandidateIDs.Add(ID);
													IDToAsset.Add(ID, Asset);
												}
												return true;
											});

											// Retryable only: pre-processor failures are permanent and must not be looped back
											// into indexing (they'd just fail the same way again). UE::SemanticSearch::FHybridSearchIndex::Get().IsRetryableFailedAsync(MoveTemp(CandidateIDs), [IDToAsset = MoveTemp(IDToAsset)](TSet<int64>&& FailedIDs) { TArray<FAssetData> AssetsToRetry; AssetsToRetry.Reserve(FailedIDs.Num()); for (int64 ID : FailedIDs) { if (const FAssetData* Asset = IDToAsset.Find(ID)) { AssetsToRetry.Add(*Asset); } } UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToRetry); }); return FReply::Handled(); }) [ MakeRefreshButton(RefreshIcon) ] ] ] // Cancel indexing button (only visible while indexing) — rightmost slot + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ContentPadding(FMargin(2.f, 0.f)) .ToolTipText(NSLOCTEXT("SemanticSearch", "CancelIndexingTooltip", "Cancel all in-flight indexing tasks and clear the queue")) .Visibility_Lambda(IndexingVisibility) .OnClicked_Lambda([]() { UE::SemanticSearch::ISemanticSearchModule::Get().CancelIndexing(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.f, 12.f)) ] ] ], FText::GetEmpty()));
1028 Записывает в Entry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
```

<a id="sym-322179"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1502

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 726 · function

```
int32 __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1502()
```

Лямбда AST · строки 726–729

```
725 Захват лямбды — []
727 Объявляет — const UE::SemanticSearch::FSemanticSearchIndexStats Stats = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats();
728 Возвращает FMath::Max(0, Stats.SupportedAssetCount - Stats.VectorCount - Stats.FailedCount - Stats.PreProcessorFailedCount)
```

<a id="sym-322180"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1602

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 732 · function

```
bool __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1602()
```

Лямбда AST · строки 732–734

```
731 Захват лямбды — []
733 Возвращает !UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().bIsIndexing
```

<a id="sym-322181"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1702

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 737 · function

```
EVisibility __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1702()
```

Лямбда AST · строки 737–741

```
736 Захват лямбды — []
738 Возвращает UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().bIsIndexing ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322182"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1802

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 744 · function

```
TSharedRef<SWidget> __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1802(const FSlateBrush* Icon)
```

Лямбда AST · строки 744–748

```
743 Захват лямбды — []
745 Возвращает SNew(SImage) .Image(Icon) .DesiredSizeOverride(FVector2D(12.f, 12.f))
```

<a id="sym-322183"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1902

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 758 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1902()
```

Лямбда AST · строки 758–762

```
757 Захват лямбды — []
759 Возвращает UE::SemanticSearch::ContentBrowser::bIsAIActive ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322184"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 790 · function

```
FText __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1a02()
```

Лямбда AST · строки 790–793

```
789 Захват лямбды — []
791 Объявляет — const int32 Count = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats().VectorCount;
792 Возвращает FText::Format(NSLOCTEXT("SemanticSearch", "IndexedCount", "{0} indexed"), FText::AsNumber(Count))
```

<a id="sym-322185"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1b02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 806 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1b02()
```

Лямбда AST · строки 806–812

```
805 Захват лямбды — []
809 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending()
810 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().IndexAllAssets(/*bForceBuild=*/true)
811 Возвращает FReply::Handled()
```

<a id="sym-322186"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1c02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 827 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1c02()
```

Лямбда AST · строки 827–831

```
826 Захват лямбды — [GetUnindexedCount]
828 Возвращает GetUnindexedCount() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322187"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1d02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 839 · function

```
FText __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1d02()
```

Лямбда AST · строки 839–843

```
838 Захват лямбды — []
840 Объявляет — const UE::SemanticSearch::FSemanticSearchIndexStats Stats = UE::SemanticSearch::ISemanticSearchModule::Get().GetIndexStats();
841 Объявляет — const int32 Unindexed = FMath::Max(0, Stats.SupportedAssetCount - Stats.VectorCount - Stats.FailedCount - Stats.PreProcessorFailedCount);
842 Возвращает FText::Format(NSLOCTEXT("SemanticSearch", "UnindexedCount", "| {0} unindexed"), FText::AsNumber(Unindexed))
```

<a id="sym-322188"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 856 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02()
```

Лямбда AST · строки 856–917

```
855 Захват лямбды — []
860 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending()
861 Объявляет — IAssetRegistry& AR = IAssetRegistry::GetChecked();
863 Объявляет — TArray<int64> CandidateIDs;
864 Объявляет — TMap<int64, FAssetData> IDToAsset;
865 Вызывает AR.EnumerateAllAssets([&](const FAssetData& Asset) { if (!Asset.IsRedirector() && UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset)) { int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset); CandidateIDs.Add(ID); IDToAsset.Add(ID, Asset); } return true; })
881 Объявляет — TArray<int64> CandidateIDsCopy = CandidateIDs;
882 Вызывает UE::SemanticSearch::FHybridSearchIndex::Get().ContainsAsync(MoveTemp(CandidateIDsCopy), [CandidateIDs = MoveTemp(CandidateIDs), IDToAsset = MoveTemp(IDToAsset)] (TSet<int64>&& IndexedIDs) mutable { TArray<int64> RemainingIDs; RemainingIDs.Reserve(CandidateIDs.Num() - IndexedIDs.Num()); for (int64 ID : CandidateIDs) { if (!IndexedIDs.Contains(ID)) { RemainingIDs.Add(ID); } } UE::SemanticSearch::FHybridSearchIndex::Get().IsFailedAsync(RemainingIDs, [RemainingIDs, IDToAsset = MoveTemp(IDToAsset)] (TSet<int64>&& FailedIDs) mutable { TArray<FAssetData> AssetsToIndex; AssetsToIndex.Reserve(RemainingIDs.Num() - FailedIDs.Num()); for (int64 ID : RemainingIDs) { if (FailedIDs.Contains(ID)) { continue; } if (const FAssetData* Asset = IDToAsset.Find(ID)) { AssetsToIndex.Add(*Asset); } } UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToIndex); }); })
916 Возвращает FReply::Handled()
```

<a id="sym-322189"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02::__anonc4ff361b1f02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 866 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02::__anonc4ff361b1f02(const FAssetData& Asset)
```

Лямбда AST · строки 866–875

```
865 Захват лямбды — [&]
867 Если (!Asset.IsRedirector() && UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset))
870   Объявляет — int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset);
871   Вызывает CandidateIDs.Add(ID)
872   Вызывает IDToAsset.Add(ID, Asset)
874 Возвращает true
```

<a id="sym-322190"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02::__anonc4ff361b2002

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 885 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02::__anonc4ff361b2002(TSet<int64>&& IndexedIDs)
```

Лямбда AST · строки 885–915

```
883 Захват лямбды — [CandidateIDs = MoveTemp(CandidateIDs), IDToAsset = MoveTemp(IDToAsset)]
886 Объявляет — TArray<int64> RemainingIDs;
887 Вызывает RemainingIDs.Reserve(CandidateIDs.Num() - IndexedIDs.Num())
888 Перебор — for (int64 ID : CandidateIDs)
890   Если (!IndexedIDs.Contains(ID))
892     Вызывает RemainingIDs.Add(ID)
896 Вызывает UE::SemanticSearch::FHybridSearchIndex::Get().IsFailedAsync(RemainingIDs, [RemainingIDs, IDToAsset = MoveTemp(IDToAsset)] (TSet<int64>&& FailedIDs) mutable { TArray<FAssetData> AssetsToIndex; AssetsToIndex.Reserve(RemainingIDs.Num() - FailedIDs.Num()); for (int64 ID : RemainingIDs) { if (FailedIDs.Contains(ID)) { continue; } if (const FAssetData* Asset = IDToAsset.Find(ID)) { AssetsToIndex.Add(*Asset); } } UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToIndex); })
```

<a id="sym-322191"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02::__anonc4ff361b2002::__anonc4ff361b2102

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 899 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b1e02::__anonc4ff361b2002::__anonc4ff361b2102(TSet<int64>&& FailedIDs)
```

Лямбда AST · строки 899–914

```
897 Захват лямбды — [RemainingIDs, IDToAsset = MoveTemp(IDToAsset)]
900 Объявляет — TArray<FAssetData> AssetsToIndex;
901 Вызывает AssetsToIndex.Reserve(RemainingIDs.Num() - FailedIDs.Num())
902 Перебор — for (int64 ID : RemainingIDs)
904   Если (FailedIDs.Contains(ID))
906     Переходит к следующей итерации — continue;
908   Если (const FAssetData* Asset = IDToAsset.Find(ID))
910     Вызывает AssetsToIndex.Add(*Asset)
913 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToIndex)
```

<a id="sym-322192"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2202

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 932 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2202()
```

Лямбда AST · строки 932–936

```
931 Захват лямбды — []
933 Возвращает UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().FailedCount > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-322193"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2302

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 944 · function

```
FText __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2302()
```

Лямбда AST · строки 944–947

```
943 Захват лямбды — []
945 Объявляет — const int32 Failed = UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().FailedCount;
946 Возвращает FText::Format(NSLOCTEXT("SemanticSearch", "FailedCount", "| {0} failed"), FText::AsNumber(Failed))
```

<a id="sym-322194"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2402

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 960 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2402()
```

Лямбда AST · строки 960–998

```
959 Захват лямбды — []
964 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().SetIndexingPending()
965 Объявляет — IAssetRegistry& AR = IAssetRegistry::GetChecked();
967 Объявляет — TArray<int64> CandidateIDs;
968 Объявляет — TMap<int64, FAssetData> IDToAsset;
969 Вызывает AR.EnumerateAllAssets([&](const FAssetData& Asset) { if (!Asset.IsRedirector() && UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset)) { int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset); CandidateIDs.Add(ID); IDToAsset.Add(ID, Asset); } return true; })
983 Вызывает UE::SemanticSearch::FHybridSearchIndex::Get().IsRetryableFailedAsync(MoveTemp(CandidateIDs), [IDToAsset = MoveTemp(IDToAsset)](TSet<int64>&& FailedIDs) { TArray<FAssetData> AssetsToRetry; AssetsToRetry.Reserve(FailedIDs.Num()); for (int64 ID : FailedIDs) { if (const FAssetData* Asset = IDToAsset.Find(ID)) { AssetsToRetry.Add(*Asset); } } UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToRetry); })
997 Возвращает FReply::Handled()
```

<a id="sym-322195"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2402::__anonc4ff361b2502

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 970 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2402::__anonc4ff361b2502(const FAssetData& Asset)
```

Лямбда AST · строки 970–979

```
969 Захват лямбды — [&]
971 Если (!Asset.IsRedirector() && UE::SemanticSearch::ISemanticSearchModule::IsInIndexedFolder(Asset))
974   Объявляет — int64 ID = UE::SemanticSearch::GetAssetIndexID(Asset);
975   Вызывает CandidateIDs.Add(ID)
976   Вызывает IDToAsset.Add(ID, Asset)
978 Возвращает true
```

<a id="sym-322196"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2402::__anonc4ff361b2602

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 985 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2402::__anonc4ff361b2602(TSet<int64>&& FailedIDs)
```

Лямбда AST · строки 985–996

```
984 Захват лямбды — [IDToAsset = MoveTemp(IDToAsset)]
986 Объявляет — TArray<FAssetData> AssetsToRetry;
987 Вызывает AssetsToRetry.Reserve(FailedIDs.Num())
988 Перебор — for (int64 ID : FailedIDs)
990   Если (const FAssetData* Asset = IDToAsset.Find(ID))
992     Вызывает AssetsToRetry.Add(*Asset)
995 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().IndexAssets(AssetsToRetry)
```

<a id="sym-322197"></a>

## __anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2702

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 1016 · function

```
__anonc4ff361b1302::__anonc4ff361b1402::__anonc4ff361b2702()
```

Лямбда AST · строки 1016–1019

```
1015 Захват лямбды — []
1017 Вызывает UE::SemanticSearch::ISemanticSearchModule::Get().CancelIndexing()
1018 Возвращает FReply::Handled()
```

<a id="sym-322198"></a>

## __anonc4ff361b2802

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 1040 · function

```
__anonc4ff361b2802
```

Лямбда AST · строки 1040–1080

```
1039 Захват лямбды — []
1041 Если (UToolMenu* AssetMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu"))
1043   Объявляет — FToolMenuSection& Section = AssetMenu->FindOrAddSection("SemanticSearchActions");
1044   Вызывает Section.AddDynamicEntry( "FindSimilarEntry", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context || Context->SelectedAssets.Num() != 1) { return; } if (!UE::SemanticSearch::ContentBrowser::bIsAIActive) { return; } const FAssetData& SelectedAsset = Context->SelectedAssets[0]; if (UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().VectorCount == 0) { return; } InSection.AddMenuEntry( "FindSimilar", NSLOCTEXT("SemanticSearch", "FindSimilarLabel", "Find Similar"), NSLOCTEXT("SemanticSearch", "FindSimilarTooltip", "Find semantically similar assets using the embedding index"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SelectedAsset]() { FContentBrowserModule& CBModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser"); FString Command = FString::Printf(TEXT("/find-similar %s"), *SelectedAsset.GetObjectPathString()); CBModule.Get().SetSearchText(FText::FromString(Command)); })) ); }))
```

<a id="sym-322199"></a>

## __anonc4ff361b2802::__anonc4ff361b2902

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 1047 · function

```
__anonc4ff361b2802::__anonc4ff361b2902(FToolMenuSection& InSection)
```

Лямбда AST · строки 1047–1078

```
1046 Захват лямбды — []
1048 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
1050 Если (!Context || Context->SelectedAssets.Num() != 1)
1052   Завершает вызов без значения
1055 Если (!UE::SemanticSearch::ContentBrowser::bIsAIActive)
1057   Завершает вызов без значения
1060 Объявляет — const FAssetData& SelectedAsset = Context->SelectedAssets[0];
1061 Если (UE::SemanticSearch::FHybridSearchIndex::Get().GetCachedIndexStats().VectorCount == 0)
1063   Завершает вызов без значения
1066 Вызывает InSection.AddMenuEntry( "FindSimilar", NSLOCTEXT("SemanticSearch", "FindSimilarLabel", "Find Similar"), NSLOCTEXT("SemanticSearch", "FindSimilarTooltip", "Find semantically similar assets using the embedding index"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SelectedAsset]() { FContentBrowserModule& CBModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser"); FString Command = FString::Printf(TEXT("/find-similar %s"), *SelectedAsset.GetObjectPathString()); CBModule.Get().SetSearchText(FText::FromString(Command)); })) )
```

<a id="sym-322200"></a>

## __anonc4ff361b2802::__anonc4ff361b2902::__anonc4ff361b2a02

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/ContentBrowser/SemanticSearchCB.cpp, строка 1072 · function

```
__anonc4ff361b2802::__anonc4ff361b2902::__anonc4ff361b2a02()
```

Лямбда AST · строки 1072–1076

```
1071 Захват лямбды — [SelectedAsset]
1073 Объявляет — FContentBrowserModule& CBModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser");
1074 Объявляет — FString Command = FString::Printf(TEXT("/find-similar %s"), *SelectedAsset.GetObjectPathString());
1075 Вызывает CBModule.Get().SetSearchText(FText::FromString(Command))
```

<a id="sym-322201"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::StartupModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 19 · prototype

```
void UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0323.md#sym-322204)

<a id="sym-322202"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::ShutdownModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 20 · prototype

```
void UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0323.md#sym-322205)

<a id="sym-322203"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 23 · prototype

```
void UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry()
```

[Разбор связанной реализации](symbols-0323.md#sym-322206)

<a id="sym-322204"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::StartupModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 26 · function

```
void UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::StartupModule()
```

AST · строки 26–33

```
28 Вызывает ContentBrowser::RegisterContentBrowserExtension()
29 Вызывает ContentBrowser::RegisterScoreBadgeGenerator()
31 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry))
```

<a id="sym-322205"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::ShutdownModule

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 35 · function

```
void UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::ShutdownModule()
```

AST · строки 35–39

```
37 Вызывает ContentBrowser::UnregisterScoreBadgeGenerator()
38 Вызывает ContentBrowser::UnregisterContentBrowserExtension()
```

<a id="sym-322206"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 41 · function

```
void UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry()
```

AST · строки 41–60

```
43 Объявляет — UToolMenu* ToolsMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
44 Если (!ToolsMenu)
46   Завершает вызов без значения
49 Объявляет — FToolMenuSection& Section = ToolsMenu->FindOrAddSection("SemanticSearch");
50 Вызывает Section.AddMenuEntry( "SemanticSearchIndex", LOCTEXT("MenuLabel", "Semantic Search"), LOCTEXT("MenuTooltip", "View and manage the semantic search index"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { SSemanticSearchIndexDialog::Open(); })) )
```

<a id="sym-322207"></a>

## UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry::__anon88e5a24c0102

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/SemanticSearchEditorIntegrationsModule.cpp, строка 56 · function

```
UE::SemanticSearch::FSemanticSearchEditorIntegrationsModule::RegisterToolsMenuEntry::__anon88e5a24c0102()
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Вызывает SSemanticSearchIndexDialog::Open()
```

<a id="sym-322208"></a>

## UE::SemanticSearch::FormatMemorySize

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 22 · function

```
FString UE::SemanticSearch::FormatMemorySize(int64 Bytes)
```

AST · строки 22–37

```
24 Если (Bytes < 1024)
26   Возвращает FString::Printf(TEXT("%lld B"), Bytes)
28 Если (Bytes < 1024 * 1024)
30   Возвращает FString::Printf(TEXT("%.1f KB"), Bytes / 1024.0)
32 Если (Bytes < 1024LL * 1024 * 1024)
34   Возвращает FString::Printf(TEXT("%.1f MB"), Bytes / (1024.0 * 1024.0))
36 Возвращает FString::Printf(TEXT("%.2f GB"), Bytes / (1024.0 * 1024.0 * 1024.0))
```

<a id="sym-322209"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::Construct

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 39 · function

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::Construct(const FArguments & InArgs)
```

AST · строки 39–67

```
41 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(500.0f) .Padding(16.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StatsBox, SVerticalBox) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ThrobberBox, SVerticalBox) .Visibility(EVisibility::Collapsed) ] ] ]
63 Записывает в IndexChangedHandle значение FHybridSearchIndex::Get().OnIndexChanged().AddSP( this, &SSemanticSearchIndexDialog::OnIndexChanged)
66 Вызывает RefreshStats()
```

<a id="sym-322210"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::~SSemanticSearchIndexDialog

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 69 · function

```
UE::SemanticSearch::SSemanticSearchIndexDialog::~SSemanticSearchIndexDialog()
```

AST · строки 69–75

```
71 Если (IndexChangedHandle.IsValid())
73   Вызывает FHybridSearchIndex::Get().OnIndexChanged().Remove(IndexChangedHandle)
```

<a id="sym-322211"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 77 · function

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats()
```

AST · строки 77–186

```
79 Записывает в CachedStats значение ISemanticSearchModule::Get().GetIndexStats()
81 Если (!StatsBox.IsValid())
83   Завершает вызов без значения
86 Вызывает StatsBox->ClearChildren()
88 Объявляет — auto AddRow = [this](const FText& Label, const FText& Value) { StatsBox->AddSlot() .AutoHeight() .Padding(0, 2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.55f) [ SNew(STextBlock) .Text(Label) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] + SHorizontalBox::Slot() .FillWidth(0.45f) [ SNew(STextBlock) .Text(Value) ] ]; };
111 Объявляет — const UEnum* IndexTypeEnum = StaticEnum<ESemanticSearchIndexType>();
112 Объявляет — const FText IndexTypeDisplayName = IndexTypeEnum ? IndexTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(CachedStats.IndexType)) : FText::FromString(TEXT("Unknown"));
116 Вызывает AddRow(LOCTEXT("IndexType", "Index Type"), IndexTypeDisplayName)
117 Вызывает AddRow(LOCTEXT("VectorCount", "Vector Index Count"), FText::AsNumber(CachedStats.VectorCount))
118 Вызывает AddRow(LOCTEXT("BM25Count", "BM25 Index Count"), FText::AsNumber(CachedStats.BM25Count))
119 Вызывает AddRow(LOCTEXT("Dimension", "Embedding Dimension"), FText::AsNumber(CachedStats.Dimension))
120 Вызывает AddRow(LOCTEXT("VectorMemoryEst", "Est. Vector Index Memory Usage"), FText::FromString(FormatMemorySize(CachedStats.EstimatedVectorMemoryBytes)))
121 Вызывает AddRow(LOCTEXT("BM25MemoryEst", "Est. BM25 Index Memory Usage"), FText::FromString(FormatMemorySize(CachedStats.EstimatedBM25MemoryBytes)))
122 Вызывает AddRow(LOCTEXT("Trained", "Trained"), FText::FromString(CachedStats.bIsTrained ? TEXT("Yes") : TEXT("No")))
123 Вызывает AddRow(LOCTEXT("SupportedAssets", "Supported Assets"), FText::AsNumber(CachedStats.SupportedAssetCount))
124 Вызывает AddRow(LOCTEXT("IndexedCount", "Indexed"), FText::AsNumber(CachedStats.VectorCount))
125 Вызывает AddRow(LOCTEXT("PreProcessorFailCount", "Skipped (ineligible)"), FText::AsNumber(CachedStats.PreProcessorFailedCount))
126 Вызывает AddRow(LOCTEXT("FailedCount", "Failed (retryable)"), FText::AsNumber(CachedStats.FailedCount))
129 Операция — StatsBox->AddSlot() .AutoHeight() .Padding(0, 8) [ SNew(SSeparator) ]
137 Если (IndexTypeEnum)
139   Цикл — for (int32 i = 0; i < IndexTypeEnum->NumEnums() - 1; ++i) // -1 to skip _MAX
141     Объявляет — const ESemanticSearchIndexType Type = static_cast<ESemanticSearchIndexType>(IndexTypeEnum->GetValueByIndex(i));
142     Если (Type == CachedStats.IndexType)
144       Переходит к следующей итерации — continue;
147     Объявляет — const FText ButtonLabel = FText::Format( LOCTEXT("SwitchToFmt", "Switch to {0}"), IndexTypeEnum->GetDisplayNameTextByIndex(i));
151     Операция — StatsBox->AddSlot() .AutoHeight() .Padding(0, 4) .HAlign(HAlign_Center) [ SNew(SButton) .Text(ButtonLabel) .OnClicked_Lambda([this, Type]() { ISemanticSearchModule::Get().SwitchIndexType(Type); ShowThrobber(); return FReply::Handled(); }) ]
169 Если (CachedStats.IndexType != ESemanticSearchIndexType::Flat && CachedStats.bIsTrained)
171   Операция — StatsBox->AddSlot() .AutoHeight() .Padding(0, 4) .HAlign(HAlign_Center) [ SNew(SButton) .Text(LOCTEXT("RetrainIndex", "Retrain Index")) .OnClicked_Lambda([this]() { ISemanticSearchModule::Get().RetrainIndex(); ShowThrobber(); return FReply::Handled(); }) ]
```

<a id="sym-322212"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats::__anon333ff9c90102

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 89 · function

```
UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats::__anon333ff9c90102(const FText& Label, const FText& Value)
```

Лямбда AST · строки 89–109

```
88 Захват лямбды — [this]
90 Операция — StatsBox->AddSlot() .AutoHeight() .Padding(0, 2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.55f) [ SNew(STextBlock) .Text(Label) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] + SHorizontalBox::Slot() .FillWidth(0.45f) [ SNew(STextBlock) .Text(Value) ] ]
```

<a id="sym-322213"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats::__anon333ff9c90202

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 159 · function

```
UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats::__anon333ff9c90202()
```

Лямбда AST · строки 159–163

```
158 Захват лямбды — [this, Type]
160 Вызывает ISemanticSearchModule::Get().SwitchIndexType(Type)
161 Вызывает ShowThrobber()
162 Возвращает FReply::Handled()
```

<a id="sym-322214"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats::__anon333ff9c90302

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 179 · function

```
UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats::__anon333ff9c90302()
```

Лямбда AST · строки 179–183

```
178 Захват лямбды — [this]
180 Вызывает ISemanticSearchModule::Get().RetrainIndex()
181 Вызывает ShowThrobber()
182 Возвращает FReply::Handled()
```

<a id="sym-322215"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::ShowThrobber

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 188 · function

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::ShowThrobber()
```

AST · строки 188–219

```
190 Если (!ThrobberBox.IsValid())
192   Завершает вызов без значения
195 Вызывает ThrobberBox->ClearChildren()
196 Операция — ThrobberBox->AddSlot() .AutoHeight() .Padding(0, 8) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SThrobber) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SwitchingIndex", "Switching index type...")) ] ]
218 Вызывает ThrobberBox->SetVisibility(EVisibility::Visible)
```

<a id="sym-322216"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::OnIndexChanged

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 221 · function

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::OnIndexChanged(bool bSuccess)
```

AST · строки 221–254

```
223 Если (!bSuccess && ThrobberBox.IsValid())
226   Вызывает ThrobberBox->ClearChildren()
227   Операция — ThrobberBox->AddSlot() .AutoHeight() .Padding(0, 8) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SwitchFailed", "Switch failed. Check the log for details.")) .ColorAndOpacity(FLinearColor(1.f, 0.3f, 0.3f)) ]
238   Объявляет — TWeakPtr<SVerticalBox> WeakThrobberBox = ThrobberBox;
239   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([WeakThrobberBox](float) -> bool { if (TSharedPtr<SVerticalBox> Box = WeakThrobberBox.Pin()) { Box->SetVisibility(EVisibility::Collapsed); } return false; // one-shot }), 10.0f)
249 Иначе
249   Если (ThrobberBox.IsValid())
251     Вызывает ThrobberBox->SetVisibility(EVisibility::Collapsed)
253 Вызывает RefreshStats()
```

<a id="sym-322217"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::OnIndexChanged::__anon333ff9c90402

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 241 · function

```
bool UE::SemanticSearch::SSemanticSearchIndexDialog::OnIndexChanged::__anon333ff9c90402(float)
```

Лямбда AST · строки 241–247

```
240 Захват лямбды — [WeakThrobberBox]
242 Если (TSharedPtr<SVerticalBox> Box = WeakThrobberBox.Pin())
244   Вызывает Box->SetVisibility(EVisibility::Collapsed)
246 Возвращает false
```

<a id="sym-322218"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::Open

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.cpp, строка 256 · function

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::Open()
```

AST · строки 256–268

```
258 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "Semantic Search")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SSemanticSearchIndexDialog) ];
267 Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-322219"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 17 · function

```
UE::SemanticSearch::SSemanticSearchIndexDialog::SLATE_BEGIN_ARGS(SSemanticSearchIndexDialog)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-322220"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::SLATE_END_ARGS

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 18 · prototype

```
UE::SemanticSearch::SSemanticSearchIndexDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-322221"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::~SSemanticSearchIndexDialog

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 21 · prototype

```
UE::SemanticSearch::SSemanticSearchIndexDialog::~SSemanticSearchIndexDialog()
```

[Разбор связанной реализации](symbols-0323.md#sym-322210)

<a id="sym-322222"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::Open

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 24 · prototype

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::Open()
```

[Разбор связанной реализации](symbols-0323.md#sym-322218)

Комментарий исходника

```
Open the dialog as a standalone window.
```

<a id="sym-322223"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 27 · prototype

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::RefreshStats()
```

[Разбор связанной реализации](symbols-0323.md#sym-322211)

<a id="sym-322224"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::ShowThrobber

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 28 · prototype

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::ShowThrobber()
```

[Разбор связанной реализации](symbols-0323.md#sym-322215)

<a id="sym-322225"></a>

## UE::SemanticSearch::SSemanticSearchIndexDialog::OnIndexChanged

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Private/Widgets/SSemanticSearchIndexDialog.h, строка 29 · prototype

```
void UE::SemanticSearch::SSemanticSearchIndexDialog::OnIndexChanged(bool bSuccess)
```

[Разбор связанной реализации](symbols-0323.md#sym-322216)

<a id="sym-322226"></a>

## UE::SemanticSearch::ContentBrowser::RegisterContentBrowserExtension

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Public/ContentBrowser/SemanticSearchCB.h, строка 9 · prototype

```
void UE::SemanticSearch::ContentBrowser::RegisterContentBrowserExtension()
```

[Разбор связанной реализации](symbols-0323.md#sym-322175)

<a id="sym-322227"></a>

## UE::SemanticSearch::ContentBrowser::UnregisterContentBrowserExtension

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Public/ContentBrowser/SemanticSearchCB.h, строка 10 · prototype

```
void UE::SemanticSearch::ContentBrowser::UnregisterContentBrowserExtension()
```

[Разбор связанной реализации](symbols-0323.md#sym-322176)

<a id="sym-322228"></a>

## UE::SemanticSearch::ISemanticSearchEditorIntegrationsModule::Get

Plugins/Experimental/SemanticSearch/Source/SemanticSearchEditorIntegrations/Public/ISemanticSearchEditorIntegrationsModule.h, строка 13 · function

```
ISemanticSearchEditorIntegrationsModule & UE::SemanticSearch::ISemanticSearchEditorIntegrationsModule::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static const FName ModuleName = "SemanticSearchEditorIntegrations";
16 Возвращает FModuleManager::LoadModuleChecked<ISemanticSearchEditorIntegrationsModule>(ModuleName)
```

<a id="sym-322229"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolColorColumn.cpp, строка 18 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolColorColumn)
```

Возвращает результат LOCTEXT с аргументами "ColorColumn", "Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–23

```
22 Возвращает LOCTEXT("ColorColumn", "Color")
```

<a id="sym-322230"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolColorColumn.cpp, строка 25 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolColorColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 25–42

```
28 Объявляет — const FName ColumnId = GetColumnId();
30 Возвращает SHeaderRow::Column(ColumnId) .FixedWidth(12.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ // Display nothing in the column header instead of the default label SNew(SBox) ]
```

<a id="sym-322231"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolColorColumn.cpp, строка 44 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolColorColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 44–54

```
48 Если (!InItem.AsModel()->IsA<IColorExtension>())
50   Возвращает SNullWidget::NullWidget
53 Возвращает SNew(SNavigationToolColor, InItem, InView, InRow)
```

<a id="sym-322232"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolColumnExtender.cpp, строка 9 · function

```
void UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn(const TSharedPtr<FNavigationToolColumn> & InColumn,const ENavigationToolExtensionPosition InExtensionPosition,const FName InReferenceColumnId)
```

AST · строки 9–28

```
14 Объявляет — int32 PlacementIndex = Columns.Num();
16 Если (InReferenceColumnId != NAME_None)
18   Объявляет — const int32 ReferenceColumnIndex = FindColumnIndex(InReferenceColumnId);
19   Если (ReferenceColumnIndex != INDEX_NONE)
21     Записывает в PlacementIndex значение InExtensionPosition == ENavigationToolExtensionPosition::Before ? ReferenceColumnIndex : ReferenceColumnIndex + 1
27 Вызывает Columns.EmplaceAt(PlacementIndex, InColumn)
```

<a id="sym-322233"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::FindColumnIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolColumnExtender.cpp, строка 30 · function

```
int32 UE::SequenceNavigator::FNavigationToolColumnExtender::FindColumnIndex(const FName InColumnId) const
```

AST · строки 30–41

```
32 Объявляет — const TSharedPtr<FNavigationToolColumn>* const FoundColumn = Columns.FindByPredicate([InColumnId](const TSharedPtr<FNavigationToolColumn>& InColumn) { return InColumn.IsValid() && InColumn->GetColumnId() == InColumnId; });
36 Если (FoundColumn)
38   Возвращает static_cast<int32>(FoundColumn - Columns.GetData())
40 Возвращает INDEX_NONE
```

<a id="sym-322234"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::FindColumnIndex::__anonc4db58bf0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolColumnExtender.cpp, строка 33 · function

```
UE::SequenceNavigator::FNavigationToolColumnExtender::FindColumnIndex::__anonc4db58bf0102(const TSharedPtr<FNavigationToolColumn>& InColumn)
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [InColumnId]
34 Возвращает InColumn.IsValid() && InColumn->GetColumnId() == InColumnId
```

<a id="sym-322235"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolCommentColumn.cpp, строка 16 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolCommentColumn)
```

Возвращает результат LOCTEXT с аргументами "CommentColumn", "Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–21

```
20 Возвращает LOCTEXT("CommentColumn", "Comment")
```

<a id="sym-322236"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolCommentColumn.cpp, строка 23 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolCommentColumn::GetIconBrush() const
```

AST · строки 23–26

```
25 Возвращает FAppStyle::GetBrush(TEXT("FoliageEditMode.BubbleBorder"))
```

<a id="sym-322237"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolCommentColumn.cpp, строка 28 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 28–41

```
31 Объявляет — const FName ColumnId = GetColumnId();
33 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322238"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolCommentColumn.cpp, строка 43 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 43–48

```
47 Возвращает SNew(SNavigationToolComment, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322239"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolDeactiveStateColumn.cpp, строка 18 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolDeactiveStateColumn)
```

Возвращает результат LOCTEXT с аргументами "NavigationToolDeactiveStateColumn", "Sequence Evaluation". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–23

```
22 Возвращает LOCTEXT("NavigationToolDeactiveStateColumn", "Sequence Evaluation")
```

<a id="sym-322240"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolDeactiveStateColumn.cpp, строка 25 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetIconBrush() const
```

AST · строки 25–28

```
27 Возвращает FAppStyle::GetBrush(TEXT("Sequencer.Column.Mute"))
```

<a id="sym-322241"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolDeactiveStateColumn.cpp, строка 30 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 30–49

```
33 Объявляет — const FName ColumnId = GetColumnId();
35 Возвращает SHeaderRow::Column(ColumnId) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FNavigationToolDeactiveStateColumn::GetIconBrush) ]
```

<a id="sym-322242"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolDeactiveStateColumn.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 51–61

```
55 Если (!InItem.AsModel()->IsA<Sequencer::IDeactivatableExtension>())
57   Возвращает SNullWidget::NullWidget
60 Возвращает SNew(SNavigationToolDeactiveState, SharedThis(this), InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322243"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolHBiasColumn.cpp, строка 14 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolHBiasColumn)
```

Возвращает результат LOCTEXT с аргументами "HBiasColumn", "HBias". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–19

```
18 Возвращает LOCTEXT("HBiasColumn", "HBias")
```

<a id="sym-322244"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolHBiasColumn.cpp, строка 21 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolHBiasColumn::GetIconBrush() const
```

AST · строки 21–24

```
23 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.TimelineComponent"))
```

<a id="sym-322245"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolHBiasColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 26–39

```
29 Объявляет — const FName ColumnId = GetColumnId();
31 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322246"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolHBiasColumn.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 41–46

```
45 Возвращает SNew(SNavigationToolHBias, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322247"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolIdColumn.cpp, строка 16 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolIdColumn)
```

Возвращает результат LOCTEXT с аргументами "IdColumn", "Id". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–21

```
20 Возвращает LOCTEXT("IdColumn", "Id")
```

<a id="sym-322248"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolIdColumn.cpp, строка 23 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolIdColumn::GetIconBrush() const
```

AST · строки 23–26

```
25 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.LevelSequence"))
```

<a id="sym-322249"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolIdColumn.cpp, строка 28 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolIdColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 28–41

```
31 Объявляет — const FName ColumnId = GetColumnId();
33 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322250"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolIdColumn.cpp, строка 43 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolIdColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 43–53

```
47 Если (!InItem.AsModel()->IsA<IIdExtension>())
49   Возвращает SNullWidget::NullWidget
52 Возвращает SNew(SNavigationToolId, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322251"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolInTimeColumn.cpp, строка 17 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolInTimeColumn)
```

Возвращает результат LOCTEXT с аргументами "InTimeColumn", "In". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–22

```
21 Возвращает LOCTEXT("InTimeColumn", "In")
```

<a id="sym-322252"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolInTimeColumn.cpp, строка 24 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolInTimeColumn::GetIconBrush() const
```

AST · строки 24–27

```
26 Возвращает FAppStyle::GetBrush(TEXT("Icons.Alignment.Left"))
```

<a id="sym-322253"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolInTimeColumn.cpp, строка 29 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 29–42

```
32 Объявляет — const FName ColumnId = GetColumnId();
34 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322254"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolInTimeColumn.cpp, строка 44 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 44–54

```
48 Если (!InItem.AsModel()->IsA<IInTimeExtension>())
50   Возвращает SNullWidget::NullWidget
53 Возвращает SNew(SNavigationToolInTime, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322255"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolItemsColumn.cpp, строка 14 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolItemsColumn)
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Items". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–19

```
18 Возвращает LOCTEXT("DisplayName", "Items")
```

<a id="sym-322256"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolItemsColumn.cpp, строка 21 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolItemsColumn::GetIconBrush() const
```

AST · строки 21–24

```
23 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.AbilitySystemComponent"))
```

<a id="sym-322257"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolItemsColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 26–39

```
29 Объявляет — const FName ColumnId = GetColumnId();
31 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322258"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolItemsColumn.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 41–46

```
45 Возвращает SNew(SNavigationToolItemList, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322259"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLabelColumn.cpp, строка 14 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolLabelColumn)
```

Возвращает результат LOCTEXT с аргументами "LabelColumn", "Label". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–19

```
18 Возвращает LOCTEXT("LabelColumn", "Label")
```

<a id="sym-322260"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLabelColumn.cpp, строка 21 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolLabelColumn::GetIconBrush() const
```

AST · строки 21–24

```
23 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.FontFace"))
```

<a id="sym-322261"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLabelColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InToolView,const float InFillSize)
```

AST · строки 26–36

```
29 Объявляет — const FName ColumnId = GetColumnId();
31 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .DefaultLabel(GetColumnDisplayNameText()) .ShouldGenerateWidget(true) .OnGetMenuContent(InToolView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322262"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLabelColumn.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

Возвращает результат InItem->GenerateLabelWidget с аргументами InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–43

```
42 Возвращает InItem->GenerateLabelWidget(InRow)
```

<a id="sym-322263"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLengthColumn.cpp, строка 14 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolLengthColumn)
```

Возвращает результат LOCTEXT с аргументами "LengthColumn", "Length". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–19

```
18 Возвращает LOCTEXT("LengthColumn", "Length")
```

<a id="sym-322264"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLengthColumn.cpp, строка 21 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolLengthColumn::GetIconBrush() const
```

AST · строки 21–24

```
23 Возвращает FAppStyle::GetBrush(TEXT("CurveEd.FitHorizontal"))
```

<a id="sym-322265"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLengthColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 26–39

```
29 Объявляет — const FName ColumnId = GetColumnId();
31 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322266"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLengthColumn.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 41–46

```
45 Возвращает SNew(SNavigationToolLength, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322267"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLockColumn.cpp, строка 19 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolLockColumn)
```

Возвращает результат LOCTEXT с аргументами "LockColumn", "Lock". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–24

```
23 Возвращает LOCTEXT("LockColumn", "Lock")
```

<a id="sym-322268"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLockColumn.cpp, строка 26 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolLockColumn::GetIconBrush() const
```

AST · строки 26–29

```
28 Возвращает FAppStyle::GetBrush(TEXT("Icons.Lock"))
```

<a id="sym-322269"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLockColumn.cpp, строка 31 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolLockColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 31–49

```
34 Объявляет — const FName ColumnId = GetColumnId();
36 Возвращает SHeaderRow::Column(ColumnId) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ SNew(SImage) .ColorAndOpacity(FStyleColors::Foreground) .Image(FAppStyle::GetBrush(TEXT("Icons.Lock"))) ]
```

<a id="sym-322270"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolLockColumn.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolLockColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 51–61

```
55 Если (!InItem.AsModel()->IsA<Sequencer::ILockableExtension>())
57   Возвращает SNullWidget::NullWidget
60 Возвращает SNew(SNavigationToolLock, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322271"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolMarkerVisibilityColumn.cpp, строка 18 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolMarkerVisibilityColumn)
```

Возвращает результат LOCTEXT с аргументами "NavigationToolMarkerVisibilityColumn", "Marker Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–23

```
22 Возвращает LOCTEXT("NavigationToolMarkerVisibilityColumn", "Marker Visibility")
```

<a id="sym-322272"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolMarkerVisibilityColumn.cpp, строка 25 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetIconBrush() const
```

AST · строки 25–28

```
27 Возвращает FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-322273"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolMarkerVisibilityColumn.cpp, строка 30 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 30–48

```
33 Объявляет — const FName ColumnId = GetColumnId();
35 Возвращает SHeaderRow::Column(ColumnId) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))) ]
```

<a id="sym-322274"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolMarkerVisibilityColumn.cpp, строка 50 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 50–60

```
54 Если (!InItem.AsModel()->IsA<IMarkerVisibilityExtension>())
56   Возвращает SNullWidget::NullWidget
59 Возвращает SNew(SNavigationToolMarkerVisibility, SharedThis(this), InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322275"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolOutTimeColumn.cpp, строка 17 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolOutTimeColumn)
```

Возвращает результат LOCTEXT с аргументами "OutTimeColumn", "Out". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–22

```
21 Возвращает LOCTEXT("OutTimeColumn", "Out")
```

<a id="sym-322276"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolOutTimeColumn.cpp, строка 24 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetIconBrush() const
```

AST · строки 24–27

```
26 Возвращает FAppStyle::GetBrush(TEXT("Icons.Alignment.Right"))
```

<a id="sym-322277"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolOutTimeColumn.cpp, строка 29 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 29–42

```
32 Объявляет — const FName ColumnId = GetColumnId();
34 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322278"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolOutTimeColumn.cpp, строка 44 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 44–54

```
48 Если (!InItem.AsModel()->IsA<IOutTimeExtension>())
50   Возвращает SNullWidget::NullWidget
53 Возвращает SNew(SNavigationToolOutTime, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322279"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolPlayheadColumn.cpp, строка 18 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolPlayheadColumn)
```

Возвращает результат LOCTEXT с аргументами "NavigationToolPlayheadColumn", "Playhead". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–23

```
22 Возвращает LOCTEXT("NavigationToolPlayheadColumn", "Playhead")
```

<a id="sym-322280"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolPlayheadColumn.cpp, строка 25 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetIconBrush() const
```

AST · строки 25–28

```
27 Возвращает FAppStyle::GetBrush(TEXT("GenericPlay"))
```

<a id="sym-322281"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolPlayheadColumn.cpp, строка 30 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 30–48

```
33 Объявляет — const FName ColumnId = GetColumnId();
35 Возвращает SHeaderRow::Column(ColumnId) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("GenericPlay"))) ]
```

<a id="sym-322282"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolPlayheadColumn.cpp, строка 50 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 50–60

```
54 Если (!InItem.AsModel()->IsA<IPlayheadExtension>())
56   Возвращает SNullWidget::NullWidget
59 Возвращает SNew(SNavigationToolPlayhead, SharedThis(this), InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322283"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolRevisionControlColumn.cpp, строка 18 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolRevisionControlColumn)
```

Возвращает результат LOCTEXT с аргументами "RevisionControl", "Revision Control". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–23

```
22 Возвращает LOCTEXT("RevisionControl", "Revision Control")
```

<a id="sym-322284"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolRevisionControlColumn.cpp, строка 25 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetIconBrush() const
```

AST · строки 25–28

```
27 Возвращает FRevisionControlStyleManager::Get().GetBrush(TEXT("RevisionControl.Icon"))
```

<a id="sym-322285"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolRevisionControlColumn.cpp, строка 30 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 30–49

```
33 Объявляет — const FName ColumnId = GetColumnId();
35 Возвращает SHeaderRow::Column(ColumnId) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FNavigationToolRevisionControlColumn::GetIconBrush) ]
```

<a id="sym-322286"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolRevisionControlColumn.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 51–61

```
55 Если (!InItem.AsModel()->IsA<IRevisionControlExtension>())
57   Возвращает SNullWidget::NullWidget
60 Возвращает SNew(SNavigationToolRevisionControl, SharedThis(this), InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322287"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolStartFrameOffsetColumn.cpp, строка 14 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolStartFrameOffsetColumn)
```

Возвращает результат LOCTEXT с аргументами "StartFrameOffset", "Start Frame Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–19

```
18 Возвращает LOCTEXT("StartFrameOffset", "Start Frame Offset")
```

<a id="sym-322288"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolStartFrameOffsetColumn.cpp, строка 21 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetIconBrush() const
```

AST · строки 21–24

```
23 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.TimelineComponent"))
```

<a id="sym-322289"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolStartFrameOffsetColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 26–39

```
29 Объявляет — const FName ColumnId = GetColumnId();
31 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322290"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolStartFrameOffsetColumn.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 41–46

```
45 Возвращает SNew(SNavigationToolStartFrameOffset, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322291"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolTakeColumn.cpp, строка 15 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolTakeColumn)
```

Возвращает результат LOCTEXT с аргументами "TakeColumn", "Take". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15–20

```
19 Возвращает LOCTEXT("TakeColumn", "Take")
```

<a id="sym-322292"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolTakeColumn.cpp, строка 22 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolTakeColumn::GetIconBrush() const
```

AST · строки 22–25

```
24 Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.LevelSequence"))
```

<a id="sym-322293"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolTakeColumn.cpp, строка 27 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

AST · строки 27–40

```
30 Объявляет — const FName ColumnId = GetColumnId();
32 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-322294"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Columns/NavigationToolTakeColumn.cpp, строка 42 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 42–47

```
46 Возвращает SNew(SNavigationToolTake, InItem.ImplicitCast(), InView, InRow)
```

<a id="sym-322295"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolItemDropHandler.cpp, строка 11 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolItemDropHandler)
```

Границы Ctags · строки 11–24

```
15 Записывает в WeakItems значение InDragDropOp.GetItems()
16 Записывает в ActionType значение InDragDropOp.GetActionType()
19 Вызывает WeakItems.RemoveAll([this](const FNavigationToolViewModelWeakPtr& InWeakItem) { const FNavigationToolViewModelPtr Item = InWeakItem.Pin(); return !Item.IsValid() || !IsDraggedItemSupported(Item); })
```

<a id="sym-322296"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE::__anon01a984580102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolItemDropHandler.cpp, строка 20 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE::__anon01a984580102(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 20–23

```
19 Захват лямбды — [this]
21 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
22 Возвращает !Item.IsValid() || !IsDraggedItemSupported(Item)
```

<a id="sym-322297"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.cpp, строка 15 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolSequenceDropHandler)
```

Границы Ctags · строки 15–20

```
19 Возвращает InDraggedItem.AsModel()->IsA<FNavigationToolSequence>()
```

<a id="sym-322298"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::CanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.cpp, строка 22 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolSequenceDropHandler::CanDrop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

AST · строки 22–39

```
38 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-322299"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::Drop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.cpp, строка 41 · function

```
bool UE::SequenceNavigator::FNavigationToolSequenceDropHandler::Drop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

AST · строки 41–59

```
44 Выбор ветви — switch (ActionType)
46   Ветка ENavigationToolDragDropActionType::Move
48     Выходит из ближайшего цикла или switch — break;
50   Ветка ENavigationToolDragDropActionType::Copy
52     Выходит из ближайшего цикла или switch — break;
54   Ветка default
55     Возвращает false
58 Возвращает false
```

<a id="sym-322300"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::MoveItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.cpp, строка 61 · function

```
void UE::SequenceNavigator::FNavigationToolSequenceDropHandler::MoveItems(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

AST · строки 61–94

```
62 Пустое тело функции.
```

<a id="sym-322301"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::IsDraggedItemSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.h, строка 22 · prototype

```
bool UE::SequenceNavigator::FNavigationToolSequenceDropHandler::IsDraggedItemSupported(const FNavigationToolViewModelPtr & InDraggedItem) const
```

Комментарий исходника

```
~ Begin FNavigationToolItemDropHandler
```

<a id="sym-322302"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::CanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.h, строка 23 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolSequenceDropHandler::CanDrop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322298)

<a id="sym-322303"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::Drop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.h, строка 24 · prototype

```
bool UE::SequenceNavigator::FNavigationToolSequenceDropHandler::Drop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

[Разбор связанной реализации](symbols-0323.md#sym-322299)

<a id="sym-322304"></a>

## UE::SequenceNavigator::FNavigationToolSequenceDropHandler::MoveItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/Handlers/NavigationToolSequenceDropHandler.h, строка 27 · prototype

```
void UE::SequenceNavigator::FNavigationToolSequenceDropHandler::MoveItems(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

[Разбор связанной реализации](symbols-0323.md#sym-322300)

<a id="sym-322305"></a>

## UE::SequenceNavigator::GetActionName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/NavigationToolItemDragDropOp.cpp, строка 20 · function

```
FText UE::SequenceNavigator::GetActionName(const ENavigationToolDragDropActionType InActionType)
```

AST · строки 20–31

```
22 Выбор ветви — switch (InActionType)
24   Ветка ENavigationToolDragDropActionType::Move
25     Возвращает LOCTEXT("MoveAction", "Moving")
27   Ветка ENavigationToolDragDropActionType::Copy
28     Возвращает LOCTEXT("CopyAction", "Copying")
30 Возвращает FText::GetEmpty()
```

<a id="sym-322306"></a>

## UE::SequenceNavigator::GetItemName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/NavigationToolItemDragDropOp.cpp, строка 33 · function

```
FText UE::SequenceNavigator::GetItemName(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems)
```

AST · строки 33–51

```
35 Объявляет — using namespace Sequencer;
37 Если (InWeakItems.IsEmpty())
39   Возвращает LOCTEXT("NoItems", "0 Items")
42 Объявляет — const FNavigationToolViewModelPtr FirstItem = InWeakItems[0].Pin();
44 Если (InWeakItems.Num() == 1)
46   Возвращает FirstItem->GetDisplayName()
49 Возвращает FText::Format(LOCTEXT("ManyItems", "{0} and {1} other item(s)") , FirstItem->GetDisplayName(), InWeakItems.Num() - 1)
```

<a id="sym-322307"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::New

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/NavigationToolItemDragDropOp.cpp, строка 53 · function

```
TSharedRef<FNavigationToolItemDragDropOp> UE::SequenceNavigator::FNavigationToolItemDragDropOp::New(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const TSharedPtr<FNavigationToolView> & InToolView,const ENavigationToolDragDropActionType InActionType)
```

AST · строки 53–60

```
57 Объявляет — const TSharedRef<FNavigationToolItemDragDropOp> DragDropOp = MakeShared<FNavigationToolItemDragDropOp>();
58 Вызывает DragDropOp->Init(InWeakItems, InToolView, InActionType)
59 Возвращает DragDropOp
```

<a id="sym-322308"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::Drop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/NavigationToolItemDragDropOp.cpp, строка 62 · function

```
FReply UE::SequenceNavigator::FNavigationToolItemDragDropOp::Drop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

AST · строки 62–87

```
64 Объявляет — FReply Reply = FReply::Unhandled();
66 Объявляет — FScopedTransaction Transaction(LOCTEXT("DropItems", "Sequence Navigator Drop Items"));
68 Перебор — for (const TSharedRef<FNavigationToolItemDropHandler>& DropHandler : DropHandlers)
70   Если (DropHandler->GetItems().IsEmpty())
72     Переходит к следующей итерации — continue;
75   Если (DropHandler->Drop(InDropZone, InTargetItem))
77     Записывает в Reply значение FReply::Handled()
81 Если (!Reply.IsEventHandled())
83   Вызывает Transaction.Cancel()
86 Возвращает Reply
```

<a id="sym-322309"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::CanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/NavigationToolItemDragDropOp.cpp, строка 89 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolItemDragDropOp::CanDrop(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

AST · строки 89–115

```
91 Объявляет — const TSharedPtr<INavigationToolView> ToolView = GetToolView();
94 Если (!ToolView.IsValid() || &InTargetItem->GetOwnerTool() != ToolView->GetOwnerTool().Get())
96   Возвращает TOptional<EItemDropZone>()
99 Перебор — for (const TSharedRef<FNavigationToolItemDropHandler>& DropHandler : DropHandlers)
101   Если (DropHandler->GetItems().IsEmpty())
103     Переходит к следующей итерации — continue;
107   Объявляет — const TOptional<EItemDropZone> DropZone = DropHandler->CanDrop(InDropZone, InTargetItem);
108   Если (DropZone.IsSet())
110     Возвращает *DropZone
114 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-322310"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/DragDropOps/NavigationToolItemDragDropOp.cpp, строка 117 · function

```
void UE::SequenceNavigator::FNavigationToolItemDragDropOp::Init(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const TSharedPtr<FNavigationToolView> & InToolView,const ENavigationToolDragDropActionType InActionType)
```

AST · строки 117–143

```
121 Записывает в WeakItems значение InWeakItems
122 Записывает в WeakToolView значение InToolView
123 Записывает в ActionType значение InActionType
124 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
126 Записывает в CurrentIconBrush значение WeakItems.Num() == 1 ? WeakItems[0].Pin()->GetIconBrush() : FSlateIconFinder::FindIconForClass(ALevelSequenceActor::StaticClass()).GetIcon()
130 Записывает в CurrentHoverText значение FText::Format(LOCTEXT("HoverText", "{0} {1}") , GetActionName(ActionType) , GetItemName(WeakItems))
134 Записывает в CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
136 Вызывает SetupDefaults()
137 Вызывает Construct()
140 Вызывает AddDropHandler<FNavigationToolSequenceDropHandler>()
142 Вызывает FNavigationToolExtender::OnItemDragDropOpInitialized().Broadcast(*this)
```

<a id="sym-322311"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::FNavigationToolBuiltInFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 12 · function

```
UE::SequenceNavigator::FNavigationToolBuiltInFilter::FNavigationToolBuiltInFilter(const FNavigationToolBuiltInFilterParams & InFilterParams)
```

AST · строки 12–17

```
13 Инициализирует — : FFilterBase<FNavigationToolViewModelPtr>(nullptr) , bIsActive(true) , FilterParams(InFilterParams)
16 Пустое тело функции.
```

<a id="sym-322312"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 19 · function

```
FText UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetDisplayName() const
```

Возвращает результат FilterParams.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FilterParams.GetDisplayName()
```

<a id="sym-322313"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 24 · function

```
FText UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToolTipText() const
```

Возвращает результат FilterParams.GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FilterParams.GetTooltipText()
```

<a id="sym-322314"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 29 · function

```
FLinearColor UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetColor() const
```

AST · строки 29–32

```
31 Возвращает FLinearColor::White
```

<a id="sym-322315"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIconName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 34 · function

```
FName UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIconName() const
```

AST · строки 34–41

```
36 Если (const FSlateBrush* const IconBrush = FilterParams.GetIconBrush())
38   Возвращает IconBrush->GetResourceName()
40 Возвращает NAME_None
```

<a id="sym-322316"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 43 · function

```
FString UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetName() const
```

AST · строки 43–46

```
45 Возвращает FilterParams.GetFilterId().ToString()
```

<a id="sym-322317"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 48 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIcon() const
```

AST · строки 48–51

```
50 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), GetIconName())
```

<a id="sym-322318"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 53 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToggleCommand() const
```

Возвращает результат FilterParams.GetToggleCommand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FilterParams.GetToggleCommand()
```

<a id="sym-322319"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 58 · function

```
bool UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 58–106

```
60 Объявляет — auto ItemObjectPassesFilter = [this](const FNavigationToolViewModelPtr& InItem) { UObject* const ItemObject = InItem->GetItemObject(); return ItemObject && FilterParams.IsValidObjectClass(ItemObject->GetClass()); };
66 Объявляет — auto ItemTypePassesFilter = [this](const FNavigationToolViewModelPtr& InItem) { return FilterParams.IsValidItemClass(InItem->ID); };
71 Объявляет — const ENavigationToolFilterMode FilterMode = FilterParams.GetFilterMode();
73 Если (EnumHasAnyFlags(FilterMode, ENavigationToolFilterMode::MatchesType))
75   Если (ItemObjectPassesFilter(InItem) || ItemTypePassesFilter(InItem))
77     Возвращает true
81 Если (EnumHasAnyFlags(FilterMode, ENavigationToolFilterMode::ContainerOfType))
83   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakRemainingItems = InItem->GetChildren();
85   Цикл с условием — while (!WeakRemainingItems.IsEmpty())
87     Объявляет — const FNavigationToolViewModelPtr Item = WeakRemainingItems.Pop().Pin();
91     Если (!Item.IsValid() || Item.AsModel()->IsA<FNavigationToolSequence>())
93       Переходит к следующей итерации — continue;
96     Если (ItemObjectPassesFilter(Item) || ItemTypePassesFilter(Item))
98       Возвращает true
101     Вызывает WeakRemainingItems.Append(Item->GetChildren())
105 Возвращает false
```

<a id="sym-322320"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter::__anoneffcee4f0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 61 · function

```
UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter::__anoneffcee4f0102(const FNavigationToolViewModelPtr& InItem)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [this]
62 Объявляет — UObject* const ItemObject = InItem->GetItemObject();
63 Возвращает ItemObject && FilterParams.IsValidObjectClass(ItemObject->GetClass())
```

<a id="sym-322321"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter::__anoneffcee4f0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 67 · function

```
UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter::__anoneffcee4f0202(const FNavigationToolViewModelPtr& InItem)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this]
68 Возвращает FilterParams.IsValidItemClass(InItem->ID)
```

<a id="sym-322322"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::IsActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 108 · function

```
bool UE::SequenceNavigator::FNavigationToolBuiltInFilter::IsActive() const
```

AST · строки 108–111

```
110 Возвращает bIsActive
```

<a id="sym-322323"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::SetActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 113 · function

```
void UE::SequenceNavigator::FNavigationToolBuiltInFilter::SetActive(const bool bInActive)
```

AST · строки 113–118

```
115 Вызывает FFilterBase<FNavigationToolViewModelPtr>::SetActive(bInActive)
117 Записывает в bIsActive значение bInActive
```

<a id="sym-322324"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetFilterParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.cpp, строка 120 · function

```
const FNavigationToolBuiltInFilterParams & UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetFilterParams() const
```

Границы Ctags · строки 120–123

```
122 Возвращает FilterParams
```

<a id="sym-322325"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::FNavigationToolBuiltInFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 15 · prototype

```
UE::SequenceNavigator::FNavigationToolBuiltInFilter::FNavigationToolBuiltInFilter(const FNavigationToolBuiltInFilterParams & InFilterParams)
```

[Разбор связанной реализации](symbols-0323.md#sym-322311)

<a id="sym-322326"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 18 · prototype

```
FText UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322312)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-322327"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 19 · prototype

```
FText UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322313)

<a id="sym-322328"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 20 · prototype

```
FLinearColor UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322314)

<a id="sym-322329"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIconName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 21 · prototype

```
FName UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIconName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322315)

<a id="sym-322330"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::IsInverseFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 22 · function

```
bool UE::SequenceNavigator::FNavigationToolBuiltInFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-322331"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 26 · prototype

```
FString UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322316)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-322332"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 27 · prototype

```
bool UE::SequenceNavigator::FNavigationToolBuiltInFilter::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322319)

<a id="sym-322333"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 30 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322317)

<a id="sym-322334"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 32 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322318)

<a id="sym-322335"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::IsActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 34 · prototype

```
bool UE::SequenceNavigator::FNavigationToolBuiltInFilter::IsActive() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322322)

<a id="sym-322336"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::SetActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 35 · prototype

```
void UE::SequenceNavigator::FNavigationToolBuiltInFilter::SetActive(const bool bInActive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322323)

<a id="sym-322337"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetFilterParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 37 · prototype

```
const FNavigationToolBuiltInFilterParams & UE::SequenceNavigator::FNavigationToolBuiltInFilter::GetFilterParams() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322324)

<a id="sym-322338"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::ActiveStateChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 40 · function

```
void UE::SequenceNavigator::FNavigationToolBuiltInFilter::ActiveStateChanged(const bool bInActive)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-322339"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::ModifyContextMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 41 · function

```
void UE::SequenceNavigator::FNavigationToolBuiltInFilter::ModifyContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-322340"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::SaveSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 43 · function

```
void UE::SequenceNavigator::FNavigationToolBuiltInFilter::SaveSettings(const FString & InIniFilename,const FString & InIniSection,const FString & InSettingsString) const
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-322341"></a>

## UE::SequenceNavigator::FNavigationToolBuiltInFilter::LoadSettings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilter.h, строка 44 · function

```
void UE::SequenceNavigator::FNavigationToolBuiltInFilter::LoadSettings(const FString & InIniFilename,const FString & InIniSection,const FString & InSettingsString)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-322342"></a>

## FNavigationToolBuiltInFilterParams::FNavigationToolBuiltInFilterParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 21 · function

```
FNavigationToolBuiltInFilterParams::FNavigationToolBuiltInFilterParams(const FName InFilterId,const TSet<UE::Sequencer::FViewModelTypeID> & InItemClasses,const TArray<TSubclassOf<UObject>> & InFilterClasses,const ENavigationToolFilterMode InFilterMode,const FSlateBrush * const InIconBrush,const FText & InDisplayName,const FText & InTooltipText,const TSharedPtr<FUICommandInfo> & InToggleCommand,const bool InEnabledByDefault,const EClassFlags InRequiredClassFlags,const EClassFlags InRestrictedClassFlags)
```

AST · строки 21–45

```
32 Инициализирует — : FilterId(InFilterId) , ItemClasses(InItemClasses) , ObjectClasses(InFilterClasses) , FilterMode(InFilterMode) , DisplayName(InDisplayName) , TooltipText(InTooltipText) , bUseOverrideIcon(false) , bEnabledByDefault(InEnabledByDefault) , ToggleCommand(InToggleCommand) , IconBrush(InIconBrush) , RequiredClassFlags(InRequiredClassFlags) , RestrictedClassFlags(InRestrictedClassFlags)
44 Пустое тело функции.
```

<a id="sym-322343"></a>

## FNavigationToolBuiltInFilterParams::HasValidFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 47 · function

```
bool FNavigationToolBuiltInFilterParams::HasValidFilterData() const
```

AST · строки 47–50

```
49 Возвращает !ObjectClasses.IsEmpty() || !FilterText.IsEmptyOrWhitespace()
```

<a id="sym-322344"></a>

## FNavigationToolBuiltInFilterParams::GetFilterId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 52 · function

```
FName FNavigationToolBuiltInFilterParams::GetFilterId() const
```

AST · строки 52–55

```
54 Возвращает FilterId
```

<a id="sym-322345"></a>

## FNavigationToolBuiltInFilterParams::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 57 · function

```
FText FNavigationToolBuiltInFilterParams::GetDisplayName() const
```

AST · строки 57–60

```
59 Возвращает DisplayName
```

<a id="sym-322346"></a>

## FNavigationToolBuiltInFilterParams::GetTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 62 · function

```
FText FNavigationToolBuiltInFilterParams::GetTooltipText() const
```

AST · строки 62–85

```
64 Если (!TooltipText.IsEmpty())
66   Возвращает TooltipText
69 Объявляет — FString SupportedClasses;
71 Перебор — for (TSubclassOf<UObject> FilterClass : ObjectClasses)
73   Если (FilterClass)
75     Если (!SupportedClasses.IsEmpty())
77       Обновляет SupportedClasses операцией += с TEXT(", ")
79     Обновляет SupportedClasses операцией += с FilterClass->GetDisplayNameText().ToString()
83 Записывает в const_cast<FNavigationToolBuiltInFilterParams*>(this)->TooltipText значение FText::FromString(MoveTemp(SupportedClasses))
84 Возвращает TooltipText
```

<a id="sym-322347"></a>

## FNavigationToolBuiltInFilterParams::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 87 · function

```
const FSlateBrush * FNavigationToolBuiltInFilterParams::GetIconBrush() const
```

AST · строки 87–109

```
89 Если (bUseOverrideIcon)
91   Возвращает &OverrideIcon
94 Если (IconBrush)
96   Возвращает IconBrush
99 Перебор — for (const TSubclassOf<UObject>& FilterClass : ObjectClasses)
101   Если (FilterClass)
103     Записывает в const_cast<FNavigationToolBuiltInFilterParams*>(this)->IconBrush значение FSlateIconFinder::FindIconForClass(FilterClass).GetIcon()
104     Возвращает IconBrush
108 Возвращает nullptr
```

<a id="sym-322348"></a>

## FNavigationToolBuiltInFilterParams::GetFilterMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 111 · function

```
ENavigationToolFilterMode FNavigationToolBuiltInFilterParams::GetFilterMode() const
```

AST · строки 111–114

```
113 Возвращает FilterMode
```

<a id="sym-322349"></a>

## FNavigationToolBuiltInFilterParams::IsEnabledByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 116 · function

```
bool FNavigationToolBuiltInFilterParams::IsEnabledByDefault() const
```

AST · строки 116–119

```
118 Возвращает bEnabledByDefault
```

<a id="sym-322350"></a>

## FNavigationToolBuiltInFilterParams::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 121 · function

```
TSharedPtr<FUICommandInfo> FNavigationToolBuiltInFilterParams::GetToggleCommand() const
```

AST · строки 121–124

```
123 Возвращает ToggleCommand
```

<a id="sym-322351"></a>

## FNavigationToolBuiltInFilterParams::SetOverrideIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 126 · function

```
void FNavigationToolBuiltInFilterParams::SetOverrideIconColor(const FSlateColor & InNewIconColor)
```

Выполняет присваивание OverrideIcon.TintColor из InNewIconColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в OverrideIcon.TintColor значение InNewIconColor
```

<a id="sym-322352"></a>

## FNavigationToolBuiltInFilterParams::IsValidItemClass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 131 · function

```
bool FNavigationToolBuiltInFilterParams::IsValidItemClass(const UE::Sequencer::FViewModelTypeID & InClassTypeId) const
```

AST · строки 131–134

```
133 Возвращает ItemClasses.IsEmpty() || ItemClasses.Contains(InClassTypeId)
```

<a id="sym-322353"></a>

## FNavigationToolBuiltInFilterParams::IsValidObjectClass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 136 · function

```
bool FNavigationToolBuiltInFilterParams::IsValidObjectClass(const UClass * const InClass) const
```

AST · строки 136–155

```
138 Если (!InClass)
140   Возвращает false
143 Если (InClass->HasAllClassFlags(RequiredClassFlags) && !InClass->HasAnyClassFlags(RestrictedClassFlags))
145   Перебор — for (const TSubclassOf<UObject>& FilterClass : ObjectClasses)
147     Если (InClass->IsChildOf(FilterClass))
149       Возвращает true
154 Возвращает false
```

<a id="sym-322354"></a>

## FNavigationToolBuiltInFilterParams::SetFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 157 · function

```
void FNavigationToolBuiltInFilterParams::SetFilterText(const FText & InText)
```

Выполняет присваивание FilterText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в FilterText значение InText
```

<a id="sym-322355"></a>

## FNavigationToolBuiltInFilterParams::PassesFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 162 · function

```
bool FNavigationToolBuiltInFilterParams::PassesFilterText(const UE::SequenceNavigator::FNavigationToolViewModelPtr & InItem) const
```

AST · строки 162–175

```
165 Если (FilterText.IsEmptyOrWhitespace())
167   Возвращает false
174 Возвращает true
```

<a id="sym-322356"></a>

## FNavigationToolBuiltInFilterParams::CreateSequenceFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 177 · function

```
FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateSequenceFilter()
```

AST · строки 177–187

```
179 Возвращает FNavigationToolBuiltInFilterParams(TEXT("Level Sequence") , { UE::SequenceNavigator::FNavigationToolSequence::ID } , { ULevelSequence::StaticClass(), UMovieSceneSequence::StaticClass() } , ENavigationToolFilterMode::MatchesType , FSlateIconFinder::FindIconForClass(ALevelSequenceActor::StaticClass()).GetIcon() , LOCTEXT("LevelSequenceFilterDisplayName", "Level Sequence") , LOCTEXT("LevelSequenceFilterTooltip", "Level Sequence") , FNavigationToolFilterCommands::Get().ToggleFilter_Sequence)
```

<a id="sym-322357"></a>

## FNavigationToolBuiltInFilterParams::CreateTrackFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 189 · function

```
FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateTrackFilter()
```

AST · строки 189–199

```
191 Возвращает FNavigationToolBuiltInFilterParams(TEXT("Track") , { UE::SequenceNavigator::FNavigationToolTrack::ID } , { UMovieSceneTrack::StaticClass() } , ENavigationToolFilterMode::MatchesType , FSlateIconFinder::FindIconForClass(UMovieSceneTrack::StaticClass()).GetIcon() , LOCTEXT("TrackFilterDisplayName", "Track") , LOCTEXT("TrackFilterTooltip", "Track") , FNavigationToolFilterCommands::Get().ToggleFilter_Track)
```

<a id="sym-322358"></a>

## FNavigationToolBuiltInFilterParams::CreateBindingFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 201 · function

```
FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateBindingFilter()
```

AST · строки 201–213

```
203 Возвращает FNavigationToolBuiltInFilterParams(TEXT("Binding") , { UE::SequenceNavigator::FNavigationToolBinding::ID , UE::SequenceNavigator::FNavigationToolActor::ID , UE::SequenceNavigator::FNavigationToolComponent::ID } , { } , ENavigationToolFilterMode::MatchesType , nullptr , LOCTEXT("BindingFilterDisplayName", "Binding") , LOCTEXT("BindingFilterTooltip", "Binding") , FNavigationToolFilterCommands::Get().ToggleFilter_Binding)
```

<a id="sym-322359"></a>

## FNavigationToolBuiltInFilterParams::CreateMarkerFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolBuiltInFilterParams.cpp, строка 215 · function

```
FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateMarkerFilter()
```

AST · строки 215–225

```
217 Возвращает FNavigationToolBuiltInFilterParams(TEXT("Marker") , { UE::SequenceNavigator::FNavigationToolMarker::ID } , { } , ENavigationToolFilterMode::MatchesType , nullptr , LOCTEXT("MarkerFilterDisplayName", "Marker") , LOCTEXT("MarkerFilterTooltip", "Marker") , FNavigationToolFilterCommands::Get().ToggleFilter_Marker)
```

<a id="sym-322360"></a>

## UE::SequenceNavigator::FNavigationToolFilter::FNavigationToolFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterBase.cpp, строка 14 · function

```
UE::SequenceNavigator::FNavigationToolFilter::FNavigationToolFilter(INavigationToolFilterBar & InOutFilterInterface,TSharedPtr<FFilterCategory> && InCategory)
```

AST · строки 14–17

```
15 Инициализирует — : FSequencerFilterBase<FNavigationToolViewModelPtr>(InOutFilterInterface, MoveTemp(InCategory))
16 Пустое тело функции.
```

<a id="sym-322361"></a>

## UE::SequenceNavigator::FNavigationToolFilter::GetFilterInterface

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterBase.cpp, строка 19 · function

```
INavigationToolFilterBar & UE::SequenceNavigator::FNavigationToolFilter::GetFilterInterface() const
```

Границы Ctags · строки 19–22

```
21 Возвращает static_cast<INavigationToolFilterBar&>(FilterInterface)
```

<a id="sym-322362"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::FNavigationToolFilterCollection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 11 · function

```
UE::SequenceNavigator::FNavigationToolFilterCollection::FNavigationToolFilterCollection(ISequencerFilterBar & InFilterInterface)
```

AST · строки 11–14

```
12 Инициализирует — : FilterInterface(InFilterInterface)
13 Пустое тело функции.
```

<a id="sym-322363"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::ContainsFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 16 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::ContainsFilter(const TSharedRef<FNavigationToolFilter> & InItem) const
```

AST · строки 16–32

```
18 Объявляет — bool bOutContains = false;
20 Вызывает ForEachFilter([&InItem, &bOutContains] (const TSharedRef<FNavigationToolFilter>& InFilter) -> bool { if (InItem == InFilter) { bOutContains = true; return false; } return true; })
31 Возвращает bOutContains
```

<a id="sym-322364"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::ContainsFilter::__anond986b1240102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 22 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::ContainsFilter::__anond986b1240102(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 22–29

```
20 Захват лямбды — [&InItem, &bOutContains]
23 Если (InItem == InFilter)
25   Записывает в bOutContains значение true
26   Возвращает false
28 Возвращает true
```

<a id="sym-322365"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::RemoveAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 34 · function

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::RemoveAll()
```

AST · строки 34–46

```
36 Объявляет — using namespace Sequencer;
38 Перебор — for (const TSharedPtr<IFilter<FNavigationToolViewModelPtr>>& Filter : ChildFilters)
40   Вызывает Filter->OnChanged().RemoveAll(this)
43 Вызывает ChildFilters.Empty()
45 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-322366"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Add

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 48 · function

```
int32 UE::SequenceNavigator::FNavigationToolFilterCollection::Add(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 48–64

```
50 Объявляет — int32 ExistingIdx = INDEX_NONE;
51 Если (ChildFilters.Find(InFilter, ExistingIdx))
54   Возвращает ExistingIdx
57 Вызывает InFilter->OnChanged().AddSP(this, &FNavigationToolFilterCollection::OnChildFilterChanged)
59 Объявляет — int32 Result = ChildFilters.Add(InFilter);
61 Вызывает ChangedEvent.Broadcast()
63 Возвращает Result
```

<a id="sym-322367"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Remove

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 66 · function

```
int32 UE::SequenceNavigator::FNavigationToolFilterCollection::Remove(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 66–79

```
68 Вызывает InFilter->OnChanged().RemoveAll(this)
70 Объявляет — int32 Result = ChildFilters.Remove(InFilter);
73 Если (Result > 0)
75   Вызывает ChangedEvent.Broadcast()
78 Возвращает Result
```

<a id="sym-322368"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterAtIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 81 · function

```
TSharedRef<FNavigationToolFilter> UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterAtIndex(const int32 InIndex)
```

AST · строки 81–85

```
83 Вызывает check(ChildFilters.IsValidIndex(InIndex))
84 Возвращает StaticCastSharedPtr<FNavigationToolFilter>(ChildFilters[InIndex]).ToSharedRef()
```

<a id="sym-322369"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Num

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 87 · function

```
int32 UE::SequenceNavigator::FNavigationToolFilterCollection::Num() const
```

Возвращает результат ChildFilters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает ChildFilters.Num()
```

<a id="sym-322370"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::IsEmpty

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 92 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::IsEmpty() const
```

Возвращает результат ChildFilters.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает ChildFilters.IsEmpty()
```

<a id="sym-322371"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Sort

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 97 · function

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::Sort()
```

AST · строки 97–109

```
99 Вызывает ChildFilters.Sort([](const TSharedPtr<IFilter<FNavigationToolViewModelPtr>>& LHS, const TSharedPtr<IFilter<FNavigationToolViewModelPtr>>& RHS) { const TSharedPtr<FNavigationToolFilter> CastedLHS = StaticCastSharedPtr<FNavigationToolFilter>(LHS); const TSharedPtr<FNavigationToolFilter> CastedRHS = StaticCastSharedPtr<FNavigationToolFilter>(RHS); if (CastedLHS.IsValid() && CastedRHS.IsValid()) { return CastedLHS->GetDisplayName().ToString() < CastedRHS->GetDisplayName().ToString(); } return true; })
```

<a id="sym-322372"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Sort::__anond986b1240202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 100 · function

```
UE::SequenceNavigator::FNavigationToolFilterCollection::Sort::__anond986b1240202(const TSharedPtr<IFilter<FNavigationToolViewModelPtr>>& LHS, const TSharedPtr<IFilter<FNavigationToolViewModelPtr>>& RHS)
```

Лямбда AST · строки 100–108

```
99 Захват лямбды — []
101 Объявляет — const TSharedPtr<FNavigationToolFilter> CastedLHS = StaticCastSharedPtr<FNavigationToolFilter>(LHS);
102 Объявляет — const TSharedPtr<FNavigationToolFilter> CastedRHS = StaticCastSharedPtr<FNavigationToolFilter>(RHS);
103 Если (CastedLHS.IsValid() && CastedRHS.IsValid())
105   Возвращает CastedLHS->GetDisplayName().ToString() < CastedRHS->GetDisplayName().ToString()
107 Возвращает true
```

<a id="sym-322373"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::OnChildFilterChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 111 · function

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::OnChildFilterChanged()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-322374"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterDisplayNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 116 · function

```
TArray<FText> UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterDisplayNames() const
```

AST · строки 116–128

```
118 Объявляет — TArray<FText> OutDisplayNames;
120 Вызывает ForEachFilter([&OutDisplayNames] (const TSharedRef<FNavigationToolFilter>& InFilter) -> bool { OutDisplayNames.Add(InFilter->GetDisplayName()); return true; })
127 Возвращает OutDisplayNames
```

<a id="sym-322375"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterDisplayNames::__anond986b1240302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 122 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterDisplayNames::__anond986b1240302(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 122–125

```
120 Захват лямбды — [&OutDisplayNames]
123 Вызывает OutDisplayNames.Add(InFilter->GetDisplayName())
124 Возвращает true
```

<a id="sym-322376"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 130 · function

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterCollection::GetAllFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories) const
```

AST · строки 130–143

```
132 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> OutFilters;
134 Вызывает ForEachFilter([&OutFilters] (const TSharedRef<FNavigationToolFilter>& InFilter) -> bool { OutFilters.Add(InFilter); return true; } , InCategories)
142 Возвращает OutFilters
```

<a id="sym-322377"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetAllFilters::__anond986b1240402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 136 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::GetAllFilters::__anond986b1240402(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 136–139

```
134 Захват лямбды — [&OutFilters]
137 Вызывает OutFilters.Add(InFilter)
138 Возвращает true
```

<a id="sym-322378"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 145 · function

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategories(const TSet<TSharedRef<FNavigationToolFilter>> * InFilters) const
```

AST · строки 145–166

```
147 Объявляет — TSet<TSharedRef<FFilterCategory>> OutCategories;
149 Вызывает ForEachFilter([InFilters, &OutCategories] (const TSharedRef<FNavigationToolFilter>& InFilter) -> bool { if (!InFilters || InFilters->Contains(InFilter)) { if (const TSharedPtr<FFilterCategory> Category = InFilter->GetCategory()) { if (const TSharedPtr<FFilterCategory> CategoryCasted = StaticCastSharedPtr<FFilterCategory>(Category)) { OutCategories.Add(CategoryCasted.ToSharedRef()); } } } return true; })
165 Возвращает OutCategories
```

<a id="sym-322379"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategories::__anond986b1240502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 151 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategories::__anond986b1240502(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 151–163

```
149 Захват лямбды — [InFilters, &OutCategories]
152 Если (!InFilters || InFilters->Contains(InFilter))
154   Если (const TSharedPtr<FFilterCategory> Category = InFilter->GetCategory())
156     Если (const TSharedPtr<FFilterCategory> CategoryCasted = StaticCastSharedPtr<FFilterCategory>(Category))
158       Вызывает OutCategories.Add(CategoryCasted.ToSharedRef())
162 Возвращает true
```

<a id="sym-322380"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategoryFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 168 · function

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategoryFilters(const TSharedRef<FFilterCategory> & InCategory) const
```

AST · строки 168–183

```
170 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> OutFilters;
172 Вызывает ForEachFilter([&InCategory, &OutFilters] (const TSharedRef<FNavigationToolFilter>& InFilter) -> bool { if (InFilter->GetCategory() == InCategory) { OutFilters.Add(InFilter); } return true; })
182 Возвращает OutFilters
```

<a id="sym-322381"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategoryFilters::__anond986b1240602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 174 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategoryFilters::__anond986b1240602(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 174–180

```
172 Захват лямбды — [&InCategory, &OutFilters]
175 Если (InFilter->GetCategory() == InCategory)
177   Вызывает OutFilters.Add(InFilter)
179 Возвращает true
```

<a id="sym-322382"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::ForEachFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilterCollection.cpp, строка 185 · function

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::ForEachFilter(const TFunctionRef<bool (const TSharedRef<FNavigationToolFilter> &)> & InFunction,const TArray<TSharedRef<FFilterCategory>> & InCategories) const
```

AST · строки 185–208

```
188 Объявляет — using namespace Sequencer;
190 Перебор — for (const TSharedPtr<IFilter<FNavigationToolViewModelPtr>>& Filter : ChildFilters)
192   Объявляет — const TSharedPtr<FNavigationToolFilter> FilterCasted = StaticCastSharedPtr<FNavigationToolFilter>(Filter);
193   Если (!FilterCasted.IsValid())
195     Переходит к следующей итерации — continue;
198   Если (!InCategories.IsEmpty() && InCategories.Contains(FilterCasted->GetCategory()))
200     Переходит к следующей итерации — continue;
203   Если (!InFunction(FilterCasted.ToSharedRef()))
205     Завершает вызов без значения
```

<a id="sym-322383"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::FNavigationToolFilter_CustomText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 10 · function

```
UE::SequenceNavigator::FNavigationToolFilter_CustomText::FNavigationToolFilter_CustomText(INavigationToolFilterBar & InFilterInterface)
```

AST · строки 10–13

```
11 Инициализирует — : FNavigationToolFilter_Text(InFilterInterface)
12 Пустое тело функции.
```

<a id="sym-322384"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::SetFromCustomTextFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 15 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_CustomText::SetFromCustomTextFilterData(const FCustomTextFilterData & InFilterData)
```

AST · строки 15–20

```
17 Записывает в Color значение InFilterData.FilterColor
18 Записывает в DisplayName значение InFilterData.FilterLabel
19 Вызывает SetRawFilterText(InFilterData.FilterString)
```

<a id="sym-322385"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::CreateCustomTextFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 22 · function

```
FCustomTextFilterData UE::SequenceNavigator::FNavigationToolFilter_CustomText::CreateCustomTextFilterData() const
```

AST · строки 22–29

```
24 Объявляет — FCustomTextFilterData CustomTextFilterData;
25 Записывает в CustomTextFilterData.FilterColor значение Color
26 Записывает в CustomTextFilterData.FilterLabel значение DisplayName
27 Записывает в CustomTextFilterData.FilterString значение GetRawFilterText()
28 Возвращает CustomTextFilterData
```

<a id="sym-322386"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 31 · function

```
TSharedPtr<FFilterBase<FNavigationToolViewModelPtr>> UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetFilter()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает AsShared()
```

<a id="sym-322387"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::IsCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 36 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_CustomText::IsCustomTextFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-322388"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 41 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDefaultToolTipText() const
```

Возвращает результат GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает GetDisplayName()
```

<a id="sym-322389"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 46 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToggleCommand() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–49

```
48 Возвращает nullptr
```

<a id="sym-322390"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 51 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDisplayName() const
```

AST · строки 51–54

```
53 Возвращает DisplayName
```

<a id="sym-322391"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 55 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToolTipText() const
```

Возвращает результат GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает GetRawFilterText()
```

<a id="sym-322392"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 60 · function

```
FLinearColor UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetColor() const
```

AST · строки 60–63

```
62 Возвращает Color
```

<a id="sym-322393"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_CustomText.cpp, строка 65 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetName() const
```

AST · строки 65–68

```
67 Возвращает FCustomTextFilter<FNavigationToolViewModelPtr>::GetFilterTypeName().ToString()
```

<a id="sym-322394"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::FNavigationToolFilter_Dirty

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 16 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Dirty::FNavigationToolFilter_Dirty(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 16–19

```
17 Инициализирует — : FNavigationToolFilter(InFilterInterface, MoveTemp(InCategory))
18 Пустое тело функции.
```

<a id="sym-322395"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 21 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Show only items that are Dirty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("Tooltip", "Show only items that are Dirty")
```

<a id="sym-322396"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 26 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetToggleCommand() const
```

AST · строки 26–29

```
28 Возвращает FNavigationToolFilterCommands::Get().ToggleFilter_Dirty
```

<a id="sym-322397"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 31 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Dirty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("DisplayName", "Dirty")
```

<a id="sym-322398"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 36 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetIcon() const
```

AST · строки 36–39

```
38 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.DirtyBadge"))
```

<a id="sym-322399"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 41 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает StaticName()
```

<a id="sym-322400"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 46 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Dirty::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 46–67

```
48 Если (const TViewModelPtr<FNavigationToolSequence> SequenceItem = InItem.ImplicitCast())
50   Объявляет — const UMovieSceneSequence* const Sequence = SequenceItem->GetSequence();
51   Возвращает Sequence && IsObjectPackageDirty(Sequence)
54 Если (const TViewModelPtr<FNavigationToolTrack> TrackItem = InItem.ImplicitCast())
56   Объявляет — const UMovieSceneTrack* const Track = TrackItem->GetTrack();
57   Возвращает Track && IsObjectPackageDirty(Track)
60 Если (const TViewModelPtr<FNavigationToolBinding> BindingItem = InItem.ImplicitCast())
62   Объявляет — const UObject* const BoundObject = BindingItem->GetCachedBoundObject();
63   Возвращает BoundObject && IsObjectPackageDirty(BoundObject)
66 Возвращает false
```

<a id="sym-322401"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::IsObjectPackageDirty

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Dirty.cpp, строка 69 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Dirty::IsObjectPackageDirty(const UObject * const InObject)
```

AST · строки 69–77

```
71 Если (InObject)
73   Объявляет — const UPackage* const Package = InObject->GetPackage();
74   Возвращает Package && Package->IsDirty()
76 Возвращает false
```

<a id="sym-322402"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::FNavigationToolFilter_Marks

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 15 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Marks::FNavigationToolFilter_Marks(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 15–18

```
16 Инициализирует — : FNavigationToolFilter(InFilterInterface, MoveTemp(InCategory))
17 Пустое тело функции.
```

<a id="sym-322403"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 20 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_MarksToolTip", "Show only sequences that contain marked frames". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("NavigationToolFilter_MarksToolTip", "Show only sequences that contain marked frames")
```

<a id="sym-322404"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 25 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Marks::GetToggleCommand() const
```

AST · строки 25–28

```
27 Возвращает FNavigationToolFilterCommands::Get().ToggleFilter_Marks
```

<a id="sym-322405"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 30 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_Marks", "Marks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("NavigationToolFilter_Marks", "Marks")
```

<a id="sym-322406"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 35 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Marks::GetIcon() const
```

AST · строки 35–38

```
37 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-322407"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 40 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Marks::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает StaticName()
```

<a id="sym-322408"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Marks.cpp, строка 45 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Marks::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 45–66

```
47 Объявляет — const TViewModelPtr<FNavigationToolSequence> SequenceItem = InItem.ImplicitCast();
48 Если (!SequenceItem)
50   Возвращает false
53 Объявляет — UMovieSceneSequence* const Sequence = SequenceItem->GetSequence();
54 Если (!Sequence)
56   Возвращает false
59 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
60 Если (!MovieScene)
62   Возвращает false
65 Возвращает MovieScene->GetMarkedFrames().Num() > 0
```

<a id="sym-322409"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::FNavigationToolFilter_Playhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 18 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Playhead::FNavigationToolFilter_Playhead(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 18–21

```
19 Инициализирует — : FNavigationToolFilter(InFilterInterface, MoveTemp(InCategory))
20 Пустое тело функции.
```

<a id="sym-322410"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::~FNavigationToolFilter_Playhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 23 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Playhead::~FNavigationToolFilter_Playhead()
```

Передаёт управление UnbindEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает UnbindEvents()
```

<a id="sym-322411"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::BindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 28 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::BindEvents()
```

AST · строки 28–37

```
30 Объявляет — ISequencer& Sequencer = FilterInterface.GetSequencer();
31 Записывает в WeakSequencer значение Sequencer.AsWeak()
33 Вызывает Sequencer.OnPlayEvent().AddSP(this, &FNavigationToolFilter_Playhead::OnPlayEvent)
34 Вызывает Sequencer.OnStopEvent().AddSP(this, &FNavigationToolFilter_Playhead::OnStopEvent)
35 Вызывает Sequencer.OnBeginScrubbingEvent().AddSP(this, &FNavigationToolFilter_Playhead::OnBeginScrubbingEvent)
36 Вызывает Sequencer.OnEndScrubbingEvent().AddSP(this, &FNavigationToolFilter_Playhead::OnEndScrubbingEvent)
```

<a id="sym-322412"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::UnbindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 39 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::UnbindEvents()
```

AST · строки 39–51

```
41 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
42 Если (!Sequencer.IsValid())
44   Завершает вызов без значения
47 Вызывает Sequencer->OnPlayEvent().RemoveAll(this)
48 Вызывает Sequencer->OnStopEvent().RemoveAll(this)
49 Вызывает Sequencer->OnBeginScrubbingEvent().RemoveAll(this)
50 Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
```

<a id="sym-322413"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 53 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_PlayheadToolTip", "Show only items whose range contains the current playhead location". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("NavigationToolFilter_PlayheadToolTip", "Show only items whose range contains the current playhead location")
```

<a id="sym-322414"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 58 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetToggleCommand() const
```

AST · строки 58–61

```
60 Возвращает FNavigationToolFilterCommands::Get().ToggleFilter_Playhead
```

<a id="sym-322415"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::ActiveStateChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 63 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::ActiveStateChanged(const bool bInActive)
```

AST · строки 63–75

```
65 Вызывает FNavigationToolFilter::ActiveStateChanged(bInActive)
67 Если (bInActive)
69   Вызывает BindEvents()
71 Иначе
73   Вызывает UnbindEvents()
```

<a id="sym-322416"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 77 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_Playhead", "Playhead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("NavigationToolFilter_Playhead", "Playhead")
```

<a id="sym-322417"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 82 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetIcon() const
```

AST · строки 82–85

```
84 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PlayWorld.ContinueExecution.Small"))
```

<a id="sym-322418"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 87 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает StaticName()
```

<a id="sym-322419"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 92 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Playhead::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 92–99

```
94 Если (const TViewModelPtr<IPlayheadExtension> PlayheadItem = InItem.ImplicitCast())
96   Возвращает PlayheadItem->ContainsPlayhead() != EItemContainsPlayhead::None
98 Возвращает false
```

<a id="sym-322420"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnPlayEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 101 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnPlayEvent()
```

Передаёт управление StartRefreshTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает StartRefreshTimer()
```

<a id="sym-322421"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnStopEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 106 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnStopEvent()
```

Передаёт управление StopRefreshTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает StopRefreshTimer()
```

<a id="sym-322422"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnBeginScrubbingEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 111 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnBeginScrubbingEvent()
```

Передаёт управление StartRefreshTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает StartRefreshTimer()
```

<a id="sym-322423"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnEndScrubbingEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 116 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnEndScrubbingEvent()
```

Передаёт управление StopRefreshTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает StopRefreshTimer()
```

<a id="sym-322424"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetTimerManager

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 121 · function

```
FTimerManager * UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetTimerManager() const
```

AST · строки 121–136

```
123 Объявляет — UObject* const ContextObject = FilterInterface.GetSequencer().GetPlaybackContext();
124 Если (!ContextObject)
126   Возвращает nullptr
129 Объявляет — UWorld* const World = ContextObject->GetWorld();
130 Если (!World)
132   Возвращает nullptr
135 Возвращает &World->GetTimerManager()
```

<a id="sym-322425"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::StartRefreshTimer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 138 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::StartRefreshTimer()
```

AST · строки 138–152

```
140 Если (TimerHandle.IsValid())
142   Завершает вызов без значения
145 Если (FTimerManager* const TimerManager = GetTimerManager())
147   Вызывает TimerManager->SetTimer(TimerHandle, [this]() { FilterInterface.RequestFilterUpdate(); }, 0.1f, true)
```

<a id="sym-322426"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::StartRefreshTimer::__anonc397ce9f0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 148 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Playhead::StartRefreshTimer::__anonc397ce9f0102()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Вызывает FilterInterface.RequestFilterUpdate()
```

<a id="sym-322427"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::StopRefreshTimer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Playhead.cpp, строка 154 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::StopRefreshTimer()
```

AST · строки 154–160

```
156 Если (FTimerManager* const TimerManager = GetTimerManager())
158   Вызывает TimerManager->ClearTimer(TimerHandle)
```

<a id="sym-322428"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::FNavigationToolFilter_Text

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Text::FNavigationToolFilter_Text(INavigationToolFilterBar & InFilterInterface)
```

AST · строки 20–50

```
21 Инициализирует — : FNavigationToolFilter(InFilterInterface, nullptr) , TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex)
24 Записывает в IsActiveEvent значение FIsActiveEvent::CreateLambda([this]() { return !GetRawFilterText().IsEmpty(); })
30 Вызывает TextFilterExpressionContexts.Add(MakeShared<FNavigationToolFilterTextExpression_Name>(InFilterInterface))
31 Вызывает TextFilterExpressionContexts.Add(MakeShared<FNavigationToolFilterTextExpression_Unbound>(InFilterInterface))
34 Цикл — for (TObjectIterator<UNavigationToolFilterTextExpressionExtension> ExtensionIt(RF_NoFlags); ExtensionIt; ++ExtensionIt)
36   Объявляет — const UNavigationToolFilterTextExpressionExtension* const PotentialExtension = *ExtensionIt;
37   Если (PotentialExtension && PotentialExtension->HasAnyFlags(RF_ClassDefaultObject) && !PotentialExtension->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
41     Объявляет — TArray<TSharedRef<FNavigationToolFilterTextExpressionContext>> ExtendedTextExpressions;
42     Вызывает PotentialExtension->AddFilterTextExpressionExtensions(static_cast<INavigationToolFilterBar&>(FilterInterface), ExtendedTextExpressions)
44     Перебор — for (const TSharedRef<FNavigationToolFilterTextExpressionContext>& TextExpression : ExtendedTextExpressions)
46       Вызывает TextFilterExpressionContexts.Add(TextExpression)
```

<a id="sym-322429"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::FNavigationToolFilter_Text::__anonfc6b7bdc0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 25 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Text::FNavigationToolFilter_Text::__anonfc6b7bdc0102()
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [this]
26 Возвращает !GetRawFilterText().IsEmpty()
```

<a id="sym-322430"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 52 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_Text", "Text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("NavigationToolFilter_Text", "Text")
```

<a id="sym-322431"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 57 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_TextTooltip", "Show only items that match the input text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("NavigationToolFilter_TextTooltip", "Show only items that match the input text")
```

<a id="sym-322432"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 62 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Text::GetName() const
```

Возвращает результат TEXT с аргументами "TextFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("TextFilter")
```

<a id="sym-322433"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 67 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 67–84

```
69 Перебор — for (const TSharedRef<FNavigationToolFilterTextExpressionContext>& TextFilterExpressionContext : TextFilterExpressionContexts)
71   Вызывает TextFilterExpressionContext->SetFilterItem(InItem)
73   Объявляет — const bool bPassedFilter = TextFilterExpressionEvaluator.TestTextFilter(*TextFilterExpressionContext);
75   Вызывает TextFilterExpressionContext->SetFilterItem(nullptr)
77   Если (!bPassedFilter)
79     Возвращает false
83 Возвращает true
```

<a id="sym-322434"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 86 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsActive() const
```

AST · строки 86–89

```
88 Возвращает !GetRawFilterText().IsEmpty()
```

<a id="sym-322435"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetRawFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 91 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetRawFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-322436"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetFilterErrorText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 96 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetFilterErrorText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает TextFilterExpressionEvaluator.GetFilterErrorText()
```

<a id="sym-322437"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::SetRawFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 101 · function

```
void UE::SequenceNavigator::FNavigationToolFilter_Text::SetRawFilterText(const FText & InFilterText)
```

AST · строки 101–107

```
103 Если (TextFilterExpressionEvaluator.SetFilterText(InFilterText))
105   Вызывает BroadcastChangedEvent()
```

<a id="sym-322438"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionEvaluator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 109 · function

```
const FTextFilterExpressionEvaluator & UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionEvaluator() const
```

Границы Ctags · строки 109–112

```
111 Возвращает TextFilterExpressionEvaluator
```

<a id="sym-322439"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 114 · function

```
TArray<TSharedRef<ISequencerTextFilterExpressionContext>> UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionContexts() const
```

AST · строки 114–123

```
116 Объявляет — TArray<TSharedRef<ISequencerTextFilterExpressionContext>> OutTextExpressions;
117 Вызывает Algo::Transform(TextFilterExpressionContexts, OutTextExpressions , [](TSharedRef<FNavigationToolFilterTextExpressionContext> InExpressionContext) { return StaticCastSharedRef<ISequencerTextFilterExpressionContext>(InExpressionContext); })
122 Возвращает OutTextExpressions
```

<a id="sym-322440"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionContexts::__anonfc6b7bdc0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 119 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionContexts::__anonfc6b7bdc0202(TSharedRef<FNavigationToolFilterTextExpressionContext> InExpressionContext)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает StaticCastSharedRef<ISequencerTextFilterExpressionContext>(InExpressionContext)
```

<a id="sym-322441"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::DoesTextFilterStringContainExpressionPair

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 125 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

AST · строки 125–169

```
127 Объявляет — const TArray<FExpressionToken>& ExpressionTokens = TextFilterExpressionEvaluator.GetFilterExpressionTokens();
128 Объявляет — const int32 ExpressionCount = ExpressionTokens.Num();
131 Если (ExpressionTokens.Num() < 3)
133   Возвращает false
136 Объявляет — const TSet<FName> Keys = InExpression.GetKeys();
137 Объявляет — const ESequencerTextFilterValueType ValueType = InExpression.GetValueType();
138 Объявляет — const TArray<FSequencerTextFilterKeyword> ValueKeywords = InExpression.GetValueKeywords();
140 Цикл — for (int32 Index = 0; Index < ExpressionCount - 2; ++Index)
143   Объявляет — const FExpressionToken& KeyToken = ExpressionTokens[Index];
144   Объявляет — const FString KeyTokenString = KeyToken.Context.GetString();
146   Если (IsTokenKey(KeyToken, Keys))
149     Объявляет — const int32 OperatorIndex = Index + 1;
150     Объявляет — const FExpressionToken& OperatorToken = ExpressionTokens[OperatorIndex];
151     Объявляет — const FString OperatorTokenString = OperatorToken.Context.GetString();
153     Если (IsTokenOperator(OperatorToken, ValueType))
156       Объявляет — const int32 ValueIndex = Index + 2;
157       Объявляет — const FExpressionToken& ValueToken = ExpressionTokens[ValueIndex];
158       Объявляет — const FString ValueTokenString = ValueToken.Context.GetString();
160       Если (IsTokenValueValid(ValueToken, ValueType))
162         Возвращает true
168 Возвращает false
```

<a id="sym-322442"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenKey

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 171 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenKey(const FExpressionToken & InToken,const TSet<FName> & InKeys)
```

AST · строки 171–184

```
173 Объявляет — const FString KeyTokenString = InToken.Context.GetString();
175 Перебор — for (const FName& Key : InKeys)
177   Если (KeyTokenString.Equals(Key.ToString(), ESearchCase::IgnoreCase))
179     Возвращает true
183 Возвращает false
```

<a id="sym-322443"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenOperator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 186 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenOperator(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

AST · строки 186–200

```
188 Если (InValueType == ESequencerTextFilterValueType::String)
190   Возвращает InToken.Node.Cast<TextFilterExpressionParser::FEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FNotEqual>()
194 Возвращает InToken.Node.Cast<TextFilterExpressionParser::FEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FNotEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FLess>() || InToken.Node.Cast<TextFilterExpressionParser::FLessOrEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FGreater>() || InToken.Node.Cast<TextFilterExpressionParser::FGreaterOrEqual>()
```

<a id="sym-322444"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenValueValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Text.cpp, строка 202 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenValueValid(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

AST · строки 202–212

```
204 Если (!InToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
206   Возвращает false
211 Возвращает true
```

<a id="sym-322445"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::FNavigationToolFilter_Unbound

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 14 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Unbound::FNavigationToolFilter_Unbound(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 14–17

```
15 Инициализирует — : FNavigationToolFilter(InFilterInterface, MoveTemp(InCategory))
16 Пустое тело функции.
```

<a id="sym-322446"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 19 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_UnboundToolTip", "Show only sequences with Unbound tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("NavigationToolFilter_UnboundToolTip", "Show only sequences with Unbound tracks")
```

<a id="sym-322447"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 24 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetToggleCommand() const
```

AST · строки 24–27

```
26 Возвращает FNavigationToolFilterCommands::Get().ToggleFilter_Unbound
```

<a id="sym-322448"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 29 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_Unbound", "Unbound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NavigationToolFilter_Unbound", "Unbound")
```

<a id="sym-322449"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 34 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetIcon() const
```

AST · строки 34–37

```
36 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("BTEditor.Graph.BTNode.Decorator.DoesPathExist.Icon"))
```

<a id="sym-322450"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 39 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает StaticName()
```

<a id="sym-322451"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilter_Unbound.cpp, строка 44 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Unbound::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 44–54

```
46 Объявляет — const TViewModelPtr<FNavigationToolBinding> BindingItem = InItem.ImplicitCast();
47 Если (!BindingItem)
49   Возвращает false
52 Объявляет — const UObject* const BoundObject = BindingItem->GetCachedBoundObject();
53 Возвращает !BoundObject
```

<a id="sym-322452"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::FNavigationToolFilter_Sequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 19 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Sequence::FNavigationToolFilter_Sequence(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 19–22

```
20 Инициализирует — : FNavigationToolFilter_ItemType<FNavigationToolSequence>(InFilterInterface, InCategory)
21 Пустое тело функции.
```

<a id="sym-322453"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 24 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_Sequence", "Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NavigationToolFilter_Sequence", "Sequence")
```

<a id="sym-322454"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 29 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetIcon() const
```

AST · строки 29–32

```
31 Возвращает FSlateIconFinder::FindIconForClass(ALevelSequenceActor::StaticClass())
```

<a id="sym-322455"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 34 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_SequenceToolTip", "Show only Sequence items". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("NavigationToolFilter_SequenceToolTip", "Show only Sequence items")
```

<a id="sym-322456"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 39 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetToggleCommand() const
```

AST · строки 39–42

```
41 Возвращает FNavigationToolFilterCommands::Get().ToggleFilter_Sequence
```

<a id="sym-322457"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::SupportsSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 44 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Sequence::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-322458"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::FNavigationToolFilter_Track

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 52 · function

```
UE::SequenceNavigator::FNavigationToolFilter_Track::FNavigationToolFilter_Track(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 52–55

```
53 Инициализирует — : FNavigationToolFilter_ItemType<FNavigationToolTrack>(InFilterInterface, InCategory)
54 Пустое тело функции.
```

<a id="sym-322459"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 57 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Track::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_Track", "Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("NavigationToolFilter_Track", "Track")
```

<a id="sym-322460"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 62 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Track::GetIcon() const
```

AST · строки 62–65

```
64 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SetAutoTrack"))
```

<a id="sym-322461"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 67 · function

```
FText UE::SequenceNavigator::FNavigationToolFilter_Track::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "NavigationToolFilter_TrackToolTip", "Show only Track items". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("NavigationToolFilter_TrackToolTip", "Show only Track items")
```

<a id="sym-322462"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 72 · function

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Track::GetToggleCommand() const
```

AST · строки 72–75

```
74 Возвращает FNavigationToolFilterCommands::Get().ToggleFilter_Track
```

<a id="sym-322463"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::SupportsSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/Filters/NavigationToolFilters.cpp, строка 77 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_Track::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-322464"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FNavigationToolFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 42 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::FNavigationToolFilterBar(FNavigationTool & InTool)
```

AST · строки 42–58

```
43 Инициализирует — : Tool(InTool) , CommandList(MakeShared<FUICommandList>()) , ClassTypeCategory(MakeShared<FFilterCategory>(LOCTEXT("ActorTypeFilterCategory", "Actor Type Filters"), FText())) , ComponentTypeCategory(MakeShared<FFilterCategory>(LOCTEXT("ObjectTypeFilterCategory", "Object Type Filters"), FText())) , MiscCategory(MakeShared<FFilterCategory>(LOCTEXT("MiscFilterCategory", "Misc Filters"), FText())) , TransientCategory(MakeShared<FFilterCategory>(LOCTEXT("TransientFilterCategory", "Transient Filters"), FText())) , CommonFilters(MakeShared<FNavigationToolFilterCollection>(*this)) , TextFilter(MakeShared<FNavigationToolFilter_Text>(*this)) //, SelectedFilter(MakeShared<FNavigationToolFilter_Selected>(*this, MiscCategory)) , FilterMenu(MakeShared<FNavigationToolFilterMenu>()) , FilterData(FString())
55 Операция — InstanceCount++
57 Вызывает FNavigationToolFilterCommands::Register()
```

<a id="sym-322465"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::~FNavigationToolFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 60 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::~FNavigationToolFilterBar()
```

AST · строки 60–72

```
62 Операция — InstanceCount--
64 Если (InstanceCount == 0)
66   Вызывает FNavigationToolFilterCommands::Unregister()
69 Вызывает CommonFilters->OnChanged().RemoveAll(this)
70 Вызывает TextFilter->OnChanged().RemoveAll(this)
```

<a id="sym-322466"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 74 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::Init()
```

AST · строки 74–83

```
76 Вызывает CommonFilters->OnChanged().AddSP(this, &FNavigationToolFilterBar::RequestFilterUpdate)
77 Вызывает TextFilter->OnChanged().AddSP(this, &FNavigationToolFilterBar::HandleTextFilterChanged)
80 Вызывает CreateDefaultFilters()
82 Вызывает CreateCustomTextFiltersFromConfig()
```

<a id="sym-322467"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 85 · function

```
TSharedPtr<ICustomTextFilter<FNavigationToolViewModelPtr>> UE::SequenceNavigator::FNavigationToolFilterBar::CreateTextFilter()
```

AST · строки 85–88

```
87 Возвращает MakeShared<FNavigationToolFilter_CustomText>(*this)
```

<a id="sym-322468"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateDefaultFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 90 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateDefaultFilters()
```

AST · строки 90–132

```
92 Объявляет — auto AddFilterIfSupported = [this] (const TSharedPtr<FNavigationToolFilterCollection>& InFilterCollection, const TSharedRef<FNavigationToolFilter>& InFilter) { if (IsFilterSupported(InFilter)) { InFilterCollection->Add(InFilter); } };
102 Вызывает CommonFilters->RemoveAll()
108 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FNavigationToolFilter_Unbound>(*this, MiscCategory))
109 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FNavigationToolFilter_Marks>(*this, MiscCategory))
110 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FNavigationToolFilter_Playhead>(*this, MiscCategory))
111 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FNavigationToolFilter_Dirty>(*this, MiscCategory))
114 Цикл — for (TObjectIterator<UNavigationToolFilterExtension> ExtensionIt(RF_NoFlags); ExtensionIt; ++ExtensionIt)
116   Объявляет — const UNavigationToolFilterExtension* const PotentialExtension = *ExtensionIt;
117   Если (PotentialExtension && PotentialExtension->HasAnyFlags(RF_ClassDefaultObject) && !PotentialExtension->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
121     Объявляет — TArray<TSharedRef<FNavigationToolFilter>> ExtendedFilters;
122     Вызывает PotentialExtension->AddFilterExtensions(*this, ClassTypeCategory, ExtendedFilters)
124     Перебор — for (const TSharedRef<FNavigationToolFilter>& ExtendedFilter : ExtendedFilters)
126       Вызывает AddFilterIfSupported(CommonFilters, ExtendedFilter)
131 Вызывает CommonFilters->Sort()
```

<a id="sym-322469"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateDefaultFilters::__anon533913c50102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 94 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::CreateDefaultFilters::__anon533913c50102(const TSharedPtr<FNavigationToolFilterCollection>& InFilterCollection, const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 94–99

```
92 Захват лямбды — [this]
95 Если (IsFilterSupported(InFilter))
97   Вызывает InFilterCollection->Add(InFilter)
```

<a id="sym-322470"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::BindCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 134 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::BindCommands(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

AST · строки 134–205

```
136 Если (InBaseCommandList.IsValid())
138   Вызывает InBaseCommandList->Append(CommandList)
141 Объявляет — const FNavigationToolFilterCommands& FilterCommands = FNavigationToolFilterCommands::Get();
143 Вызывает CommandList->MapAction(FilterCommands.ToggleFilterBarVisibility, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::ToggleFilterBarVisibility), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNavigationToolFilterBar::IsFilterBarVisible))
148 Вызывает CommandList->MapAction(FilterCommands.SetToVerticalLayout, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::SetToVerticalLayout), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNavigationToolFilterBar::IsFilterBarLayout, EFilterBarLayout::Vertical))
153 Вызывает CommandList->MapAction(FilterCommands.SetToHorizontalLayout, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::SetToHorizontalLayout), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNavigationToolFilterBar::IsFilterBarLayout, EFilterBarLayout::Horizontal))
158 Вызывает CommandList->MapAction(FilterCommands.ResetFilters, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::ResetFilters), FCanExecuteAction::CreateSP(this, &FNavigationToolFilterBar::CanResetFilters))
162 Вызывает CommandList->MapAction(FilterCommands.ToggleMuteFilters, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::ToggleMuteFilters), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FNavigationToolFilterBar::AreFiltersMuted))
167 Вызывает CommandList->MapAction(FilterCommands.DisableAllFilters, FExecuteAction::CreateSPLambda(this, [this]() { EnableAllFilters(false, {}); }), FCanExecuteAction::CreateSP(this, &FNavigationToolFilterBar::HasAnyFilterEnabled))
174 Вызывает CommandList->MapAction(FilterCommands.ToggleActivateEnabledFilters, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::ToggleActivateAllEnabledFilters), FCanExecuteAction::CreateSP(this, &FNavigationToolFilterBar::HasAnyFilterEnabled))
178 Вызывает CommandList->MapAction(FilterCommands.ActivateAllFilters, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::ActivateAllEnabledFilters, true, TArray<FString>()))
181 Вызывает CommandList->MapAction(FilterCommands.DeactivateAllFilters, FExecuteAction::CreateSP(this, &FNavigationToolFilterBar::ActivateAllEnabledFilters, false, TArray<FString>()))
185 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
186 Если (!Sequencer.IsValid())
188   Завершает вызов без значения
191 Объявляет — UMovieSceneSequence* const FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
192 Если (!FocusedSequence)
194   Завершает вызов без значения
197 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> AllFilters = GetFilterList(true);
198 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : AllFilters)
200   Если (Filter->SupportsSequence(FocusedSequence))
202     Вызывает Filter->BindCommands()
```

<a id="sym-322471"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::BindCommands::__anon533913c50202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 169 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::BindCommands::__anon533913c50202()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this]
170 Вызывает EnableAllFilters(false, {})
```

<a id="sym-322472"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateCustomTextFiltersFromConfig

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 207 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateCustomTextFiltersFromConfig()
```

AST · строки 207–225

```
209 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
210 Если (!ToolSettings)
212   Завершает вызов без значения
215 Вызывает CustomTextFilters.Empty()
217 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), false);
219 Перебор — for (const FCustomTextFilterData& CustomTextFilterData : Config.GetCustomTextFilters())
221   Объявляет — const TSharedRef<FNavigationToolFilter_CustomText> NewCustomTextFilter = MakeShared<FNavigationToolFilter_CustomText>(*this);
222   Вызывает NewCustomTextFilter->SetFromCustomTextFilterData(CustomTextFilterData)
223   Вызывает CustomTextFilters.Add(NewCustomTextFilter)
```

<a id="sym-322473"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 227 · function

```
ISequencer & UE::SequenceNavigator::FNavigationToolFilterBar::GetSequencer() const
```

Границы Ctags · строки 227–230

```
229 Возвращает *Tool.GetSequencer()
```

<a id="sym-322474"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 232 · function

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationToolFilterBar::GetCommandList() const
```

AST · строки 232–235

```
234 Возвращает CommandList
```

<a id="sym-322475"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetIdentifier

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 237 · function

```
FName UE::SequenceNavigator::FNavigationToolFilterBar::GetIdentifier() const
```

AST · строки 237–254

```
239 Объявляет — const FName DefaultIdentifier = TEXT("NavigationToolMain");
241 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
242 Если (!Sequencer.IsValid())
244   Возвращает DefaultIdentifier
247 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
248 Если (!SequencerSettings)
250   Возвращает DefaultIdentifier
253 Возвращает *SequencerSettings->GetName()
```

<a id="sym-322476"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetOrCreateSearchBoxWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 256 · function

```
TSharedRef<SSequencerSearchBox> UE::SequenceNavigator::FNavigationToolFilterBar::GetOrCreateSearchBoxWidget()
```

AST · строки 256–265

```
258 Возвращает SAssignNew(WeakSearchBoxWidget, SSequencerSearchBox, SharedThis(this)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("NavigationToolFilterSearch"))) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search (pressing enter selects the results)")) .OnTextChanged(this, &FNavigationToolFilterBar::OnSearchTextChanged) .OnTextCommitted(this, &FNavigationToolFilterBar::OnSearchTextCommitted) .OnSaveSearchClicked(this, &FNavigationToolFilterBar::OnSearchTextSaved)
```

<a id="sym-322477"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GenerateWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 267 · function

```
TSharedRef<SNavigationToolFilterBar> UE::SequenceNavigator::FNavigationToolFilterBar::GenerateWidget()
```

AST · строки 267–282

```
269 Объявляет — EFilterBarLayout Layout = EFilterBarLayout::Horizontal;
271 Объявляет — const UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
272 Если (ensure(ToolSettings))
274   Записывает в Layout значение ToolSettings->GetFilterBarLayout()
277 Возвращает SAssignNew(FilterBarWidget, SNavigationToolFilterBar, SharedThis(this)) .FilterBarLayout(Layout) .FiltersMuted(AreFiltersMuted()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("NavigationToolFilters"))) .FilterSearchBox(WeakSearchBoxWidget.Pin())
```

<a id="sym-322478"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AreFiltersMuted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 284 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AreFiltersMuted() const
```

AST · строки 284–287

```
286 Возвращает bFiltersMuted
```

<a id="sym-322479"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MuteFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 289 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::MuteFilters(const bool bInMute)
```

AST · строки 289–300

```
291 Записывает в bFiltersMuted значение bInMute
293 Если (FilterBarWidget.IsValid())
295   Вызывает FilterBarWidget->SetMuted(bFiltersMuted)
298 Вызывает MuteFiltersChangedEvent.Broadcast(bFiltersMuted)
299 Вызывает RequestFilterUpdate()
```

<a id="sym-322480"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleMuteFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 302 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleMuteFilters()
```

AST · строки 302–305

```
304 Вызывает MuteFilters(!AreFiltersMuted())
```

<a id="sym-322481"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 307 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ResetFilters()
```

AST · строки 307–311

```
309 Вызывает EnableAllFilters(false, {})
310 Вызывает EnableCustomTextFilters(false)
```

<a id="sym-322482"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CanResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 313 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::CanResetFilters() const
```

AST · строки 313–318

```
315 Объявляет — const TArray<TSharedRef<FFilterCategory>> Categories = { GetClassTypeCategory(), GetComponentTypeCategory(), GetMiscCategory() };
316 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> ClassAndCompFilters = GetCommonFilters(Categories);
317 Возвращает HasEnabledFilter(ClassAndCompFilters)
```

<a id="sym-322483"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 320 · function

```
FText UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterText() const
```

Возвращает результат TextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает TextFilter->GetRawFilterText()
```

<a id="sym-322484"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterString

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 325 · function

```
FString UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterString() const
```

AST · строки 325–328

```
327 Возвращает GetTextFilterText().ToString()
```

<a id="sym-322485"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetTextFilterString

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 330 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SetTextFilterString(const FString & InText)
```

AST · строки 330–338

```
332 Вызывает TextFilter->SetRawFilterText(FText::FromString(InText))
334 Если (FilterBarWidget.IsValid())
336   Вызывает FilterBarWidget->SetTextFilterString(InText)
```

<a id="sym-322486"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DoesTextFilterStringContainExpressionPair

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 340 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

Возвращает результат TextFilter->DoesTextFilterStringContainExpressionPair с аргументами InExpression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает TextFilter->DoesTextFilterStringContainExpressionPair(InExpression)
```

<a id="sym-322487"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 345 · function

```
TSharedRef<FNavigationToolFilter_Text> UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilter() const
```

AST · строки 345–348

```
347 Возвращает TextFilter
```

<a id="sym-322488"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterErrorText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 350 · function

```
FText UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterErrorText() const
```

Возвращает результат TextFilter->GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает TextFilter->GetFilterErrorText()
```

<a id="sym-322489"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::RequestFilterUpdate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 355 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::RequestFilterUpdate()
```

AST · строки 355–365

```
357 Если (const TSharedPtr<INavigationToolView> RecentToolView = Tool.GetMostRecentToolView())
359   Вызывает RecentToolView->RequestRefresh()
362 Вызывает Tool.RequestRefresh()
364 Вызывает RequestUpdateEvent.Broadcast()
```

<a id="sym-322490"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FindFilterByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 367 · function

```
TSharedPtr<FNavigationToolFilter> UE::SequenceNavigator::FNavigationToolFilterBar::FindFilterByDisplayName(const FString & InFilterName) const
```

AST · строки 367–384

```
369 Объявляет — TSharedPtr<FNavigationToolFilter> OutFilter;
371 Вызывает CommonFilters->ForEachFilter([&InFilterName, &OutFilter] (const TSharedRef<FNavigationToolFilter>& InFilter) { const FString FilterName = InFilter->GetDisplayName().ToString(); if (FilterName.Equals(InFilterName, ESearchCase::IgnoreCase)) { OutFilter = InFilter; return false; } return true; })
383 Возвращает OutFilter
```

<a id="sym-322491"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FindFilterByDisplayName::__anon533913c50302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 373 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::FindFilterByDisplayName::__anon533913c50302(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 373–381

```
371 Захват лямбды — [&InFilterName, &OutFilter]
374 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
375 Если (FilterName.Equals(InFilterName, ESearchCase::IgnoreCase))
377   Записывает в OutFilter значение InFilter
378   Возвращает false
380 Возвращает true
```

<a id="sym-322492"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FindCustomTextFilterByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 386 · function

```
TSharedPtr<FNavigationToolFilter_CustomText> UE::SequenceNavigator::FNavigationToolFilterBar::FindCustomTextFilterByDisplayName(const FString & InFilterName) const
```

AST · строки 386–401

```
388 Объявляет — TSharedPtr<FNavigationToolFilter_CustomText> OutFilter;
390 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : CustomTextFilters)
392   Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
393   Если (FilterName.Equals(InFilterName, ESearchCase::IgnoreCase))
395     Записывает в OutFilter значение CustomTextFilter
396     Выходит из ближайшего цикла или switch — break;
400 Возвращает OutFilter
```

<a id="sym-322493"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFiltersEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 403 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFiltersEnabled() const
```

AST · строки 403–406

```
405 Возвращает HasEnabledCommonFilters() || HasEnabledCustomTextFilters()
```

<a id="sym-322494"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActiveByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 408 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActiveByDisplayName(const FString & InFilterName) const
```

AST · строки 408–415

```
410 Если (const TSharedPtr<FNavigationToolFilter> Filter = FindFilterByDisplayName(InFilterName))
412   Возвращает IsFilterActive(Filter.ToSharedRef())
414 Возвращает false
```

<a id="sym-322495"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabledByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 417 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabledByDisplayName(const FString & InFilterName) const
```

AST · строки 417–424

```
419 Если (const TSharedPtr<FNavigationToolFilter> Filter = FindFilterByDisplayName(InFilterName))
421   Возвращает IsFilterEnabled(Filter.ToSharedRef())
423 Возвращает false
```

<a id="sym-322496"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActiveByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 426 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActiveByDisplayName(const FString & InFilterName,const bool bInActive,const bool bInRequestFilterUpdate)
```

AST · строки 426–439

```
428 Если (const TSharedPtr<FNavigationToolFilter> Filter = FindFilterByDisplayName(InFilterName))
430   Возвращает SetFilterActive(Filter.ToSharedRef(), bInActive, bInRequestFilterUpdate)
433 Если (const TSharedPtr<FNavigationToolFilter> Filter = FindCustomTextFilterByDisplayName(InFilterName))
435   Возвращает SetFilterActive(Filter.ToSharedRef(), bInActive, bInRequestFilterUpdate)
438 Возвращает false
```

<a id="sym-322497"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabledByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 441 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabledByDisplayName(const FString & InFilterName,const bool bInEnabled,const bool bInRequestFilterUpdate)
```

AST · строки 441–454

```
443 Если (const TSharedPtr<FNavigationToolFilter> Filter = FindFilterByDisplayName(InFilterName))
445   Возвращает SetFilterEnabled(Filter.ToSharedRef(), bInEnabled, bInRequestFilterUpdate)
448 Если (const TSharedPtr<FNavigationToolFilter> Filter = FindCustomTextFilterByDisplayName(InFilterName))
450   Возвращает SetFilterEnabled(Filter.ToSharedRef(), bInEnabled, bInRequestFilterUpdate)
453 Возвращает false
```

<a id="sym-322498"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AnyCommonFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 456 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AnyCommonFilterActive() const
```

AST · строки 456–472

```
458 Объявляет — bool bOutActiveFilter = false;
460 Вызывает CommonFilters->ForEachFilter([this, &bOutActiveFilter] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (IsFilterActive(InFilter)) { bOutActiveFilter = true; return false; } return true; })
471 Возвращает bOutActiveFilter
```

<a id="sym-322499"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AnyCommonFilterActive::__anon533913c50402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 462 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::AnyCommonFilterActive::__anon533913c50402(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 462–469

```
460 Захват лямбды — [this, &bOutActiveFilter]
463 Если (IsFilterActive(InFilter))
465   Записывает в bOutActiveFilter значение true
466   Возвращает false
468 Возвращает true
```

<a id="sym-322500"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 474 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterActive(const bool bCheckTextFilter,const bool bInCheckHideIsolateFilter,const bool bInCheckCommonFilters,const bool bInCheckInternalFilters,const bool bInCheckCustomTextFilters) const
```

AST · строки 474–492

```
480 Если (bFiltersMuted)
482   Возвращает false
485 Объявляет — const bool bTextFilterActive = bCheckTextFilter && TextFilter->IsActive();
486 Объявляет — const bool bCommonFilterActive = bInCheckCommonFilters && AnyCommonFilterActive();
487 Объявляет — const bool bCustomTextFilterActive = bInCheckCustomTextFilters && AnyCustomTextFilterActive();
489 Возвращает bTextFilterActive || bCommonFilterActive || bCustomTextFilterActive
```

<a id="sym-322501"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 494 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActive(const TSharedRef<FNavigationToolFilter> InFilter) const
```

AST · строки 494–506

```
496 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
497 Если (!ToolSettings)
499   Возвращает false
502 Объявляет — const FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), false);
504 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
505 Возвращает Config.IsFilterActive(FilterName)
```

<a id="sym-322502"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 508 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActive(const TSharedRef<FNavigationToolFilter> & InFilter,const bool bInActive,const bool bInRequestFilterUpdate)
```

AST · строки 508–542

```
510 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
511 Если (!ToolSettings)
513   Возвращает false
516 Объявляет — const bool bNewActive = InFilter->IsInverseFilter() ? !bInActive : bInActive;
518 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
520 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
521 Объявляет — const bool bSuccess = (Config.IsFilterActive(FilterName) == bInActive) || Config.SetFilterActive(FilterName, bNewActive);
524 Если (bSuccess)
526   Вызывает ToolSettings->SaveConfig()
528   Вызывает InFilter->SetActive(bNewActive)
529   Вызывает InFilter->ActiveStateChanged(bNewActive)
531   Объявляет — const ENavigationToolFilterChange FilterChangeType = bNewActive ? ENavigationToolFilterChange::Activate : ENavigationToolFilterChange::Deactivate;
533   Вызывает BroadcastFiltersChanged(InFilter, FilterChangeType)
535   Если (bInRequestFilterUpdate)
537     Вызывает RequestFilterUpdate()
541 Возвращает bSuccess
```

<a id="sym-322503"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 544 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::EnableAllFilters(const bool bInEnable,const TArray<FString> & InExceptionFilterNames)
```

AST · строки 544–563

```
546 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> ExceptionFilters;
547 Объявляет — TArray<TSharedRef<FNavigationToolFilter_CustomText>> ExceptionCustomTextFilters;
549 Перебор — for (const FString& FilterName : InExceptionFilterNames)
551   Если (const TSharedPtr<FNavigationToolFilter> Filter = FindFilterByDisplayName(FilterName))
553     Вызывает ExceptionFilters.Add(Filter.ToSharedRef())
555   Иначе
555     Если (const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = FindCustomTextFilterByDisplayName(FilterName))
557       Вызывает ExceptionCustomTextFilters.Add(CustomTextFilter.ToSharedRef())
561 Вызывает EnableFilters(bInEnable, {}, ExceptionFilters)
562 Вызывает EnableCustomTextFilters(bInEnable, ExceptionCustomTextFilters)
```

<a id="sym-322504"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFiltersImpl

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 565 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFiltersImpl(TArray<TSharedPtr<void>> & OutTypeErasedFilters) const
```

AST · строки 565–571

```
567 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : CommonFilters->GetAllFilters())
569   Вызывает OutTypeErasedFilters.Add(Filter)
```

<a id="sym-322505"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 573 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<FString> & InExceptionFilterNames)
```

AST · строки 573–586

```
575 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> ExceptionFilters;
577 Перебор — for (const FString& FilterName : InExceptionFilterNames)
579   Если (const TSharedPtr<FNavigationToolFilter> Filter = FindFilterByDisplayName(FilterName))
581     Вызывает ExceptionFilters.Add(Filter.ToSharedRef())
585 Возвращает ActivateCommonFilters(bInActivate, {}, ExceptionFilters)
```

<a id="sym-322506"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 588 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<TSharedRef<FFilterCategory>> & InMatchCategories,const TArray<TSharedRef<FNavigationToolFilter>> & InExceptions)
```

AST · строки 588–632

```
592 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
593 Если (!ToolSettings)
595   Завершает вызов без значения
598 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
600 Объявляет — bool bNeedsSave = false;
602 Вызывает CommonFilters->ForEachFilter([this, bInActivate, &InExceptions, &Config, &bNeedsSave] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (InExceptions.Contains(InFilter)) { return true; } const FString FilterName = InFilter->GetDisplayName().ToString(); if (Config.SetFilterActive(FilterName, bInActivate)) { const ENavigationToolFilterChange FilterChangeType = bInActivate ? ENavigationToolFilterChange::Activate : ENavigationToolFilterChange::Deactivate; BroadcastFiltersChanged(InFilter, FilterChangeType); InFilter->SetActive(bInActivate); InFilter->ActiveStateChanged(bInActivate); bNeedsSave = true; } return true; } , InMatchCategories)
626 Если (bNeedsSave)
628   Вызывает ToolSettings->SaveConfig()
631 Вызывает RequestFilterUpdate()
```

<a id="sym-322507"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters::__anon533913c50502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 604 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters::__anon533913c50502(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 604–623

```
602 Захват лямбды — [this, bInActivate, &InExceptions, &Config, &bNeedsSave]
605 Если (InExceptions.Contains(InFilter))
607   Возвращает true
610 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
611 Если (Config.SetFilterActive(FilterName, bInActivate))
613   Объявляет — const ENavigationToolFilterChange FilterChangeType = bInActivate ? ENavigationToolFilterChange::Activate : ENavigationToolFilterChange::Deactivate;
614   Вызывает BroadcastFiltersChanged(InFilter, FilterChangeType)
616   Вызывает InFilter->SetActive(bInActivate)
617   Вызывает InFilter->ActiveStateChanged(bInActivate)
619   Записывает в bNeedsSave значение true
622 Возвращает true
```

<a id="sym-322508"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AreAllEnabledFiltersActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 634 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AreAllEnabledFiltersActive(const bool bInActive,const TArray<FString> InExceptionFilterNames) const
```

AST · строки 634–667

```
636 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> EnabledFilters = GetEnabledFilters();
637 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : EnabledFilters)
639   Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
640   Если (InExceptionFilterNames.Contains(FilterName))
642     Переходит к следующей итерации — continue;
645   Если (IsFilterActive(Filter) != bInActive)
647     Возвращает false
651 Объявляет — const TArray<TSharedRef<FNavigationToolFilter_CustomText>> EnabledCustomTextFilters = GetEnabledCustomTextFilters();
652 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : EnabledCustomTextFilters)
654   Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
655   Если (InExceptionFilterNames.Contains(FilterName))
657     Переходит к следующей итерации — continue;
660   Если (IsFilterActive(CustomTextFilter) != bInActive)
662     Возвращает false
666 Возвращает true
```

<a id="sym-322509"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateAllEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 669 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateAllEnabledFilters(const bool bInActivate,const TArray<FString> InExceptionFilterNames)
```

AST · строки 669–706

```
671 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> EnabledFilters = GetEnabledFilters();
672 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : EnabledFilters)
674   Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
675   Если (InExceptionFilterNames.Contains(FilterName))
677     Переходит к следующей итерации — continue;
680   Если (IsFilterActive(Filter) != bInActivate)
682     Вызывает SetFilterActive(Filter, bInActivate)
686 Объявляет — const TArray<TSharedRef<FNavigationToolFilter_CustomText>> EnabledCustomTextFilters = GetEnabledCustomTextFilters();
687 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : EnabledCustomTextFilters)
689   Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
690   Если (InExceptionFilterNames.Contains(FilterName))
692     Переходит к следующей итерации — continue;
695   Если (IsFilterActive(CustomTextFilter) != bInActivate)
697     Вызывает SetFilterActive(CustomTextFilter, bInActivate)
702 Если (!bInActivate || HasAnyFilterActive(false, false, true, true, true))
704   Вызывает ActivationStateChangedEvent.Broadcast()
```

<a id="sym-322510"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleActivateAllEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 708 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleActivateAllEnabledFilters()
```

AST · строки 708–712

```
710 Объявляет — const bool bNewActive = !AreAllEnabledFiltersActive(true, {});
711 Вызывает ActivateAllEnabledFilters(bNewActive, {})
```

<a id="sym-322511"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetActiveFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 714 · function

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetActiveFilters() const
```

AST · строки 714–729

```
716 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> OutFilters;
718 Вызывает CommonFilters->ForEachFilter([this, &OutFilters] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (IsFilterActive(InFilter)) { OutFilters.Add(InFilter); } return true; })
728 Возвращает OutFilters
```

<a id="sym-322512"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetActiveFilters::__anon533913c50602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 720 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::GetActiveFilters::__anon533913c50602(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 720–726

```
718 Захват лямбды — [this, &OutFilters]
721 Если (IsFilterActive(InFilter))
723   Вызывает OutFilters.Add(InFilter)
725 Возвращает true
```

<a id="sym-322513"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 731 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCommonFilters() const
```

AST · строки 731–752

```
733 Объявляет — bool bOutReturn = false;
735 Вызывает CommonFilters->ForEachFilter([this, &bOutReturn] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (IsFilterEnabled(InFilter)) { bOutReturn = true; return false; } return true; })
746 Если (bOutReturn)
748   Возвращает true
751 Возвращает bOutReturn
```

<a id="sym-322514"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCommonFilters::__anon533913c50702

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 737 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCommonFilters::__anon533913c50702(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 737–744

```
735 Захват лямбды — [this, &bOutReturn]
738 Если (IsFilterEnabled(InFilter))
740   Записывает в bOutReturn значение true
741   Возвращает false
743 Возвращает true
```

<a id="sym-322515"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 754 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledFilter(const TArray<TSharedRef<FNavigationToolFilter>> & InFilters) const
```

AST · строки 754–767

```
756 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>>& Filters = InFilters.IsEmpty() ? GetCommonFilters() : InFilters;
758 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : Filters)
760   Если (IsFilterEnabled(Filter))
762     Возвращает true
766 Возвращает false
```

<a id="sym-322516"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 769 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterEnabled() const
```

AST · строки 769–776

```
771 Объявляет — const bool bCommonFilterEnabled = HasEnabledCommonFilters();
772 Объявляет — const bool bCustomTextFilterEnabled = HasEnabledCustomTextFilters();
774 Возвращает bCommonFilterEnabled || bCustomTextFilterEnabled
```

<a id="sym-322517"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 778 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter) const
```

AST · строки 778–790

```
780 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
781 Если (!ToolSettings)
783   Возвращает false
786 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), false);
788 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
789 Возвращает Config.IsFilterEnabled(FilterName)
```

<a id="sym-322518"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 792 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter,const bool bInEnabled,const bool bInRequestFilterUpdate)
```

AST · строки 792–826

```
794 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
795 Если (!ToolSettings)
797   Возвращает false
800 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
802 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
803 Объявляет — const bool bSuccess = Config.SetFilterEnabled(FilterName, bInEnabled);
805 Если (bSuccess)
807   Вызывает ToolSettings->SaveConfig()
809   Объявляет — const ENavigationToolFilterChange FilterChangeType = bInEnabled ? ENavigationToolFilterChange::Enable : ENavigationToolFilterChange::Disable;
811   Вызывает BroadcastFiltersChanged(InFilter, FilterChangeType)
813   Если (!bInEnabled && IsFilterActive(InFilter))
815     Вызывает InFilter->SetActive(false)
816     Вызывает InFilter->ActiveStateChanged(false)
819   Если (bInRequestFilterUpdate)
821     Вызывает RequestFilterUpdate()
825 Возвращает bSuccess
```

<a id="sym-322519"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 828 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::EnableFilters(const bool bInEnable,const TArray<TSharedRef<FFilterCategory>> InMatchCategories,const TArray<TSharedRef<FNavigationToolFilter>> InExceptions)
```

AST · строки 828–866

```
832 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
833 Если (!ToolSettings)
835   Завершает вызов без значения
838 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), true);
840 Вызывает CommonFilters->ForEachFilter([this, bInEnable, &InExceptions, &Config] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (InExceptions.IsEmpty() || !InExceptions.Contains(InFilter)) { const FString FilterName = InFilter->GetDisplayName().ToString(); if (Config.SetFilterEnabled(FilterName, bInEnable)) { const ENavigationToolFilterChange FilterChangeType = bInEnable ? ENavigationToolFilterChange::Enable : ENavigationToolFilterChange::Disable; BroadcastFiltersChanged(InFilter, FilterChangeType); if (!bInEnable && IsFilterActive(InFilter)) { InFilter->SetActive(false); InFilter->ActiveStateChanged(false); } } } return true; } , InMatchCategories)
863 Вызывает ToolSettings->SaveConfig()
865 Вызывает RequestFilterUpdate()
```

<a id="sym-322520"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableFilters::__anon533913c50802

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 842 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::EnableFilters::__anon533913c50802(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 842–860

```
840 Захват лямбды — [this, bInEnable, &InExceptions, &Config]
843 Если (InExceptions.IsEmpty() || !InExceptions.Contains(InFilter))
845   Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
846   Если (Config.SetFilterEnabled(FilterName, bInEnable))
848     Объявляет — const ENavigationToolFilterChange FilterChangeType = bInEnable ? ENavigationToolFilterChange::Enable : ENavigationToolFilterChange::Disable;
850     Вызывает BroadcastFiltersChanged(InFilter, FilterChangeType)
852     Если (!bInEnable && IsFilterActive(InFilter))
854       Вызывает InFilter->SetActive(false)
855       Вызывает InFilter->ActiveStateChanged(false)
859 Возвращает true
```

<a id="sym-322521"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 868 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter)
```

AST · строки 868–871

```
870 Вызывает SetFilterEnabled(InFilter, !IsFilterEnabled(InFilter), true)
```

<a id="sym-322522"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 873 · function

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledFilters() const
```

AST · строки 873–888

```
875 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> OutFilters;
877 Вызывает CommonFilters->ForEachFilter([this, &OutFilters] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (IsFilterEnabled(InFilter)) { OutFilters.Add(InFilter); } return true; })
887 Возвращает OutFilters
```

<a id="sym-322523"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledFilters::__anon533913c50902

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 879 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledFilters::__anon533913c50902(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 879–885

```
877 Захват лямбды — [this, &OutFilters]
880 Если (IsFilterEnabled(InFilter))
882   Вызывает OutFilters.Add(InFilter)
884 Возвращает true
```

<a id="sym-322524"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 890 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyCommonFilters() const
```

AST · строки 890–893

```
892 Возвращает !CommonFilters->IsEmpty()
```

<a id="sym-322525"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AddFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 895 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AddFilter(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 895–900

```
897 Объявляет — const bool bSuccess = CommonFilters->Add(InFilter) == 1;
899 Возвращает bSuccess
```

<a id="sym-322526"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::RemoveFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 902 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::RemoveFilter(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 902–912

```
904 Объявляет — const bool bSuccess = CommonFilters->Remove(InFilter) == 1;
906 Если (bSuccess)
908   Вызывает BroadcastFiltersChanged(InFilter, ENavigationToolFilterChange::Disable)
911 Возвращает bSuccess
```

<a id="sym-322527"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterDisplayNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 914 · function

```
TArray<FText> UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterDisplayNames() const
```

Возвращает результат CommonFilters->GetFilterDisplayNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает CommonFilters->GetFilterDisplayNames()
```

<a id="sym-322528"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCustomTextFilterNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 919 · function

```
TArray<FText> UE::SequenceNavigator::FNavigationToolFilterBar::GetCustomTextFilterNames() const
```

AST · строки 919–930

```
921 Объявляет — TArray<FText> OutLabels;
923 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : CustomTextFilters)
925   Объявляет — const FCustomTextFilterData TextFilterData = CustomTextFilter->CreateCustomTextFilterData();
926   Вызывает OutLabels.Add(TextFilterData.FilterLabel)
929 Возвращает OutLabels
```

<a id="sym-322529"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTotalDisplayNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 932 · function

```
int32 UE::SequenceNavigator::FNavigationToolFilterBar::GetTotalDisplayNodeCount() const
```

Возвращает результат FilterData.GetTotalNodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–935

```
934 Возвращает FilterData.GetTotalNodeCount()
```

<a id="sym-322530"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilteredDisplayNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 937 · function

```
int32 UE::SequenceNavigator::FNavigationToolFilterBar::GetFilteredDisplayNodeCount() const
```

Возвращает результат FilterData.GetDisplayNodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает FilterData.GetDisplayNodeCount()
```

<a id="sym-322531"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 942 · function

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories) const
```

Возвращает результат CommonFilters->GetAllFilters с аргументами InCategories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает CommonFilters->GetAllFilters(InCategories)
```

<a id="sym-322532"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AnyCustomTextFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 947 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AnyCustomTextFilterActive() const
```

AST · строки 947–958

```
949 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& Filter : CustomTextFilters)
951   Если (IsFilterActive(Filter))
953     Возвращает true
957 Возвращает false
```

<a id="sym-322533"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 960 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCustomTextFilters() const
```

AST · строки 960–970

```
962 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& Filter : CustomTextFilters)
964   Если (IsFilterEnabled(Filter))
966     Возвращает true
969 Возвращает false
```

<a id="sym-322534"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetAllCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 972 · function

```
TArray<TSharedRef<FNavigationToolFilter_CustomText>> UE::SequenceNavigator::FNavigationToolFilterBar::GetAllCustomTextFilters() const
```

AST · строки 972–975

```
974 Возвращает CustomTextFilters
```

<a id="sym-322535"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AddCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 977 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AddCustomTextFilter(const TSharedRef<FNavigationToolFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

AST · строки 977–1000

```
979 Если (CustomTextFilters.Add(InFilter) != 1)
981   Возвращает false
984 Если (bInAddToConfig)
986   Если (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>())
988     Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
990     Если (Config.AddCustomTextFilter(InFilter->CreateCustomTextFilterData()))
992       Вызывает ToolSettings->SaveConfig()
997 Вызывает BroadcastFiltersChanged(InFilter, ENavigationToolFilterChange::Activate)
999 Возвращает true
```

<a id="sym-322536"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::RemoveCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1002 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::RemoveCustomTextFilter(const TSharedRef<FNavigationToolFilter_CustomText> & InFilter,const bool bInRemoveFromConfig)
```

AST · строки 1002–1026

```
1004 Если (CustomTextFilters.Remove(InFilter) != 1)
1006   Возвращает false
1009 Если (bInRemoveFromConfig)
1011   Если (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>())
1013     Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
1015     Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
1016     Если (Config.RemoveCustomTextFilter(FilterName))
1018       Вызывает ToolSettings->SaveConfig()
1023 Вызывает BroadcastFiltersChanged(InFilter, ENavigationToolFilterChange::Disable)
1025 Возвращает true
```

<a id="sym-322537"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1028 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCustomTextFilters(const bool bInActivate,const TArray<TSharedRef<FNavigationToolFilter_CustomText>> InExceptions)
```

AST · строки 1028–1068

```
1030 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1031 Если (!ToolSettings)
1033   Завершает вызов без значения
1036 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
1038 Объявляет — bool bNeedsSave = false;
1040 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1042   Если (InExceptions.IsEmpty() || !InExceptions.Contains(CustomTextFilter))
1044     Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
1045     Если (Config.SetFilterActive(FilterName, bInActivate))
1047       Если (!bInActivate && IsFilterActive(CustomTextFilter))
1049         Вызывает CustomTextFilter->SetActive(false)
1050         Вызывает CustomTextFilter->ActiveStateChanged(false)
1053       Объявляет — const ENavigationToolFilterChange FilterChangeType = bInActivate ? ENavigationToolFilterChange::Activate : ENavigationToolFilterChange::Deactivate;
1055       Вызывает BroadcastFiltersChanged(CustomTextFilter, FilterChangeType)
1057       Записывает в bNeedsSave значение true
1062 Если (bNeedsSave)
1064   Вызывает ToolSettings->SaveConfig()
1067 Вызывает RequestFilterUpdate()
```

<a id="sym-322538"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1070 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::EnableCustomTextFilters(const bool bInEnable,const TArray<TSharedRef<FNavigationToolFilter_CustomText>> InExceptions)
```

AST · строки 1070–1110

```
1072 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1073 Если (!ToolSettings)
1075   Завершает вызов без значения
1078 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
1080 Объявляет — bool bNeedsSave = false;
1082 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1084   Если (InExceptions.IsEmpty() || !InExceptions.Contains(CustomTextFilter))
1086     Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
1087     Если (Config.SetFilterEnabled(FilterName, bInEnable))
1089       Если (!bInEnable && IsFilterActive(CustomTextFilter))
1091         Вызывает CustomTextFilter->SetActive(false)
1092         Вызывает CustomTextFilter->ActiveStateChanged(false)
1095       Объявляет — const ENavigationToolFilterChange FilterChangeType = bInEnable ? ENavigationToolFilterChange::Enable : ENavigationToolFilterChange::Disable;
1097       Вызывает BroadcastFiltersChanged(CustomTextFilter, FilterChangeType)
1099       Записывает в bNeedsSave значение true
1104 Если (bNeedsSave)
1106   Вызывает ToolSettings->SaveConfig()
1109 Вызывает RequestFilterUpdate()
```

<a id="sym-322539"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1112 · function

```
TArray<TSharedRef<FNavigationToolFilter_CustomText>> UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledCustomTextFilters() const
```

AST · строки 1112–1125

```
1114 Объявляет — TArray<TSharedRef<FNavigationToolFilter_CustomText>> OutFilters;
1116 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1118   Если (IsFilterEnabled(CustomTextFilter))
1120     Вызывает OutFilters.Add(CustomTextFilter)
1124 Возвращает OutFilters
```

<a id="sym-322540"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1127 · function

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterCategories(const TSet<TSharedRef<FNavigationToolFilter>> * InFilters) const
```

Возвращает результат CommonFilters->GetCategories с аргументами InFilters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1130

```
1129 Возвращает CommonFilters->GetCategories(InFilters)
```

<a id="sym-322541"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetConfigCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1132 · function

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::FNavigationToolFilterBar::GetConfigCategories() const
```

AST · строки 1132–1135

```
1134 Возвращает { ClassTypeCategory, ComponentTypeCategory, MiscCategory }
```

<a id="sym-322542"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetClassTypeCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1137 · function

```
TSharedRef<FFilterCategory> UE::SequenceNavigator::FNavigationToolFilterBar::GetClassTypeCategory() const
```

AST · строки 1137–1140

```
1139 Возвращает ClassTypeCategory
```

<a id="sym-322543"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetComponentTypeCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1142 · function

```
TSharedRef<FFilterCategory> UE::SequenceNavigator::FNavigationToolFilterBar::GetComponentTypeCategory() const
```

AST · строки 1142–1145

```
1144 Возвращает ComponentTypeCategory
```

<a id="sym-322544"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetMiscCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1147 · function

```
TSharedRef<FFilterCategory> UE::SequenceNavigator::FNavigationToolFilterBar::GetMiscCategory() const
```

AST · строки 1147–1150

```
1149 Возвращает MiscCategory
```

<a id="sym-322545"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::PassesAnyCommonFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1152 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::PassesAnyCommonFilter(const FNavigationToolViewModelPtr & InNode)
```

AST · строки 1152–1181

```
1154 Объявляет — bool bPassedAnyFilters = false;
1155 Объявляет — bool bAnyFilterActive = false;
1158 Вызывает CommonFilters->ForEachFilter([this, &InNode, &bPassedAnyFilters, &bAnyFilterActive] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (IsFilterActive(InFilter)) { bAnyFilterActive = true; if (InFilter->PassesFilter(InNode)) { bPassedAnyFilters = true; return false; // Stop processing filters } } return true; })
1175 Если (!bAnyFilterActive)
1177   Возвращает true
1180 Возвращает bPassedAnyFilters
```

<a id="sym-322546"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::PassesAnyCommonFilter::__anon533913c50a02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1160 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::PassesAnyCommonFilter::__anon533913c50a02(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 1160–1173

```
1158 Захват лямбды — [this, &InNode, &bPassedAnyFilters, &bAnyFilterActive]
1161 Если (IsFilterActive(InFilter))
1163   Записывает в bAnyFilterActive значение true
1165   Если (InFilter->PassesFilter(InNode))
1167     Записывает в bPassedAnyFilters значение true
1168     Возвращает false
1172 Возвращает true
```

<a id="sym-322547"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::PassesAllCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1183 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::PassesAllCustomTextFilters(const FNavigationToolViewModelPtr & InNode)
```

AST · строки 1183–1197

```
1185 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& Filter : CustomTextFilters)
1187   Если (IsFilterActive(Filter))
1189     Если (!Filter->PassesFilter(InNode))
1191       Возвращает false
1196 Возвращает true
```

<a id="sym-322548"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1199 · function

```
const FNavigationToolFilterData & UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodes()
```

Границы Ctags · строки 1199–1232

```
1203 Объявляет — const TSharedPtr<INavigationToolView> ToolView = Tool.GetMostRecentToolView();
1204 Если (!ToolView.IsValid())
1206   Возвращает FilterData
1209 Объявляет — const FNavigationToolViewModelPtr RootItem = Tool.GetTreeRoot().Pin();
1210 Если (!RootItem.IsValid())
1212   Возвращает FilterData
1215 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
1216 Если (!ToolSettings)
1218   Возвращает FilterData
1222 Вызывает FilterData.Reset()
1225 Объявляет — const bool bHasActiveFilter = HasAnyFilterActive();
1226 Перебор — for (const FNavigationToolViewModelWeakPtr& RootNode : RootItem->GetChildren())
1228   Вызывает FilterNodesRecursive(*ToolView, *ToolSettings, bHasActiveFilter, RootNode)
1231 Возвращает FilterData
```

<a id="sym-322549"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1234 · function

```
FNavigationToolFilterData & UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterData()
```

Границы Ctags · строки 1234–1237

```
1236 Возвращает FilterData
```

<a id="sym-322550"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionEvaluator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1239 · function

```
const FTextFilterExpressionEvaluator & UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionEvaluator() const
```

Границы Ctags · строки 1239–1242

```
1241 Возвращает GetTextFilter()->GetTextFilterExpressionEvaluator()
```

<a id="sym-322551"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1244 · function

```
TArray<TSharedRef<ISequencerTextFilterExpressionContext>> UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionContexts() const
```

Возвращает результат TextFilter->GetTextFilterExpressionContexts без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1247

```
1246 Возвращает TextFilter->GetTextFilterExpressionContexts()
```

<a id="sym-322552"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GenerateTextFilterStringFromEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1249 · function

```
FString UE::SequenceNavigator::FNavigationToolFilterBar::GenerateTextFilterStringFromEnabledFilters() const
```

AST · строки 1249–1273

```
1251 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> FiltersToSave;
1253 Вызывает FiltersToSave.Append(GetCommonFilters())
1255 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& Filter : CustomTextFilters)
1257   Вызывает FiltersToSave.Add(Filter)
1260 Объявляет — FString GeneratedFilterString = TextFilter->GetRawFilterText().ToString();
1262 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : FiltersToSave)
1264   Если (IsFilterActive(Filter) && IsFilterEnabled(Filter))
1266     Объявляет — const FString AndAddString = GeneratedFilterString.IsEmpty() ? TEXT("") : TEXT(" AND ");
1267     Объявляет — const FString ThisFilterGeneratedString = FString::Format(TEXT("{0}{1}==TRUE"), { AndAddString, *Filter->GetName() });
1268     Вызывает GeneratedFilterString.Append(ThisFilterGeneratedString)
1272 Возвращает GeneratedFilterString
```

<a id="sym-322553"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodesRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1275 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodesRecursive(INavigationToolView & InToolView,const UNavigationToolSettings & InSettings,const bool bInHasActiveFilter,const FNavigationToolViewModelWeakPtr & InWeakStartNode)
```

AST · строки 1275–1337

```
1280 Объявляет — const FNavigationToolViewModelPtr StartNode = InWeakStartNode.Pin();
1281 Если (!StartNode.IsValid())
1283   Возвращает false
1294 Объявляет — bool bAnyChildPassed = false;
1297 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakNode : StartNode->GetChildren())
1299   Если (FilterNodesRecursive(InToolView, InSettings, bInHasActiveFilter, WeakNode))
1301     Записывает в bAnyChildPassed значение true
1306 Вызывает FilterData.IncrementTotalNodeCount()
1309 Если (!bInHasActiveFilter)
1311   Вызывает FilterData.FilterInNode(StartNode)
1312   Возвращает false
1315 Объявляет — const bool bPassedTextFilter = !TextFilter->IsActive() || TextFilter->PassesFilter(StartNode);
1316 Объявляет — const bool bPassedAnyCommonFilters = PassesAnyCommonFilter(StartNode);
1317 Объявляет — const bool bPassedAnyCustomTextFilters = PassesAllCustomTextFilters(StartNode);
1319 Объявляет — const bool bAllFiltersPassed = bPassedTextFilter && bPassedAnyCommonFilters && bPassedAnyCustomTextFilters;
1323 Если (bAllFiltersPassed || bAnyChildPassed)
1325   Если (InSettings.ShouldAutoExpandNodesOnFilterPass())
1327     Вызывает InToolView.SetParentItemExpansions(InWeakStartNode, true)
1330   Вызывает FilterData.FilterInNodeWithAncestors(InWeakStartNode)
1331   Возвращает true
1335 Вызывает FilterData.FilterOutNode(InWeakStartNode)
1336 Возвращает false
```

<a id="sym-322554"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1339 · function

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterList(const bool bInIncludeCustomTextFilters) const
```

AST · строки 1339–1356

```
1341 Объявляет — TArray<TSharedRef<FNavigationToolFilter>> AllFilters;
1343 Вызывает AllFilters.Append(CommonFilters->GetAllFilters())
1345 Вызывает AllFilters.Add(TextFilter)
1347 Если (bInIncludeCustomTextFilters)
1349   Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& Filter : CustomTextFilters)
1351     Вызывает AllFilters.Add(Filter)
1355 Возвращает AllFilters
```

<a id="sym-322555"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ShouldUpdateOnTrackValueChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1358 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::ShouldUpdateOnTrackValueChanged() const
```

AST · строки 1358–1376

```
1360 Если (bFiltersMuted)
1362   Возвращает false
1365 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> AllFilters = GetFilterList();
1367 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : AllFilters)
1369   Если (IsFilterActive(Filter))
1371     Возвращает true
1375 Возвращает false
```

<a id="sym-322556"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1378 · function

```
TSharedRef<SComboButton> UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton()
```

AST · строки 1378–1437

```
1380 Объявляет — const TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Filter"))) .ColorAndOpacity_Lambda([this]() { return AreFiltersMuted() ? FLinearColor(1.f, 1.f, 1.f, 0.2f) : FSlateColor::UseForeground(); });
1388 Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>::CreateLambda([this]() -> const FSlateBrush* { if (AreFiltersMuted() || !HasAnyFilterEnabled()) { return nullptr; } if (HasAnyFilterActive(false, false)) { return FAppStyle::Get().GetBrush(TEXT("Icons.BadgeModified")); } return FAppStyle::Get().GetBrush(TEXT("Icons.Badge")); }))
1403 Объявляет — const TSharedRef<SComboButton> ComboButton = SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>(TEXT("SimpleComboButtonWithIcon"))) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText_Lambda([this]() { return LOCTEXT("AddFilterToolTip", "Open the Add Filter Menu to add or manage filters\n\n" "Shift + Click to temporarily mute all active filters"); }) .OnComboBoxOpened_Lambda([this]() { // Don't allow opening the menu if filters are muted or we are toggling the filter mute state if (AreFiltersMuted() || FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { FSlateApplication::Get().DismissAllMenus(); } }) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { MuteFilters(!AreFiltersMuted()); FSlateApplication::Get().DismissAllMenus(); return SNullWidget::NullWidget; } return FilterMenu->CreateMenu(SharedThis(this)); }) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ FilterImage.ToSharedRef() ];
1434 Вызывает ComboButton->AddMetadata(MakeShared<FTagMetaData>(TEXT("NavigationToolFiltersCombo")))
1436 Возвращает ComboButton
```

<a id="sym-322557"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50b02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1383 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50b02()
```

Лямбда AST · строки 1383–1385

```
1382 Захват лямбды — [this]
1384 Возвращает AreFiltersMuted() ? FLinearColor(1.f, 1.f, 1.f, 0.2f) : FSlateColor::UseForeground()
```

<a id="sym-322558"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50c02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1389 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50c02()
```

Лямбда AST · строки 1389–1401

```
1388 Захват лямбды — [this]
1390 Если (AreFiltersMuted() || !HasAnyFilterEnabled())
1392   Возвращает nullptr
1395 Если (HasAnyFilterActive(false, false))
1397   Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.BadgeModified"))
1400 Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Badge"))
```

<a id="sym-322559"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50d02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1407 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50d02()
```

Лямбда AST · строки 1407–1410

```
1406 Захват лямбды — [this]
1408 Возвращает LOCTEXT("AddFilterToolTip", "Open the Add Filter Menu to add or manage filters\n\n" "Shift + Click to temporarily mute all active filters")
```

<a id="sym-322560"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50e02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1412 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50e02()
```

Лямбда AST · строки 1412–1418

```
1411 Захват лямбды — [this]
1414 Если (AreFiltersMuted() || FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1416   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-322561"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50f02

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1420 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton::__anon533913c50f02()
```

Лямбда AST · строки 1420–1428

```
1419 Захват лямбды — [this]
1421 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1423   Вызывает MuteFilters(!AreFiltersMuted())
1424   Вызывает FSlateApplication::Get().DismissAllMenus()
1425   Возвращает SNullWidget::NullWidget
1427 Возвращает FilterMenu->CreateMenu(SharedThis(this))
```

<a id="sym-322562"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ShouldShowFilterBarWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1439 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::ShouldShowFilterBarWidget() const
```

AST · строки 1439–1446

```
1441 Если (const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>())
1443   Возвращает ToolSettings->IsFilterBarVisible() && HasAnyFiltersEnabled()
1445 Возвращает false
```

<a id="sym-322563"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1448 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarVisible() const
```

AST · строки 1448–1455

```
1450 Если (const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>())
1452   Возвращает ToolSettings->IsFilterBarVisible()
1454 Возвращает false
```

<a id="sym-322564"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1457 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarVisibility()
```

AST · строки 1457–1468

```
1459 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1460 Если (!ToolSettings)
1462   Завершает вызов без значения
1465 Объявляет — const bool bNewVisibility = !ToolSettings->IsFilterBarVisible();
1466 Вызывает ToolSettings->SetFilterBarVisible(bNewVisibility)
1467 Вызывает VisibilityChangedEvent.Broadcast(bNewVisibility)
```

<a id="sym-322565"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1470 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarLayout(const EFilterBarLayout InLayout) const
```

AST · строки 1470–1477

```
1472 Если (const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>())
1474   Возвращает (ToolSettings->GetFilterBarLayout() == InLayout)
1476 Возвращает false
```

<a id="sym-322566"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetToVerticalLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1479 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SetToVerticalLayout()
```

AST · строки 1479–1489

```
1481 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1482 Если (!ToolSettings)
1484   Завершает вызов без значения
1487 Вызывает ToolSettings->SetFilterBarLayout(EFilterBarLayout::Vertical)
1488 Вызывает LayoutChangedEvent.Broadcast(ToolSettings->GetFilterBarLayout())
```

<a id="sym-322567"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetToHorizontalLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1491 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SetToHorizontalLayout()
```

AST · строки 1491–1501

```
1493 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1494 Если (!ToolSettings)
1496   Завершает вызов без значения
1499 Вызывает ToolSettings->SetFilterBarLayout(EFilterBarLayout::Horizontal)
1500 Вызывает LayoutChangedEvent.Broadcast(ToolSettings->GetFilterBarLayout())
```

<a id="sym-322568"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1503 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarLayout()
```

AST · строки 1503–1513

```
1505 Если (IsFilterBarLayout(EFilterBarLayout::Horizontal))
1507   Вызывает SetToVerticalLayout()
1509 Иначе
1509   Если (IsFilterBarLayout(EFilterBarLayout::Vertical))
1511     Вызывает SetToHorizontalLayout()
```

<a id="sym-322569"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_AddCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1515 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_AddCustomTextFilter(const FCustomTextFilterData & InCustomTextFilterData)
```

AST · строки 1515–1529

```
1517 Если (SNavigationToolCustomTextFilterDialog::DialogInstance.IsValid() && SNavigationToolCustomTextFilterDialog::DialogInstance->IsVisible())
1520   Вызывает SNavigationToolCustomTextFilterDialog::DialogInstance->BringToFront()
1521   Завершает вызов без значения
1524 Записывает в SNavigationToolCustomTextFilterDialog::DialogInstance значение SNew(SNavigationToolCustomTextFilterDialog) .CustomTextFilterData(InCustomTextFilterData) .OnTryCreateFilter(this, &FNavigationToolFilterBar::TryCreateCustomTextFilter)
1528 Вызывает SNavigationToolCustomTextFilterDialog::ShowWindow(SNavigationToolCustomTextFilterDialog::DialogInstance.ToSharedRef(), true)
```

<a id="sym-322570"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_EditCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1531 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_EditCustomTextFilter(const TSharedPtr<FNavigationToolFilter_CustomText> & InCustomTextFilter)
```

AST · строки 1531–1546

```
1533 Если (SNavigationToolCustomTextFilterDialog::DialogInstance.IsValid() && SNavigationToolCustomTextFilterDialog::DialogInstance->IsVisible())
1536   Вызывает SNavigationToolCustomTextFilterDialog::DialogInstance->BringToFront()
1537   Завершает вызов без значения
1540 Записывает в SNavigationToolCustomTextFilterDialog::DialogInstance значение SNew(SNavigationToolCustomTextFilterDialog) .CustomTextFilterData(InCustomTextFilter->CreateCustomTextFilterData()) .OnTryModifyFilter(this, &FNavigationToolFilterBar::TryModifyCustomTextFilter) .OnTryDeleteFilter(this, &FNavigationToolFilterBar::TryDeleteCustomTextFilter)
1545 Вызывает SNavigationToolCustomTextFilterDialog::ShowWindow(SNavigationToolCustomTextFilterDialog::DialogInstance.ToSharedRef(), true)
```

<a id="sym-322571"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CheckFilterNameValidity

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1548 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::CheckFilterNameValidity(const FString & InNewFilterName,const FString & InOldFilterName,const bool bInIsEdit,FText & OutErrorText) const
```

AST · строки 1548–1580

```
1550 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1551 Если (!ToolSettings)
1553   Возвращает false
1556 Если (InNewFilterName.IsEmpty())
1558   Записывает в OutErrorText значение LOCTEXT("EmptyFilterLabelError", "Filter Label cannot be empty")
1559   Возвращает false
1562 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), true);
1564 Объявляет — const TArray<FCustomTextFilterData> CustomTextFilterDatas = Config.GetCustomTextFilters();
1567 Перебор — for (const FCustomTextFilterData& Data : CustomTextFilterDatas)
1571   Если (Data.FilterLabel.ToString().Equals(InNewFilterName) && !(bInIsEdit && Data.FilterLabel.ToString().Equals(InOldFilterName)))
1574     Записывает в OutErrorText значение LOCTEXT("DuplicateFilterLabelError", "A filter with this label already exists!")
1575     Возвращает false
1579 Возвращает true
```

<a id="sym-322572"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::TryCreateCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1582 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::TryCreateCustomTextFilter(const FCustomTextFilterData & InNewFilterData,const FString & InOldFilterName,const bool bInApply,FText & OutErrorText)
```

AST · строки 1582–1620

```
1584 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1585 Если (!ToolSettings)
1587   Возвращает false
1590 Если (!CheckFilterNameValidity(InNewFilterData.FilterLabel.ToString(), InOldFilterName, false, OutErrorText))
1592   Возвращает false
1595 Объявляет — const TSharedRef<FNavigationToolFilter_CustomText> NewCustomTextFilter = MakeShared<FNavigationToolFilter_CustomText>(*this);
1596 Вызывает NewCustomTextFilter->SetFromCustomTextFilterData(InNewFilterData)
1598 Объявляет — const TSharedPtr<FNavigationToolFilter> NewFilter = StaticCastSharedPtr<FNavigationToolFilter>(NewCustomTextFilter->GetFilter());
1599 Если (!NewFilter.IsValid())
1601   Возвращает false
1604 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
1605 Вызывает Config.AddCustomTextFilter(InNewFilterData)
1607 Вызывает AddCustomTextFilter(NewCustomTextFilter, false)
1609 Если (bInApply)
1611   Вызывает SetTextFilterString(TEXT(""))
1612   Вызывает SetFilterActive(NewFilter.ToSharedRef(), true, true)
1614 Иначе
1616   Вызывает SetFilterEnabled(NewFilter.ToSharedRef(), true, true)
1619 Возвращает true
```

<a id="sym-322573"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::TryDeleteCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1622 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::TryDeleteCustomTextFilter(const FString & InFilterName,FText & OutErrorText)
```

AST · строки 1622–1639

```
1624 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1625 Если (!ToolSettings)
1627   Возвращает false
1630 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
1631 Вызывает Config.RemoveCustomTextFilter(InFilterName)
1633 Если (const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = FindCustomTextFilterByDisplayName(InFilterName))
1635   Вызывает RemoveCustomTextFilter(CustomTextFilter.ToSharedRef(), true)
1638 Возвращает true
```

<a id="sym-322574"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HandleTextFilterChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1641 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::HandleTextFilterChanged()
```

AST · строки 1641–1645

```
1643 Вызывает TextFilterTextChangedEvent.Broadcast()
1644 Вызывает RequestFilterUpdate()
```

<a id="sym-322575"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::TryModifyCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1647 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::TryModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,const FString & InOldFilterName,FText & OutErrorText)
```

AST · строки 1647–1699

```
1649 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
1650 Если (!ToolSettings)
1652   Возвращает false
1655 Объявляет — const FString NewFilterName = InFilterData.FilterLabel.ToString();
1657 Если (!CheckFilterNameValidity(NewFilterName, InOldFilterName, true, OutErrorText))
1659   Возвращает false
1662 Объявляет — const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = FindCustomTextFilterByDisplayName(InOldFilterName);
1663 Если (!CustomTextFilter.IsValid())
1665   Возвращает false
1668 Объявляет — const TSharedRef<FNavigationToolFilter_CustomText> CustomTextFilterRef = CustomTextFilter.ToSharedRef();
1669 Объявляет — const bool bWasFilterEnabled = IsFilterEnabled(CustomTextFilterRef);
1670 Объявляет — const bool bWasFilterActive = IsFilterActive(CustomTextFilterRef);
1672 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(GetIdentifier(), /*bInSaveConfig=*/false);
1673 Вызывает Config.RemoveCustomTextFilter(InOldFilterName)
1675 Если (CustomTextFilter.IsValid())
1677   Вызывает CustomTextFilter->SetFromCustomTextFilterData(InFilterData)
1680 Вызывает Config.AddCustomTextFilter(InFilterData)
1682 Вызывает RemoveCustomTextFilter(CustomTextFilterRef, false)
1683 Вызывает AddCustomTextFilter(CustomTextFilterRef, false)
1685 Если (bWasFilterActive)
1687   Вызывает SetFilterActiveByDisplayName(NewFilterName, true, true)
1689 Иначе
1689   Если (bWasFilterEnabled)
1691     Вызывает SetFilterEnabledByDisplayName(NewFilterName, true, true)
1693   Иначе
1695     Вызывает ToolSettings->SaveConfig()
1698 Возвращает true
```

<a id="sym-322576"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DefaultNewCustomTextFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1701 · function

```
FCustomTextFilterData UE::SequenceNavigator::FNavigationToolFilterBar::DefaultNewCustomTextFilterData(const FText & InFilterString)
```

AST · строки 1701–1707

```
1703 Объявляет — FCustomTextFilterData CustomTextFilterData;
1704 Записывает в CustomTextFilterData.FilterLabel значение LOCTEXT("NewFilterName", "New Filter Name")
1705 Записывает в CustomTextFilterData.FilterString значение InFilterString
1706 Возвращает MoveTemp(CustomTextFilterData)
```

<a id="sym-322577"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1709 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 1709–1714

```
1711 Вызывает TextFilter->SetRawFilterText(InFilterText)
1713 Вызывает RequestFilterUpdate()
```

<a id="sym-322578"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1716 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextCommitted(const FText & InFilterText,const ETextCommit::Type InCommitType)
```

AST · строки 1716–1721

```
1718 Вызывает TextFilter->SetRawFilterText(InFilterText)
1720 Вызывает RequestFilterUpdate()
```

<a id="sym-322579"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextSaved

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1723 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextSaved(const FText & InFilterText)
```

AST · строки 1723–1728

```
1725 Объявляет — FCustomTextFilterData CustomTextFilterData;
1726 Записывает в CustomTextFilterData.FilterString значение InFilterText
1727 Вызывает CreateWindow_AddCustomTextFilter(CustomTextFilterData)
```

<a id="sym-322580"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::BroadcastFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1730 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::BroadcastFiltersChanged(const TSharedRef<FNavigationToolFilter> & InFilter,const ENavigationToolFilterChange InChangeType)
```

Передаёт управление FiltersChangedEvent.Broadcast с аргументами InChangeType, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 1730–1733

```
1732 Вызывает FiltersChangedEvent.Broadcast(InChangeType, InFilter)
```

<a id="sym-322581"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1735 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported(const TSharedRef<FNavigationToolFilter> & InFilter) const
```

AST · строки 1735–1753

```
1737 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
1738 Если (!Sequencer.IsValid())
1740   Возвращает false
1743 Объявляет — UMovieSceneSequence* const RootMovieSceneSequence = Sequencer->GetRootMovieSceneSequence();
1744 Если (!RootMovieSceneSequence)
1746   Возвращает false
1749 Объявляет — const FString FilterName = InFilter->GetName();
1750 Объявляет — const bool bFilterSupportsSequence = InFilter->SupportsSequence(RootMovieSceneSequence);
1751 Объявляет — const bool bSequenceSupportsFilter = RootMovieSceneSequence->IsFilterSupported(FilterName);
1752 Возвращает bFilterSupportsSequence || bSequenceSupportsFilter
```

<a id="sym-322582"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1755 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported(const FString & InFilterName) const
```

AST · строки 1755–1764

```
1757 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> FilterList = GetFilterList();
1758 Объявляет — const TSharedRef<FNavigationToolFilter>* const FoundFilter = FilterList.FindByPredicate( [InFilterName](const TSharedRef<FNavigationToolFilter>& InFilter) { return InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase); });
1763 Возвращает FoundFilter ? IsFilterSupported(*FoundFilter) : false
```

<a id="sym-322583"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported::__anon533913c51002

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1760 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported::__anon533913c51002(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 1760–1762

```
1759 Захват лямбды — [InFilterName]
1761 Возвращает InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase)
```

<a id="sym-322584"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OpenTextExpressionHelp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1766 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OpenTextExpressionHelp()
```

AST · строки 1766–1774

```
1768 Объявляет — FFilterExpressionHelpDialogConfig Config;
1769 Записывает в Config.IdentifierName значение TEXT("NavigationToolCustomTextFilterHelp")
1770 Записывает в Config.DialogTitle значение LOCTEXT("CustomTextFilterHelp", "Sequence Navigator Custom Text Filter Help")
1771 Вызывает Config.AddCommonFilterHelpEntries<FNavigationToolFilter>(SharedThis(this))
1773 Вызывает SFilterExpressionHelpDialog::Open(MoveTemp(Config))
```

<a id="sym-322585"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SaveCurrentFilterSetAsCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1776 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SaveCurrentFilterSetAsCustomTextFilter()
```

AST · строки 1776–1780

```
1778 Объявляет — const FText NewFilterString = FText::FromString(GenerateTextFilterStringFromEnabledFilters());
1779 Вызывает CreateWindow_AddCustomTextFilter(DefaultNewCustomTextFilterData(NewFilterString))
```

<a id="sym-322586"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateNewTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1782 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateNewTextFilter()
```

AST · строки 1782–1786

```
1784 Объявляет — const FText NewFilterString = FText::FromString(GetTextFilterString());
1785 Вызывает CreateWindow_AddCustomTextFilter(DefaultNewCustomTextFilterData(NewFilterString))
```

<a id="sym-322587"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DoesCommonFilterPass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1788 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::DoesCommonFilterPass(const TViewModelPtr<FViewModel> & InViewModel,const FString & InFilterName) const
```

AST · строки 1788–1805

```
1790 Объявляет — bool bAnyPassed = false;
1792 Вызывает CommonFilters->ForEachFilter([this, &bAnyPassed, &InViewModel, &InFilterName] (const TSharedRef<FNavigationToolFilter>& InFilter) { if (InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase) && InFilter->PassesFilter(InViewModel.ImplicitCast())) { bAnyPassed = true; return false; // Stop looping } return true; })
1804 Возвращает bAnyPassed
```

<a id="sym-322588"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DoesCommonFilterPass::__anon533913c51102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1794 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::DoesCommonFilterPass::__anon533913c51102(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 1794–1802

```
1792 Захват лямбды — [this, &bAnyPassed, &InViewModel, &InFilterName]
1795 Если (InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase) && InFilter->PassesFilter(InViewModel.ImplicitCast()))
1798   Записывает в bAnyPassed значение true
1799   Возвращает false
1801 Возвращает true
```

<a id="sym-322589"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterKeySuggestions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1807 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterKeySuggestions(TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

AST · строки 1807–1818

```
1809 Перебор — for (const TSharedRef<FNavigationToolFilter>& CommonFilter : CommonFilters->GetAllFilters())
1811   Объявляет — FSequencerFilterSuggestion NewSuggestion;
1812   Записывает в NewSuggestion.Suggestion значение CommonFilter->GetName()
1813   Записывает в NewSuggestion.DisplayName значение CommonFilter->GetDisplayName()
1814   Записывает в NewSuggestion.Description значение CommonFilter->GetDefaultToolTipText()
1816   Вызывает OutSuggestions.AddUnique(NewSuggestion)
```

<a id="sym-322590"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterValueSuggestions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1820 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterValueSuggestions(const FString & InKey,TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

AST · строки 1820–1831

```
1822 Перебор — for (const TSharedRef<FNavigationToolFilter>& CommonFilter : CommonFilters->GetAllFilters())
1824   Если (InKey.Equals(CommonFilter->GetName(), ESearchCase::IgnoreCase))
1827     Вызывает FSequencerFilterSuggestion::MakeBooleanSuggestions(OutSuggestions)
1828     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-322591"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsCommonFilterName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1833 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsCommonFilterName(const FString & InFilterName) const
```

AST · строки 1833–1845

```
1835 Объявляет — bool bFoundFilter = false;
1837 Вызывает CommonFilters->ForEachFilter([&InFilterName, &bFoundFilter](const TSharedRef<FNavigationToolFilter>& InFilter) { bFoundFilter = InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase); const bool bContinue = !bFoundFilter; return bContinue; })
1844 Возвращает bFoundFilter
```

<a id="sym-322592"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsCommonFilterName::__anon533913c51202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterBar.cpp, строка 1838 · function

```
UE::SequenceNavigator::FNavigationToolFilterBar::IsCommonFilterName::__anon533913c51202(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 1838–1842

```
1837 Захват лямбды — [&InFilterName, &bFoundFilter]
1839 Записывает в bFoundFilter значение InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase)
1840 Объявляет — const bool bContinue = !bFoundFilter;
1841 Возвращает bContinue
```

<a id="sym-322593"></a>

## FNavigationToolFilterCommands::RegisterCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterCommands.cpp, строка 7 · function

```
void FNavigationToolFilterCommands::RegisterCommands()
```

AST · строки 7–125

```
9 Вызывает UI_COMMAND(ToggleFilterBarVisibility , "Filter Bar Visibility" , "Toggle the visibility of the filter bar. The filter bar will only be displayed when there are enabled filters" , EUserInterfaceActionType::ToggleButton , FInputChord())
15 Вызывает UI_COMMAND(SetToVerticalLayout , "Vertical" , "Swap to a vertical layout for the filter bar" , EUserInterfaceActionType::RadioButton , FInputChord())
21 Вызывает UI_COMMAND(SetToHorizontalLayout , "Horizontal" , "Swap to a horizontal layout for the filter bar" , EUserInterfaceActionType::RadioButton , FInputChord())
27 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , ResetFilters , TEXT("ResetFilters") , LOCTEXT("ResetFilters", "Reset Filters") , LOCTEXT("ResetFiltersTooltip", "Reset all enabled filters") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")) , EUserInterfaceActionType::Button , FInputChord())
36 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , ToggleMuteFilters , TEXT("ToggleMuteFilters") , LOCTEXT("ToggleMuteFilters", "Mute Filters") , LOCTEXT("ToggleMuteFiltersTooltip", "Mute or Unmute all active filters") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Denied")) , EUserInterfaceActionType::ToggleButton , FInputChord())
45 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , DisableAllFilters , TEXT("DisableAllFilters") , LOCTEXT("DisableAllFilters", "Remove All Filters") , LOCTEXT("DisableAllFiltersTooltip", "Disables all filters and removes them from the filter bar") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Minus")) , EUserInterfaceActionType::Button , FInputChord())
54 Вызывает UI_COMMAND(ToggleActivateEnabledFilters , "Toggle Active State" , "Activates or deactivates all enabled filters" , EUserInterfaceActionType::Button , FInputChord())
60 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , ActivateAllFilters , TEXT("ActivateAllFilters") , LOCTEXT("ActivateAllFilters", "Activate All Filters") , LOCTEXT("ActivateAllFiltersTooltip", "Activates all enabled filters.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")) , EUserInterfaceActionType::Button , FInputChord())
69 Вызывает FUICommandInfo::MakeCommandInfo(AsShared() , DeactivateAllFilters , TEXT("DeactivateAllFilters") , LOCTEXT("DeactivateAllFilters", "Deactivate All Filters") , LOCTEXT("DeactivateAllFiltersTooltip", "Deactivates all enabled filters.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Minus")) , EUserInterfaceActionType::Button , FInputChord())
78 Вызывает UI_COMMAND(ToggleFilter_Sequence , "Toggle Sequence Filter" , "Toggle the filter for Sequence items" , EUserInterfaceActionType::ToggleButton , FInputChord())
84 Вызывает UI_COMMAND(ToggleFilter_Track , "Toggle Track Filter" , "Toggle the filter for Track items" , EUserInterfaceActionType::ToggleButton , FInputChord())
90 Вызывает UI_COMMAND(ToggleFilter_Binding , "Toggle Binding Filter" , "Toggle the filter for Binding items" , EUserInterfaceActionType::ToggleButton , FInputChord())
96 Вызывает UI_COMMAND(ToggleFilter_Marker , "Toggle Marker Filter" , "Toggle the filter for Marker items" , EUserInterfaceActionType::ToggleButton , FInputChord())
102 Вызывает UI_COMMAND(ToggleFilter_Unbound , "Toggle Unbound Filter" , "Toggle the filter for displaying items that contain unbound tracks" , EUserInterfaceActionType::ToggleButton , FInputChord())
108 Вызывает UI_COMMAND(ToggleFilter_Marks , "Toggle Marks Filter" , "Toggle the filter for displaying items that contain marked frames" , EUserInterfaceActionType::ToggleButton , FInputChord())
114 Вызывает UI_COMMAND(ToggleFilter_Playhead , "Toggle Playhead Filter" , "Toggle the filter for displaying items whose range contains the current playhead location" , EUserInterfaceActionType::ToggleButton , FInputChord())
120 Вызывает UI_COMMAND(ToggleFilter_Dirty , "Toggle Dirty Filter" , "Toggle the filter for displaying items whose package is marked dirty" , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-322594"></a>

## FNavigationToolFilterCommands::FNavigationToolFilterCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterCommands.h, строка 14 · function

```
FNavigationToolFilterCommands::FNavigationToolFilterCommands()
```

AST · строки 14–19

```
15 Инициализирует — : TCommands<FNavigationToolFilterCommands>(TEXT("SequenceNavigationToolFilters") , LOCTEXT("SequenceNavigatorFilters", "Sequence Navigator Filters") , NAME_None , FAppStyle::GetAppStyleSetName())
19 Пустое тело функции.
```

<a id="sym-322595"></a>

## FNavigationToolFilterCommands::RegisterCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterCommands.h, строка 21 · prototype

```
void FNavigationToolFilterCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0323.md#sym-322593)

<a id="sym-322596"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FNavigationToolFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 11 · function

```
UE::SequenceNavigator::FNavigationToolFilterData::FNavigationToolFilterData(const FString & InRawFilterText)
```

AST · строки 11–14

```
12 Инициализирует — : RawFilterText(InRawFilterText)
13 Пустое тело функции.
```

<a id="sym-322597"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::operator ==

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 16 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterData::operator ==(const FNavigationToolFilterData & InRhs) const
```

AST · строки 16–21

```
18 Возвращает GetTotalNodeCount() == InRhs.GetTotalNodeCount() && GetDisplayNodeCount() == InRhs.GetDisplayNodeCount() && ContainsFilterInNodes(InRhs)
```

<a id="sym-322598"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::operator !=

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 23 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterData::operator !=(const FNavigationToolFilterData & InRhs) const
```

AST · строки 23–26

```
25 Возвращает !(*this == InRhs)
```

<a id="sym-322599"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::Reset

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 28 · function

```
void UE::SequenceNavigator::FNavigationToolFilterData::Reset()
```

AST · строки 28–33

```
30 Вызывает RawFilterText.Reset()
31 Записывает в TotalNodeCount значение 0
32 Вызывает FilterInNodes.Reset()
```

<a id="sym-322600"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetRawFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 35 · function

```
FString UE::SequenceNavigator::FNavigationToolFilterData::GetRawFilterText() const
```

AST · строки 35–38

```
37 Возвращает RawFilterText
```

<a id="sym-322601"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetDisplayNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 40 · function

```
uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetDisplayNodeCount() const
```

Возвращает результат FilterInNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FilterInNodes.Num()
```

<a id="sym-322602"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetTotalNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 45 · function

```
uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetTotalNodeCount() const
```

AST · строки 45–48

```
47 Возвращает TotalNodeCount
```

<a id="sym-322603"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetFilterInCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 50 · function

```
uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetFilterInCount() const
```

Возвращает результат FilterInNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FilterInNodes.Num()
```

<a id="sym-322604"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetFilterOutCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 55 · function

```
uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetFilterOutCount() const
```

AST · строки 55–58

```
57 Возвращает GetTotalNodeCount() - GetFilterInCount()
```

<a id="sym-322605"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::IncrementTotalNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 60 · function

```
void UE::SequenceNavigator::FNavigationToolFilterData::IncrementTotalNodeCount()
```

AST · строки 60–63

```
62 Операция — ++TotalNodeCount
```

<a id="sym-322606"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInNode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 65 · function

```
void UE::SequenceNavigator::FNavigationToolFilterData::FilterInNode(const FNavigationToolViewModelWeakPtr & InWeakNode)
```

AST · строки 65–68

```
67 Вызывает FilterInNodes.Add(InWeakNode.Pin())
```

<a id="sym-322607"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterOutNode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 70 · function

```
void UE::SequenceNavigator::FNavigationToolFilterData::FilterOutNode(const FNavigationToolViewModelWeakPtr & InWeakNode)
```

AST · строки 70–77

```
72 Объявляет — const FSetElementId ElementId = FilterInNodes.FindId(InWeakNode.Pin());
73 Если (ElementId.IsValidId())
75   Вызывает FilterInNodes.Remove(ElementId)
```

<a id="sym-322608"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInParentChildNodes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 79 · function

```
void UE::SequenceNavigator::FNavigationToolFilterData::FilterInParentChildNodes(const FNavigationToolViewModelWeakPtr & InWeakNode,const bool bInIncludeSelf,const bool bInIncludeParents,const bool bInIncludeChildren)
```

AST · строки 79–123

```
82 Объявляет — const FNavigationToolViewModelPtr Item = InWeakNode.Pin();
83 Если (!Item.IsValid())
85   Завершает вызов без значения
88 Если (bInIncludeParents)
90   Объявляет — FNavigationToolViewModelPtr CurrentParent = Item->GetParent();
91   Цикл с условием — while (CurrentParent.IsValid())
93     Вызывает FilterInNode(CurrentParent)
95     Записывает в CurrentParent значение CurrentParent->GetParent()
96     Если (CurrentParent.IsValid() && CurrentParent->GetItemId() == FNavigationToolItemId::RootId)
98       Записывает в CurrentParent значение nullptr
103 Если (bInIncludeSelf)
105   Вызывает FilterInNode(InWeakNode)
108 Если (bInIncludeChildren)
110   Объявляет — auto AddAllChildren = [this](const FNavigationToolViewModelPtr& InNode) { for (const FNavigationToolViewModelWeakPtr& WeakChild : InNode->GetChildren()) { FilterInNode(WeakChild); } };
118   Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChild : Item->GetChildren())
120     Вызывает AddAllChildren(WeakChild.Pin())
```

<a id="sym-322609"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInParentChildNodes::__anon9b07222a0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 111 · function

```
UE::SequenceNavigator::FNavigationToolFilterData::FilterInParentChildNodes::__anon9b07222a0102(const FNavigationToolViewModelPtr& InNode)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [this]
112 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChild : InNode->GetChildren())
114   Вызывает FilterInNode(WeakChild)
```

<a id="sym-322610"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInNodeWithAncestors

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 125 · function

```
void UE::SequenceNavigator::FNavigationToolFilterData::FilterInNodeWithAncestors(const FNavigationToolViewModelWeakPtr & InWeakNode)
```

AST · строки 125–128

```
127 Вызывает FilterInParentChildNodes(InWeakNode.Pin(), true, true, false)
```

<a id="sym-322611"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::ContainsFilterInNodes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 130 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterData::ContainsFilterInNodes(const FNavigationToolFilterData & InOtherData) const
```

Возвращает результат FilterInNodes.Includes с аргументами InOtherData.FilterInNodes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FilterInNodes.Includes(InOtherData.FilterInNodes)
```

<a id="sym-322612"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredIn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 135 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredIn(const FNavigationToolViewModelWeakPtr & InWeakNode) const
```

AST · строки 135–138

```
137 Возвращает FilterInNodes.Contains(InWeakNode.Pin())
```

<a id="sym-322613"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredOut

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/NavigationToolFilterData.cpp, строка 140 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredOut(const FNavigationToolViewModelWeakPtr & InWeakNode) const
```

AST · строки 140–143

```
142 Возвращает !FilterInNodes.Contains(InWeakNode.Pin())
```

<a id="sym-322614"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::FNavigationToolFilterTextExpressionContext

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.cpp, строка 12 · function

```
UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::FNavigationToolFilterTextExpressionContext(INavigationToolFilterBar & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FilterInterface(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-322615"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::SetFilterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.cpp, строка 17 · function

```
void UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::SetFilterItem(const FNavigationToolViewModelPtr & InFilterItem)
```

Выполняет присваивание WeakFilterItem из InFilterItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в WeakFilterItem значение InFilterItem
```

<a id="sym-322616"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestBasicStringExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.cpp, строка 22 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 22–50

```
25 Объявляет — const FNavigationToolViewModelPtr FilterItem = WeakFilterItem.Pin();
26 Если (!FilterItem.IsValid())
28   Возвращает false
31 Объявляет — constexpr ETextFilterTextComparisonMode TextComparisonMode = ETextFilterTextComparisonMode::Partial;
33 Объявляет — FString Label = FilterItem->GetDisplayName().ToString();
35 Если (TextFilterUtils::TestBasicStringExpression(Label, InValue, TextComparisonMode))
37   Возвращает true
40 Перебор — for (const FNavigationToolViewModelPtr& ParentItem : FilterItem->GetParents())
42   Записывает в Label значение ParentItem->GetDisplayName().ToString()
43   Если (TextFilterUtils::TestBasicStringExpression(Label, InValue, TextComparisonMode))
45     Возвращает true
49 Возвращает false
```

<a id="sym-322617"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestComplexExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.cpp, строка 52 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 52–64

```
57 Объявляет — const TSet<FName> Keys = GetKeys();
58 Если (!Keys.IsEmpty() && !Keys.Contains(InKey))
60   Возвращает false
63 Возвращает !InValue.IsEmpty()
```

<a id="sym-322618"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedMovieSceneSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.cpp, строка 66 · function

```
UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedMovieSceneSequence() const
```

AST · строки 66–69

```
68 Возвращает FilterInterface.GetSequencer().GetFocusedMovieSceneSequence()
```

<a id="sym-322619"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedGetMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.cpp, строка 71 · function

```
UMovieScene * UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedGetMovieScene() const
```

AST · строки 71–75

```
73 Объявляет — const UMovieSceneSequence* const FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
74 Возвращает FocusedMovieSceneSequence ? FocusedMovieSceneSequence->GetMovieScene() : nullptr
```

<a id="sym-322620"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::FNavigationToolFilterTextExpression_Name

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.cpp, строка 14 · function

```
UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::FNavigationToolFilterTextExpression_Name(INavigationToolFilterBar & InFilterInterface)
```

AST · строки 14–17

```
15 Инициализирует — : FNavigationToolFilterTextExpressionContext(InFilterInterface)
16 Пустое тело функции.
```

<a id="sym-322621"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetKeys

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.cpp, строка 19 · function

```
TSet<FName> UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetKeys() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("Name") }
```

<a id="sym-322622"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetValueType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.cpp, строка 24 · function

```
ESequencerTextFilterValueType UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetValueType() const
```

AST · строки 24–27

```
26 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-322623"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetDescription

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.cpp, строка 29 · function

```
FText UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription", "Filter by item name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("ExpressionDescription", "Filter by item name")
```

<a id="sym-322624"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::TestComplexExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.cpp, строка 34 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 34–94

```
62 Если (!FNavigationToolFilterTextExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
64   Возвращает true
67 Объявляет — const TViewModelPtr<INavigationToolItem> FilterItem = WeakFilterItem.Pin();
68 Если (!FilterItem.IsValid())
70   Возвращает false
73 Объявляет — const bool bIsNotEqual = (InComparisonOperation == ETextFilterComparisonOperation::NotEqual);
77 Объявляет — const ETextFilterComparisonOperation ActualOperation = bIsNotEqual ? ETextFilterComparisonOperation::Equal : InComparisonOperation;
80 Объявляет — bool bAnyMatched = false;
82 Перебор — for (const TViewModelPtr<IOutlinerExtension>& OutlinerExtension : FilterItem.AsModel()->GetAncestorsOfType<IOutlinerExtension>(/*bIncludeThis=*/true))
85   Объявляет — const FString Label = OutlinerExtension->GetLabel().ToString();
86   Если (TextFilterUtils::TestComplexExpression(Label, InValue, ActualOperation, InTextComparisonMode))
88     Записывает в bAnyMatched значение true
89     Выходит из ближайшего цикла или switch — break;
93 Возвращает bIsNotEqual ? !bAnyMatched : bAnyMatched
```

<a id="sym-322625"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::FNavigationToolFilterTextExpression_Name

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.h, строка 16 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::FNavigationToolFilterTextExpression_Name(INavigationToolFilterBar & InFilterInterface)
```

[Разбор связанной реализации](symbols-0323.md#sym-322620)

<a id="sym-322626"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetKeys

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.h, строка 19 · prototype

```
TSet<FName> UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetKeys() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322621)

Комментарий исходника

```
~ Begin ISequencerTextFilterExpressionContext
```

<a id="sym-322627"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetValueType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.h, строка 20 · prototype

```
ESequencerTextFilterValueType UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetValueType() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322622)

<a id="sym-322628"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetDescription

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.h, строка 21 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::GetDescription() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322623)

<a id="sym-322629"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::TestComplexExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Name.h, строка 25 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterTextExpression_Name::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322624)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-322630"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::FNavigationToolFilterTextExpression_Unbound

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.cpp, строка 12 · function

```
UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::FNavigationToolFilterTextExpression_Unbound(INavigationToolFilterBar & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FNavigationToolFilterTextExpressionContext(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-322631"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetKeys

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.cpp, строка 17 · function

```
TSet<FName> UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetKeys() const
```

AST · строки 17–20

```
19 Возвращает { TEXT("Unbound") }
```

<a id="sym-322632"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetValueType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.cpp, строка 22 · function

```
ESequencerTextFilterValueType UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetValueType() const
```

AST · строки 22–25

```
24 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-322633"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetDescription

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.cpp, строка 27 · function

```
FText UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription", "Filter by Sequences that contain unbound tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ExpressionDescription", "Filter by Sequences that contain unbound tracks")
```

<a id="sym-322634"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::TestComplexExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.cpp, строка 32 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 32–50

```
37 Если (!FNavigationToolFilterTextExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
39   Возвращает true
49 Возвращает false
```

<a id="sym-322635"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::FNavigationToolFilterTextExpression_Unbound

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.h, строка 15 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::FNavigationToolFilterTextExpression_Unbound(INavigationToolFilterBar & InFilterInterface)
```

[Разбор связанной реализации](symbols-0323.md#sym-322630)

<a id="sym-322636"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetKeys

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.h, строка 18 · prototype

```
TSet<FName> UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetKeys() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322631)

Комментарий исходника

```
~ Begin ISequencerTextFilterExpressionContext
```

<a id="sym-322637"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetValueType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.h, строка 19 · prototype

```
ESequencerTextFilterValueType UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetValueType() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322632)

<a id="sym-322638"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetDescription

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.h, строка 20 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::GetDescription() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322633)

<a id="sym-322639"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::TestComplexExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Filters/TextExpressions/NavigationToolFilterTextExpression_Unbound.h, строка 24 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterTextExpression_Unbound::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322634)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-322640"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolAddItem.cpp, строка 15 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolAddItem)
```

Границы Ctags · строки 15–20

```
19 Пустое тело функции.
```

<a id="sym-322641"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::ShouldTransact

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolAddItem.cpp, строка 22 · function

```
bool UE::SequenceNavigator::FNavigationToolAddItem::ShouldTransact() const
```

Возвращает результат EnumHasAnyFlags с аргументами AddParams.Flags, ENavigationToolAddItemFlags::Transact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает EnumHasAnyFlags(AddParams.Flags, ENavigationToolAddItemFlags::Transact)
```

<a id="sym-322642"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::Execute

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolAddItem.cpp, строка 27 · function

```
void UE::SequenceNavigator::FNavigationToolAddItem::Execute(FNavigationTool & InTool)
```

AST · строки 27–120

```
29 Объявляет — const FNavigationToolViewModelPtr TreeRoot = InTool.GetTreeRoot().Pin();
30 Если (!TreeRoot.IsValid())
32   Завершает вызов без значения
35 Объявляет — const FNavigationToolViewModelPtr ItemToAdd = AddParams.WeakItem.Pin();
36 Если (!ItemToAdd.IsValid())
38   Завершает вызов без значения
42 Если (EnumHasAnyFlags(AddParams.Flags, ENavigationToolAddItemFlags::AddChildren))
44   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildren;
45   Вызывает ItemToAdd->FindValidChildren(WeakChildren, /*bInRecursive=*/true)
48 Объявляет — const FNavigationToolViewModelPtr ParentItem = ItemToAdd->GetParent();
51 Объявляет — const TArray<FNavigationToolViewModelPtr> PathToRelativeItem = ItemToAdd->FindPath({ AddParams.WeakRelativeItem });
52 Если (PathToRelativeItem.Num() > 0 && ParentItem.IsValid())
54   Объявляет — FNavigationToolAddItemParams CircularSolverParams;
55   Записывает в CircularSolverParams.WeakItem значение PathToRelativeItem[0]
56   Записывает в CircularSolverParams.WeakRelativeItem значение AddParams.WeakItem
57   Записывает в CircularSolverParams.RelativeDropZone значение EItemDropZone::AboveItem
58   Записывает в CircularSolverParams.Flags значение AddParams.Flags
60   Вызывает ParentItem->AddChild(MoveTemp(CircularSolverParams))
63 Если (const FNavigationToolViewModelPtr RelativeItem = AddParams.WeakRelativeItem.Pin())
65   Объявляет — const FNavigationToolViewModelPtr RelativeItemParent = RelativeItem->GetParent();
68   Если (!AddParams.RelativeDropZone.IsSet() || AddParams.RelativeDropZone == EItemDropZone::OntoItem)
72     Если (RelativeItem == ParentItem && RelativeItemParent)
74       Записывает в AddParams.RelativeDropZone значение EItemDropZone::BelowItem
75       Вызывает RelativeItemParent->AddChild(AddParams)
77     Иначе
79       Вызывает RelativeItem->AddChild(AddParams)
83   Иначе
83     Если (RelativeItemParent)
85       Вызывает RelativeItemParent->AddChild(AddParams)
88     Иначе
90       Вызывает TreeRoot->AddChild(AddParams)
93 Иначе
96   Вызывает TreeRoot->AddChild(AddParams)
99 Объявляет — const FNavigationToolScopedSelection ScopedSelection(*InTool.GetSequencer(), ENavigationToolScopedSelectionPurpose::Read);
102 Если (ItemToAdd->IsSelected(ScopedSelection))
105   Записывает в AddParams.Flags значение ENavigationToolAddItemFlags::Select
106   Обновляет AddParams.SelectionFlags операцией &= с ~ENavigationToolItemSelectionFlags::SignalSelectionChange
109 Иначе
109   Если (EnumHasAnyFlags(AddParams.Flags, ENavigationToolAddItemFlags::Select))
111     Обновляет AddParams.SelectionFlags операцией |= с ENavigationToolItemSelectionFlags::SignalSelectionChange
114 Если (EnumHasAnyFlags(AddParams.Flags, ENavigationToolAddItemFlags::Select))
116   Вызывает InTool.SelectItems({ ItemToAdd }, AddParams.SelectionFlags)
119 Вызывает InTool.SetToolModified()
```

<a id="sym-322643"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolAddItem.cpp, строка 122 · function

```
void UE::SequenceNavigator::FNavigationToolAddItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

AST · строки 122–135

```
124 Объявляет — using namespace Sequencer;
126 Если (const FNavigationToolViewModelPtr ItemToAdd = AddParams.WeakItem.Pin())
128   Вызывает ItemToAdd->OnObjectsReplaced(InReplacementMap, bRecursive)
131 Если (const FNavigationToolViewModelPtr RelativeItem = AddParams.WeakRelativeItem.Pin())
133   Вызывает RelativeItem->OnObjectsReplaced(InReplacementMap, bRecursive)
```

<a id="sym-322644"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolRemoveItem.cpp, строка 14 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolRemoveItem)
```

Границы Ctags · строки 14–23

```
19 Если (const FNavigationToolViewModelPtr Item = RemoveParams.WeakItem.Pin())
21   Вызывает Item->AddFlags(ENavigationToolItemFlags::PendingRemoval)
```

<a id="sym-322645"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItem::Execute

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolRemoveItem.cpp, строка 25 · function

```
void UE::SequenceNavigator::FNavigationToolRemoveItem::Execute(FNavigationTool & InTool)
```

AST · строки 25–98

```
27 Объявляет — using namespace Sequencer;
29 Объявляет — const FNavigationToolViewModelPtr Item = RemoveParams.WeakItem.Pin();
30 Если (!Item.IsValid())
32   Завершает вызов без значения
35 Объявляет — const FNavigationToolItemFlagGuard Guard(Item, ENavigationToolItemFlags::IgnorePendingKill);
38 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakChildren = Item->GetChildren();
40 Объявляет — FNavigationToolViewModelPtr Parent = Item->GetParent();
41 Объявляет — FNavigationToolViewModelPtr RelativeItem = Item;
44 Цикл с условием — while (Parent.IsValid() && Parent->HasAnyFlags(ENavigationToolItemFlags::PendingRemoval))
46   Записывает в RelativeItem значение Parent
47   Записывает в Parent значение Parent->GetParent()
51 Если (Parent.IsValid())
53   Объявляет — FNavigationToolAddItemParams ReparentParams;
54   Записывает в ReparentParams.WeakRelativeItem значение RelativeItem
55   Записывает в ReparentParams.RelativeDropZone значение EItemDropZone::BelowItem
56   Записывает в ReparentParams.Flags значение ENavigationToolAddItemFlags::Select
58   Объявляет — TArray<FNavigationToolViewModelWeakPtr> ItemsToReparent;
60   Вызывает ItemsToReparent.Append(WeakChildren)
61   Цикл с условием — while (ItemsToReparent.Num() > 0)
63     Вызывает ItemsToReparent.Pop()
64     Записывает в ReparentParams.WeakItem значение ItemsToReparent.Pop()
69     Если (!Parent->AddChild(ReparentParams))
72       Если (const FNavigationToolViewModelPtr ChildItem = ReparentParams.WeakItem.Pin())
74         Вызывает ItemsToReparent.Append(ChildItem->GetChildren())
80   Если (Parent == Item->GetParent())
82     Вызывает Parent->RemoveChild(Item)
85 Иначе
87   Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChild : WeakChildren)
89     Если (const FNavigationToolViewModelPtr ChildItem = WeakChild.Pin())
91       Вызывает Item->RemoveChild(ChildItem)
96 Вызывает InTool.UnregisterItem(Item->GetItemId())
97 Вызывает InTool.SetToolModified()
```

<a id="sym-322646"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemActions/NavigationToolRemoveItem.cpp, строка 100 · function

```
void UE::SequenceNavigator::FNavigationToolRemoveItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,const bool bInRecursive)
```

AST · строки 100–106

```
102 Если (const FNavigationToolViewModelPtr Item = RemoveParams.WeakItem.Pin())
104   Вызывает Item->OnObjectsReplaced(InReplacementMap, bInRecursive)
```

<a id="sym-322647"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemProxies/NavigationToolComponentProxy.cpp, строка 12 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolComponentProxy)
```

Границы Ctags · строки 12–17

```
16 Пустое тело функции.
```

<a id="sym-322648"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemProxies/NavigationToolComponentProxy.cpp, строка 19 · function

```
FText UE::SequenceNavigator::FNavigationToolComponentProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Components". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("DisplayName", "Components")
```

<a id="sym-322649"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemProxies/NavigationToolComponentProxy.cpp, строка 24 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolComponentProxy::GetIcon() const
```

AST · строки 24–27

```
26 Возвращает FSlateIconFinder::FindIconForClass(USceneComponent::StaticClass())
```

<a id="sym-322650"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemProxies/NavigationToolComponentProxy.cpp, строка 29 · function

```
FText UE::SequenceNavigator::FNavigationToolComponentProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Shows the Components in an Actor. Visualization, non-editable and UCS Components are excluded". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("Tooltip", "Shows the Components in an Actor. Visualization, non-editable and UCS Components are excluded")
```

<a id="sym-322651"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemProxies/NavigationToolComponentProxy.cpp, строка 34 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolComponentProxy::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

AST · строки 34–39

```
38 Возвращает ~ENavigationToolItemViewMode::ItemTree | ENavigationToolItemViewMode::HorizontalItemList
```

<a id="sym-322652"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetProxiedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/ItemProxies/NavigationToolComponentProxy.cpp, строка 41 · function

```
void UE::SequenceNavigator::FNavigationToolComponentProxy::GetProxiedItems(const FNavigationToolViewModelPtr & InParent,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-322653"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 24 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolActor)
```

Границы Ctags · строки 24–32

```
31 Пустое тело функции.
```

<a id="sym-322654"></a>

## UE::SequenceNavigator::FNavigationToolActor::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 34 · function

```
void UE::SequenceNavigator::FNavigationToolActor::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 34–100

```
36 Вызывает FNavigationToolBinding::FindChildren(OutWeakChildren, bInRecursive)
38 Объявляет — const AActor* const ThisActor = GetActor();
39 Если (!ThisActor)
41   Завершает вызов без значения
44 Объявляет — const TViewModelPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin();
45 Если (!ParentSequenceItem.IsValid())
47   Завершает вызов без значения
50 Объявляет — UMovieSceneSequence* const Sequence = ParentSequenceItem->GetSequence();
51 Если (!Sequence)
53   Завершает вызов без значения
56 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
57 Если (!MovieScene)
59   Завершает вызов без значения
62 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
63 Если (!Sequencer.IsValid())
65   Завершает вызов без значения
68 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = GetProvider();
69 Если (!Provider.IsValid())
71   Завершает вызов без значения
74 Объявляет — const TSharedRef<FNavigationToolProvider> ProviderRef = Provider.ToSharedRef();
75 Объявляет — const FNavigationToolViewModelPtr ParentItem = AsItemViewModel();
76 Объявляет — const TArray<FMovieSceneBinding> Bindings = ParentSequenceItem->GetSortedBindings();
78 Перебор — for (const FMovieSceneBinding& CurrentBinding : Bindings)
80   Объявляет — const FGuid& CurrentBindingGuid = CurrentBinding.GetObjectGuid();
81   Объявляет — const UClass* const CurrentObjectClass = MovieSceneHelpers::GetBoundObjectClass(Sequence, CurrentBindingGuid);
82   Если (CurrentObjectClass && CurrentObjectClass->IsChildOf<UActorComponent>())
84     Объявляет — const TArrayView<TWeakObjectPtr<>> WeakBoundObjects = ResolveBoundObjects(*Sequencer, Sequence, CurrentBindingGuid);
85     Объявляет — const TWeakObjectPtr<> CurrentBoundObject = WeakBoundObjects.IsEmpty() ? nullptr : WeakBoundObjects[0];
86     Объявляет — const UActorComponent* const CurrentBoundActorComponent = Cast<UActorComponent>(CurrentBoundObject);
88     Если (CurrentBoundActorComponent && CurrentBoundActorComponent->GetOwner() == ThisActor)
90       Объявляет — const FNavigationToolViewModelPtr NewItem = Tool.FindOrAdd<FNavigationToolComponent>(ProviderRef , ParentItem, ParentSequenceItem, CurrentBinding);
92       Вызывает OutWeakChildren.Add(NewItem)
93       Если (bInRecursive)
95         Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322655"></a>

## UE::SequenceNavigator::FNavigationToolActor::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 102 · function

```
bool UE::SequenceNavigator::FNavigationToolActor::IsAllowedInTool() const
```

AST · строки 102–116

```
104 Объявляет — FNavigationTool& ToolPrivate = static_cast<FNavigationTool&>(Tool);
106 Объявляет — const AActor* const UnderlyingActor = GetActor();
107 Если (!UnderlyingActor)
110   Возвращает true
113 Объявляет — const bool bActorAllowed = ToolPrivate.IsObjectAllowedInTool(UnderlyingActor);
115 Возвращает bActorAllowed
```

<a id="sym-322656"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 118 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolActor::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

AST · строки 118–121

```
120 Возвращает ENavigationToolItemViewMode::ItemTree | ENavigationToolItemViewMode::HorizontalItemList
```

<a id="sym-322657"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetTags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 123 · function

```
TArray<FName> UE::SequenceNavigator::FNavigationToolActor::GetTags() const
```

AST · строки 123–130

```
125 Если (const AActor* const UnderlyingActor = GetActor())
127   Возвращает UnderlyingActor->Tags
129 Возвращает FNavigationToolBinding::GetTags()
```

<a id="sym-322658"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 132 · function

```
bool UE::SequenceNavigator::FNavigationToolActor::GetVisibility() const
```

AST · строки 132–139

```
134 Если (const AActor* const UnderlyingActor = GetActor())
136   Возвращает !UnderlyingActor->IsTemporarilyHiddenInEditor(true)
138 Возвращает false
```

<a id="sym-322659"></a>

## UE::SequenceNavigator::FNavigationToolActor::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 141 · function

```
void UE::SequenceNavigator::FNavigationToolActor::OnVisibilityChanged(const bool bInNewVisibility)
```

AST · строки 141–147

```
143 Если (AActor* const UnderlyingActor = GetActor())
145   Вызывает UnderlyingActor->SetIsTemporarilyHiddenInEditor(!bInNewVisibility)
```

<a id="sym-322660"></a>

## UE::SequenceNavigator::FNavigationToolActor::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 149 · function

```
bool UE::SequenceNavigator::FNavigationToolActor::CanRename() const
```

AST · строки 149–152

```
151 Возвращает FNavigationToolBinding::CanRename() && !GetActor()
```

<a id="sym-322661"></a>

## UE::SequenceNavigator::FNavigationToolActor::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 154 · function

```
void UE::SequenceNavigator::FNavigationToolActor::Rename(const FText & InNewName)
```

AST · строки 154–173

```
156 Объявляет — AActor* const UnderlyingActor = GetActor();
157 Если (!UnderlyingActor || !UnderlyingActor->IsActorLabelEditable())
159   Завершает вызов без значения
162 Объявляет — const FString NewNameString = InNewName.ToString();
163 Если (NewNameString.Equals(UnderlyingActor->GetActorLabel(), ESearchCase::CaseSensitive))
165   Завершает вызов без значения
168 Объявляет — const FScopedTransaction Transaction(LOCTEXT("NavigationToolRenameActor", "Rename Actor"));
170 Вызывает FActorLabelUtilities::RenameExistingActor(UnderlyingActor, NewNameString)
172 Вызывает FNavigationToolBinding::Rename(InNewName)
```

<a id="sym-322662"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetActor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolActor.cpp, строка 175 · function

```
AActor * UE::SequenceNavigator::FNavigationToolActor::GetActor() const
```

AST · строки 175–178

```
177 Возвращает WeakBoundObject.IsValid() ? Cast<AActor>(GetCachedBoundObject()) : nullptr
```

<a id="sym-322663"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 27 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolBinding)
```

Границы Ctags · строки 27–40

```
37 Записывает в Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.InvalidSpawnableIcon"))
39 Вызывает CacheBoundObject()
```

<a id="sym-322664"></a>

## UE::SequenceNavigator::FNavigationToolBinding::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 42 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::IsItemValid() const
```

AST · строки 42–45

```
44 Возвращает Binding.GetObjectGuid().IsValid()
```

<a id="sym-322665"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 47 · function

```
UObject * UE::SequenceNavigator::FNavigationToolBinding::GetItemObject() const
```

Возвращает результат GetCachedBoundObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetCachedBoundObject()
```

<a id="sym-322666"></a>

## UE::SequenceNavigator::FNavigationToolBinding::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 52 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::IsAllowedInTool() const
```

Возвращает результат IsItemValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает IsItemValid()
```

<a id="sym-322667"></a>

## UE::SequenceNavigator::FNavigationToolBinding::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 57 · function

```
void UE::SequenceNavigator::FNavigationToolBinding::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 57–62

```
59 Вызывает CacheBoundObject()
61 Вызывает FNavigationToolItem::FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322668"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 64 · function

```
FText UE::SequenceNavigator::FNavigationToolBinding::GetDisplayName() const
```

AST · строки 64–71

```
66 Если (UMovieScene* const MovieScene = GetMovieScene())
68   Возвращает MovieScene->GetObjectDisplayName(Binding.GetObjectGuid())
70 Возвращает FText::GetEmpty()
```

<a id="sym-322669"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 73 · function

```
FText UE::SequenceNavigator::FNavigationToolBinding::GetClassName() const
```

AST · строки 73–80

```
75 Если (WeakBoundObjectClass.IsValid())
77   Возвращает WeakBoundObjectClass->GetDisplayNameText()
79 Возвращает FText::GetEmpty()
```

<a id="sym-322670"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 82 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolBinding::GetIcon() const
```

AST · строки 82–85

```
84 Возвращает Icon
```

<a id="sym-322671"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 87 · function

```
FText UE::SequenceNavigator::FNavigationToolBinding::GetIconTooltipText() const
```

AST · строки 87–96

```
89 Если (const UObject* const UnderlyingObject = GetCachedBoundObject())
91   Возвращает FText::Format(LOCTEXT("BoundObjectToolTip", " Class: %s (BindingID: %s)") , UnderlyingObject->GetClass()->GetDisplayNameText(), FText::FromString(LexToString(Binding.GetObjectGuid())))
94 Возвращает FText::Format(LOCTEXT("InvalidBoundObjectToolTip", "The object bound to this track is missing (BindingID: {0}).") , FText::FromString(LexToString(Binding.GetObjectGuid())))
```

<a id="sym-322672"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 98 · function

```
FSlateColor UE::SequenceNavigator::FNavigationToolBinding::GetIconColor() const
```

AST · строки 98–101

```
100 Возвращает IconColor
```

<a id="sym-322673"></a>

## UE::SequenceNavigator::FNavigationToolBinding::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 103 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

AST · строки 103–106

```
105 Возвращает InSelection.IsSelected(Binding.GetObjectGuid())
```

<a id="sym-322674"></a>

## UE::SequenceNavigator::FNavigationToolBinding::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 108 · function

```
void UE::SequenceNavigator::FNavigationToolBinding::Select(FNavigationToolScopedSelection & InSelection) const
```

AST · строки 108–115

```
110 Объявляет — const FGuid ObjectGuid = Binding.GetObjectGuid();
111 Если (ObjectGuid.IsValid())
113   Вызывает InSelection.Select(ObjectGuid)
```

<a id="sym-322675"></a>

## UE::SequenceNavigator::FNavigationToolBinding::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 117 · function

```
void UE::SequenceNavigator::FNavigationToolBinding::OnSelect()
```

Передаёт управление FNavigationToolItem::OnSelect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает FNavigationToolItem::OnSelect()
```

<a id="sym-322676"></a>

## UE::SequenceNavigator::FNavigationToolBinding::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 122 · function

```
void UE::SequenceNavigator::FNavigationToolBinding::OnDoubleClick()
```

AST · строки 122–128

```
124 Если (UMovieSceneSequence* const Sequence = GetSequence())
126   Вызывает FocusSequence(Tool, *Sequence, *this)
```

<a id="sym-322677"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CanDelete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 130 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–135

```
133 Возвращает false
```

<a id="sym-322678"></a>

## UE::SequenceNavigator::FNavigationToolBinding::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 137 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::Delete()
```

AST · строки 137–140

```
139 Возвращает !WeakBoundObject.IsValid()
```

<a id="sym-322679"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 142 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolBinding::CalculateItemId() const
```

AST · строки 142–152

```
144 Объявляет — const TSharedPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin();
145 Вызывает check(ParentSequenceItem.IsValid())
147 Возвращает FNavigationToolItemId(GetParent() , ParentSequenceItem->GetSequence() , ParentSequenceItem->GetSubSection() , ParentSequenceItem->GetSubSectionIndex() , Binding.GetObjectGuid().ToString())
```

<a id="sym-322680"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 154 · function

```
bool UE::SequenceNavigator::FNavigationToolBinding::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–159

```
157 Возвращает false
```

<a id="sym-322681"></a>

## UE::SequenceNavigator::FNavigationToolBinding::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 161 · function

```
void UE::SequenceNavigator::FNavigationToolBinding::Rename(const FText & InNewName)
```

AST · строки 161–211

```
163 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
164 Если (!Sequence)
166   Завершает вызов без значения
169 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
170 Если (!MovieScene)
172   Завершает вызов без значения
175 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
176 Если (!Sequencer.IsValid())
178   Завершает вызов без значения
181 Объявляет — const FGuid ObjectBindingID = Binding.GetObjectGuid();
182 Объявляет — const FString NewNameString = InNewName.ToString();
184 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetTrackName", "Set Track Name"));
187 Вызывает MovieScene->Modify()
190 Объявляет — const TArrayView<TWeakObjectPtr<>> Objects = Sequencer->FindObjectsInCurrentSequence(ObjectBindingID);
191 Если (Objects.Num() == 1)
193   Если (AActor* const Actor = Cast<AActor>(Objects[0].Get()))
195     Вызывает Actor->SetActorLabel(NewNameString)
199 Если (FMovieSceneSpawnable* const Spawnable = MovieScene->FindSpawnable(ObjectBindingID))
201   Вызывает Spawnable->SetName(NewNameString)
203 Иначе
203   Если (FMovieScenePossessable* const Possessable = MovieScene->FindPossessable(ObjectBindingID))
205     Вызывает Possessable->SetName(NewNameString)
207   Иначе
209     Вызывает MovieScene->SetObjectDisplayName(ObjectBindingID, InNewName)
```

<a id="sym-322682"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 258 · function

```
FText UE::SequenceNavigator::FNavigationToolBinding::GetId() const
```

AST · строки 258–261

```
260 Возвращает FText::FromString(Binding.GetObjectGuid().ToString())
```

<a id="sym-322683"></a>

## UE::SequenceNavigator::FNavigationToolBinding::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 263 · function

```
EItemContainsPlayhead UE::SequenceNavigator::FNavigationToolBinding::ContainsPlayhead() const
```

AST · строки 263–296

```
265 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : GetChildren())
267   Если (const TViewModelPtr<IPlayheadExtension> PlayheadExtension = WeakItem.ImplicitPin())
269     Возвращает PlayheadExtension->ContainsPlayhead()
273 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
274 Если (!Sequencer.IsValid())
276   Возвращает EItemContainsPlayhead::None
279 Объявляет — const FQualifiedFrameTime PlayheadTime = Sequencer->GetLocalTime();
280 Объявляет — const FFrameNumber PlayheadFrame = PlayheadTime.ConvertTo(Sequencer->GetFocusedTickResolution()).FloorToFrame();
282 Перебор — for (const UMovieSceneTrack* const Track : Binding.GetTracks())
284   Объявляет — const TArray<UMovieSceneSection*> Sections = Track->GetAllSections();
285   Перебор — for (const UMovieSceneSection* const Section : Sections)
287     Объявляет — const TRange<FFrameNumber> Range = Section->ComputeEffectiveRange();
288     Если (Range.Contains(PlayheadFrame))
290       Возвращает EItemContainsPlayhead::ContainsPlayhead
295 Возвращает EItemContainsPlayhead::None
```

<a id="sym-322684"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetCachedBoundObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 298 · function

```
UObject * UE::SequenceNavigator::FNavigationToolBinding::GetCachedBoundObject() const
```

Возвращает результат WeakBoundObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает WeakBoundObject.Get()
```

<a id="sym-322685"></a>

## UE::SequenceNavigator::FNavigationToolBinding::CacheBoundObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 303 · function

```
UObject * UE::SequenceNavigator::FNavigationToolBinding::CacheBoundObject()
```

AST · строки 303–330

```
305 Объявляет — using namespace ItemUtils;
307 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
308 Если (!Sequencer.IsValid())
310   Возвращает nullptr
313 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
314 Если (!Sequence)
316   Возвращает nullptr
319 Объявляет — const TArrayView<TWeakObjectPtr<>> WeakBoundObjects = ResolveBoundObjects(*Sequencer, Sequence, Binding.GetObjectGuid());
320 Записывает в WeakBoundObject значение WeakBoundObjects.IsEmpty() ? nullptr : WeakBoundObjects[0]
322 Записывает в WeakBoundObjectClass значение MovieSceneHelpers::GetBoundObjectClass(Sequence, Binding.GetObjectGuid())
324 Записывает в Icon значение FSlateIconFinder::FindIconForClass(WeakBoundObjectClass.Get())
326 Объявляет — const FSlateColor DefaultColor = FNavigationToolItem::GetItemLabelColor();
327 Записывает в IconColor значение GetItemBindingColor(*Sequencer, *Sequence, Binding.GetObjectGuid(), DefaultColor)
329 Возвращает WeakBoundObject.Get()
```

<a id="sym-322686"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetBinding

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 332 · function

```
const FMovieSceneBinding & UE::SequenceNavigator::FNavigationToolBinding::GetBinding() const
```

Границы Ctags · строки 332–335

```
334 Возвращает Binding
```

<a id="sym-322687"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 337 · function

```
UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolBinding::GetSequence() const
```

AST · строки 337–344

```
339 Если (const TSharedPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin())
341   Возвращает ParentSequenceItem->GetSequence()
343 Возвращает nullptr
```

<a id="sym-322688"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 346 · function

```
UMovieScene * UE::SequenceNavigator::FNavigationToolBinding::GetMovieScene() const
```

AST · строки 346–353

```
348 Если (UMovieSceneSequence* const Sequence = GetSequence())
350   Возвращает Sequence->GetMovieScene()
352 Возвращает nullptr
```

<a id="sym-322689"></a>

## UE::SequenceNavigator::FNavigationToolBinding::GetViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolBinding.cpp, строка 355 · function

```
TViewModelPtr<FObjectBindingModel> UE::SequenceNavigator::FNavigationToolBinding::GetViewModel() const
```

AST · строки 355–388

```
357 Объявляет — const FGuid ObjectGuid = Binding.GetObjectGuid();
358 Если (!ObjectGuid.IsValid())
360   Возвращает nullptr
363 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
364 Если (!Sequencer.IsValid())
366   Возвращает nullptr
369 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel();
370 Если (!ViewModel.IsValid())
372   Возвращает nullptr
375 Объявляет — const FViewModelPtr RootViewModel = ViewModel->GetRootModel();
376 Если (!RootViewModel.IsValid())
378   Возвращает nullptr
381 Объявляет — const FObjectBindingModelStorageExtension* const StorageExtension = RootViewModel->CastDynamic<FObjectBindingModelStorageExtension>();
382 Если (!StorageExtension)
384   Возвращает nullptr
387 Возвращает StorageExtension->FindModelForObjectBinding(ObjectGuid)
```

<a id="sym-322690"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 18 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolComponent)
```

Границы Ctags · строки 18–26

```
25 Пустое тело функции.
```

<a id="sym-322691"></a>

## UE::SequenceNavigator::FNavigationToolComponent::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 28 · function

```
void UE::SequenceNavigator::FNavigationToolComponent::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

Передаёт управление FNavigationToolBinding::FindChildren с аргументами OutWeakChildren, bInRecursive. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FNavigationToolBinding::FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322692"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetItemProxies

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 33 · function

```
void UE::SequenceNavigator::FNavigationToolComponent::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

AST · строки 33–44

```
35 Вызывает FNavigationToolBinding::GetItemProxies(OutItemProxies)
37 Если (UPrimitiveComponent* const PrimitiveComponent = Cast<UPrimitiveComponent>(GetComponent()))
39   Если (const TSharedPtr<FNavigationToolItemProxy> MaterialItemProxy = Tool.GetOrCreateItemProxy<FNavigationToolItemProxy>(AsItemViewModel()))
41     Вызывает OutItemProxies.Add(MaterialItemProxy)
```

<a id="sym-322693"></a>

## UE::SequenceNavigator::FNavigationToolComponent::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 46 · function

```
bool UE::SequenceNavigator::FNavigationToolComponent::IsAllowedInTool() const
```

AST · строки 46–61

```
48 Объявляет — FNavigationTool& ToolPrivate = static_cast<FNavigationTool&>(Tool);
50 Объявляет — const UActorComponent* const UnderlyingComponent = GetComponent();
51 Если (!UnderlyingComponent)
54   Возвращает true
57 Объявляет — const bool bOwnerAllowed = ToolPrivate.IsObjectAllowedInTool(UnderlyingComponent->GetOwner());
58 Объявляет — const bool bComponentAllowed = ToolPrivate.IsObjectAllowedInTool(UnderlyingComponent);
60 Возвращает bOwnerAllowed && bComponentAllowed
```

<a id="sym-322694"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 63 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolComponent::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

AST · строки 63–66

```
65 Возвращает ENavigationToolItemViewMode::ItemTree | ENavigationToolItemViewMode::HorizontalItemList
```

<a id="sym-322695"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 68 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolComponent::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 68–71

```
70 Возвращает SNew(SNavigationToolLabelComponent, AsItemViewModel(), InRow)
```

<a id="sym-322696"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetItemTintColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 73 · function

```
FLinearColor UE::SequenceNavigator::FNavigationToolComponent::GetItemTintColor() const
```

Возвращает результат FStyleColors::White25.GetSpecifiedColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FStyleColors::White25.GetSpecifiedColor()
```

<a id="sym-322697"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetTags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 78 · function

```
TArray<FName> UE::SequenceNavigator::FNavigationToolComponent::GetTags() const
```

AST · строки 78–85

```
80 Если (const UActorComponent* const UnderlyingComponent = GetComponent())
82   Возвращает UnderlyingComponent->ComponentTags
84 Возвращает FNavigationToolBinding::GetTags()
```

<a id="sym-322698"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 87 · function

```
bool UE::SequenceNavigator::FNavigationToolComponent::GetVisibility() const
```

AST · строки 87–94

```
89 Если (const USceneComponent* const UnderlyingComponent = Cast<USceneComponent>(GetComponent()))
91   Возвращает UnderlyingComponent->IsVisibleInEditor()
93 Возвращает false
```

<a id="sym-322699"></a>

## UE::SequenceNavigator::FNavigationToolComponent::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 96 · function

```
void UE::SequenceNavigator::FNavigationToolComponent::OnVisibilityChanged(const bool bInNewVisibility)
```

AST · строки 96–102

```
98 Если (USceneComponent* const UnderlyingComponent = Cast<USceneComponent>(GetComponent()))
100   Вызывает UnderlyingComponent->SetVisibility(bInNewVisibility)
```

<a id="sym-322700"></a>

## UE::SequenceNavigator::FNavigationToolComponent::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 104 · function

```
bool UE::SequenceNavigator::FNavigationToolComponent::CanRename() const
```

AST · строки 104–107

```
106 Возвращает FNavigationToolBinding::CanRename() && !GetComponent()
```

<a id="sym-322701"></a>

## UE::SequenceNavigator::FNavigationToolComponent::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 109 · function

```
void UE::SequenceNavigator::FNavigationToolComponent::Rename(const FText & InNewName)
```

AST · строки 109–130

```
111 Объявляет — UActorComponent* const UnderlyingComponent = GetComponent();
112 Если (!UnderlyingComponent)
114   Завершает вызов без значения
117 Объявляет — const FString NewNameString = InNewName.ToString();
119 Если (NewNameString.Equals(UnderlyingComponent->GetName(), ESearchCase::CaseSensitive))
121   Завершает вызов без значения
124 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameComponent", "Rename Component"));
126 Вызывает UnderlyingComponent->Modify()
127 Вызывает UnderlyingComponent->Rename(*NewNameString)
129 Вызывает FNavigationToolBinding::Rename(InNewName)
```

<a id="sym-322702"></a>

## UE::SequenceNavigator::FNavigationToolComponent::GetComponent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolComponent.cpp, строка 132 · function

```
UActorComponent * UE::SequenceNavigator::FNavigationToolComponent::GetComponent() const
```

AST · строки 132–135

```
134 Возвращает WeakBoundObject.IsValid() ? Cast<UActorComponent>(GetCachedBoundObject()) : nullptr
```

<a id="sym-322703"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 27 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolItem)
```

Границы Ctags · строки 27–33

```
32 Пустое тело функции.
```

<a id="sym-322704"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetOwnerTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 35 · function

```
INavigationTool & UE::SequenceNavigator::FNavigationToolItem::GetOwnerTool() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Tool
```

<a id="sym-322705"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 40 · function

```
TSharedPtr<FNavigationToolProvider> UE::SequenceNavigator::FNavigationToolItem::GetProvider() const
```

Возвращает результат WeakProvider.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает WeakProvider.Pin()
```

<a id="sym-322706"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 45 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::IsItemValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-322707"></a>

## UE::SequenceNavigator::FNavigationToolItem::RefreshChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 50 · function

```
void UE::SequenceNavigator::FNavigationToolItem::RefreshChildren()
```

AST · строки 50–126

```
52 Объявляет — using namespace ItemUtils;
54 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakFoundChildren;
55 Вызывает FindValidChildren(WeakFoundChildren, /*bRecursiveFind=*/false)
57 Объявляет — TArray<FNavigationToolViewModelWeakPtr> Sortable;
58 Объявляет — TArray<FNavigationToolViewModelWeakPtr> Unsortable;
59 Вызывает SplitSortableAndUnsortableItems(WeakFoundChildren, Sortable, Unsortable)
62 Объявляет — TSet<FNavigationToolViewModelWeakPtr> NewSortableChildren(Sortable);
63 Объявляет — TSet<FNavigationToolViewModelWeakPtr> NewUnsortableChildren(Unsortable);
67 Объявляет — TSet<FNavigationToolViewModelWeakPtr> ItemsToRemove;
69 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChildItem : WeakChildren)
71   Объявляет — const FNavigationToolViewModelPtr Item = WeakChildItem.Pin();
73   Если (!Item.IsValid() || NewUnsortableChildren.Contains(Item))
75     Вызывает ItemsToRemove.Add(WeakChildItem)
77   Иначе
77     Если (!NewSortableChildren.Contains(Item) || !Item->IsItemValid())
79       Вызывает Item->SetParent(nullptr)
80       Вызывает ItemsToRemove.Add(WeakChildItem)
83   Вызывает NewSortableChildren.Remove(Item)
84   Вызывает NewUnsortableChildren.Remove(Item)
87 Вызывает WeakChildren.RemoveAll([&ItemsToRemove](const FNavigationToolViewModelWeakPtr& InWeakItem) { return ItemsToRemove.Contains(InWeakItem); })
94 Объявляет — auto FindGrandChildren = [](const TSet<FNavigationToolViewModelWeakPtr>& InWeakChildren) { for (const FNavigationToolViewModelWeakPtr& WeakChild : InWeakChildren) { TArray<FNavigationToolViewModelWeakPtr> WeakGrandChildren; WeakChild.Pin()->FindValidChildren(WeakGrandChildren, /*bRecursiveFind=*/true); } };
103 Вызывает FindGrandChildren(NewUnsortableChildren)
104 Вызывает FindGrandChildren(NewSortableChildren)
109 Если (Sortable.Num() > WeakChildren.Num())
111   Вызывает check(!NewSortableChildren.IsEmpty())
112   Вызывает HandleNewSortableChildren(NewSortableChildren.Array())
117 Вызывает Unsortable.Append(MoveTemp(WeakChildren))
118 Записывает в WeakChildren значение MoveTemp(Unsortable)
121 Объявляет — const FNavigationToolViewModelPtr ThisRef = SharedThis(this);
122 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChild : WeakChildren)
124   Вызывает WeakChild.Pin()->SetParent(ThisRef)
```

<a id="sym-322708"></a>

## UE::SequenceNavigator::FNavigationToolItem::RefreshChildren::__anonedfb44020102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 88 · function

```
UE::SequenceNavigator::FNavigationToolItem::RefreshChildren::__anonedfb44020102(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&ItemsToRemove]
89 Возвращает ItemsToRemove.Contains(InWeakItem)
```

<a id="sym-322709"></a>

## UE::SequenceNavigator::FNavigationToolItem::RefreshChildren::__anonedfb44020202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 95 · function

```
UE::SequenceNavigator::FNavigationToolItem::RefreshChildren::__anonedfb44020202(const TSet<FNavigationToolViewModelWeakPtr>& InWeakChildren)
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — []
96 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChild : InWeakChildren)
98   Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakGrandChildren;
99   Вызывает WeakChild.Pin()->FindValidChildren(WeakGrandChildren, /*bRecursiveFind=*/true)
```

<a id="sym-322710"></a>

## UE::SequenceNavigator::FNavigationToolItem::ResetChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 128 · function

```
void UE::SequenceNavigator::FNavigationToolItem::ResetChildren()
```

AST · строки 128–141

```
130 Объявляет — using namespace Sequencer;
132 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : GetChildren())
134   Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
136     Вызывает Item->SetParent(nullptr)
140 Вызывает GetChildrenMutable().Reset()
```

<a id="sym-322711"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 143 · function

```
void UE::SequenceNavigator::FNavigationToolItem::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 143–162

```
146 Объявляет — FNavigationTool& ToolPrivate = static_cast<FNavigationTool&>(Tool);
148 Объявляет — const FNavigationToolViewModelPtr ThisRef = SharedThis(this);
150 Объявляет — TArray<TSharedPtr<FNavigationToolItemProxy>> ItemProxies;
151 Вызывает ToolPrivate.GetItemProxiesForItem(ThisRef, ItemProxies)
152 Вызывает OutWeakChildren.Reserve(OutWeakChildren.Num() + ItemProxies.Num())
154 Перебор — for (const TSharedPtr<FNavigationToolItemProxy>& ItemProxy : ItemProxies)
156   Вызывает OutWeakChildren.Add(ItemProxy)
157   Если (bInRecursive)
159     Вызывает ItemProxy->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322712"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindValidChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 164 · function

```
void UE::SequenceNavigator::FNavigationToolItem::FindValidChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 164–174

```
167 Вызывает FindChildren(OutWeakChildren, bInRecursive)
169 Вызывает OutWeakChildren.RemoveAll([](const FNavigationToolViewModelWeakPtr& InWeakItem) { const FNavigationToolViewModelPtr Item = InWeakItem.Pin(); return !Item.IsValid() || !Item->IsAllowedInTool(); })
```

<a id="sym-322713"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindValidChildren::__anonedfb44020302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 170 · function

```
UE::SequenceNavigator::FNavigationToolItem::FindValidChildren::__anonedfb44020302(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 170–173

```
169 Захват лямбды — []
171 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
172 Возвращает !Item.IsValid() || !Item->IsAllowedInTool()
```

<a id="sym-322714"></a>

## UE::SequenceNavigator::FNavigationToolItem::FindPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 176 · function

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationToolItem::FindPath(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems) const
```

AST · строки 176–201

```
178 Объявляет — using namespace Sequencer;
180 Объявляет — TArray<FNavigationToolViewModelPtr> Path;
182 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : InWeakItems)
184   Вызывает Path.Reset()
185   Объявляет — FNavigationToolViewModelPtr CurrentItem = WeakItem.Pin();
187   Цикл с условием — while (CurrentItem.IsValid())
189     Если (this == CurrentItem.Get())
191       Вызывает Algo::Reverse(Path)
192       Возвращает Path
195     Вызывает Path.Add(CurrentItem)
196     Записывает в CurrentItem значение CurrentItem->GetParent()
200 Возвращает TArray<FNavigationToolViewModelPtr>()
```

<a id="sym-322715"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetFullPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 203 · function

```
FString UE::SequenceNavigator::FNavigationToolItem::GetFullPath() const
```

AST · строки 203–223

```
205 Объявляет — FString OutPath;
207 Объявляет — FNavigationToolViewModelPtr CurrentParent = GetParent();
208 Цикл с условием — while (CurrentParent.IsValid())
210   Если (OutPath.IsEmpty())
212     Записывает в OutPath значение CurrentParent->GetItemId().GetStringId()
214   Иначе
216     Записывает в OutPath значение CurrentParent->GetItemId().GetStringId() + TEXT(",") + OutPath
219   Записывает в CurrentParent значение CurrentParent->GetParent()
222 Возвращает OutPath
```

<a id="sym-322716"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetChildIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 225 · function

```
FNavigationToolItem::IndexType UE::SequenceNavigator::FNavigationToolItem::GetChildIndex(const FNavigationToolViewModelWeakPtr & InWeakChildItem) const
```

AST · строки 225–228

```
227 Возвращает GetChildren().Find(InWeakChildItem)
```

<a id="sym-322717"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetChildAt

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 230 · function

```
FNavigationToolViewModelWeakPtr UE::SequenceNavigator::FNavigationToolItem::GetChildAt(const IndexType InIndex) const
```

AST · строки 230–238

```
232 Объявляет — const TArray<FNavigationToolViewModelWeakPtr>& ChildItems = GetChildren();
233 Если (ChildItems.IsValidIndex(InIndex))
235   Возвращает ChildItems[InIndex].Pin()
237 Возвращает nullptr
```

<a id="sym-322718"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 240 · function

```
FNavigationToolViewModelPtr UE::SequenceNavigator::FNavigationToolItem::GetParent() const
```

AST · строки 240–243

```
242 Возвращает FindAncestorOfType<FNavigationToolItem>()
```

<a id="sym-322719"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetParents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 245 · function

```
TSet<FNavigationToolViewModelPtr> UE::SequenceNavigator::FNavigationToolItem::GetParents(const bool bInIncludeRoot) const
```

AST · строки 245–259

```
247 Объявляет — TSet<FNavigationToolViewModelPtr> OutParents;
249 Объявляет — FNavigationToolViewModelPtr CurrentParent = GetParent();
250 Цикл с условием — while (CurrentParent.IsValid() && (bInIncludeRoot || CurrentParent->GetItemId() != FNavigationToolItemId::RootId))
253   Вызывает OutParents.Add(CurrentParent)
255   Записывает в CurrentParent значение CurrentParent->GetParent()
258 Возвращает OutParents
```

<a id="sym-322720"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanAddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 261 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::CanAddChild(const FNavigationToolViewModelPtr & InChild) const
```

Возвращает результат InChild.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает InChild.IsValid()
```

<a id="sym-322721"></a>

## UE::SequenceNavigator::FNavigationToolItem::AddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 266 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

AST · строки 266–275

```
268 Объявляет — const FNavigationToolViewModelPtr Item = InAddItemParams.WeakItem.Pin();
269 Если (CanAddChild(Item))
271   Вызывает AddChildChecked(InAddItemParams)
272   Возвращает true
274 Возвращает false
```

<a id="sym-322722"></a>

## UE::SequenceNavigator::FNavigationToolItem::RemoveChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 277 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

Возвращает результат RemoveChildChecked с аргументами InRemoveItemParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает RemoveChildChecked(InRemoveItemParams)
```

<a id="sym-322723"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 282 · function

```
void UE::SequenceNavigator::FNavigationToolItem::SetParent(FNavigationToolViewModelPtr InParent)
```

Выполняет присваивание WeakParent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–286

```
285 Записывает в WeakParent значение InParent
```

<a id="sym-322724"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 288 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolItem::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

Возвращает результат InToolView.GetItemDefaultViewMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает InToolView.GetItemDefaultViewMode()
```

<a id="sym-322725"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsViewModeSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 293 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::IsViewModeSupported(const ENavigationToolItemViewMode InViewMode,const INavigationToolView & InToolView) const
```

AST · строки 293–296

```
295 Возвращает EnumHasAnyFlags(InViewMode, GetSupportedViewModes(InToolView))
```

<a id="sym-322726"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 298 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolItem::GetItemId() const
```

AST · строки 298–306

```
300 Если (ItemId.IsValidId())
302   Возвращает ItemId
304 Вызывает const_cast<FNavigationToolItem*>(this)->RecalculateItemId()
305 Возвращает ItemId
```

<a id="sym-322727"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetItemLabelColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 308 · function

```
FSlateColor UE::SequenceNavigator::FNavigationToolItem::GetItemLabelColor() const
```

AST · строки 308–311

```
310 Возвращает FStyleColors::Foreground
```

<a id="sym-322728"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 313 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolItem::GetIconBrush() const
```

AST · строки 313–327

```
315 Объявляет — const FSlateIcon Icon = FNavigationToolExtender::FindOverrideIcon(AsItemViewModelConst());
316 Если (Icon.IsSet())
318   Возвращает Icon.GetIcon()
321 Если (const FSlateBrush* const DefaultIconBrush = GetDefaultIconBrush())
323   Возвращает DefaultIconBrush
326 Возвращает GetIcon().GetIcon()
```

<a id="sym-322729"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 329 · function

```
FSlateColor UE::SequenceNavigator::FNavigationToolItem::GetIconColor() const
```

AST · строки 329–332

```
331 Возвращает FStyleColors::Foreground
```

<a id="sym-322730"></a>

## UE::SequenceNavigator::FNavigationToolItem::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 334 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolItem::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 334–337

```
336 Возвращает SNew(SNavigationToolLabelItem, SharedThis(this), InRow)
```

<a id="sym-322731"></a>

## UE::SequenceNavigator::FNavigationToolItem::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 339 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::Delete()
```

AST · строки 339–343

```
341 Вызывает GetOwnerTool().NotifyToolItemDeleted(SharedThis(this))
342 Возвращает true
```

<a id="sym-322732"></a>

## UE::SequenceNavigator::FNavigationToolItem::AddFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 345 · function

```
void UE::SequenceNavigator::FNavigationToolItem::AddFlags(ENavigationToolItemFlags Flags)
```

Передаёт управление EnumAddFlags с аргументами ItemFlags, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает EnumAddFlags(ItemFlags, Flags)
```

<a id="sym-322733"></a>

## UE::SequenceNavigator::FNavigationToolItem::RemoveFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 350 · function

```
void UE::SequenceNavigator::FNavigationToolItem::RemoveFlags(ENavigationToolItemFlags Flags)
```

Передаёт управление EnumRemoveFlags с аргументами ItemFlags, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает EnumRemoveFlags(ItemFlags, Flags)
```

<a id="sym-322734"></a>

## UE::SequenceNavigator::FNavigationToolItem::HasAnyFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 355 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::HasAnyFlags(ENavigationToolItemFlags Flags) const
```

Возвращает результат EnumHasAnyFlags с аргументами ItemFlags, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает EnumHasAnyFlags(ItemFlags, Flags)
```

<a id="sym-322735"></a>

## UE::SequenceNavigator::FNavigationToolItem::HasAllFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 360 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::HasAllFlags(ENavigationToolItemFlags Flags) const
```

Возвращает результат EnumHasAllFlags с аргументами ItemFlags, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает EnumHasAllFlags(ItemFlags, Flags)
```

<a id="sym-322736"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 365 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolItem::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

AST · строки 365–396

```
367 Если (const TSharedPtr<FNavigationToolItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FNavigationToolItemDragDropOp>())
369   Объявляет — const TOptional<EItemDropZone> DropZone = ItemDragDropOp->CanDrop(InDropZone, SharedThis(this));
370   Если (DropZone.IsSet())
372     Если (GetItemId() != FNavigationToolItemId::RootId)
374       Записывает в ItemDragDropOp->CurrentIconBrush значение GetIconBrush()
376     Возвращает *DropZone
379   Записывает в ItemDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"))
382 Объявляет — TOptional<EItemDropZone> OutDropZone;
384 Вызывает GetOwnerTool().ForEachProvider([this, &InDragDropEvent, InDropZone, &OutDropZone] (const TSharedRef<FNavigationToolProvider>& InProvider) { OutDropZone = InProvider->OnToolItemCanAcceptDrop(InDragDropEvent, InDropZone, SharedThis(this)); if (OutDropZone.IsSet()) { return false; } return true; })
395 Возвращает OutDropZone
```

<a id="sym-322737"></a>

## UE::SequenceNavigator::FNavigationToolItem::CanAcceptDrop::__anonedfb44020402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 386 · function

```
UE::SequenceNavigator::FNavigationToolItem::CanAcceptDrop::__anonedfb44020402(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 386–393

```
384 Захват лямбды — [this, &InDragDropEvent, InDropZone, &OutDropZone]
387 Записывает в OutDropZone значение InProvider->OnToolItemCanAcceptDrop(InDragDropEvent, InDropZone, SharedThis(this))
388 Если (OutDropZone.IsSet())
390   Возвращает false
392 Возвращает true
```

<a id="sym-322738"></a>

## UE::SequenceNavigator::FNavigationToolItem::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 398 · function

```
FReply UE::SequenceNavigator::FNavigationToolItem::AcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

AST · строки 398–423

```
400 Если (const TSharedPtr<FNavigationToolItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FNavigationToolItemDragDropOp>())
402   Объявляет — const FReply Reply = ItemDragDropOp->Drop(InDropZone, SharedThis(this));
403   Если (Reply.IsEventHandled())
405     Возвращает Reply
409 Объявляет — FReply OutReply = FReply::Unhandled();
411 Вызывает GetOwnerTool().ForEachProvider([this, &InDragDropEvent, InDropZone, &OutReply] (const TSharedRef<FNavigationToolProvider>& InProvider) { OutReply = InProvider->OnToolItemAcceptDrop(InDragDropEvent, InDropZone, SharedThis(this)); if (OutReply.IsEventHandled()) { return false; } return true; })
422 Возвращает OutReply
```

<a id="sym-322739"></a>

## UE::SequenceNavigator::FNavigationToolItem::AcceptDrop::__anonedfb44020502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 413 · function

```
UE::SequenceNavigator::FNavigationToolItem::AcceptDrop::__anonedfb44020502(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 413–420

```
411 Захват лямбды — [this, &InDragDropEvent, InDropZone, &OutReply]
414 Записывает в OutReply значение InProvider->OnToolItemAcceptDrop(InDragDropEvent, InDropZone, SharedThis(this))
415 Если (OutReply.IsEventHandled())
417   Возвращает false
419 Возвращает true
```

<a id="sym-322740"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsIgnoringPendingKill

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 425 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::IsIgnoringPendingKill() const
```

Возвращает результат HasAllFlags с аргументами ENavigationToolItemFlags::IgnorePendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает HasAllFlags(ENavigationToolItemFlags::IgnorePendingKill)
```

<a id="sym-322741"></a>

## UE::SequenceNavigator::FNavigationToolItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 430 · function

```
void UE::SequenceNavigator::FNavigationToolItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,const bool bInRecursive)
```

AST · строки 430–444

```
432 Объявляет — using namespace Sequencer;
434 Если (bInRecursive)
436   Перебор — for (const FNavigationToolViewModelWeakPtr& WeakChildItem : GetChildren())
438     Если (const FNavigationToolViewModelPtr ChildItem = WeakChildItem.Pin())
440       Вызывает ChildItem->OnObjectsReplaced(InReplacementMap, bInRecursive)
```

<a id="sym-322742"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetItemTintColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 446 · function

```
FLinearColor UE::SequenceNavigator::FNavigationToolItem::GetItemTintColor() const
```

Возвращает результат FStyleColors::White.GetSpecifiedColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает FStyleColors::White.GetSpecifiedColor()
```

<a id="sym-322743"></a>

## UE::SequenceNavigator::FNavigationToolItem::IsExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 451 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::IsExpanded() const
```

AST · строки 451–458

```
453 Если (const TSharedPtr<INavigationToolView> ToolView = Tool.GetMostRecentToolView())
455   Возвращает ToolView->IsItemExpanded(SharedThis(const_cast<FNavigationToolItem*>(this)))
457 Возвращает false
```

<a id="sym-322744"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 460 · function

```
void UE::SequenceNavigator::FNavigationToolItem::SetExpansion(const bool bInExpand)
```

AST · строки 460–466

```
462 Если (const TSharedPtr<INavigationToolView> ToolView = Tool.GetMostRecentToolView())
464   Возвращает ToolView->SetItemExpansion(SharedThis(this), bInExpand)
```

<a id="sym-322745"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 468 · function

```
TOptional<FColor> UE::SequenceNavigator::FNavigationToolItem::GetColor() const
```

AST · строки 468–471

```
470 Возвращает Tool.FindItemColor(SharedThis(const_cast<FNavigationToolItem*>(this)))
```

<a id="sym-322746"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 473 · function

```
void UE::SequenceNavigator::FNavigationToolItem::SetColor(const TOptional<FColor> & InColor)
```

AST · строки 473–476

```
475 Вызывает Tool.SetItemColor(SharedThis(this), InColor.Get(FColor()))
```

<a id="sym-322747"></a>

## UE::SequenceNavigator::FNavigationToolItem::MakeSerializedItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 478 · function

```
FNavigationToolSerializedItem UE::SequenceNavigator::FNavigationToolItem::MakeSerializedItem()
```

AST · строки 478–481

```
480 Возвращает FNavigationToolSerializedItem(GetItemId().GetStringId())
```

<a id="sym-322748"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetOutlinerSizing

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 483 · function

```
FOutlinerSizing UE::SequenceNavigator::FNavigationToolItem::GetOutlinerSizing() const
```

AST · строки 483–493

```
485 Объявляет — int32 Height = 0;
486 Объявляет — FNavigationToolViewModelPtr TopParent = GetParent();
487 Цикл с условием — while (TopParent.IsValid())
489   Записывает в TopParent значение TopParent->GetParent()
490   Операция — ++Height
492 Возвращает Height
```

<a id="sym-322749"></a>

## UE::SequenceNavigator::FNavigationToolItem::SetProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 495 · function

```
void UE::SequenceNavigator::FNavigationToolItem::SetProvider(const TWeakPtr<FNavigationToolProvider> & InWeakProvider)
```

Выполняет присваивание WeakProvider из InWeakProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 495–498

```
497 Записывает в WeakProvider значение InWeakProvider
```

<a id="sym-322750"></a>

## UE::SequenceNavigator::FNavigationToolItem::RecalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 500 · function

```
void UE::SequenceNavigator::FNavigationToolItem::RecalculateItemId()
```

AST · строки 500–507

```
502 Объявляет — const FNavigationToolItemId OldItemId = ItemId;
503 Записывает в ItemId значение CalculateItemId()
505 Объявляет — FNavigationTool& ToolPrivate = static_cast<FNavigationTool&>(Tool);
506 Вызывает ToolPrivate.NotifyItemIdChanged(OldItemId, SharedThis(this))
```

<a id="sym-322751"></a>

## UE::SequenceNavigator::FNavigationToolItem::AddChildChecked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 509 · function

```
void UE::SequenceNavigator::FNavigationToolItem::AddChildChecked(const FNavigationToolAddItemParams & InAddItemParams)
```

AST · строки 509–558

```
511 Объявляет — using namespace Sequencer;
513 Объявляет — const FNavigationToolViewModelPtr ItemToAdd = InAddItemParams.WeakItem.Pin();
514 Если (!ItemToAdd.IsValid())
516   Завершает вызов без значения
519 Если (const FNavigationToolViewModelPtr OldParent = ItemToAdd->GetParent())
523   Если (OldParent.Get() == this)
525     Вызывает WeakChildren.Remove(InAddItemParams.WeakItem)
527   Иначе
529     Объявляет — FNavigationToolRemoveItemParams RemoveParams(ItemToAdd);
530     Вызывает OldParent->RemoveChild(RemoveParams)
534 Если (ItemToAdd.IsValid() && InAddItemParams.RelativeDropZone.IsSet() && InAddItemParams.RelativeDropZone != EItemDropZone::OntoItem)
538   Объявляет — const int32 RelativeItemIndex = WeakChildren.Find(InAddItemParams.WeakRelativeItem);
539   Если (RelativeItemIndex != INDEX_NONE)
541     Объявляет — const int32 TargetIndex = InAddItemParams.RelativeDropZone == EItemDropZone::BelowItem ? RelativeItemIndex + 1 : RelativeItemIndex;
545     Вызывает WeakChildren.EmplaceAt(TargetIndex, InAddItemParams.WeakItem)
547   Иначе
549     Вызывает WeakChildren.EmplaceAt(0, InAddItemParams.WeakItem)
552 Иначе
554   Вызывает WeakChildren.EmplaceAt(0, InAddItemParams.WeakItem)
557 Вызывает ItemToAdd->SetParent(SharedThis(this))
```

<a id="sym-322752"></a>

## UE::SequenceNavigator::FNavigationToolItem::RemoveChildChecked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 560 · function

```
bool UE::SequenceNavigator::FNavigationToolItem::RemoveChildChecked(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

AST · строки 560–567

```
562 Если (const FNavigationToolViewModelPtr Item = InRemoveItemParams.WeakItem.Pin())
564   Вызывает Item->SetParent(nullptr)
566 Возвращает WeakChildren.Remove(InRemoveItemParams.WeakItem) > 0
```

<a id="sym-322753"></a>

## UE::SequenceNavigator::FNavigationToolItem::HandleNewSortableChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 569 · function

```
void UE::SequenceNavigator::FNavigationToolItem::HandleNewSortableChildren(TArray<FNavigationToolViewModelWeakPtr> InWeakSortableChildren)
```

AST · строки 569–626

```
571 Вызывает InWeakSortableChildren.Sort([this](const FNavigationToolViewModelWeakPtr& InWeakItemA, const FNavigationToolViewModelWeakPtr& InWeakItemB) { const TViewModelPtr<INavigationToolItem> ItemA = InWeakItemA.Pin(); const FNavigationToolSaveState* const SaveStateA = ItemA->GetProviderSaveState(); if (!SaveStateA) { return false; } const TViewModelPtr<INavigationToolItem> ItemB = InWeakItemB.Pin(); const FNavigationToolSaveState* const SaveStateB = ItemB->GetProviderSaveState(); if (!SaveStateB) { return false; } const FNavigationToolSerializedTreeNode* const NodeA = SaveStateA->SerializedTree.FindTreeNode(ItemA->MakeSerializedItem()); const FNavigationToolSerializedTreeNode* const NodeB = SaveStateB->SerializedTree.FindTreeNode(ItemB->MakeSerializedItem()); return FNavigationToolSerializedTree::CompareTreeItemOrder(NodeA, NodeB); })
593 Объявляет — FNavigationToolAddItemParams AddItemParams;
594 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakNewChild : InWeakSortableChildren)
596   Объявляет — const FNavigationToolViewModelPtr NewChild = WeakNewChild.Pin();
597   Если (!NewChild.IsValid())
599     Переходит к следующей итерации — continue;
602   Объявляет — const FNavigationToolSaveState* const SaveState = NewChild->GetProviderSaveState();
603   Если (!SaveState)
605     Переходит к следующей итерации — continue;
608   Записывает в AddItemParams.WeakItem значение WeakNewChild
610   Объявляет — const FNavigationToolSerializedTreeNode* const TreeNode = SaveState->SerializedTree.FindTreeNode(NewChild->MakeSerializedItem());
611   Если (TreeNode && WeakChildren.IsValidIndex(TreeNode->GetLocalIndex()))
614     Записывает в AddItemParams.WeakRelativeItem значение WeakChildren[TreeNode->GetLocalIndex()]
615     Записывает в AddItemParams.RelativeDropZone значение EItemDropZone::AboveItem
617   Иначе
620     Записывает в AddItemParams.WeakRelativeItem значение WeakChildren.IsEmpty() ? nullptr : WeakChildren.Last()
621     Записывает в AddItemParams.RelativeDropZone значение EItemDropZone::BelowItem
624   Вызывает AddChild(AddItemParams)
```

<a id="sym-322754"></a>

## UE::SequenceNavigator::FNavigationToolItem::HandleNewSortableChildren::__anonedfb44020602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 572 · function

```
UE::SequenceNavigator::FNavigationToolItem::HandleNewSortableChildren::__anonedfb44020602(const FNavigationToolViewModelWeakPtr& InWeakItemA, const FNavigationToolViewModelWeakPtr& InWeakItemB)
```

Лямбда AST · строки 572–591

```
571 Захват лямбды — [this]
573 Объявляет — const TViewModelPtr<INavigationToolItem> ItemA = InWeakItemA.Pin();
574 Объявляет — const FNavigationToolSaveState* const SaveStateA = ItemA->GetProviderSaveState();
575 Если (!SaveStateA)
577   Возвращает false
580 Объявляет — const TViewModelPtr<INavigationToolItem> ItemB = InWeakItemB.Pin();
581 Объявляет — const FNavigationToolSaveState* const SaveStateB = ItemB->GetProviderSaveState();
582 Если (!SaveStateB)
584   Возвращает false
587 Объявляет — const FNavigationToolSerializedTreeNode* const NodeA = SaveStateA->SerializedTree.FindTreeNode(ItemA->MakeSerializedItem());
588 Объявляет — const FNavigationToolSerializedTreeNode* const NodeB = SaveStateB->SerializedTree.FindTreeNode(ItemB->MakeSerializedItem());
590 Возвращает FNavigationToolSerializedTree::CompareTreeItemOrder(NodeA, NodeB)
```

<a id="sym-322755"></a>

## UE::SequenceNavigator::FNavigationToolItem::GetProviderSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItem.cpp, строка 628 · function

```
FNavigationToolSaveState * UE::SequenceNavigator::FNavigationToolItem::GetProviderSaveState() const
```

AST · строки 628–635

```
630 Если (const TSharedPtr<FNavigationToolProvider> Provider = GetProvider())
632   Возвращает Provider->GetSaveState(Tool)
634 Возвращает nullptr
```

<a id="sym-322756"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 21 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FString & InUniqueId)
```

AST · строки 21–25

```
23 Записывает в Id значение InUniqueId
24 Вызывает CalculateTypeHash()
```

<a id="sym-322757"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 27 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const UObject * InObject,const FNavigationToolViewModelPtr & InReferencingItem,const FString & InReferencingId)
```

AST · строки 27–35

```
30 Инициализирует — : FNavigationToolItemId(InReferencingItem->GetItemId())
32 Вызывает AddSeparatedSegment(Id, GetObjectPath(InObject))
33 Вызывает AddSeparatedSegment(Id, InReferencingId)
34 Вызывает CalculateTypeHash()
```

<a id="sym-322758"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 37 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolViewModelPtr & InParentItem,const INavigationToolItemProxyFactory & InItemProxyFactory)
```

AST · строки 37–43

```
39 Инициализирует — : FNavigationToolItemId(InParentItem->GetItemId())
41 Вызывает AddSeparatedSegment(Id, InItemProxyFactory.GetItemProxyTypeName().ToString())
42 Вызывает CalculateTypeHash()
```

<a id="sym-322759"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 45 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolViewModelPtr & InParentItem,const FNavigationToolViewModelPtr & InItemProxy)
```

AST · строки 45–51

```
47 Инициализирует — : FNavigationToolItemId(InParentItem->GetItemId())
49 Вызывает AddSeparatedSegment(Id, InItemProxy.AsModel()->GetTypeTable().GetTypeName().ToString())
50 Вызывает CalculateTypeHash()
```

<a id="sym-322760"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 53 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolViewModelPtr & InParentItem,const UMovieSceneSequence * const InSequence,const UMovieSceneSection * const InSection,const int32 InSectionIndex,const FString & InReferenceId)
```

AST · строки 53–61

```
59 Вызывает ConstructId(InParentItem, InSequence, InSection, InSectionIndex, InReferenceId)
60 Вызывает CalculateTypeHash()
```

<a id="sym-322761"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 63 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const UE::Sequencer::FViewModelPtr & InViewModel)
```

AST · строки 63–103

```
65 Объявляет — using namespace Sequencer;
67 Вызывает check(InViewModel.IsValid())
69 Объявляет — const TViewModelPtr<FSectionModel> SectionModel = InViewModel->FindAncestorOfType<FSectionModel>(true);
70 Объявляет — const TViewModelPtr<FSequenceModel> SequenceModel = InViewModel->FindAncestorOfType<FSequenceModel>();
72 Объявляет — UMovieSceneSequence* const Sequence = SequenceModel->GetSequence();
73 Объявляет — UMovieSceneSection* const Section = SectionModel.IsValid() ? SectionModel->GetSection() : nullptr;
75 Объявляет — int32 SectionIndex = 0;
76 Объявляет — FString ReferenceId;
78 Объявляет — const TArray<UMovieSceneSection*> AllSections = SequenceModel->GetMovieScene()->GetAllSections();
79 Цикл — for (int32 Index = 0; Index < AllSections.Num(); ++Index)
81   Если (AllSections[Index] == Section)
83     Записывает в SectionIndex значение Index
84     Выходит из ближайшего цикла или switch — break;
88 Если (const TViewModelPtr<ITrackExtension> TrackExtension = InViewModel.ImplicitCast())
90   Если (const UMovieSceneTrack* const Track = TrackExtension->GetTrack())
92     Записывает в ReferenceId значение GetObjectPath(Track)
95 Иначе
95   Если (const TViewModelPtr<IObjectBindingExtension> ObjectBindingExtension = InViewModel.ImplicitCast())
97     Записывает в ReferenceId значение ObjectBindingExtension->GetObjectGuid().ToString()
100 Вызывает ConstructId(nullptr, Sequence, Section, SectionIndex, ReferenceId)
102 Вызывает CalculateTypeHash()
```

<a id="sym-322762"></a>

## UE::SequenceNavigator::FNavigationToolItemId::ConstructId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 105 · function

```
void UE::SequenceNavigator::FNavigationToolItemId::ConstructId(const FNavigationToolViewModelPtr & InParentItem,const UMovieSceneSequence * const InSequence,const UMovieSceneSection * const InSection,const int32 InSectionIndex,const FString & InReferenceId)
```

AST · строки 105–130

```
111 Вызывает check(InSequence)
113 Если (InParentItem.IsValid())
115   Вызывает AddSeparatedSegment(Id, InParentItem->GetFullPath())
118 Вызывает AddSeparatedSegment(Id, GetObjectPath(InSequence))
120 Если (InSection)
122   Вызывает AddSeparatedSegment(Id, GetObjectPath(InSection))
123   Вызывает AddSeparatedSegment(Id, FString::FromInt(InSectionIndex))
126 Если (!InReferenceId.IsEmpty())
128   Вызывает AddSeparatedSegment(Id, InReferenceId)
```

<a id="sym-322763"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 132 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(const FNavigationToolItemId & Other)
```

AST · строки 132–135

```
134 Записывает в *this значение Other
```

<a id="sym-322764"></a>

## UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 137 · function

```
UE::SequenceNavigator::FNavigationToolItemId::FNavigationToolItemId(FNavigationToolItemId && Other)
```

AST · строки 137–140

```
139 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-322765"></a>

## UE::SequenceNavigator::FNavigationToolItemId::operator =

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 142 · function

```
FNavigationToolItemId & UE::SequenceNavigator::FNavigationToolItemId::operator =(const FNavigationToolItemId & Other)
```

Границы Ctags · строки 142–147

```
144 Записывает в Id значение Other.Id
145 Вызывает CalculateTypeHash()
146 Возвращает *this
```

<a id="sym-322766"></a>

## UE::SequenceNavigator::FNavigationToolItemId::operator =

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 149 · function

```
FNavigationToolItemId & UE::SequenceNavigator::FNavigationToolItemId::operator =(FNavigationToolItemId && Other)
```

Границы Ctags · строки 149–154

```
151 Вызывает Swap(*this, Other)
152 Вызывает CalculateTypeHash()
153 Возвращает *this
```

<a id="sym-322767"></a>

## UE::SequenceNavigator::FNavigationToolItemId::operator ==

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 156 · function

```
bool UE::SequenceNavigator::FNavigationToolItemId::operator ==(const FNavigationToolItemId & Other) const
```

AST · строки 156–159

```
158 Возвращает Id == Other.Id && CachedHash == Other.CachedHash
```

<a id="sym-322768"></a>

## UE::SequenceNavigator::FNavigationToolItemId::IsValidId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 161 · function

```
bool UE::SequenceNavigator::FNavigationToolItemId::IsValidId() const
```

AST · строки 161–164

```
163 Возвращает bHasCachedHash
```

<a id="sym-322769"></a>

## UE::SequenceNavigator::FNavigationToolItemId::GetStringId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 166 · function

```
FString UE::SequenceNavigator::FNavigationToolItemId::GetStringId() const
```

AST · строки 166–169

```
168 Возвращает Id
```

<a id="sym-322770"></a>

## UE::SequenceNavigator::FNavigationToolItemId::GetObjectPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 171 · function

```
FString UE::SequenceNavigator::FNavigationToolItemId::GetObjectPath(const UObject * const InObject)
```

AST · строки 171–174

```
173 Возвращает FSoftObjectPath(InObject).ToString()
```

<a id="sym-322771"></a>

## UE::SequenceNavigator::FNavigationToolItemId::AddSeparatedSegment

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 176 · function

```
void UE::SequenceNavigator::FNavigationToolItemId::AddSeparatedSegment(FString & OutString,const FString & InSegment)
```

AST · строки 176–185

```
178 Если (OutString.IsEmpty())
180   Записывает в OutString значение InSegment
181   Завершает вызов без значения
184 Обновляет OutString операцией += с Separator + InSegment
```

<a id="sym-322772"></a>

## UE::SequenceNavigator::FNavigationToolItemId::CalculateTypeHash

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemId.cpp, строка 187 · function

```
void UE::SequenceNavigator::FNavigationToolItemId::CalculateTypeHash()
```

AST · строки 187–191

```
189 Записывает в CachedHash значение GetTypeHash(Id)
190 Записывает в bHasCachedHash значение true
```

<a id="sym-322773"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 13 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolItemProxy)
```

Выполняет присваивание WeakParent из InParentItem. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 13–19

```
18 Записывает в WeakParent значение InParentItem
```

<a id="sym-322774"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 21 · function

```
bool UE::SequenceNavigator::FNavigationToolItemProxy::IsItemValid() const
```

AST · строки 21–26

```
23 Возвращает FNavigationToolItem::IsItemValid() && WeakParent.Pin().IsValid() && Tool.FindItem(WeakParent.Pin()->GetItemId()).IsValid()
```

<a id="sym-322775"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 28 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxy::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 28–39

```
30 Объявляет — const FNavigationToolViewModelPtr Parent = GetParent();
31 Если (!Parent.IsValid() || !Parent->IsAllowedInTool())
33   Завершает вызов без значения
36 Вызывает FNavigationToolItem::FindChildren(OutWeakChildren, bInRecursive)
38 Вызывает GetProxiedItems(Parent, OutWeakChildren, bInRecursive)
```

<a id="sym-322776"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::SetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 41 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxy::SetParent(FNavigationToolViewModelPtr InParent)
```

AST · строки 41–47

```
43 Вызывает FNavigationToolItem::SetParent(InParent)
46 Вызывает RecalculateItemId()
```

<a id="sym-322777"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 49 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolItemProxy::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

AST · строки 49–57

```
52 Если (WeakChildren.IsEmpty())
54   Возвращает ENavigationToolItemViewMode::None
56 Возвращает InToolView.GetItemProxyViewMode()
```

<a id="sym-322778"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::CanAutoExpand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 59 · function

```
bool UE::SequenceNavigator::FNavigationToolItemProxy::CanAutoExpand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-322779"></a>

## UE::SequenceNavigator::FNavigationToolItemProxy::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemProxy.cpp, строка 64 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolItemProxy::CalculateItemId() const
```

AST · строки 64–72

```
66 Если (const FNavigationToolViewModelPtr Parent = WeakParent.Pin())
68   Объявляет — const FNavigationToolViewModelPtr ViewModel = AsItemViewModelConst();
69   Возвращает FNavigationToolItemId(Parent, ViewModel)
71 Возвращает FNavigationToolItemId()
```

<a id="sym-322780"></a>

## UE::SequenceNavigator::ItemUtils::CompareToolItemOrder

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 23 · function

```
bool UE::SequenceNavigator::ItemUtils::CompareToolItemOrder(const FNavigationToolViewModelPtr & InA,const FNavigationToolViewModelPtr & InB)
```

AST · строки 23–65

```
25 Если (!InA.IsValid())
27   Возвращает false
30 Если (!InB.IsValid())
32   Возвращает false
35 Если (const FNavigationToolViewModelPtr LowestCommonAncestor = FNavigationTool::FindLowestCommonAncestor({ InA, InB }))
37   Объявляет — const TArray<FNavigationToolViewModelPtr> PathToA = LowestCommonAncestor->FindPath({ InA });
38   Объявляет — const TArray<FNavigationToolViewModelPtr> PathToB = LowestCommonAncestor->FindPath({ InB });
40   Объявляет — int32 Index = 0;
42   Объявляет — int32 PathAIndex = -1;
43   Объявляет — int32 PathBIndex = -1;
45   Цикл с условием — while (PathAIndex == PathBIndex)
47     Если (!PathToA.IsValidIndex(Index))
49       Возвращает true
51     Если (!PathToB.IsValidIndex(Index))
53       Возвращает false
56     Записывает в PathAIndex значение LowestCommonAncestor->GetChildIndex(PathToA[Index])
57     Записывает в PathBIndex значение LowestCommonAncestor->GetChildIndex(PathToB[Index])
58     Операция — ++Index
61   Возвращает PathAIndex < PathBIndex
64 Возвращает false
```

<a id="sym-322781"></a>

## UE::SequenceNavigator::ItemUtils::SplitSortableAndUnsortableItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 67 · function

```
void UE::SequenceNavigator::ItemUtils::SplitSortableAndUnsortableItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,TArray<FNavigationToolViewModelWeakPtr> & OutWeakSortable,TArray<FNavigationToolViewModelWeakPtr> & OutWeakUnsortable)
```

AST · строки 67–92

```
72 Вызывает OutWeakSortable.Reserve(InWeakItems.Num())
73 Вызывает OutWeakUnsortable.Reserve(InWeakItems.Num())
75 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : InWeakItems)
77   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
78   Если (!Item.IsValid())
80     Переходит к следующей итерации — continue;
83   Если (Item->ShouldSort())
85     Вызывает OutWeakSortable.Add(WeakItem)
87   Иначе
89     Вызывает OutWeakUnsortable.Add(WeakItem)
```

<a id="sym-322782"></a>

## UE::SequenceNavigator::ItemUtils::GetSequenceItemSubSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 94 · function

```
UMovieSceneSubSection * UE::SequenceNavigator::ItemUtils::GetSequenceItemSubSection(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 94–101

```
96 Если (const TViewModelPtr<FNavigationToolSequence> SequenceItem = InItem.ImplicitCast())
98   Возвращает SequenceItem->GetSubSection()
100 Возвращает nullptr
```

<a id="sym-322783"></a>

## UE::SequenceNavigator::ItemUtils::GetSequenceItemMetaData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 103 · function

```
UMovieSceneMetaData * UE::SequenceNavigator::ItemUtils::GetSequenceItemMetaData(const FNavigationToolViewModelPtr & InItem)
```

AST · строки 103–110

```
105 Если (const TViewModelPtr<FNavigationToolSequence> SequenceItem = InItem.ImplicitCast())
107   Возвращает FSubTrackEditorUtil::FindOrAddMetaData(SequenceItem->GetSequence())
109 Возвращает nullptr
```

<a id="sym-322784"></a>

## UE::SequenceNavigator::ItemUtils::RemoveSequenceDisplayNameParentPrefix

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 112 · function

```
void UE::SequenceNavigator::ItemUtils::RemoveSequenceDisplayNameParentPrefix(FText & InOutDisplayName,const TViewModelPtr<FNavigationToolSequence> & InSequenceItem)
```

AST · строки 112–174

```
115 Если (!InSequenceItem.IsValid())
117   Завершает вызов без значения
120 Объявляет — UMovieSceneSequence* const Sequence = InSequenceItem->GetSequence();
121 Если (!Sequence)
123   Завершает вызов без значения
126 Объявляет — const FNavigationToolViewModelPtr Parent = InSequenceItem->GetParent();
127 Если (!Parent.IsValid() || Parent.AsModel()->IsA<FNavigationToolTreeRoot>())
129   Завершает вызов без значения
133 Объявляет — const TViewModelPtr<FNavigationToolSequence> ParentSequenceItem = InSequenceItem->FindAncestorOfType<FNavigationToolSequence>();
134 Если (!ParentSequenceItem)
136   Завершает вызов без значения
139 Объявляет — UMovieSceneSequence* const ParentSequence = ParentSequenceItem->GetSequence();
140 Если (!ParentSequence)
142   Завершает вызов без значения
145 Объявляет — const UMovieSceneCinematicShotSection* const ShotSection = Cast<UMovieSceneCinematicShotSection>(InSequenceItem->GetSubSection());
147 Объявляет — FText NewSequenceName = ShotSection ? FText::FromString(ShotSection->GetShotDisplayName()) : Sequence->GetDisplayName();
148 Если (NewSequenceName.IsEmpty())
150   Завершает вызов без значения
154 Объявляет — static FString SeparatorString = TEXT("_");
155 Объявляет — const FString ParentSequenceNameStr = ParentSequence->GetDisplayName().ToString();
157 Объявляет — FString Prefix;
158 Объявляет — FString BaseName;
159 Если (ParentSequenceNameStr.Split(SeparatorString, &Prefix, &BaseName))
161   Обновляет Prefix операцией += с SeparatorString
163   Объявляет — FString NewSequenceNameStr = NewSequenceName.ToString();
165   Если (NewSequenceNameStr.StartsWith(Prefix) && NewSequenceNameStr.Len() > Prefix.Len())
168     Вызывает NewSequenceNameStr.RemoveFromStart(Prefix)
169     Записывает в NewSequenceName значение FText::FromString(NewSequenceNameStr)
173 Записывает в InOutDisplayName значение NewSequenceName
```

<a id="sym-322785"></a>

## UE::SequenceNavigator::ItemUtils::AppendSequenceDisplayNameDirtyStatus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 176 · function

```
void UE::SequenceNavigator::ItemUtils::AppendSequenceDisplayNameDirtyStatus(FText & InOutDisplayName,const UMovieSceneSequence & InSequence)
```

AST · строки 176–184

```
179 Объявляет — UPackage* const Package = InSequence.GetPackage();
180 Если (Package && Package->IsDirty())
182   Записывает в InOutDisplayName значение FText::Format(LOCTEXT("DirtySymbol", "{0}*"), InOutDisplayName)
```

<a id="sym-322786"></a>

## UE::SequenceNavigator::ItemUtils::GetItemBindingColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolItemUtils.cpp, строка 186 · function

```
FSlateColor UE::SequenceNavigator::ItemUtils::GetItemBindingColor(const ISequencer & InSequencer,UMovieSceneSequence & InSequence,const FGuid & InObjectGuid,const FSlateColor & DefaultColor)
```

AST · строки 186–216

```
191 Объявляет — const TArrayView<TWeakObjectPtr<>> BoundObjects = ResolveBoundObjects(InSequencer, &InSequence, InObjectGuid);
192 Если (BoundObjects.Num() > 0)
194   Объявляет — int32 NumValidObjects = 0;
196   Перебор — for (const TWeakObjectPtr<>& BoundObject : BoundObjects)
198     Если (BoundObject.IsValid())
200       Операция — ++NumValidObjects
204   Если (NumValidObjects == BoundObjects.Num())
206     Возвращает DefaultColor
209   Если (NumValidObjects > 0)
211     Возвращает FStyleColors::Warning
215 Возвращает FStyleColors::Error
```

<a id="sym-322787"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 23 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolMarker)
```

Границы Ctags · строки 23–33

```
32 Пустое тело функции.
```

<a id="sym-322788"></a>

## UE::SequenceNavigator::FNavigationToolMarker::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 35 · function

```
bool UE::SequenceNavigator::FNavigationToolMarker::IsItemValid() const
```

AST · строки 35–38

```
37 Возвращает WeakParentSequenceItem.Pin().IsValid() && MarkedFrameIndex != INDEX_NONE
```

<a id="sym-322789"></a>

## UE::SequenceNavigator::FNavigationToolMarker::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 40 · function

```
bool UE::SequenceNavigator::FNavigationToolMarker::IsAllowedInTool() const
```

Возвращает результат IsItemValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает IsItemValid()
```

<a id="sym-322790"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 45 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolMarker::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

AST · строки 45–48

```
47 Возвращает ENavigationToolItemViewMode::ItemTree | ENavigationToolItemViewMode::HorizontalItemList
```

<a id="sym-322791"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 50 · function

```
FText UE::SequenceNavigator::FNavigationToolMarker::GetDisplayName() const
```

AST · строки 50–57

```
52 Если (const FMovieSceneMarkedFrame* const MarkedFrame = GetMarkedFrame())
54   Возвращает FText::FromString(MarkedFrame->Label)
56 Возвращает FText::GetEmpty()
```

<a id="sym-322792"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 59 · function

```
FText UE::SequenceNavigator::FNavigationToolMarker::GetClassName() const
```

AST · строки 59–62

```
61 Возвращает FMovieSceneMarkedFrame::StaticStruct()->GetDisplayNameText()
```

<a id="sym-322793"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 64 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolMarker::GetIcon() const
```

AST · строки 64–67

```
66 Возвращает FSlateIcon(FNavigationToolStyle::Get().GetStyleSetName(), TEXT("Item.Marker.Icon"))
```

<a id="sym-322794"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 69 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolMarker::GetIconBrush() const
```

AST · строки 69–72

```
71 Возвращает FNavigationToolStyle::Get().GetBrush(TEXT("Item.Marker.Icon"))
```

<a id="sym-322795"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 74 · function

```
FSlateColor UE::SequenceNavigator::FNavigationToolMarker::GetIconColor() const
```

AST · строки 74–89

```
76 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
77 Если (!Sequencer.IsValid())
79   Возвращает FStyleColors::Foreground
82 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
83 Если (!SequencerSettings)
85   Возвращает FStyleColors::Foreground
88 Возвращает SequencerSettings->GetMarkedFrameColor()
```

<a id="sym-322796"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 91 · function

```
FText UE::SequenceNavigator::FNavigationToolMarker::GetIconTooltipText() const
```

AST · строки 91–98

```
93 Если (const FMovieSceneMarkedFrame* const MarkedFrame = GetMarkedFrame())
95   Возвращает FText::FromString(MarkedFrame->Label)
97 Возвращает FText::GetEmpty()
```

<a id="sym-322797"></a>

## UE::SequenceNavigator::FNavigationToolMarker::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 100 · function

```
bool UE::SequenceNavigator::FNavigationToolMarker::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

AST · строки 100–103

```
102 Возвращает InSelection.IsSelected(GetParentSequence(), MarkedFrameIndex)
```

<a id="sym-322798"></a>

## UE::SequenceNavigator::FNavigationToolMarker::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 105 · function

```
void UE::SequenceNavigator::FNavigationToolMarker::Select(FNavigationToolScopedSelection & InSelection) const
```

AST · строки 105–108

```
107 Вызывает InSelection.Select(GetParentSequence(), MarkedFrameIndex)
```

<a id="sym-322799"></a>

## UE::SequenceNavigator::FNavigationToolMarker::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 110 · function

```
void UE::SequenceNavigator::FNavigationToolMarker::OnSelect()
```

Передаёт управление FNavigationToolItem::OnSelect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает FNavigationToolItem::OnSelect()
```

<a id="sym-322800"></a>

## UE::SequenceNavigator::FNavigationToolMarker::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 115 · function

```
void UE::SequenceNavigator::FNavigationToolMarker::OnDoubleClick()
```

AST · строки 115–130

```
117 Объявляет — UMovieSceneSequence* const Sequence = GetParentSequence();
118 Если (!Sequence)
120   Завершает вызов без значения
123 Объявляет — const FMovieSceneMarkedFrame* const MarkedFrame = GetMarkedFrame();
124 Если (!MarkedFrame)
126   Завершает вызов без значения
129 Вызывает FocusSequence(Tool, *Sequence, *MarkedFrame)
```

<a id="sym-322801"></a>

## UE::SequenceNavigator::FNavigationToolMarker::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 132 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolMarker::CalculateItemId() const
```

AST · строки 132–145

```
134 Объявляет — const TSharedPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin();
135 Вызывает check(ParentSequenceItem.IsValid())
137 Объявляет — FString MarkId = TEXT("Mark");
138 Вызывает FNavigationToolItemId::AddSeparatedSegment(MarkId, FString::FromInt(MarkedFrameIndex))
140 Возвращает FNavigationToolItemId(GetParent() , ParentSequenceItem->GetSequence() , ParentSequenceItem->GetSubSection() , ParentSequenceItem->GetSubSectionIndex() , MarkId)
```

<a id="sym-322802"></a>

## UE::SequenceNavigator::FNavigationToolMarker::CanDelete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 147 · function

```
bool UE::SequenceNavigator::FNavigationToolMarker::CanDelete() const
```

Возвращает результат IsItemValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает IsItemValid()
```

<a id="sym-322803"></a>

## UE::SequenceNavigator::FNavigationToolMarker::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 152 · function

```
bool UE::SequenceNavigator::FNavigationToolMarker::Delete()
```

AST · строки 152–171

```
154 Если (!IsItemValid())
156   Возвращает false
159 Объявляет — UMovieScene* const MovieScene = GetParentMovieScene();
160 Если (!MovieScene)
162   Возвращает false
165 Объявляет — const FScopedTransaction Transaction(LOCTEXT("NavigationToolDeleteMarker", "Delete Marker"));
167 Вызывает MovieScene->Modify()
168 Вызывает MovieScene->DeleteMarkedFrame(MarkedFrameIndex)
170 Возвращает true
```

<a id="sym-322804"></a>

## UE::SequenceNavigator::FNavigationToolMarker::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 173 · function

```
bool UE::SequenceNavigator::FNavigationToolMarker::CanRename() const
```

AST · строки 173–193

```
175 Если (!IsItemValid())
177   Возвращает false
180 Объявляет — const TSharedPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin();
181 Если (!ParentSequenceItem.IsValid())
183   Возвращает false
186 Объявляет — const UMovieScene* const MovieScene = ParentSequenceItem->GetSequenceMovieScene();
187 Если (!MovieScene)
189   Возвращает false
192 Возвращает MovieScene->CanModify()
```

<a id="sym-322805"></a>

## UE::SequenceNavigator::FNavigationToolMarker::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 195 · function

```
void UE::SequenceNavigator::FNavigationToolMarker::Rename(const FText & InNewName)
```

AST · строки 195–229

```
197 Объявляет — const TViewModelPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.ImplicitPin();
198 Если (!ParentSequenceItem.IsValid() || MarkedFrameIndex == INDEX_NONE)
200   Завершает вызов без значения
203 Объявляет — UMovieScene* const MovieScene = WeakParentSequenceItem.Pin()->GetSequenceMovieScene();
204 Если (!MovieScene)
206   Завершает вызов без значения
209 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
210 Если (!MarkedFrames.IsValidIndex(MarkedFrameIndex))
212   Завершает вызов без значения
215 Объявляет — FMovieSceneMarkedFrame& MarkedFrame = const_cast<FMovieSceneMarkedFrame&>(MarkedFrames[MarkedFrameIndex]);
217 Объявляет — const FString NewNameString = InNewName.ToString();
219 Если (NewNameString.Equals(MarkedFrame.Label, ESearchCase::CaseSensitive))
221   Завершает вызов без значения
224 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameTransaction", "Rename Marker"));
226 Вызывает MovieScene->Modify()
228 Записывает в MarkedFrame.Label значение NewNameString
```

<a id="sym-322806"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 231 · function

```
FFrameNumber UE::SequenceNavigator::FNavigationToolMarker::GetInTime() const
```

AST · строки 231–260

```
233 Объявляет — const TViewModelPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.ImplicitPin();
234 Если (!ParentSequenceItem.IsValid() || MarkedFrameIndex == INDEX_NONE)
236   Возвращает 0
239 Объявляет — UMovieSceneSequence* const Sequence = WeakParentSequenceItem.Pin()->GetSequence();
240 Если (!Sequence)
242   Возвращает 0
245 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
246 Если (!MovieScene)
248   Возвращает 0
251 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
252 Если (!MarkedFrames.IsValidIndex(MarkedFrameIndex))
254   Возвращает 0
257 Объявляет — FMovieSceneMarkedFrame& MarkedFrame = const_cast<FMovieSceneMarkedFrame&>(MarkedFrames[MarkedFrameIndex]);
259 Возвращает MarkedFrame.FrameNumber
```

<a id="sym-322807"></a>

## UE::SequenceNavigator::FNavigationToolMarker::SetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 262 · function

```
void UE::SequenceNavigator::FNavigationToolMarker::SetInTime(const FFrameNumber & InTime)
```

AST · строки 262–302

```
264 Объявляет — const TViewModelPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.ImplicitPin();
265 Если (!ParentSequenceItem.IsValid() || MarkedFrameIndex == INDEX_NONE)
267   Завершает вызов без значения
270 Объявляет — UMovieSceneSequence* const Sequence = WeakParentSequenceItem.Pin()->GetSequence();
271 Если (!Sequence)
273   Завершает вызов без значения
276 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
277 Если (!MovieScene)
279   Завершает вызов без значения
282 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
283 Если (!MarkedFrames.IsValidIndex(MarkedFrameIndex))
285   Завершает вызов без значения
288 Объявляет — FMovieSceneMarkedFrame& MarkedFrame = const_cast<FMovieSceneMarkedFrame&>(MarkedFrames[MarkedFrameIndex]);
290 Если (InTime == MarkedFrame.FrameNumber)
292   Завершает вызов без значения
295 Вызывает MovieScene->Modify()
296 Записывает в MarkedFrame.FrameNumber значение InTime
298 Если (const TSharedPtr<ISequencer> Sequencer = GetOwnerTool().GetSequencer())
```

<a id="sym-322808"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrameIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 304 · function

```
int32 UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrameIndex() const
```

AST · строки 304–307

```
306 Возвращает MarkedFrameIndex
```

<a id="sym-322809"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrame

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 309 · function

```
FMovieSceneMarkedFrame * UE::SequenceNavigator::FNavigationToolMarker::GetMarkedFrame() const
```

AST · строки 309–329

```
311 Если (!IsItemValid())
313   Возвращает nullptr
316 Объявляет — UMovieScene* const MovieScene = GetParentMovieScene();
317 Если (!MovieScene)
319   Возвращает nullptr
322 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
323 Если (!MarkedFrames.IsValidIndex(MarkedFrameIndex))
325   Возвращает nullptr
328 Возвращает const_cast<FMovieSceneMarkedFrame*>(&MarkedFrames[MarkedFrameIndex])
```

<a id="sym-322810"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetParentSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 331 · function

```
UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolMarker::GetParentSequence() const
```

AST · строки 331–338

```
333 Если (const TSharedPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin())
335   Возвращает ParentSequenceItem->GetSequence()
337 Возвращает nullptr
```

<a id="sym-322811"></a>

## UE::SequenceNavigator::FNavigationToolMarker::GetParentMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolMarker.cpp, строка 340 · function

```
UMovieScene * UE::SequenceNavigator::FNavigationToolMarker::GetParentMovieScene() const
```

AST · строки 340–347

```
342 Если (const TSharedPtr<FNavigationToolSequence> ParentSequenceItem = WeakParentSequenceItem.Pin())
344   Возвращает ParentSequenceItem->GetSequenceMovieScene()
346 Возвращает nullptr
```

<a id="sym-322812"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 38 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolSequence)
```

Границы Ctags · строки 38–51

```
50 Пустое тело функции.
```

<a id="sym-322813"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 53 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::IsItemValid() const
```

Возвращает результат WeakSequence.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает WeakSequence.IsValid()
```

<a id="sym-322814"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 58 · function

```
UObject * UE::SequenceNavigator::FNavigationToolSequence::GetItemObject() const
```

Возвращает результат GetSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetSequence()
```

<a id="sym-322815"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 63 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::IsAllowedInTool() const
```

Возвращает результат WeakSequence.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает WeakSequence.IsValid()
```

<a id="sym-322816"></a>

## UE::SequenceNavigator::FNavigationToolSequence::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 68 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 68–156

```
70 Вызывает FNavigationToolItem::FindChildren(OutWeakChildren, bInRecursive)
72 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
73 Если (!Sequence)
75   Завершает вызов без значения
78 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
79 Если (!MovieScene)
81   Завершает вызов без значения
84 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = GetProvider();
85 Если (!Provider.IsValid())
87   Завершает вызов без значения
90 Объявляет — TArray<UMovieSceneTrack*> MovieSceneTracks = MovieScene->GetTracks();
91 Вызывает MovieSceneTracks.Sort([](const UMovieSceneTrack& InA, const UMovieSceneTrack& InB) { return InA.GetSortingOrder() < InB.GetSortingOrder(); })
96 Объявляет — const TSharedRef<FNavigationToolProvider> ProviderRef = Provider.ToSharedRef();
97 Объявляет — const FNavigationToolViewModelPtr ParentItem = AsItemViewModel();
99 Перебор — for (UMovieSceneTrack* const Track : MovieSceneTracks)
101   Объявляет — FNavigationToolViewModelPtr NewItem;
103   Если (UMovieSceneSubTrack* const SubTrack = Cast<UMovieSceneSubTrack>(Track))
105     Записывает в NewItem значение Tool.FindOrAdd<FNavigationToolSubTrack>(ProviderRef , ParentItem, SubTrack, Sequence, WeakSubSection, SubSectionIndex)
108   Иначе
108     Если (Track)
110       Записывает в NewItem значение Tool.FindOrAdd<FNavigationToolTrack>(ProviderRef , ParentItem, Track, Sequence, WeakSubSection, SubSectionIndex)
114   Если (NewItem.IsValid())
116     Вызывает OutWeakChildren.Add(NewItem)
117     Если (bInRecursive)
119       Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
124 Объявляет — const TSharedRef<FNavigationToolSequence> ThisRef = SharedThis(this);
127 Объявляет — const TArray<FMovieSceneBinding> Bindings = GetSortedBindings();
128 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
130   Объявляет — const FGuid& BindingObjectGuid = Binding.GetObjectGuid();
131   Объявляет — const UClass* const BoundObjectClass = MovieSceneHelpers::GetBoundObjectClass(Sequence, BindingObjectGuid);
132   Если (BoundObjectClass && BoundObjectClass->IsChildOf<AActor>())
134     Объявляет — const FNavigationToolViewModelPtr NewItem = Tool.FindOrAdd<FNavigationToolActor>(ProviderRef , ThisRef, ThisRef, Binding);
136     Вызывает OutWeakChildren.Add(NewItem)
137     Если (bInRecursive)
139       Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
145 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
146 Цикл — for (int32 Index = 0; Index < MarkedFrames.Num(); ++Index)
148   Объявляет — const FNavigationToolViewModelPtr NewItem = Tool.FindOrAdd<FNavigationToolMarker>(ProviderRef , ThisRef, ThisRef, Index);
150   Вызывает OutWeakChildren.Add(NewItem)
151   Если (bInRecursive)
153     Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322817"></a>

## UE::SequenceNavigator::FNavigationToolSequence::FindChildren::__anon217cf9ec0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 92 · function

```
UE::SequenceNavigator::FNavigationToolSequence::FindChildren::__anon217cf9ec0102(const UMovieSceneTrack& InA, const UMovieSceneTrack& InB)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — []
93 Возвращает InA.GetSortingOrder() < InB.GetSortingOrder()
```

<a id="sym-322818"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetItemProxies

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 158 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

Передаёт управление FNavigationToolItem::GetItemProxies с аргументами OutItemProxies. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает FNavigationToolItem::GetItemProxies(OutItemProxies)
```

<a id="sym-322819"></a>

## UE::SequenceNavigator::FNavigationToolSequence::AddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 163 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

Возвращает результат FNavigationToolItem::AddChild с аргументами InAddItemParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–167

```
166 Возвращает FNavigationToolItem::AddChild(InAddItemParams)
```

<a id="sym-322820"></a>

## UE::SequenceNavigator::FNavigationToolSequence::RemoveChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 169 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

Возвращает результат FNavigationToolItem::RemoveChild с аргументами InRemoveItemParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–173

```
172 Возвращает FNavigationToolItem::RemoveChild(InRemoveItemParams)
```

<a id="sym-322821"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 175 · function

```
ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolSequence::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

AST · строки 175–180

```
179 Возвращает ENavigationToolItemViewMode::ItemTree | ~ENavigationToolItemViewMode::HorizontalItemList
```

<a id="sym-322822"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 182 · function

```
FText UE::SequenceNavigator::FNavigationToolSequence::GetDisplayName() const
```

AST · строки 182–219

```
184 Объявляет — using namespace ItemUtils;
186 Объявляет — FText NewDisplayName = FText::GetEmpty();
188 Если (const UMovieSceneCinematicShotSection* const ShotSection = Cast<UMovieSceneCinematicShotSection>(WeakSubSection.Get()))
190   Записывает в NewDisplayName значение FText::FromString(ShotSection->GetShotDisplayName())
192 Иначе
194   Если (const UMovieSceneSequence* const Sequence = GetSequence())
196     Записывает в NewDisplayName значение Sequence->GetDisplayName()
200 Если (NewDisplayName.IsEmpty())
202   Возвращает NewDisplayName
206 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
208 Если (ToolSettings->ShouldUseShortNames())
210   Вызывает RemoveSequenceDisplayNameParentPrefix(NewDisplayName, AsItemViewModelConst().ImplicitCast())
213 Если (UMovieSceneSequence* const Sequence = GetSequence())
215   Вызывает AppendSequenceDisplayNameDirtyStatus(NewDisplayName, *Sequence)
218 Возвращает NewDisplayName
```

<a id="sym-322823"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 221 · function

```
FText UE::SequenceNavigator::FNavigationToolSequence::GetClassName() const
```

AST · строки 221–228

```
223 Если (const UMovieSceneSequence* const Sequence = GetSequence())
225   Возвращает FText::FromString(Sequence->GetClass()->GetName())
227 Возвращает FText::FromString(UMovieSceneSequence::StaticClass()->GetName())
```

<a id="sym-322824"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 230 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolSequence::GetIcon() const
```

AST · строки 230–233

```
232 Возвращает FSlateIconFinder::FindIconForClass(ALevelSequenceActor::StaticClass())
```

<a id="sym-322825"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 235 · function

```
FText UE::SequenceNavigator::FNavigationToolSequence::GetIconTooltipText() const
```

AST · строки 235–238

```
237 Возвращает ALevelSequenceActor::StaticClass()->GetDisplayNameText()
```

<a id="sym-322826"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 240 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

AST · строки 240–243

```
242 Возвращает WeakSubSection.IsValid() && InSelection.IsSelected(WeakSubSection.Get())
```

<a id="sym-322827"></a>

## UE::SequenceNavigator::FNavigationToolSequence::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 245 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::Select(FNavigationToolScopedSelection & InSelection) const
```

AST · строки 245–251

```
247 Если (WeakSubSection.IsValid())
249   Вызывает InSelection.Select(WeakSubSection.Get())
```

<a id="sym-322828"></a>

## UE::SequenceNavigator::FNavigationToolSequence::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 253 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::OnSelect()
```

Передаёт управление FNavigationToolItem::OnSelect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает FNavigationToolItem::OnSelect()
```

<a id="sym-322829"></a>

## UE::SequenceNavigator::FNavigationToolSequence::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 258 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::OnDoubleClick()
```

AST · строки 258–281

```
260 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
261 Если (!Sequence)
263   Завершает вызов без значения
266 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
268 Если (ModifierKeys.IsAltDown())
271   Если (const TViewModelPtr<FNavigationToolSequence> ParentSequenceItem = FindAncestorOfType<FNavigationToolSequence>())
273     Если (UMovieSceneSequence* const ParentSequence = ParentSequenceItem->GetSequence())
275       Вызывает FocusSequence(Tool, *ParentSequence, *this)
280 Вызывает FocusSequence(Tool, *Sequence)
```

<a id="sym-322830"></a>

## UE::SequenceNavigator::FNavigationToolSequence::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 283 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bInRecursive)
```

AST · строки 283–294

```
286 Объявляет — const UMovieSceneSequence* const ObjectPendingKill = WeakSequence.Get(true);
287 Если (ObjectPendingKill && InReplacementMap.Contains(ObjectPendingKill))
289   Записывает в WeakSequence значение Cast<UMovieSceneSequence>(InReplacementMap[ObjectPendingKill])
293 Вызывает FNavigationToolItem::OnObjectsReplaced(InReplacementMap, bInRecursive)
```

<a id="sym-322831"></a>

## UE::SequenceNavigator::FNavigationToolSequence::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 296 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolSequence::CalculateItemId() const
```

AST · строки 296–299

```
298 Возвращает FNavigationToolItemId(GetParent(), GetSequence(), WeakSubSection.Get(), SubSectionIndex)
```

<a id="sym-322832"></a>

## UE::SequenceNavigator::FNavigationToolSequence::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 301 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 301–318

```
304 Возвращает false
```

<a id="sym-322833"></a>

## UE::SequenceNavigator::FNavigationToolSequence::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 320 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::Rename(const FText & InNewName)
```

AST · строки 320–353

```
322 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
323 Если (!Sequence)
325   Завершает вызов без значения
328 Объявляет — const FString NewNameString = InNewName.ToString();
330 Если (NewNameString.Equals(Sequence->GetName(), ESearchCase::CaseSensitive))
332   Завершает вызов без значения
335 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SequenceRename", "Rename Sequence"));
337 Если (UMovieSceneCinematicShotSection* const ShotSection = Cast<UMovieSceneCinematicShotSection>(WeakSubSection.Get()))
339   Вызывает ShotSection->Modify()
340   Вызывает ShotSection->SetShotDisplayName(NewNameString)
342   Вызывает Tool.NotifyToolItemRenamed(SharedThis(this))
344 Иначе
346   Вызывает Sequence->Modify()
348   Если (Sequence->Rename(*NewNameString))
350     Вызывает Tool.NotifyToolItemRenamed(SharedThis(this))
```

<a id="sym-322834"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 355 · function

```
bool UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated() const
```

AST · строки 355–375

```
357 Объявляет — using namespace ItemUtils;
359 Если (WeakSubSection.IsValid())
361   Возвращает !WeakSubSection->IsActive()
364 Объявляет — const ENavigationToolCompareState State = CompareChildrenItemState<IDeactivatableExtension>(AsItemViewModelConst(), [](const TViewModelPtr<IDeactivatableExtension>& InItem) { return InItem->IsDeactivated(); }, [](const TViewModelPtr<IDeactivatableExtension>& InItem) { return !InItem->IsDeactivated(); });
374 Возвращает State == ENavigationToolCompareState::AllTrue
```

<a id="sym-322835"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated::__anon217cf9ec0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 366 · function

```
UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated::__anon217cf9ec0202(const TViewModelPtr<IDeactivatableExtension>& InItem)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — []
367 Возвращает InItem->IsDeactivated()
```

<a id="sym-322836"></a>

## UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated::__anon217cf9ec0302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 370 · function

```
UE::SequenceNavigator::FNavigationToolSequence::IsDeactivated::__anon217cf9ec0302(const TViewModelPtr<IDeactivatableExtension>& InItem)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — []
371 Возвращает !InItem->IsDeactivated()
```

<a id="sym-322837"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetIsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 377 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::SetIsDeactivated(const bool bInIsDeactivated)
```

AST · строки 377–392

```
379 Если (WeakSubSection.IsValid())
381   Если (!WeakSubSection->IsReadOnly() && WeakSubSection->IsActive() == bInIsDeactivated)
383     Вызывает WeakSubSection->Modify()
384     Вызывает WeakSubSection->SetIsActive(!bInIsDeactivated)
388 Перебор — for (const TViewModelPtr<IDeactivatableExtension>& InactivableItem : GetChildrenOfType<IDeactivatableExtension>())
390   Вызывает InactivableItem->SetIsDeactivated(bInIsDeactivated)
```

<a id="sym-322838"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 394 · function

```
ELockableLockState UE::SequenceNavigator::FNavigationToolSequence::GetLockState() const
```

AST · строки 394–414

```
396 Объявляет — using namespace ItemUtils;
398 Если (WeakSubSection.IsValid())
400   Возвращает WeakSubSection->IsLocked() ? ELockableLockState::Locked : ELockableLockState::None
403 Объявляет — const ENavigationToolCompareState State = CompareChildrenItemState<ILockableExtension>(AsItemViewModelConst(), [](const TViewModelPtr<ILockableExtension>& InItem) { return InItem->GetLockState() == ELockableLockState::Locked; }, [](const TViewModelPtr<ILockableExtension>& InItem) { return InItem->GetLockState() != ELockableLockState::Locked; });
413 Возвращает static_cast<ELockableLockState>(State)
```

<a id="sym-322839"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetLockState::__anon217cf9ec0402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 405 · function

```
UE::SequenceNavigator::FNavigationToolSequence::GetLockState::__anon217cf9ec0402(const TViewModelPtr<ILockableExtension>& InItem)
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — []
406 Возвращает InItem->GetLockState() == ELockableLockState::Locked
```

<a id="sym-322840"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetLockState::__anon217cf9ec0502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 409 · function

```
UE::SequenceNavigator::FNavigationToolSequence::GetLockState::__anon217cf9ec0502(const TViewModelPtr<ILockableExtension>& InItem)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — []
410 Возвращает InItem->GetLockState() != ELockableLockState::Locked
```

<a id="sym-322841"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetIsLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 416 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::SetIsLocked(const bool bInIsLocked)
```

AST · строки 416–433

```
418 Если (WeakSubSection.IsValid())
420   Если (WeakSubSection->IsLocked() != bInIsLocked)
422     Вызывает WeakSubSection->Modify()
423     Вызывает WeakSubSection->SetIsLocked(bInIsLocked)
426   Завершает вызов без значения
429 Перебор — for (const TViewModelPtr<ILockableExtension>& LockableItem : GetChildrenOfType<ILockableExtension>())
431   Вызывает LockableItem->SetIsLocked(bInIsLocked)
```

<a id="sym-322842"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 435 · function

```
EItemMarkerVisibility UE::SequenceNavigator::FNavigationToolSequence::GetMarkerVisibility() const
```

AST · строки 435–439

```
437 Возвращает IsGloballyMarkedFramesForSequence(GetSequence()) ? EItemMarkerVisibility::Visible : EItemMarkerVisibility::None
```

<a id="sym-322843"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 441 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::SetMarkerVisibility(const bool bInVisible)
```

AST · строки 441–467

```
443 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
444 Если (!Sequencer.IsValid())
446   Завершает вызов без значения
449 Объявляет — const bool bVisible = (GetMarkerVisibility() == EItemMarkerVisibility::Visible);
450 Если (bVisible == bInVisible)
452   Завершает вызов без значения
455 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
456 Если (Sequence == Sequencer->GetRootMovieSceneSequence())
458   Вызывает Sequencer->GetSequencerSettings()->SetShowMarkedFrames(bInVisible)
461 Вызывает ShowGloballyMarkedFramesForSequence(*Sequencer, Sequence, bInVisible)
463 Перебор — for (const TViewModelPtr<IMarkerVisibilityExtension>& MarkerVisibilityItem : GetChildrenOfType<IMarkerVisibilityExtension>())
465   Вызывает MarkerVisibilityItem->SetMarkerVisibility(bInVisible)
```

<a id="sym-322844"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 469 · function

```
TOptional<FColor> UE::SequenceNavigator::FNavigationToolSequence::GetColor() const
```

AST · строки 469–484

```
471 Если (!WeakSubSection.IsValid())
473   Возвращает FColor::Transparent
476 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
477 Если (!Sequencer.IsValid())
479   Возвращает FColor::Transparent
482 Объявляет — const FColor TrackColor = WeakSubSection->GetColorTint();
483 Возвращает (TrackColor == FColor()) ? TOptional<FColor>() : WeakSubSection->GetColorTint()
```

<a id="sym-322845"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 486 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::SetColor(const TOptional<FColor> & InColor)
```

AST · строки 486–501

```
488 Если (!WeakSubSection.IsValid())
490   Завершает вызов без значения
493 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
494 Если (!Sequencer.IsValid())
496   Завершает вызов без значения
499 Вызывает WeakSubSection->Modify()
500 Вызывает WeakSubSection->SetColorTint(InColor.Get(FColor()))
```

<a id="sym-322846"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 503 · function

```
FText UE::SequenceNavigator::FNavigationToolSequence::GetId() const
```

AST · строки 503–531

```
505 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
506 Если (!Sequence)
508   Возвращает FText()
511 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
512 Если (!Sequencer.IsValid())
514   Возвращает FText()
517 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer->GetEvaluationTemplate();
518 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
519 Если (Hierarchy)
521   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
523     Если (Sequence == Pair.Value.GetSequence())
525       Возвращает FText::FromString(FString::Printf(TEXT("%d"), Pair.Key.GetInternalValue()))
530 Возвращает FText()
```

<a id="sym-322847"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 533 · function

```
EItemRevisionControlState UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlState() const
```

AST · строки 533–548

```
535 Объявляет — UMovieSceneSequence* const Sequence = GetSequence();
536 Если (!Sequence)
538   Возвращает EItemRevisionControlState::None
541 Объявляет — const FSourceControlStatePtr RevisionControlState = FindSourceControlState(Sequence->GetPackage());
542 Если (!RevisionControlState.IsValid())
544   Возвращает EItemRevisionControlState::None
547 Возвращает EItemRevisionControlState::SourceControlled
```

<a id="sym-322848"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 550 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusIcon() const
```

AST · строки 550–557

```
552 Если (const UMovieSceneSequence* const Sequence = GetSequence())
554   Возвращает FindSourceControlStatusBrush(Sequence->GetPackage())
556 Возвращает nullptr
```

<a id="sym-322849"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 559 · function

```
FText UE::SequenceNavigator::FNavigationToolSequence::GetRevisionControlStatusText() const
```

AST · строки 559–566

```
561 Если (const UMovieSceneSequence* const Sequence = GetSequence())
563   Возвращает FindSourceControlStatusText(Sequence->GetPackage())
565 Возвращает FText::GetEmpty()
```

<a id="sym-322850"></a>

## UE::SequenceNavigator::FNavigationToolSequence::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 568 · function

```
EItemContainsPlayhead UE::SequenceNavigator::FNavigationToolSequence::ContainsPlayhead() const
```

AST · строки 568–609

```
570 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
571 Если (!Sequencer.IsValid())
573   Возвращает EItemContainsPlayhead::None
576 Объявляет — const UMovieSceneSequence* const Sequence = WeakSequence.Get();
577 Если (!Sequence)
579   Возвращает EItemContainsPlayhead::None
582 Объявляет — UMovieSceneSequence* const FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
583 Если (!FocusedSequence)
585   Возвращает EItemContainsPlayhead::None
588 Объявляет — const FQualifiedFrameTime PlayheadTime = Sequencer->GetLocalTime();
589 Объявляет — const FFrameNumber PlayheadFrame = PlayheadTime.ConvertTo(Sequencer->GetFocusedTickResolution()).FloorToFrame();
591 Если (Sequence == FocusedSequence)
593   Если (UMovieScene* const SequenceMovieScene = Sequence->GetMovieScene())
595     Возвращает SequenceMovieScene->GetPlaybackRange().Contains(PlayheadFrame) ? EItemContainsPlayhead::ContainsPlayhead : EItemContainsPlayhead::None
599 Иначе
601   Если (UMovieSceneSubSection* const SubSection = GetSubSection())
603     Возвращает SubSection->GetRange().Contains(PlayheadTime.Time.FrameNumber) ? EItemContainsPlayhead::ContainsPlayhead : EItemContainsPlayhead::None
608 Возвращает EItemContainsPlayhead::None
```

<a id="sym-322851"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 611 · function

```
FFrameNumber UE::SequenceNavigator::FNavigationToolSequence::GetInTime() const
```

AST · строки 611–627

```
613 Объявляет — const UMovieSceneSequence* const Sequence = WeakSequence.Get();
614 Если (!Sequence)
616   Возвращает 0
619 Объявляет — const UMovieSceneSubSection* const SubSection = WeakSubSection.Get();
620 Если (!SubSection)
622   Возвращает 0
625 Объявляет — const FFrameTime LowerBoundValue = SubSection->SectionRange.Value.GetLowerBoundValue();
626 Возвращает LowerBoundValue.FrameNumber
```

<a id="sym-322852"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 629 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::SetInTime(const FFrameNumber & InTime)
```

AST · строки 629–650

```
631 Объявляет — const UMovieSceneSequence* const Sequence = WeakSequence.Get();
632 Если (!Sequence)
634   Завершает вызов без значения
637 Объявляет — UMovieSceneSubSection* const SubSection = WeakSubSection.Get();
638 Если (!SubSection)
640   Завершает вызов без значения
643 Если (SubSection->SectionRange.Value.GetLowerBoundValue() == InTime)
645   Завершает вызов без значения
648 Вызывает SubSection->Modify()
649 Вызывает SubSection->SectionRange.Value.SetLowerBoundValue(InTime)
```

<a id="sym-322853"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 652 · function

```
FFrameNumber UE::SequenceNavigator::FNavigationToolSequence::GetOutTime() const
```

AST · строки 652–668

```
654 Объявляет — const UMovieSceneSequence* const Sequence = WeakSequence.Get();
655 Если (!Sequence)
657   Возвращает 0
660 Объявляет — const UMovieSceneSubSection* const SubSection = WeakSubSection.Get();
661 Если (!SubSection)
663   Возвращает 0
666 Объявляет — const FFrameTime UpperBoundValue = SubSection->SectionRange.Value.GetUpperBoundValue();
667 Возвращает UpperBoundValue.FrameNumber
```

<a id="sym-322854"></a>

## UE::SequenceNavigator::FNavigationToolSequence::SetOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 670 · function

```
void UE::SequenceNavigator::FNavigationToolSequence::SetOutTime(const FFrameNumber & InTime)
```

AST · строки 670–691

```
672 Объявляет — const UMovieSceneSequence* const Sequence = WeakSequence.Get();
673 Если (!Sequence)
675   Завершает вызов без значения
678 Объявляет — UMovieSceneSubSection* const SubSection = WeakSubSection.Get();
679 Если (!SubSection)
681   Завершает вызов без значения
684 Если (SubSection->SectionRange.Value.GetUpperBoundValue() == InTime)
686   Завершает вызов без значения
689 Вызывает SubSection->Modify()
690 Вызывает SubSection->SectionRange.Value.SetUpperBoundValue(InTime)
```

<a id="sym-322855"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 693 · function

```
UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolSequence::GetSequence() const
```

Возвращает результат WeakSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает WeakSequence.Get()
```

<a id="sym-322856"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSubSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 698 · function

```
UMovieSceneSubSection * UE::SequenceNavigator::FNavigationToolSequence::GetSubSection() const
```

AST · строки 698–701

```
700 Возвращает WeakSubSection.IsValid() ? WeakSubSection.Get() : nullptr
```

<a id="sym-322857"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSubSectionIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 703 · function

```
int32 UE::SequenceNavigator::FNavigationToolSequence::GetSubSectionIndex() const
```

AST · строки 703–706

```
705 Возвращает SubSectionIndex
```

<a id="sym-322858"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSequenceMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 708 · function

```
UMovieScene * UE::SequenceNavigator::FNavigationToolSequence::GetSequenceMovieScene() const
```

AST · строки 708–715

```
710 Если (const UMovieSceneSequence* const Sequence = GetSequence())
712   Возвращает Sequence->GetMovieScene()
714 Возвращает nullptr
```

<a id="sym-322859"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSortedBindings

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 717 · function

```
TArray<FMovieSceneBinding> UE::SequenceNavigator::FNavigationToolSequence::GetSortedBindings() const
```

AST · строки 717–739

```
719 Объявляет — const UMovieScene* MovieScene = GetSequenceMovieScene();
720 Если (!MovieScene)
722   Возвращает {}
725 Объявляет — TArray<FMovieSceneBinding> Bindings = MovieScene->GetBindings();
727 Вызывает Bindings.Sort([MovieScene](const FMovieSceneBinding& InA, const FMovieSceneBinding& InB) { const int32 SortingOrderA = InA.GetSortingOrder(); const int32 SortingOrderB = InB.GetSortingOrder(); if (SortingOrderA == SortingOrderB) { return MovieScene->GetObjectDisplayName(InA.GetObjectGuid()).ToString() < MovieScene->GetObjectDisplayName(InB.GetObjectGuid()).ToString(); } return SortingOrderA < SortingOrderB; })
738 Возвращает MoveTemp(Bindings)
```

<a id="sym-322860"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetSortedBindings::__anon217cf9ec0602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 728 · function

```
UE::SequenceNavigator::FNavigationToolSequence::GetSortedBindings::__anon217cf9ec0602(const FMovieSceneBinding& InA, const FMovieSceneBinding& InB)
```

Лямбда AST · строки 728–736

```
727 Захват лямбды — [MovieScene]
729 Объявляет — const int32 SortingOrderA = InA.GetSortingOrder();
730 Объявляет — const int32 SortingOrderB = InB.GetSortingOrder();
731 Если (SortingOrderA == SortingOrderB)
733   Возвращает MovieScene->GetObjectDisplayName(InA.GetObjectGuid()).ToString() < MovieScene->GetObjectDisplayName(InB.GetObjectGuid()).ToString()
735 Возвращает SortingOrderA < SortingOrderB
```

<a id="sym-322861"></a>

## UE::SequenceNavigator::FNavigationToolSequence::GetViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSequence.cpp, строка 741 · function

```
TViewModelPtr<FSectionModel> UE::SequenceNavigator::FNavigationToolSequence::GetViewModel() const
```

AST · строки 741–773

```
743 Если (!WeakSubSection.IsValid())
745   Возвращает nullptr
748 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
749 Если (!Sequencer.IsValid())
751   Возвращает nullptr
754 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel();
755 Если (!ViewModel.IsValid())
757   Возвращает nullptr
760 Объявляет — const FViewModelPtr RootViewModel = ViewModel->GetRootModel();
761 Если (!RootViewModel.IsValid())
763   Возвращает nullptr
766 Объявляет — const FSectionModelStorageExtension* const StorageExtension = RootViewModel->CastDynamic<FSectionModelStorageExtension>();
767 Если (!StorageExtension)
769   Возвращает nullptr
772 Возвращает StorageExtension->FindModelForSection(WeakSubSection.Get())
```

<a id="sym-322862"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 21 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolSubTrack)
```

Передаёт управление OnTrackObjectChanged без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 21–37

```
36 Вызывает OnTrackObjectChanged()
```

<a id="sym-322863"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 39 · function

```
void UE::SequenceNavigator::FNavigationToolSubTrack::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 39–75

```
41 Вызывает FNavigationToolTrack::FindChildren(OutWeakChildren, bInRecursive)
43 Объявляет — UMovieSceneSubTrack* const SubTrack = GetSubTrack();
44 Если (!SubTrack)
46   Завершает вызов без значения
49 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = GetProvider();
50 Если (!Provider.IsValid())
52   Завершает вызов без значения
55 Объявляет — const TSharedRef<FNavigationToolProvider> ProviderRef = Provider.ToSharedRef();
56 Объявляет — const FNavigationToolViewModelPtr ParentItem = AsItemViewModel();
57 Объявляет — const TArray<UMovieSceneSection*>& AllSections = SubTrack->GetAllSections();
59 Цикл — for (int32 Index = 0; Index < AllSections.Num(); ++Index)
61   Если (UMovieSceneSubSection* const SubSection = Cast<UMovieSceneSubSection>(AllSections[Index]))
63     Если (UMovieSceneSequence* const Sequence = SubSection->GetSequence())
65       Объявляет — const FNavigationToolViewModelPtr NewItem = Tool.FindOrAdd<FNavigationToolSequence>(ProviderRef , ParentItem, Sequence, SubSection, Index);
67       Вызывает OutWeakChildren.Add(NewItem)
68       Если (bInRecursive)
70         Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322864"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 77 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolSubTrack::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Возвращает результат FNavigationToolTrack::CanAcceptDrop с аргументами InDragDropEvent, InDropZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FNavigationToolTrack::CanAcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-322865"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 82 · function

```
FReply UE::SequenceNavigator::FNavigationToolSubTrack::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Возвращает результат FNavigationToolTrack::AcceptDrop с аргументами InDragDropEvent, InDropZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FNavigationToolTrack::AcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-322866"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::GetSubTrack

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 87 · function

```
UMovieSceneSubTrack * UE::SequenceNavigator::FNavigationToolSubTrack::GetSubTrack() const
```

AST · строки 87–90

```
89 Возвращает Cast<UMovieSceneSubTrack>(GetTrack())
```

<a id="sym-322867"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 92 · function

```
bool UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated() const
```

AST · строки 92–112

```
94 Объявляет — using namespace ItemUtils;
96 Если (UMovieSceneSubSection* const ThisSubSection = Cast<UMovieSceneSubSection>(WeakSection.Get()))
98   Возвращает !ThisSubSection->IsActive()
101 Объявляет — const ENavigationToolCompareState State = CompareChildrenItemState<IDeactivatableExtension>(AsItemViewModelConst(), [](const TViewModelPtr<IDeactivatableExtension>& InItem) { return InItem->IsDeactivated(); }, [](const TViewModelPtr<IDeactivatableExtension>& InItem) { return !InItem->IsDeactivated(); });
111 Возвращает State == ENavigationToolCompareState::AllTrue
```

<a id="sym-322868"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated::__anon4dae88920102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 103 · function

```
UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated::__anon4dae88920102(const TViewModelPtr<IDeactivatableExtension>& InItem)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает InItem->IsDeactivated()
```

<a id="sym-322869"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated::__anon4dae88920202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 107 · function

```
UE::SequenceNavigator::FNavigationToolSubTrack::IsDeactivated::__anon4dae88920202(const TViewModelPtr<IDeactivatableExtension>& InItem)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает !InItem->IsDeactivated()
```

<a id="sym-322870"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::SetIsDeactivated

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 114 · function

```
void UE::SequenceNavigator::FNavigationToolSubTrack::SetIsDeactivated(const bool bInIsDeactivated)
```

AST · строки 114–131

```
116 Объявляет — const bool bNewActiveState = !bInIsDeactivated;
118 Если (UMovieSceneSubSection* const ThisSubSection = Cast<UMovieSceneSubSection>(WeakSection.Get()))
120   Если (ThisSubSection->IsActive() != bNewActiveState)
122     Вызывает ThisSubSection->Modify()
123     Вызывает ThisSubSection->SetIsActive(bNewActiveState)
127 Перебор — for (const TViewModelPtr<IDeactivatableExtension>& InactivableItem : GetChildrenOfType<IDeactivatableExtension>())
129   Вызывает InactivableItem->SetIsDeactivated(bInIsDeactivated)
```

<a id="sym-322871"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 133 · function

```
EItemMarkerVisibility UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility() const
```

AST · строки 133–148

```
135 Объявляет — using namespace ItemUtils;
137 Объявляет — const ENavigationToolCompareState State = CompareChildrenItemState<IMarkerVisibilityExtension>(AsItemViewModelConst(), [](const TViewModelPtr<IMarkerVisibilityExtension>& InItem) { return InItem->GetMarkerVisibility() == EItemMarkerVisibility::Visible; }, [](const TViewModelPtr<IMarkerVisibilityExtension>& InItem) { return InItem->GetMarkerVisibility() == EItemMarkerVisibility::None; });
147 Возвращает static_cast<EItemMarkerVisibility>(State)
```

<a id="sym-322872"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility::__anon4dae88920302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 139 · function

```
UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility::__anon4dae88920302(const TViewModelPtr<IMarkerVisibilityExtension>& InItem)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает InItem->GetMarkerVisibility() == EItemMarkerVisibility::Visible
```

<a id="sym-322873"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility::__anon4dae88920402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 143 · function

```
UE::SequenceNavigator::FNavigationToolSubTrack::GetMarkerVisibility::__anon4dae88920402(const TViewModelPtr<IMarkerVisibilityExtension>& InItem)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — []
144 Возвращает InItem->GetMarkerVisibility() == EItemMarkerVisibility::None
```

<a id="sym-322874"></a>

## UE::SequenceNavigator::FNavigationToolSubTrack::SetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolSubTrack.cpp, строка 150 · function

```
void UE::SequenceNavigator::FNavigationToolSubTrack::SetMarkerVisibility(const bool bInVisible)
```

AST · строки 150–173

```
152 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
153 Если (!Sequencer.IsValid())
155   Завершает вызов без значения
158 Если (UMovieSceneSubSection* const ThisSubSection = Cast<UMovieSceneSubSection>(WeakSection.Get()))
160   Объявляет — UMovieSceneSequence* const Sequence = ThisSubSection->GetSequence();
161   Объявляет — const bool bIsVisible = IsGloballyMarkedFramesForSequence(Sequence);
162   Если (bIsVisible != bInVisible)
164     Вызывает ModifySequenceAndMovieScene(Sequence)
165     Вызывает ShowGloballyMarkedFramesForSequence(*Sequencer, Sequence, bInVisible)
169 Перебор — for (const TViewModelPtr<IMarkerVisibilityExtension>& MarkerVisibilityItem : GetChildrenOfType<IMarkerVisibilityExtension>())
171   Вызывает MarkerVisibilityItem->SetMarkerVisibility(bInVisible)
```

<a id="sym-322875"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 26 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolTrack)
```

Передаёт управление OnTrackObjectChanged без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 26–41

```
40 Вызывает OnTrackObjectChanged()
```

<a id="sym-322876"></a>

## UE::SequenceNavigator::FNavigationToolTrack::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 43 · function

```
bool UE::SequenceNavigator::FNavigationToolTrack::IsItemValid() const
```

Возвращает результат WeakTrack.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает WeakTrack.IsValid()
```

<a id="sym-322877"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 48 · function

```
UObject * UE::SequenceNavigator::FNavigationToolTrack::GetItemObject() const
```

Возвращает результат GetTrack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetTrack()
```

<a id="sym-322878"></a>

## UE::SequenceNavigator::FNavigationToolTrack::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 53 · function

```
bool UE::SequenceNavigator::FNavigationToolTrack::IsAllowedInTool() const
```

Возвращает результат IsItemValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает IsItemValid()
```

<a id="sym-322879"></a>

## UE::SequenceNavigator::FNavigationToolTrack::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 58 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolTrack::CalculateItemId() const
```

AST · строки 58–65

```
60 Возвращает FNavigationToolItemId(GetParent() , WeakSequence.Get() , WeakSection.Get() , SectionIndex , FNavigationToolItemId::GetObjectPath(WeakTrack.Get()))
```

<a id="sym-322880"></a>

## UE::SequenceNavigator::FNavigationToolTrack::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 67 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

Передаёт управление FNavigationToolItem::FindChildren с аргументами OutWeakChildren, bInRecursive. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает FNavigationToolItem::FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-322881"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 72 · function

```
FText UE::SequenceNavigator::FNavigationToolTrack::GetDisplayName() const
```

AST · строки 72–79

```
74 Если (UMovieSceneTrack* const Track = GetTrack())
76   Возвращает Track->GetDisplayName()
78 Возвращает FNavigationToolItem::GetDisplayName()
```

<a id="sym-322882"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 81 · function

```
FText UE::SequenceNavigator::FNavigationToolTrack::GetClassName() const
```

AST · строки 81–88

```
83 Если (UMovieSceneTrack* const Track = GetTrack())
85   Возвращает FText::FromString(Track->GetClass()->GetName())
87 Возвращает FText::FromString(UMovieSceneTrack::StaticClass()->GetName())
```

<a id="sym-322883"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetDefaultIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 90 · function

```
const FSlateBrush * UE::SequenceNavigator::FNavigationToolTrack::GetDefaultIconBrush() const
```

AST · строки 90–110

```
92 Объявляет — UMovieSceneTrack* const Track = GetTrack();
93 Если (!Track)
95   Возвращает nullptr
98 Если (const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer())
100   Если (const TSharedPtr<ISequencerTrackEditor> TrackEditor = Sequencer->GetTrackEditor(Track))
102     Если (const FSlateBrush* const IconBrush = TrackEditor->GetIconBrush())
104       Возвращает IconBrush
109 Возвращает FSlateIconFinder::FindIconForClass(UMovieSceneTrack::StaticClass()).GetIcon()
```

<a id="sym-322884"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 112 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolTrack::GetIcon() const
```

AST · строки 112–115

```
114 Возвращает Icon
```

<a id="sym-322885"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 117 · function

```
FText UE::SequenceNavigator::FNavigationToolTrack::GetIconTooltipText() const
```

AST · строки 117–124

```
119 Если (const UMovieSceneTrack* const Track = GetTrack())
121   Возвращает Track->GetClass()->GetDisplayNameText()
123 Возвращает FText::GetEmpty()
```

<a id="sym-322886"></a>

## UE::SequenceNavigator::FNavigationToolTrack::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 126 · function

```
bool UE::SequenceNavigator::FNavigationToolTrack::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

AST · строки 126–130

```
128 Объявляет — UMovieSceneTrack* const Track = GetTrack();
129 Возвращает Track && InSelection.IsSelected(Track)
```

<a id="sym-322887"></a>

## UE::SequenceNavigator::FNavigationToolTrack::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 132 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::Select(FNavigationToolScopedSelection & InSelection) const
```

AST · строки 132–138

```
134 Если (UMovieSceneTrack* const Track = GetTrack())
136   Вызывает InSelection.Select(Track)
```

<a id="sym-322888"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 140 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::OnSelect()
```

Передаёт управление FNavigationToolItem::OnSelect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FNavigationToolItem::OnSelect()
```

<a id="sym-322889"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 145 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::OnDoubleClick()
```

AST · строки 145–159

```
147 Если (!WeakSequence.IsValid())
149   Завершает вызов без значения
152 Объявляет — UMovieSceneTrack* const Track = GetTrack();
153 Если (!Track)
155   Завершает вызов без значения
158 Вызывает FocusSequence(Tool, *WeakSequence.Get(), *this)
```

<a id="sym-322890"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 161 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bInRecursive)
```

AST · строки 161–174

```
164 Объявляет — const UMovieSceneTrack* const ObjectPendingKill = WeakTrack.Get(true);
165 Если (ObjectPendingKill && InReplacementMap.Contains(ObjectPendingKill))
167   Записывает в WeakTrack значение Cast<UMovieSceneTrack>(InReplacementMap[ObjectPendingKill])
171 Вызывает FNavigationToolItem::OnObjectsReplaced(InReplacementMap, bInRecursive)
173 Вызывает OnTrackObjectChanged()
```

<a id="sym-322891"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetLockState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 176 · function

```
Sequencer::ELockableLockState UE::SequenceNavigator::FNavigationToolTrack::GetLockState() const
```

AST · строки 176–197

```
178 Объявляет — using namespace Sequencer;
179 Объявляет — using namespace ItemUtils;
181 Если (WeakSection.IsValid())
183   Возвращает WeakSection->IsLocked() ? ELockableLockState::Locked : ELockableLockState::None
186 Объявляет — const ENavigationToolCompareState State = CompareChildrenItemState<ILockableExtension>(AsItemViewModelConst(), [](const TViewModelPtr<ILockableExtension>& InItem) { return InItem->GetLockState() == ELockableLockState::Locked; }, [](const TViewModelPtr<ILockableExtension>& InItem) { return InItem->GetLockState() != ELockableLockState::Locked; });
196 Возвращает static_cast<ELockableLockState>(State)
```

<a id="sym-322892"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetLockState::__anon8f2efc080102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 188 · function

```
UE::SequenceNavigator::FNavigationToolTrack::GetLockState::__anon8f2efc080102(const TViewModelPtr<ILockableExtension>& InItem)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — []
189 Возвращает InItem->GetLockState() == ELockableLockState::Locked
```

<a id="sym-322893"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetLockState::__anon8f2efc080202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 192 · function

```
UE::SequenceNavigator::FNavigationToolTrack::GetLockState::__anon8f2efc080202(const TViewModelPtr<ILockableExtension>& InItem)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — []
193 Возвращает InItem->GetLockState() != ELockableLockState::Locked
```

<a id="sym-322894"></a>

## UE::SequenceNavigator::FNavigationToolTrack::SetIsLocked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 199 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::SetIsLocked(const bool bInIsLocked)
```

AST · строки 199–216

```
201 Объявляет — using namespace Sequencer;
203 Если (WeakSection.IsValid())
205   Если (WeakSection->IsLocked() != bInIsLocked)
207     Вызывает WeakSection->Modify()
208     Вызывает WeakSection->SetIsLocked(bInIsLocked)
212 Перебор — for (const TViewModelPtr<ILockableExtension>& LockableItem : GetChildrenOfType<ILockableExtension>())
214   Вызывает LockableItem->SetIsLocked(bInIsLocked)
```

<a id="sym-322895"></a>

## UE::SequenceNavigator::FNavigationToolTrack::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 218 · function

```
EItemContainsPlayhead UE::SequenceNavigator::FNavigationToolTrack::ContainsPlayhead() const
```

AST · строки 218–251

```
220 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
221 Если (!Sequencer.IsValid())
223   Возвращает EItemContainsPlayhead::None
226 Объявляет — const FQualifiedFrameTime PlayheadTime = Sequencer->GetLocalTime();
227 Объявляет — const FFrameNumber PlayheadFrame = PlayheadTime.ConvertTo(Sequencer->GetFocusedTickResolution()).FloorToFrame();
229 Если (WeakSection.IsValid())
231   Возвращает WeakSection.Pin()->ComputeEffectiveRange().Contains(PlayheadFrame) ? EItemContainsPlayhead::ContainsPlayhead : EItemContainsPlayhead::None
235 Объявляет — UMovieSceneTrack* const Track = GetTrack();
236 Если (!Track)
238   Возвращает EItemContainsPlayhead::None
241 Объявляет — const TArray<UMovieSceneSection*> Sections = Track->GetAllSections();
242 Перебор — for (const UMovieSceneSection* const Section : Sections)
244   Если (Section->ComputeEffectiveRange().Contains(PlayheadFrame))
246     Возвращает EItemContainsPlayhead::ContainsPlayhead
250 Возвращает EItemContainsPlayhead::None
```

<a id="sym-322896"></a>

## UE::SequenceNavigator::FNavigationToolTrack::OnTrackObjectChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 253 · function

```
void UE::SequenceNavigator::FNavigationToolTrack::OnTrackObjectChanged()
```

AST · строки 253–276

```
255 Объявляет — UMovieSceneTrack* const Track = GetTrack();
256 Если (!Track)
258   Завершает вызов без значения
261 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
262 Если (!Sequencer.IsValid())
264   Завершает вызов без значения
268 Объявляет — const TSharedPtr<ISequencerTrackEditor> TrackEditor = Sequencer->GetTrackEditor(Track);
269 Если (TrackEditor.IsValid())
271   Если (const FSlateBrush* const IconBrush = TrackEditor->GetIconBrush())
273     Записывает в Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), IconBrush->GetResourceName())
```

<a id="sym-322897"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetTrack

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 278 · function

```
UMovieSceneTrack * UE::SequenceNavigator::FNavigationToolTrack::GetTrack() const
```

Возвращает результат WeakTrack.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает WeakTrack.Get()
```

<a id="sym-322898"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 283 · function

```
UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolTrack::GetSequence() const
```

Возвращает результат WeakSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает WeakSequence.Get()
```

<a id="sym-322899"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 288 · function

```
UMovieSceneSection * UE::SequenceNavigator::FNavigationToolTrack::GetSection() const
```

Возвращает результат WeakSection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает WeakSection.Get()
```

<a id="sym-322900"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetSectionIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 293 · function

```
int32 UE::SequenceNavigator::FNavigationToolTrack::GetSectionIndex() const
```

AST · строки 293–296

```
295 Возвращает SectionIndex
```

<a id="sym-322901"></a>

## UE::SequenceNavigator::FNavigationToolTrack::GetViewModel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTrack.cpp, строка 298 · function

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::FTrackModel> UE::SequenceNavigator::FNavigationToolTrack::GetViewModel() const
```

AST · строки 298–333

```
300 Объявляет — using namespace Sequencer;
302 Объявляет — UMovieSceneTrack* const Track = GetTrack();
303 Если (!Track)
305   Возвращает nullptr
308 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
309 Если (!Sequencer.IsValid())
311   Возвращает nullptr
314 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel();
315 Если (!ViewModel.IsValid())
317   Возвращает nullptr
320 Объявляет — const FViewModelPtr RootViewModel = ViewModel->GetRootModel();
321 Если (!RootViewModel.IsValid())
323   Возвращает nullptr
326 Объявляет — const FTrackModelStorageExtension* const StorageExtension = RootViewModel->CastDynamic<FTrackModelStorageExtension>();
327 Если (!StorageExtension)
329   Возвращает nullptr
332 Возвращает StorageExtension->FindModelForTrack(Track)
```

<a id="sym-322902"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 12 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolTreeRoot)
```

Границы Ctags · строки 12–17

```
16 Пустое тело функции.
```

<a id="sym-322903"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 19 · function

```
void UE::SequenceNavigator::FNavigationToolTreeRoot::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 19–34

```
21 Вызывает FNavigationToolItem::FindChildren(OutWeakChildren, bInRecursive)
24 Вызывает GetOwnerTool().ForEachProvider([this, &OutWeakChildren, bInRecursive] (const TSharedRef<FNavigationToolProvider>& InToolProvider) { TArray<FNavigationToolViewModelWeakPtr> WeakProviderItems; InToolProvider->OnExtendItemChildren(Tool, SharedThis(this), WeakProviderItems, bInRecursive); OutWeakChildren.Append(WeakProviderItems); return true; })
```

<a id="sym-322904"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::FindChildren::__anon810475270102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 26 · function

```
UE::SequenceNavigator::FNavigationToolTreeRoot::FindChildren::__anon810475270102(const TSharedRef<FNavigationToolProvider>& InToolProvider)
```

Лямбда AST · строки 26–33

```
24 Захват лямбды — [this, &OutWeakChildren, bInRecursive]
27 Объявляет — TArray<FNavigationToolViewModelWeakPtr> WeakProviderItems;
28 Вызывает InToolProvider->OnExtendItemChildren(Tool, SharedThis(this), WeakProviderItems, bInRecursive)
30 Вызывает OutWeakChildren.Append(WeakProviderItems)
32 Возвращает true
```

<a id="sym-322905"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::CanAddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 36 · function

```
bool UE::SequenceNavigator::FNavigationToolTreeRoot::CanAddChild(const FNavigationToolViewModelPtr & InChild) const
```

AST · строки 36–39

```
38 Возвращает FNavigationToolItem::CanAddChild(InChild) && InChild->CanBeTopLevel()
```

<a id="sym-322906"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 41 · function

```
bool UE::SequenceNavigator::FNavigationToolTreeRoot::IsAllowedInTool() const
```

AST · строки 41–45

```
43 Вызывает checkNoEntry()
44 Возвращает false
```

<a id="sym-322907"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 47 · function

```
FText UE::SequenceNavigator::FNavigationToolTreeRoot::GetDisplayName() const
```

AST · строки 47–51

```
49 Вызывает checkNoEntry()
50 Возвращает FText::GetEmpty()
```

<a id="sym-322908"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 53 · function

```
FText UE::SequenceNavigator::FNavigationToolTreeRoot::GetClassName() const
```

AST · строки 53–57

```
55 Вызывает checkNoEntry()
56 Возвращает FText::GetEmpty()
```

<a id="sym-322909"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 59 · function

```
FText UE::SequenceNavigator::FNavigationToolTreeRoot::GetIconTooltipText() const
```

AST · строки 59–63

```
61 Вызывает checkNoEntry()
62 Возвращает FText::GetEmpty()
```

<a id="sym-322910"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 65 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolTreeRoot::GetIcon() const
```

AST · строки 65–69

```
67 Вызывает checkNoEntry()
68 Возвращает FSlateIcon()
```

<a id="sym-322911"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 71 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolTreeRoot::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 71–75

```
73 Вызывает checkNoEntry()
74 Возвращает SNullWidget::NullWidget
```

<a id="sym-322912"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 77 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolTreeRoot::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

Возвращает результат FNavigationToolItem::CanAcceptDrop с аргументами InDragDropEvent, InDropZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FNavigationToolItem::CanAcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-322913"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 82 · function

```
FReply UE::SequenceNavigator::FNavigationToolTreeRoot::AcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

AST · строки 82–87

```
85 Объявляет — constexpr EItemDropZone ForcedDropZone = EItemDropZone::OntoItem;
86 Возвращает FNavigationToolItem::AcceptDrop(InDragDropEvent, ForcedDropZone)
```

<a id="sym-322914"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.cpp, строка 89 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolTreeRoot::CalculateItemId() const
```

AST · строки 89–92

```
91 Возвращает FNavigationToolItemId::RootId
```

<a id="sym-322915"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 23 · prototype

```
UE::SequenceNavigator::FNavigationToolTreeRoot::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolTreeRoot,FNavigationToolItem)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-322916"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 29 · prototype

```
void UE::SequenceNavigator::FNavigationToolTreeRoot::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322903)

Комментарий исходника

```
~ Begin INavigationToolItem
```

<a id="sym-322917"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::CanAddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 30 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTreeRoot::CanAddChild(const FNavigationToolViewModelPtr & InChild) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322905)

<a id="sym-322918"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 31 · prototype

```
bool UE::SequenceNavigator::FNavigationToolTreeRoot::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322906)

<a id="sym-322919"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 32 · prototype

```
FText UE::SequenceNavigator::FNavigationToolTreeRoot::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322907)

<a id="sym-322920"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 33 · prototype

```
FText UE::SequenceNavigator::FNavigationToolTreeRoot::GetClassName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322908)

<a id="sym-322921"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 34 · prototype

```
FText UE::SequenceNavigator::FNavigationToolTreeRoot::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322909)

<a id="sym-322922"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 35 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolTreeRoot::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322910)

<a id="sym-322923"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolTreeRoot::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322911)

<a id="sym-322924"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 37 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolTreeRoot::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0323.md#sym-322912)

<a id="sym-322925"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 38 · prototype

```
FReply UE::SequenceNavigator::FNavigationToolTreeRoot::AcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0323.md#sym-322913)

<a id="sym-322926"></a>

## UE::SequenceNavigator::FNavigationToolTreeRoot::CalculateItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Items/NavigationToolTreeRoot.h, строка 43 · prototype

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolTreeRoot::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322914)

Комментарий исходника

```
~ Begin FNavigationToolItem
```

<a id="sym-322927"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::CreateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 15 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::CreateMenu(const TSharedRef<INavigationToolFilterBar> & InFilterBar)
```

AST · строки 15–36

```
17 Объявляет — const FName FilterMenuName = TEXT("SequenceNavigator.FilterBarContextMenu");
18 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
20   Объявляет — UToolMenu* const Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
21   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (UNavigationToolFilterBarContext* const Context = InMenu->FindContext<UNavigationToolFilterBarContext>()) { Context->OnPopulateMenu.ExecuteIfBound(InMenu); } }))
30 Объявляет — UNavigationToolFilterBarContext* const ContextObject = NewObject<UNavigationToolFilterBarContext>();
31 Вызывает ContextObject->Init(InFilterBar)
32 Записывает в ContextObject->OnPopulateMenu значение FOnPopulateFilterBarMenu::CreateRaw(this, &FNavigationToolFilterBarContextMenu::PopulateMenu)
34 Объявляет — const FToolMenuContext MenuContext(InFilterBar->GetCommandList(), nullptr, ContextObject);
35 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, MenuContext)
```

<a id="sym-322928"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::CreateMenu::__anon368d286e0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 22 · function

```
UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::CreateMenu::__anon368d286e0102(UToolMenu* const InMenu)
```

Лямбда AST · строки 22–27

```
21 Захват лямбды — [this]
23 Если (UNavigationToolFilterBarContext* const Context = InMenu->FindContext<UNavigationToolFilterBarContext>())
25   Вызывает Context->OnPopulateMenu.ExecuteIfBound(InMenu)
```

<a id="sym-322929"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 38 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 38–56

```
40 Если (!InMenu)
42   Завершает вызов без значения
45 Объявляет — UNavigationToolFilterBarContext* const Context = InMenu->FindContext<UNavigationToolFilterBarContext>();
46 Если (!Context)
48   Завершает вызов без значения
51 Записывает в WeakFilterBar значение Context->GetFilterBar()
53 Объявляет — UToolMenu& MenuRef = *InMenu;
55 Вызывает PopulateOptionsSection(MenuRef)
```

<a id="sym-322930"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 58 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateOptionsSection(UToolMenu & InMenu)
```

AST · строки 58–86

```
60 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
61 Если (!FilterBar.IsValid())
63   Завершает вызов без значения
66 Объявляет — const TSharedRef<INavigationToolFilterBar> FilterBarRef = FilterBar.ToSharedRef();
68 Объявляет — const FNavigationToolFilterCommands& FilterCommands = FNavigationToolFilterCommands::Get();
70 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("Options") , LOCTEXT("OptionsHeading", "Filter Bar Options"));
73 Вызывает Section.AddMenuEntry(FilterCommands.ToggleFilterBarVisibility)
75 Вызывает Section.AddSeparator(NAME_Name)
77 Вызывает Section.AddMenuEntry(TEXT("SaveCurrentFilterSetAsCustomTextFilter"), LOCTEXT("SaveCurrentFilterSetAsCustomTextFilter", "Save Current as New Filter"), LOCTEXT("SaveCurrentFilterSetAsCustomTextFilterTooltip", "Saves the enabled and active set of common filters as a custom text filter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.SaveAs")), FExecuteAction::CreateSP(FilterBarRef, &INavigationToolFilterBar::SaveCurrentFilterSetAsCustomTextFilter))
83 Вызывает Section.AddSeparator(NAME_Name)
85 Вызывает PopulateFilterBulkOptionsSection(InMenu)
```

<a id="sym-322931"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateFilterBulkOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 88 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateFilterBulkOptionsSection(UToolMenu & InMenu)
```

AST · строки 88–120

```
90 Объявляет — const FNavigationToolFilterCommands& FilterCommands = FNavigationToolFilterCommands::Get();
92 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterBulkOptions") , LOCTEXT("BulkOptionsContextHeading", "Filter Bulk Options"));
95 Вызывает Section.AddMenuEntry(TEXT("ActivateAllFilters"), LOCTEXT("ActivateAllFilters", "Activate All Filters"), LOCTEXT("ActivateAllFiltersTooltip", "Activates all enabled filters."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")), FExecuteAction::CreateSP(this, &FNavigationToolFilterBarContextMenu::OnActivateAllFilters, true))
101 Вызывает Section.AddMenuEntry(TEXT("DeactivateAllFilters"), LOCTEXT("DeactivateAllFilters", "Deactivate All Filters"), LOCTEXT("DeactivateAllFiltersTooltip", "Deactivates all enabled filters."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Minus")), FExecuteAction::CreateSP(this, &FNavigationToolFilterBarContextMenu::OnActivateAllFilters, false))
107 Вызывает Section.AddSeparator(NAME_None)
109 Вызывает Section.AddMenuEntry(FilterCommands.ResetFilters , FilterCommands.ResetFilters->GetLabel() , FilterCommands.ResetFilters->GetDescription() , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
114 Вызывает Section.AddSeparator(NAME_None)
116 Вызывает Section.AddMenuEntry(FilterCommands.ToggleMuteFilters , FilterCommands.ToggleMuteFilters->GetLabel() , FilterCommands.ToggleMuteFilters->GetDescription() , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Denied")))
```

<a id="sym-322932"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnActivateAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 122 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnActivateAllFilters(const bool bInActivate)
```

AST · строки 122–131

```
124 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
125 Если (!FilterBar.IsValid())
127   Завершает вызов без значения
130 Вызывает FilterBar->ActivateAllEnabledFilters(bInActivate, {})
```

<a id="sym-322933"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.cpp, строка 133 · function

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnResetFilters()
```

AST · строки 133–143

```
135 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
136 Если (!FilterBar.IsValid())
138   Завершает вызов без значения
141 Вызывает FilterBar->EnableAllFilters(false, {})
142 Вызывает FilterBar->EnableCustomTextFilters(false, {})
```

<a id="sym-322934"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::CreateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::CreateMenu(const TSharedRef<INavigationToolFilterBar> & InFilterBar)
```

[Разбор связанной реализации](symbols-0323.md#sym-322927)

<a id="sym-322935"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.h, строка 21 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322929)

<a id="sym-322936"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.h, строка 23 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322930)

<a id="sym-322937"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateFilterBulkOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.h, строка 24 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::PopulateFilterBulkOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322931)

<a id="sym-322938"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnActivateAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.h, строка 26 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnActivateAllFilters(const bool bInActivate)
```

[Разбор связанной реализации](symbols-0323.md#sym-322932)

<a id="sym-322939"></a>

## UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterBarContextMenu.h, строка 27 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBarContextMenu::OnResetFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322933)

<a id="sym-322940"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::CreateMenuWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 19 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterContextMenu::CreateMenuWidget(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 19–47

```
21 Записывает в WeakFilter значение InFilter
23 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
24 Вызывает check(ToolMenus)
26 Объявляет — const FName FilterMenuName = TEXT("SequenceNavigator.FilterContextMenu");
27 Если (!ToolMenus->IsMenuRegistered(FilterMenuName))
29   Объявляет — UToolMenu* const Menu = ToolMenus->RegisterMenu(FilterMenuName);
30   Вызывает Menu->AddDynamicSection(TEXT("PopulateMenu"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (UNavigationToolFilterMenuContext* const Context = InMenu->FindContext<UNavigationToolFilterMenuContext>()) { Context->OnPopulateMenu.ExecuteIfBound(InMenu); } }))
39 Объявляет — const TSharedPtr<FUICommandList> CommandList = InFilter->GetFilterInterface().GetCommandList();
41 Объявляет — UNavigationToolFilterMenuContext* const ContextObject = NewObject<UNavigationToolFilterMenuContext>();
42 Вызывает ContextObject->Init(InFilter)
43 Записывает в ContextObject->OnPopulateMenu значение FOnPopulateFilterBarMenu::CreateSP(this, &FNavigationToolFilterContextMenu::PopulateMenu)
45 Объявляет — const FToolMenuContext MenuContext(CommandList, nullptr, ContextObject);
46 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, MenuContext)
```

<a id="sym-322941"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::CreateMenuWidget::__anon3208ca190102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 31 · function

```
UE::SequenceNavigator::FNavigationToolFilterContextMenu::CreateMenuWidget::__anon3208ca190102(UToolMenu* const InMenu)
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [this]
32 Если (UNavigationToolFilterMenuContext* const Context = InMenu->FindContext<UNavigationToolFilterMenuContext>())
34   Вызывает Context->OnPopulateMenu.ExecuteIfBound(InMenu)
```

<a id="sym-322942"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 49 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 49–61

```
51 Если (!InMenu)
53   Завершает вызов без значения
56 Объявляет — UToolMenu& MenuRef = *InMenu;
58 Вызывает PopulateFilterOptionsSection(MenuRef)
59 Вызывает PopulateCustomFilterOptionsSection(MenuRef)
60 Вызывает PopulateBulkOptionsSection(MenuRef)
```

<a id="sym-322943"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateFilterOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 63 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 63–87

```
65 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
66 Если (!Filter.IsValid())
68   Завершает вызов без значения
71 Объявляет — const FText FilterDisplayName = Filter->GetDisplayName();
73 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterOptions") , LOCTEXT("FilterOptionsContextHeading", "Filter Options"));
76 Вызывает Section.AddMenuEntry(TEXT("ActivateOnlyThisFilter"), FText::Format(LOCTEXT("ActivateOnlyThisFilter", "Activate Only: {0}"), FilterDisplayName), LOCTEXT("ActivateOnlyThisFilterTooltip", "Activate only this filter from the list."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")), FExecuteAction::CreateSP(this, &FNavigationToolFilterContextMenu::OnActivateWithFilterException))
82 Вызывает Section.AddMenuEntry(TEXT("DisableFilter"), FText::Format(LOCTEXT("DisableFilter", "Remove: {0}"), FilterDisplayName), LOCTEXT("DisableFilterTooltip", "Disable this filter and remove it from the list. It can be added again in the filters menu."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Minus")), FExecuteAction::CreateSP(this, &FNavigationToolFilterContextMenu::OnDisableFilter))
```

<a id="sym-322944"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateCustomFilterOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 89 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateCustomFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 89–120

```
91 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
92 Если (!Filter.IsValid())
94   Завершает вызов без значения
97 Объявляет — const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = StaticCastSharedPtr<FNavigationToolFilter_CustomText>(Filter);
99 Если (!CustomTextFilter.IsValid() || !CustomTextFilter->IsCustomTextFilter())
101   Завершает вызов без значения
104 Объявляет — const FText FilterDisplayName = CustomTextFilter->GetDisplayName();
106 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("CustomFilterOptions") , LOCTEXT("CustomFilterOptionsContextHeading", "Custom Filter Options"));
109 Вызывает Section.AddMenuEntry(TEXT("EditCustomTextFilter"), FText::Format(LOCTEXT("EditCustomTextFilter", "Edit: {0}"), FilterDisplayName), LOCTEXT("EditCustomTextFilterTooltip", "Edit this custom text filter saved to config."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Edit")), FExecuteAction::CreateSP(this, &FNavigationToolFilterContextMenu::OnEditFilter))
115 Вызывает Section.AddMenuEntry(TEXT("DeleteCustomTextFilter"), FText::Format(LOCTEXT("DeleteCustomTextFilter", "Delete: {0}"), FilterDisplayName), LOCTEXT("DeleteCustomTextFilterTooltip", "Delete this custom text filter from config.\n\nCAUTION: This cannot be undone!"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Delete")), FExecuteAction::CreateSP(this, &FNavigationToolFilterContextMenu::OnDeleteFilter))
```

<a id="sym-322945"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateBulkOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 122 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateBulkOptionsSection(UToolMenu & InMenu)
```

AST · строки 122–135

```
124 Объявляет — const FNavigationToolFilterCommands& FilterCommands = FNavigationToolFilterCommands::Get();
126 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterBulkOptions") , LOCTEXT("BulkOptionsContextHeading", "Filter Bulk Options"));
129 Вызывает Section.AddMenuEntry(FilterCommands.ActivateAllFilters)
130 Вызывает Section.AddMenuEntry(FilterCommands.DeactivateAllFilters)
131 Вызывает Section.AddSeparator(NAME_None)
132 Вызывает Section.AddMenuEntry(FilterCommands.ResetFilters)
133 Вызывает Section.AddSeparator(NAME_None)
134 Вызывает Section.AddMenuEntry(FilterCommands.ToggleMuteFilters)
```

<a id="sym-322946"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDisableFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 137 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDisableFilter()
```

AST · строки 137–147

```
139 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
140 Если (!Filter.IsValid())
142   Завершает вызов без значения
145 Объявляет — const FString FilterDisplayName = Filter->GetDisplayName().ToString();
146 Вызывает Filter->GetFilterInterface().SetFilterEnabledByDisplayName(FilterDisplayName, false)
```

<a id="sym-322947"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 149 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnResetFilters()
```

AST · строки 149–158

```
151 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
152 Если (!Filter.IsValid())
154   Завершает вызов без значения
157 Вызывает Filter->GetFilterInterface().EnableAllFilters(false, {})
```

<a id="sym-322948"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateWithFilterException

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 160 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateWithFilterException()
```

AST · строки 160–173

```
162 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
163 Если (!Filter.IsValid())
165   Завершает вызов без значения
168 Объявляет — INavigationToolFilterBar& FilterInterface = Filter->GetFilterInterface();
169 Объявляет — const FString FilterDisplayName = Filter->GetDisplayName().ToString();
171 Вызывает FilterInterface.ActivateAllEnabledFilters(false, { FilterDisplayName })
172 Вызывает FilterInterface.SetFilterActiveByDisplayName(FilterDisplayName, true)
```

<a id="sym-322949"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 175 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateAllFilters(const bool bInActivate)
```

AST · строки 175–184

```
177 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
178 Если (!Filter.IsValid())
180   Завершает вызов без значения
183 Вызывает Filter->GetFilterInterface().ActivateAllEnabledFilters(bInActivate, {})
```

<a id="sym-322950"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnEditFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 186 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnEditFilter()
```

AST · строки 186–203

```
188 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
189 Если (!Filter.IsValid())
191   Завершает вызов без значения
194 Объявляет — const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = StaticCastSharedPtr<FNavigationToolFilter_CustomText>(Filter);
195 Если (!CustomTextFilter.IsValid())
197   Завершает вызов без значения
200 Объявляет — FNavigationToolFilterBar& FilterBar = static_cast<FNavigationToolFilterBar&>(Filter->GetFilterInterface());
202 Вызывает FilterBar.CreateWindow_EditCustomTextFilter(CustomTextFilter)
```

<a id="sym-322951"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDeleteFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 205 · function

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDeleteFilter()
```

AST · строки 205–236

```
207 Объявляет — const TSharedPtr<FNavigationToolFilter> Filter = GetFilter();
208 Если (!Filter.IsValid())
210   Завершает вызов без значения
213 Объявляет — const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = StaticCastSharedPtr<FNavigationToolFilter_CustomText>(Filter);
214 Если (!CustomTextFilter.IsValid())
216   Завершает вызов без значения
219 Объявляет — INavigationToolFilterBar& FilterInterface = Filter->GetFilterInterface();
220 Объявляет — const FString FilterDisplayName = Filter->GetDisplayName().ToString();
222 Вызывает FilterInterface.SetFilterActiveByDisplayName(FilterDisplayName, false)
223 Вызывает FilterInterface.RemoveCustomTextFilter(CustomTextFilter.ToSharedRef(), false)
225 Если (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>())
227   Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(FilterInterface.GetIdentifier(), false);
229   Если (!Config.RemoveCustomTextFilter(FilterDisplayName))
231     Завершает вызов без значения
234   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-322952"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::GetFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.cpp, строка 238 · function

```
const TSharedPtr<FNavigationToolFilter> UE::SequenceNavigator::FNavigationToolFilterContextMenu::GetFilter() const
```

AST · строки 238–241

```
240 Возвращает WeakFilter.IsValid() ? WeakFilter.Pin() : nullptr
```

<a id="sym-322953"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::CreateMenuWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 18 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterContextMenu::CreateMenuWidget(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322940)

<a id="sym-322954"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 21 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322942)

<a id="sym-322955"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateFilterOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 23 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322943)

<a id="sym-322956"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateCustomFilterOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 24 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateCustomFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322944)

<a id="sym-322957"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateBulkOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 25 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::PopulateBulkOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322945)

<a id="sym-322958"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDisableFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 27 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDisableFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322946)

<a id="sym-322959"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 28 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnResetFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322947)

<a id="sym-322960"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateWithFilterException

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 30 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateWithFilterException()
```

[Разбор связанной реализации](symbols-0323.md#sym-322948)

<a id="sym-322961"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 32 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnActivateAllFilters(const bool bInActivate)
```

[Разбор связанной реализации](symbols-0323.md#sym-322949)

<a id="sym-322962"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnEditFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 34 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnEditFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322950)

<a id="sym-322963"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDeleteFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 35 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterContextMenu::OnDeleteFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322951)

<a id="sym-322964"></a>

## UE::SequenceNavigator::FNavigationToolFilterContextMenu::GetFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterContextMenu.h, строка 37 · prototype

```
const TSharedPtr<FNavigationToolFilter> UE::SequenceNavigator::FNavigationToolFilterContextMenu::GetFilter() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322952)

<a id="sym-322965"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::CreateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 18 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterMenu::CreateMenu(const TSharedRef<INavigationToolFilterBar> & InFilterBar)
```

AST · строки 18–40

```
20 Объявляет — const FName FilterMenuName = TEXT("SequenceNavigator.FilterMenu");
21 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
23   Объявляет — UToolMenu* const Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
24   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение false
25   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (UNavigationToolFilterBarContext* const Context = InMenu->FindContext<UNavigationToolFilterBarContext>()) { Context->OnPopulateMenu.ExecuteIfBound(InMenu); } }))
34 Объявляет — UNavigationToolFilterBarContext* const ContextObject = NewObject<UNavigationToolFilterBarContext>();
35 Вызывает ContextObject->Init(InFilterBar)
36 Записывает в ContextObject->OnPopulateMenu значение FOnPopulateFilterBarMenu::CreateRaw(this, &FNavigationToolFilterMenu::PopulateMenu)
38 Объявляет — const FToolMenuContext MenuContext(InFilterBar->GetCommandList(), nullptr, ContextObject);
39 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, MenuContext)
```

<a id="sym-322966"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::CreateMenu::__anon256bef940102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 26 · function

```
UE::SequenceNavigator::FNavigationToolFilterMenu::CreateMenu::__anon256bef940102(UToolMenu* const InMenu)
```

Лямбда AST · строки 26–31

```
25 Захват лямбды — [this]
27 Если (UNavigationToolFilterBarContext* const Context = InMenu->FindContext<UNavigationToolFilterBarContext>())
29   Вызывает Context->OnPopulateMenu.ExecuteIfBound(InMenu)
```

<a id="sym-322967"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 42 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 42–62

```
44 Если (!InMenu)
46   Завершает вызов без значения
49 Объявляет — UNavigationToolFilterBarContext* const Context = InMenu->FindContext<UNavigationToolFilterBarContext>();
50 Если (!Context)
52   Завершает вызов без значения
55 Записывает в WeakFilterBar значение Context->GetFilterBar()
57 Объявляет — UToolMenu& Menu = *InMenu;
59 Вызывает PopulateFilterOptionsSection(Menu)
60 Вызывает PopulateCustomsSection(Menu)
61 Вызывает PopulateCommonFilterSections(Menu)
```

<a id="sym-322968"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCustomsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 64 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCustomsSection(UToolMenu & InMenu)
```

AST · строки 64–81

```
66 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
67 Если (!FilterBar.IsValid())
69   Завершает вызов без значения
72 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("UserCreated"));
74 Вызывает Section.AddSubMenu(TEXT("CustomTextFilters"), LOCTEXT("CustomTextFilters_SubMenuLabel", "Custom Text Filters"), LOCTEXT("CustomTextFilters_SubMenuTooltip", "Custom Text Filters"), FNewToolMenuDelegate::CreateSP(this, &FNavigationToolFilterMenu::FillCustomTextFiltersMenu), false, FSlateIcon(), false)
```

<a id="sym-322969"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateFilterOptionsSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 83 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 83–107

```
85 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
86 Если (!FilterBar.IsValid())
88   Завершает вызов без значения
91 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterOptions"), LOCTEXT("FilterOptionsHeading", "Filters"));
93 Вызывает Section.AddMenuEntry(TEXT("ResetFilters"), LOCTEXT("FilterListResetFilters", "Reset Filters"), LOCTEXT("FilterListResetToolTip", "Resets current filter selection"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")), FUIAction( FExecuteAction::CreateSP(this, &FNavigationToolFilterMenu::ResetFilters), FCanExecuteAction::CreateSP(this, &FNavigationToolFilterMenu::CanResetFilters) ))
102 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
103 Если (ToolSettings && ToolSettings->ShouldUseFilterSubmenusForCategories())
105   Вызывает Section.AddSeparator(NAME_None)
```

<a id="sym-322970"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCommonFilterSections

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 109 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::PopulateCommonFilterSections(UToolMenu & InMenu)
```

AST · строки 109–152

```
111 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
112 Если (!FilterBar.IsValid())
114   Завершает вызов без значения
117 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
118 Если (!ToolSettings)
120   Завершает вызов без значения
123 Если (ToolSettings->ShouldUseFilterSubmenusForCategories())
125   Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("OtherFilters"), LOCTEXT("OtherFiltersHeading", "Other Filters"));
127   Перебор — for (const TSharedRef<FFilterCategory>& Category : FilterBar->GetFilterCategories())
129     Вызывает Section.AddSubMenu(*Category->Title.ToString(), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &FNavigationToolFilterMenu::FillFiltersMenuCategory, Category), FUIAction( FExecuteAction::CreateSP(this, &FNavigationToolFilterMenu::OnFilterCategoryClicked, Category), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FNavigationToolFilterMenu::GetFilterCategoryCheckedState, Category) ), EUserInterfaceActionType::ToggleButton, false, FSlateIcon(), false)
144 Иначе
146   Перебор — for (const TSharedRef<FFilterCategory>& Category : FilterBar->GetFilterCategories())
148     Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(*Category->Title.ToString(), Category->Title);
149     Вызывает FillFiltersMenuCategory(Section, Category)
```

<a id="sym-322971"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillCustomTextFiltersMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 154 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::FillCustomTextFiltersMenu(UToolMenu * const InMenu)
```

AST · строки 154–216

```
156 Если (!InMenu)
158   Завершает вызов без значения
161 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
162 Если (!FilterBar.IsValid())
164   Завершает вызов без значения
167 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
168 Если (!ToolSettings)
170   Завершает вызов без значения
173 Объявляет — const TSharedRef<INavigationToolFilterBar> FilterBarRef = FilterBar.ToSharedRef();
175 Объявляет — FToolMenuSection& CustomTextOptionsSection = InMenu->FindOrAddSection(TEXT("CustomTextFilterOptions") , LOCTEXT("CustomTextFilterOptions", "Custom Text Filter Options") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
179 Вызывает CustomTextOptionsSection.AddMenuEntry(TEXT("TextExpressionHelp"), LOCTEXT("TextExpressionHelp", "Text Expression Help"), LOCTEXT("TextExpressionHelpToolTip", "Opens the help dialog for the advanced search syntax text expressions"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Help")), FExecuteAction::CreateSP(FilterBarRef, &INavigationToolFilterBar::OpenTextExpressionHelp))
185 Вызывает CustomTextOptionsSection.AddMenuEntry(TEXT("SaveCurrentAsNewTextFilter"), LOCTEXT("SaveCurrentAsNewTextFilter", "Save Current as New Filter"), LOCTEXT("SaveCurrentAsNewTextFilterToolTip", "Saves the enabled and active set of common filters as a custom text filter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.SaveAs")), FExecuteAction::CreateSP(FilterBarRef, &INavigationToolFilterBar::SaveCurrentFilterSetAsCustomTextFilter))
191 Вызывает CustomTextOptionsSection.AddMenuEntry(TEXT("CreateNewTextFilter"), LOCTEXT("CreateNewTextFilter", "Create New Filter"), LOCTEXT("CreateNewTextFilterTooltip", "Create a new text filter"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.PlusCircle")), FExecuteAction::CreateSP(FilterBarRef, &INavigationToolFilterBar::CreateNewTextFilter))
197 Объявляет — FSequencerFilterBarConfig& Config = ToolSettings->FindOrAddFilterBar(FilterBar->GetIdentifier(), true);
199 Объявляет — const TArray<FCustomTextFilterData>& CustomTextFilterDatas = Config.GetCustomTextFilters();
200 Если (CustomTextFilterDatas.IsEmpty())
202   Завершает вызов без значения
205 Объявляет — FToolMenuSection& FiltersSection = InMenu->AddSection(TEXT("CustomTextFilters"), LOCTEXT("CustomTextFilters", "Custom Text Filters"));
207 Перебор — for (const FCustomTextFilterData& CustomTextFilterData : CustomTextFilterDatas)
209   Объявляет — const TSharedPtr<SWidget> MenuItem = ConstructCustomMenuItemWidget(CustomTextFilterData.FilterLabel , FSimpleDelegate::CreateSP(this, &FNavigationToolFilterMenu::OnCustomTextFilterClicked, CustomTextFilterData.FilterLabel) , TAttribute<ECheckBoxState>::CreateSP(this, &FNavigationToolFilterMenu::GetCustomTextFilerCheckState, CustomTextFilterData.FilterLabel) , FAppStyle::GetBrush(TEXT("Icons.Edit")) , FSimpleDelegate::CreateSP(this, &FNavigationToolFilterMenu::OnEditCustomTextFilterClicked, CustomTextFilterData.FilterLabel));
214   Вызывает FiltersSection.AddEntry(FToolMenuEntry::InitWidget(*CustomTextFilterData.FilterLabel.ToString(), MenuItem.ToSharedRef(), FText::GetEmpty()))
```

<a id="sym-322972"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 218 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory(FToolMenuSection & InOutSection,const TSharedRef<FFilterCategory> InMenuCategory)
```

AST · строки 218–268

```
220 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
221 Если (!FilterBar.IsValid())
223   Завершает вызов без значения
226 Объявляет — UMovieSceneSequence* const FocusedSequence = FilterBar->GetSequencer().GetFocusedMovieSceneSequence();
227 Если (!FocusedSequence)
229   Завершает вызов без значения
232 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : FilterBar->GetCommonFilters())
234   Если (Filter->GetCategory() != InMenuCategory)
236     Переходит к следующей итерации — continue;
239   Если (!FocusedSequence->IsFilterSupported(Filter->GetName()) && !Filter->SupportsSequence(FocusedSequence))
241     Переходит к следующей итерации — continue;
244   Объявляет — const FText DisplayName = Filter->GetDisplayName();
246   Объявляет — FToolMenuEntry& NewMenuEntry = InOutSection.AddMenuEntry(*DisplayName.ToString(), DisplayName, Filter->GetToolTipText(), Filter->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FNavigationToolFilterMenu::OnFilterClicked, Filter), FCanExecuteAction::CreateLambda([this]() { return WeakFilterBar.IsValid() ? !WeakFilterBar.Pin()->AreFiltersMuted() : false; }), FIsActionChecked::CreateLambda([this, Filter]() { return WeakFilterBar.IsValid() ? WeakFilterBar.Pin()->IsFilterEnabled(Filter) : false; }) ), EUserInterfaceActionType::ToggleButton);
263   Если (const TSharedPtr<FUICommandInfo> ToggleCommand = Filter->GetToggleCommand())
265     Записывает в NewMenuEntry.InputBindingLabel значение ToggleCommand->GetInputText()
```

<a id="sym-322973"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory::__anon256bef940202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 253 · function

```
UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory::__anon256bef940202()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [this]
254 Возвращает WeakFilterBar.IsValid() ? !WeakFilterBar.Pin()->AreFiltersMuted() : false
```

<a id="sym-322974"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory::__anon256bef940302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 257 · function

```
UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory::__anon256bef940302()
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — [this, Filter]
258 Возвращает WeakFilterBar.IsValid() ? WeakFilterBar.Pin()->IsFilterEnabled(Filter) : false
```

<a id="sym-322975"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 270 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::FillFiltersMenuCategory(UToolMenu * const InMenu,const TSharedRef<FFilterCategory> InMenuCategory)
```

AST · строки 270–276

```
272 Если (InMenu)
274   Вызывает FillFiltersMenuCategory(InMenu->AddSection(TEXT("Section")), InMenuCategory)
```

<a id="sym-322976"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 278 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget(const TAttribute<FText> & InItemText,const FSimpleDelegate & InOnItemClicked,const TAttribute<ECheckBoxState> & InIsChecked,const FSlateBrush * const InButtonImage,const FSimpleDelegate & InOnButtonClicked,const bool bInRadioButton)
```

AST · строки 278–340

```
285 Объявляет — const FCheckBoxStyle& CheckBoxStyle = bInRadioButton ? FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>(TEXT("Menu.RadioButton")) : FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>(TEXT("Checkbox"));
289 Возвращает SNew(SButton) .ContentPadding(0.f) .ButtonStyle(FAppStyle::Get(), TEXT("Menu.Button")) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(InItemText) .OnClicked_Lambda([InOnItemClicked]() { InOnItemClicked.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(12.f, 0.f, 12.f, 0.f) [ SNew(SCheckBox) .Style(&CheckBoxStyle) .OnCheckStateChanged_Lambda([InOnItemClicked](const ECheckBoxState InNewState) { InOnItemClicked.ExecuteIfBound(); }) .IsChecked(InIsChecked) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .Text(InItemText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(FMargin(0, 2)) .OnClicked_Lambda([InOnButtonClicked]() { InOnButtonClicked.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(InButtonImage) ] ] ]
```

<a id="sym-322977"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget::__anon256bef940402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 295 · function

```
UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget::__anon256bef940402()
```

Лямбда AST · строки 295–298

```
294 Захват лямбды — [InOnItemClicked]
296 Вызывает InOnItemClicked.ExecuteIfBound()
297 Возвращает FReply::Handled()
```

<a id="sym-322978"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget::__anon256bef940502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 308 · function

```
UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget::__anon256bef940502(const ECheckBoxState InNewState)
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [InOnItemClicked]
309 Вызывает InOnItemClicked.ExecuteIfBound()
```

<a id="sym-322979"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget::__anon256bef940602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 329 · function

```
UE::SequenceNavigator::FNavigationToolFilterMenu::ConstructCustomMenuItemWidget::__anon256bef940602()
```

Лямбда AST · строки 329–332

```
328 Захват лямбды — [InOnButtonClicked]
330 Вызывает InOnButtonClicked.ExecuteIfBound()
331 Возвращает FReply::Handled()
```

<a id="sym-322980"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterCategoryClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 342 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterCategoryClicked(const TSharedRef<FFilterCategory> InMenuCategory)
```

AST · строки 342–353

```
344 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = StaticCastSharedPtr<FNavigationToolFilterBar>(WeakFilterBar.Pin());
345 Если (!FilterBar.IsValid())
347   Завершает вызов без значения
350 Объявляет — const ECheckBoxState CategoryCheckState = GetFilterCategoryCheckedState(InMenuCategory);
351 Объявляет — const bool bIsCategoryEnabled = (CategoryCheckState == ECheckBoxState::Checked);
352 Вызывает FilterBar->ActivateCommonFilters(bIsCategoryEnabled, { InMenuCategory }, {})
```

<a id="sym-322981"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::GetFilterCategoryCheckedState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 355 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolFilterMenu::GetFilterCategoryCheckedState(const TSharedRef<FFilterCategory> InMenuCategory) const
```

AST · строки 355–372

```
357 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
358 Если (!FilterBar.IsValid())
360   Возвращает ECheckBoxState::Unchecked
363 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : FilterBar->GetCommonFilters())
365   Если (Filter->GetCategory() == InMenuCategory && !FilterBar->IsFilterEnabled(Filter))
367     Возвращает ECheckBoxState::Unchecked
371 Возвращает ECheckBoxState::Checked
```

<a id="sym-322982"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 374 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnFilterClicked(const TSharedRef<FNavigationToolFilter> InFilter)
```

AST · строки 374–390

```
376 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
377 Если (!FilterBar.IsValid())
379   Завершает вызов без значения
382 Если (FilterBar->IsFilterEnabled(InFilter))
384   Вызывает FilterBar->SetFilterEnabled(InFilter, false, true)
386 Иначе
388   Вызывает FilterBar->SetFilterActive(InFilter, true, true)
```

<a id="sym-322983"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnCustomTextFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 392 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnCustomTextFilterClicked(const FText InFilterLabel)
```

AST · строки 392–416

```
394 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
395 Если (!FilterBar.IsValid())
397   Завершает вызов без значения
400 Объявляет — const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = FilterBar->FindCustomTextFilterByDisplayName(InFilterLabel.ToString());
401 Если (!CustomTextFilter.IsValid())
403   Завершает вызов без значения
406 Объявляет — const TSharedRef<FNavigationToolFilter_CustomText> CustomTextFilterRef = CustomTextFilter.ToSharedRef();
408 Если (FilterBar->IsFilterEnabled(CustomTextFilterRef))
410   Вызывает FilterBar->SetFilterEnabled(CustomTextFilterRef, false, true)
412 Иначе
414   Вызывает FilterBar->SetFilterActive(CustomTextFilterRef, true, true)
```

<a id="sym-322984"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::GetCustomTextFilerCheckState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 418 · function

```
ECheckBoxState UE::SequenceNavigator::FNavigationToolFilterMenu::GetCustomTextFilerCheckState(const FText InFilterLabel) const
```

AST · строки 418–432

```
420 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
421 Если (!FilterBar.IsValid())
423   Возвращает ECheckBoxState::Unchecked
426 Если (const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = FilterBar->FindCustomTextFilterByDisplayName(InFilterLabel.ToString()))
428   Возвращает FilterBar->IsFilterEnabled(CustomTextFilter.ToSharedRef()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
431 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-322985"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::OnEditCustomTextFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 434 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::OnEditCustomTextFilterClicked(const FText InFilterLabel)
```

AST · строки 434–446

```
436 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
437 Если (!FilterBar.IsValid())
439   Завершает вызов без значения
442 Если (const TSharedPtr<FNavigationToolFilter_CustomText> CustomTextFilter = FilterBar->FindCustomTextFilterByDisplayName(InFilterLabel.ToString()))
444   Вызывает FilterBar->CreateWindow_EditCustomTextFilter(CustomTextFilter)
```

<a id="sym-322986"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::CanResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 448 · function

```
bool UE::SequenceNavigator::FNavigationToolFilterMenu::CanResetFilters() const
```

AST · строки 448–469

```
450 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = StaticCastSharedPtr<FNavigationToolFilterBar>(WeakFilterBar.Pin());
451 Если (!FilterBar.IsValid())
453   Возвращает false
456 Если (FilterBar->AreFiltersMuted())
458   Возвращает true
461 Объявляет — const TArray<TSharedRef<FFilterCategory>> Categories = { FilterBar->GetClassTypeCategory(), FilterBar->GetComponentTypeCategory(), FilterBar->GetMiscCategory() };
466 Объявляет — const TArray<TSharedRef<FNavigationToolFilter>> ClassAndCompFilters = FilterBar->GetCommonFilters(Categories);
468 Возвращает FilterBar->HasEnabledFilter(ClassAndCompFilters) || FilterBar->HasEnabledCustomTextFilters()
```

<a id="sym-322987"></a>

## UE::SequenceNavigator::FNavigationToolFilterMenu::ResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolFilterMenu.cpp, строка 471 · function

```
void UE::SequenceNavigator::FNavigationToolFilterMenu::ResetFilters()
```

AST · строки 471–480

```
473 Объявляет — const TSharedPtr<INavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
474 Если (!FilterBar.IsValid())
476   Завершает вызов без значения
479 Вызывает FilterBar->ResetFilters()
```

<a id="sym-322988"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::GetMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.cpp, строка 19 · function

```
FName UE::SequenceNavigator::FNavigationToolItemContextMenu::GetMenuName()
```

AST · строки 19–23

```
21 Объявляет — static const FName MenuName(TEXT("SequenceNavigator.ItemContextMenu"));
22 Возвращает MenuName
```

<a id="sym-322989"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateMenu(const TSharedRef<FNavigationToolView> & InToolView,const TArray<FNavigationToolViewModelWeakPtr> & InWeakItemList)
```

AST · строки 25–43

```
28 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
30 Объявляет — const FName MenuName = GetMenuName();
32 Если (!ToolMenus->IsMenuRegistered(MenuName))
34   Объявляет — UToolMenu* const ContextMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
35   Вызывает ContextMenu->AddDynamicSection(TEXT("Main"), FNewToolMenuDelegate::CreateStatic(&FNavigationToolItemContextMenu::PopulateMenu))
38 Объявляет — UNavigationToolItemMenuContext* const ContextObject = NewObject<UNavigationToolItemMenuContext>();
39 Вызывает ContextObject->Init(InToolView->GetOwnerTool(), InWeakItemList)
41 Объявляет — FToolMenuContext Context(InToolView->GetBaseCommandList(), nullptr, ContextObject);
42 Возвращает ToolMenus->GenerateWidget(MenuName, Context)
```

<a id="sym-322990"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.cpp, строка 45 · function

```
void UE::SequenceNavigator::FNavigationToolItemContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 45–84

```
47 Если (!InMenu)
49   Завершает вызов без значения
52 Объявляет — UToolMenu& MenuRef = *InMenu;
54 Объявляет — UNavigationToolItemMenuContext* const ItemsContext = MenuRef.FindContext<UNavigationToolItemMenuContext>();
55 Если (!ItemsContext)
57   Завершает вызов без значения
60 Вызывает CreateToolSection(MenuRef)
61 Вызывает CreateGenericSection(MenuRef)
```

<a id="sym-322991"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateGenericSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.cpp, строка 86 · function

```
void UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateGenericSection(UToolMenu & InMenu)
```

AST · строки 86–99

```
87 Пустое тело функции.
```

<a id="sym-322992"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateToolSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.cpp, строка 101 · function

```
void UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateToolSection(UToolMenu & InMenu)
```

AST · строки 101–124

```
103 Объявляет — const FNavigationToolCommands& ToolCommands = FNavigationToolCommands::Get();
105 Объявляет — FToolMenuSection& ToolSection = InMenu.FindOrAddSection(TEXT("ToolActions"), LOCTEXT("ToolActionsHeader", "Sequence Navigator Actions"));
107 Объявляет — FToolMenuEntry& ExpandAllEntry = ToolSection.AddMenuEntry(ToolCommands.ExpandAll);
108 Записывает в ExpandAllEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("TreeArrow_Expanded"))
110 Объявляет — FToolMenuEntry& CollapseAllEntry = ToolSection.AddMenuEntry(ToolCommands.CollapseAll);
111 Записывает в CollapseAllEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("TreeArrow_Collapsed"))
113 Объявляет — FToolMenuEntry& SelectAllChildrenEntry = ToolSection.AddMenuEntry(ToolCommands.SelectAllChildren);
114 Записывает в SelectAllChildrenEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.SelectAllDescendants"))
116 Объявляет — FToolMenuEntry& SelectImmediateChildrenEntry = ToolSection.AddMenuEntry(ToolCommands.SelectImmediateChildren);
117 Записывает в SelectImmediateChildrenEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.SelectImmediateChildren"))
119 Объявляет — FToolMenuEntry& FocusSelectionEntry = ToolSection.AddMenuEntry(ToolCommands.FocusSingleSelection);
120 Записывает в FocusSelectionEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("WorldPartition.FocusSelection"))
122 Объявляет — FToolMenuEntry& FocusInContentBrowserEntry = ToolSection.AddMenuEntry(ToolCommands.FocusInContentBrowser);
123 Записывает в FocusInContentBrowserEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("ContentBrowser.TabIcon"))
```

<a id="sym-322993"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::GetMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.h, строка 21 · prototype

```
FName UE::SequenceNavigator::FNavigationToolItemContextMenu::GetMenuName()
```

[Разбор связанной реализации](symbols-0323.md#sym-322988)

<a id="sym-322994"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateMenu(const TSharedRef<FNavigationToolView> & InToolView,const TArray<FNavigationToolViewModelWeakPtr> & InWeakItemList)
```

[Разбор связанной реализации](symbols-0323.md#sym-322989)

<a id="sym-322995"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::PopulateMenu

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.h, строка 27 · prototype

```
void UE::SequenceNavigator::FNavigationToolItemContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322990)

<a id="sym-322996"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateGenericSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.h, строка 29 · prototype

```
void UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateGenericSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322991)

<a id="sym-322997"></a>

## UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateToolSection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolItemContextMenu.h, строка 30 · prototype

```
void UE::SequenceNavigator::FNavigationToolItemContextMenu::CreateToolSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0323.md#sym-322992)

<a id="sym-322998"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::GetMenuName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 23 · function

```
FName UE::SequenceNavigator::FNavigationToolToolbarMenu::GetMenuName()
```

AST · строки 23–27

```
25 Объявляет — static const FName ToolBarName(TEXT("SequenceNavigator.ToolBar"));
26 Возвращает ToolBarName
```

<a id="sym-322999"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateToolbar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 29 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateToolbar(const TSharedRef<FNavigationToolView> & InToolView)
```

AST · строки 29–57

```
31 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
33 Объявляет — const FName ToolbarName = GetMenuName();
35 Если (!ToolMenus->IsMenuRegistered(ToolbarName))
37   Объявляет — UToolMenu* const ToolBar = ToolMenus->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
38   Записывает в ToolBar->StyleName значение TEXT("StatusBarToolBar")
39   Записывает в ToolBar->bToolBarForceSmallIcons значение true
40   Записывает в ToolBar->bToolBarIsFocusable значение true
41   Записывает в ToolBar->bShouldCloseWindowAfterMenuSelection значение false
42   Вызывает ToolBar->AddDynamicSection(TEXT("Main"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (UNavigationToolViewMenuContext* const Context = InMenu->FindContext<UNavigationToolViewMenuContext>()) { Context->OnPopulateMenu.ExecuteIfBound(InMenu); } }))
51 Объявляет — UNavigationToolViewMenuContext* const ContextObject = NewObject<UNavigationToolViewMenuContext>();
52 Вызывает ContextObject->Init(InToolView)
53 Записывает в ContextObject->OnPopulateMenu значение FOnPopulateNavigationToolViewToolbarMenu::CreateRaw(this, &FNavigationToolToolbarMenu::PopulateToolBar)
55 Объявляет — const FToolMenuContext Context(InToolView->GetBaseCommandList(), nullptr, ContextObject);
56 Возвращает ToolMenus->GenerateWidget(ToolbarName, Context)
```

<a id="sym-323000"></a>

## UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateToolbar::__anona5a350a10102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Menus/NavigationToolToolbarMenu.cpp, строка 43 · function

```
UE::SequenceNavigator::FNavigationToolToolbarMenu::CreateToolbar::__anona5a350a10102(UToolMenu* const InMenu)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — [this]
44 Если (UNavigationToolViewMenuContext* const Context = InMenu->FindContext<UNavigationToolViewMenuContext>())
46   Вызывает Context->OnPopulateMenu.ExecuteIfBound(InMenu)
```

