# Записи 471001–472000

[По модулям](README.md) · [Предыдущий том](symbols-0471.md) · [Следующий том](symbols-0473.md)

<a id="sym-471001"></a>

## FTmvSharedTilePool::GetTotalVisibleTileCount

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 217 · prototype

```
UE_API int32 FTmvSharedTilePool::GetTotalVisibleTileCount() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471348)

Комментарий исходника

```
Sum of per-owner VisibleTiles counts. This is the *true minimum*
capacity needed to never return INDEX_NONE from AllocateSlot at the
current moment - every owner's visible tile must have a slot. Used by
the reader's INDEX_NONE-retry path to size the grow precisely to
demand instead of blindly doubling. Thread-safe via the Cs critical
section.
```

<a id="sym-471002"></a>

## FTmvSharedTilePool::ListRemove

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 261 · prototype

```
void FTmvSharedTilePool::ListRemove(int32 SlotIdx)
```

[Разбор связанной реализации](symbols-0472.md#sym-471332)

Комментарий исходника

```
Intrusive list ops. All callers must hold Cs.
```

<a id="sym-471003"></a>

## FTmvSharedTilePool::ListInsertAtHead_Free

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 262 · prototype

```
void FTmvSharedTilePool::ListInsertAtHead_Free(int32 SlotIdx)
```

[Разбор связанной реализации](symbols-0472.md#sym-471333)

<a id="sym-471004"></a>

## FTmvSharedTilePool::ListInsertAtHead_VisibleLRU

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 263 · prototype

```
void FTmvSharedTilePool::ListInsertAtHead_VisibleLRU(int32 SlotIdx)
```

[Разбор связанной реализации](symbols-0472.md#sym-471334)

<a id="sym-471005"></a>

## FTmvSharedTilePool::ListInsertAtHead_NonVisibleLRU

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 264 · prototype

```
void FTmvSharedTilePool::ListInsertAtHead_NonVisibleLRU(int32 SlotIdx)
```

[Разбор связанной реализации](symbols-0472.md#sym-471335)

<a id="sym-471006"></a>

## FTmvSharedTilePool::MoveToList

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 265 · prototype

```
void FTmvSharedTilePool::MoveToList(int32 SlotIdx,ESlotList NewList)
```

[Разбор связанной реализации](symbols-0472.md#sym-471336)

<a id="sym-471007"></a>

## FTmvSharedTilePool::PickFreeOrEvictableSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 268 · prototype

```
int32 FTmvSharedTilePool::PickFreeOrEvictableSlot()
```

[Разбор связанной реализации](symbols-0472.md#sym-471337)

Комментарий исходника

```
Returns INDEX_NONE if neither a free slot nor an evictable non-visible
slot is available (caller will trigger grow).
```

<a id="sym-471008"></a>

## FTmvSharedTilePool::EnqueueInitialAllocation_GameOrDecodeThread

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 276 · prototype

```
void FTmvSharedTilePool::EnqueueInitialAllocation_GameOrDecodeThread(int32 InCapacity,SIZE_T InAllocSize)
```

[Разбор связанной реализации](symbols-0472.md#sym-471340)

Комментарий исходника

```
Async initial allocation: enqueues the render command, returns
immediately. On render thread the command sets the RHI refs and
flips bGpuReady to true. Must be called by the manager AFTER the
pool is owned by a TSharedPtr (AsWeak asserts otherwise).
```

<a id="sym-471009"></a>

## FTmvSharedTilePool::BeginInitialAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 281 · function

```
void FTmvSharedTilePool::BeginInitialAllocation()
```

AST · строки 281–287

```
283 Если (Capacity > 0 && AllocatedBufferSize > 0)
285   Вызывает EnqueueInitialAllocation_GameOrDecodeThread(Capacity, AllocatedBufferSize)
```

<a id="sym-471010"></a>

## FTmvSharedTilePoolManager::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 359 · prototype

```
UE_API FTmvSharedTilePoolManager & FTmvSharedTilePoolManager::Get()
```

[Разбор связанной реализации](symbols-0472.md#sym-471355)

<a id="sym-471011"></a>

## FTmvSharedTilePoolManager::GetOrCreatePool

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 361 · prototype

```
UE_API TSharedPtr<FTmvSharedTilePool,ESPMode::ThreadSafe> FTmvSharedTilePoolManager::GetOrCreatePool(const FTmvMediaFrameMipInfo & InMipInfo,int32 InitialCapacity)
```

[Разбор связанной реализации](symbols-0472.md#sym-471356)

<a id="sym-471012"></a>

## FTmvSharedTilePoolManager::ReleaseOwner

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 371 · prototype

```
UE_API void FTmvSharedTilePoolManager::ReleaseOwner(const TSharedPtr<FTmvSharedTilePool,ESPMode::ThreadSafe> & InPool,FTmvSharedTilePool::FOwnerHandle InOwner)
```

[Разбор связанной реализации](symbols-0472.md#sym-471357)

Комментарий исходника

```
Unregister an owner from its pool and, if that was the pool's last owner,
drop the pool from the manager so its GPU buffers are freed now rather than
lingering for the whole process. Re-opening a clip of the same format
recreates the pool on demand. Callers should release their own TSharedPtr
to the pool after this returns (the structured buffer does so when it is
destroyed) so the final reference goes away and ~FTmvSharedTilePool runs.
```

<a id="sym-471013"></a>

## FTmvSharedTilePoolManager::ReleaseAll

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTilePool.h, строка 373 · prototype

```
UE_API void FTmvSharedTilePoolManager::ReleaseAll()
```

[Разбор связанной реализации](symbols-0472.md#sym-471358)

<a id="sym-471014"></a>

## FTmvSharedTileSession::FTmvSharedTileSession

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTileSession.h, строка 43 · prototype

```
FTmvSharedTileSession::FTmvSharedTileSession(FTmvMediaFrameMipBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-0472.md#sym-471360)

<a id="sym-471015"></a>

## FTmvSharedTileSession::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTileSession.h, строка 46 · prototype

```
void FTmvSharedTileSession::EnsureCapacityFor(int32 InVisibleCount)
```

[Разбор связанной реализации](symbols-0472.md#sym-471361)

Комментарий исходника

```
Grow the buffer to hold at least InVisibleCount slots if it is currently short.
```

<a id="sym-471016"></a>

## FTmvSharedTileSession::PublishVisibility

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTileSession.h, строка 54 · prototype

```
void FTmvSharedTileSession::PublishVisibility(const TSet<FIntPoint> & InVisibleSet)
```

[Разбор связанной реализации](symbols-0472.md#sym-471362)

Комментарий исходника

```
Shared mode: publish this owner's visible set for cross-owner eviction
protection and clear the local TileToSlot mirror (the pool may have
evicted slots since last frame; ResolveSlot re-resolves them). No-op in
local mode.
```

<a id="sym-471017"></a>

## FTmvSharedTileSession::ResolveSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvSharedTileSession.h, строка 61 · prototype

```
FSlotResolution FTmvSharedTileSession::ResolveSlot(FIntPoint InTile,const TSet<FIntPoint> & InVisibleSet)
```

[Разбор связанной реализации](symbols-0472.md#sym-471363)

Комментарий исходника

```
Resolve a slot for InTile: returns its existing slot if resident (mirroring
it locally in shared mode), otherwise allocates; on exhaustion runs a
bounded grow-and-retry. See FSlotResolution::Result for the three outcomes.
```

<a id="sym-471018"></a>

## FTmvTileDescriptorBuilder::BuildNaturalIndex

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvTileDescriptorBuilder.h, строка 29 · prototype

```
void FTmvTileDescriptorBuilder::BuildNaturalIndex(const FTmvMediaFrameMipInfo & InMipInfo,TArray<FTmvMediaShaderTileDesc> & OutDescs)
```

[Разбор связанной реализации](symbols-0472.md#sym-471366)

Комментарий исходника

```
Non-virtualized tiled mip: the tile at natural index (Y*NumTilesX + X)
lives at byte base TileBytes*Idx. Sizes OutDescs to the tile count, zeroes
it, then fills every tile. For a virtualized mip the descriptors instead
come from the residency map post-decode (slots don't track tile coords),
so OutDescs is only sized+zeroed here. No-op when the mip has no tiles.
```

<a id="sym-471019"></a>

## FTmvTileDescriptorBuilder::BuildFromResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/SampleConverter/TmvTileDescriptorBuilder.h, строка 38 · prototype

```
void FTmvTileDescriptorBuilder::BuildFromResidency(const FTmvMediaFrameMipInfo & InMipInfo,const FTmvMediaTileResidency & InResidency,TArray<FTmvMediaShaderTileDesc> & OutDescs)
```

[Разбор связанной реализации](symbols-0472.md#sym-471367)

Комментарий исходника

```
Virtualized tiled mip: each resident tile (X,Y) lives at byte base
TileBytes*Slot per the residency map; non-resident tiles stay zeroed so
they trip the shader's "no tile here" sentinel. Reuses the existing
OutDescs allocation when the tile count is unchanged (only re-zeroing it),
otherwise resizes. No-op when the mip has no tiles.
```

<a id="sym-471020"></a>

## UE::TmvMedia::IsSharedTilePoolEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/TmvMediaTuningCVars.h, строка 14 · prototype

```
bool UE::TmvMedia::IsSharedTilePoolEnabled()
```

[Разбор связанной реализации](symbols-0472.md#sym-471204)

Комментарий исходника

```
True when r.TmvMedia.UseSharedTilePool routes virtualized buffers through the global shared pool.
```

<a id="sym-471021"></a>

## UE::TmvMedia::IsSparseOutputMipEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/TmvMediaTuningCVars.h, строка 26 · prototype

```
bool UE::TmvMedia::IsSparseOutputMipEnabled()
```

[Разбор связанной реализации](symbols-0472.md#sym-471205)

Комментарий исходника

```
True when r.TmvMedia.SparseOutputMip is on. Primary switch for sparse output residency.
```

<a id="sym-471022"></a>

## UE::TmvMedia::GetSparseOutputMipMinBytesMB

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/TmvMediaTuningCVars.h, строка 34 · prototype

```
int32 UE::TmvMedia::GetSparseOutputMipMinBytesMB()
```

[Разбор связанной реализации](symbols-0472.md#sym-471206)

Комментарий исходника

```
Per-mip byte-threshold for sparse eligibility. A mip is sparse-managed
when mip_bytes >= GetSparseOutputMipMinBytesMB() * 1 MB. Default 128 MB
so an HD-plate output texture skips the sparse path (all mips below
threshold) while a 16K plate puts mips 0..3 in the sparse set.
```

<a id="sym-471023"></a>

## UE::TmvMedia::GetSparseOutputMipBudgetMB

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/TmvMediaTuningCVars.h, строка 44 · prototype

```
int32 UE::TmvMedia::GetSparseOutputMipBudgetMB()
```

[Разбор связанной реализации](symbols-0472.md#sym-471207)

Комментарий исходника

```
Hard ceiling on heap-pool size across all sparse output mips. When a
fresh allocation would push the pool past this, the backend force-steals
the oldest-LRU owned chunk regardless of hysteresis (safety valve). In
normal operation the pool sits at peak concurrent demand, well below
the budget; the budget only matters under pathological pressure or
when intentionally tightened for testing. Default 2048 MB.
```

<a id="sym-471024"></a>

## UE::TmvMedia::GetSparseOutputMipHysteresisSeconds

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/TmvMediaTuningCVars.h, строка 54 · prototype

```
int32 UE::TmvMedia::GetSparseOutputMipHysteresisSeconds()
```

[Разбор связанной реализации](symbols-0472.md#sym-471208)

Комментарий исходника

```
Minimum wall-clock age of an owned chunk before it becomes eligible to
be stolen by another texture's commit. Prevents ping-pong thrash on
rapid camera cuts; no decommit ever fires at this threshold (memory is
only released at UnregisterOutput). Independent of frame rate.
Default 2 (seconds) - long enough to ride out rapid camera cuts
without re-committing, short enough to release VRAM promptly.
```

<a id="sym-471025"></a>

## UE::TmvMedia::GetSparseOutputMipDebugForceFloor

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/TmvMediaTuningCVars.h, строка 63 · prototype

```
int32 UE::TmvMedia::GetSparseOutputMipDebugForceFloor()
```

[Разбор связанной реализации](symbols-0472.md#sym-471209)

Комментарий исходника

```
Debug: pin the target floor for all sparse output textures. -1
(default) means "follow Viewports". 0 means "always commit mip 0 too";
a positive N means "never commit mips finer than N." Used to A/B
what the residency tradeoff looks like without depending on camera
motion.
```

<a id="sym-471026"></a>

## UTmvMediaContainerTranscodeMuxer::UTmvMediaContainerTranscodeMuxer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 30 · prototype

```
UTmvMediaContainerTranscodeMuxer::UTmvMediaContainerTranscodeMuxer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471445)

<a id="sym-471027"></a>

## UTmvMediaContainerTranscodeMuxer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 33 · prototype

```
UE_API bool UTmvMediaContainerTranscodeMuxer::Start(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471446)

Комментарий исходника

```
~Begin UTmvMediaTranscodeStage
```

<a id="sym-471028"></a>

## UTmvMediaContainerTranscodeMuxer::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 34 · prototype

```
UE_API void UTmvMediaContainerTranscodeMuxer::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471447)

<a id="sym-471029"></a>

## UTmvMediaContainerTranscodeMuxer::OpenStream

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 38 · prototype

```
UE_API int32 UTmvMediaContainerTranscodeMuxer::OpenStream(UTmvMediaTranscodeJob * InParentJob,const FString & InStreamName,const FString & InExtension)
```

[Разбор связанной реализации](symbols-0472.md#sym-471448)

Комментарий исходника

```
~Begin UTmvMediaTranscodeMuxer
```

<a id="sym-471030"></a>

## UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 39 · prototype

```
UE_API void UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit(UTmvMediaTranscodeJob * InParentJob,int32 InStreamId,const FTmvMediaFrameTimeInfo & TimeInfo,TSharedPtr<TArray64<uint8>> && InAccessUnit)
```

[Разбор связанной реализации](symbols-0472.md#sym-471450)

<a id="sym-471031"></a>

## UTmvMediaContainerTranscodeMuxer::SetStreamTrackConfig

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 52 · prototype

```
UE_API void UTmvMediaContainerTranscodeMuxer::SetStreamTrackConfig(int32 InStreamId,const FTmvMediaMuxerTrackConfig & InTrackConfig)
```

[Разбор связанной реализации](symbols-0472.md#sym-471449)

Комментарий исходника

```
Set the track configuration for a stream opened with OpenStream.
Must be called before the first ReceiveAccessUnit for this stream.
@param InStreamId Stream index returned by OpenStream.
@param InTrackConfig Track configuration for the container.
```

<a id="sym-471032"></a>

## UTmvMediaContainerTranscodeMuxer::FlushPendingRequests

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaContainerTranscodeMuxer.h, строка 63 · prototype

```
void UTmvMediaContainerTranscodeMuxer::FlushPendingRequests()
```

[Разбор связанной реализации](symbols-0472.md#sym-471453)

Комментарий исходника

```
Try to fulfill pending muxer requests from the buffer.
```

<a id="sym-471033"></a>

## UTmvMediaFileSequenceFrameProducer::UTmvMediaFileSequenceFrameProducer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceFrameProducer.h, строка 17 · prototype

```
UTmvMediaFileSequenceFrameProducer::UTmvMediaFileSequenceFrameProducer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471456)

<a id="sym-471034"></a>

## UTmvMediaFileSequenceFrameProducer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceFrameProducer.h, строка 20 · prototype

```
bool UTmvMediaFileSequenceFrameProducer::Start(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471457)

Комментарий исходника

```
~ Begin UTmvMediaTranscodeStage
```

<a id="sym-471035"></a>

## UTmvMediaFileSequenceFrameProducer::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceFrameProducer.h, строка 21 · prototype

```
void UTmvMediaFileSequenceFrameProducer::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471459)

<a id="sym-471036"></a>

## UTmvMediaFileSequenceFrameProducer::ProcessAllImages

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceFrameProducer.h, строка 26 · prototype

```
void UTmvMediaFileSequenceFrameProducer::ProcessAllImages(UTmvMediaTranscodeJob * InParentJob,const FString & InSequencePath)
```

[Разбор связанной реализации](symbols-0472.md#sym-471460)

Комментарий исходника

```
Main loop of the frame producer.
```

<a id="sym-471037"></a>

## UTmvMediaFileSequenceFrameProducer::ProcessImage

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceFrameProducer.h, строка 29 · prototype

```
bool UTmvMediaFileSequenceFrameProducer::ProcessImage(UTmvMediaTranscodeJob * InParentJob,const FString & InImagePath,int32 InFirstFrameIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471464)

Комментарий исходника

```
Process one image.
```

<a id="sym-471038"></a>

## UTmvMediaFileSequenceFrameProducer::IsCancelled

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceFrameProducer.h, строка 32 · prototype

```
bool UTmvMediaFileSequenceFrameProducer::IsCancelled(const UTmvMediaTranscodeJob * InParentJob) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471463)

Комментарий исходника

```
Returns true if the job is cancelled.
```

<a id="sym-471039"></a>

## UTmvMediaFileSequenceTranscodeMuxer::OpenStream

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceTranscodeMuxer.h, строка 20 · prototype

```
UE_API int32 UTmvMediaFileSequenceTranscodeMuxer::OpenStream(UTmvMediaTranscodeJob * InParentJob,const FString & InStreamName,const FString & InExtension)
```

[Разбор связанной реализации](symbols-0472.md#sym-471465)

<a id="sym-471040"></a>

## UTmvMediaFileSequenceTranscodeMuxer::ReceiveAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaFileSequenceTranscodeMuxer.h, строка 22 · prototype

```
UE_API void UTmvMediaFileSequenceTranscodeMuxer::ReceiveAccessUnit(UTmvMediaTranscodeJob * InParentJob,int32 InStreamId,const FTmvMediaFrameTimeInfo & TimeInfo,TSharedPtr<TArray64<uint8>> && InAccessUnit)
```

[Разбор связанной реализации](symbols-0472.md#sym-471466)

<a id="sym-471041"></a>

## UTmvMediaPlayerFrameProducer::UTmvMediaPlayerFrameProducer

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 35 · prototype

```
UTmvMediaPlayerFrameProducer::UTmvMediaPlayerFrameProducer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471528)

<a id="sym-471042"></a>

## UTmvMediaPlayerFrameProducer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 38 · prototype

```
bool UTmvMediaPlayerFrameProducer::Start(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471529)

Комментарий исходника

```
~ Begin UTmvMediaTranscodeStage
```

<a id="sym-471043"></a>

## UTmvMediaPlayerFrameProducer::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 39 · prototype

```
void UTmvMediaPlayerFrameProducer::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471531)

<a id="sym-471044"></a>

## UTmvMediaPlayerFrameProducer::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 40 · prototype

```
void UTmvMediaPlayerFrameProducer::Tick(UTmvMediaTranscodeJob * InParentJob,const FTmvMediaTranscodeJobTime & InTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471532)

<a id="sym-471045"></a>

## UTmvMediaPlayerFrameProducer::HandlePlaying

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 45 · prototype

```
void UTmvMediaPlayerFrameProducer::HandlePlaying(UTmvMediaTranscodeJob * InParentJob,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471536)

Комментарий исходника

```
Sub-Tick function that handles the "playing" state.
```

<a id="sym-471046"></a>

## UTmvMediaPlayerFrameProducer::TryApplyMemoryAwareConcurrencyLimit

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 55 · prototype

```
void UTmvMediaPlayerFrameProducer::TryApplyMemoryAwareConcurrencyLimit()
```

[Разбор связанной реализации](symbols-0472.md#sym-471535)

Комментарий исходника

```
Caps MaxProcessingFrames to what memory can hold, from the per-frame readback footprint. No-op
until the resource reports a size (after the first frame renders), and applied only once.

Deliberately one-shot. Free memory has the in-flight frames subtracted from it, so re-measuring
once the job is running reads its own footprint back as external pressure and ratchets the
ceiling down. See the comment on the definition.
```

<a id="sym-471047"></a>

## UTmvMediaPlayerFrameProducer::TryFailOnInsufficientMemory

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 65 · prototype

```
bool UTmvMediaPlayerFrameProducer::TryFailOnInsufficientMemory(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471534)

Комментарий исходника

```
Fails the job if the render thread refused a frame readback for lack of memory. Polled every
tick, though the flag behind it can only be set when the per-frame footprint changes - the first
frame, or a resolution/format change - so this catches a frame that never fit, not pressure that
arrives later. Failing is the only safe response: refusing the readback drops that frame from the
output, and the play head has already advanced past it by this point.
@return true if the job was failed.
```

<a id="sym-471048"></a>

## UTmvMediaPlayerFrameProducer::Close

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 68 · prototype

```
void UTmvMediaPlayerFrameProducer::Close(const UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471537)

Комментарий исходника

```
CLose the player and associated resources.
```

<a id="sym-471049"></a>

## UTmvMediaPlayerFrameProducer::TryUpdateMediaInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 71 · prototype

```
void UTmvMediaPlayerFrameProducer::TryUpdateMediaInfo()
```

[Разбор связанной реализации](symbols-0472.md#sym-471539)

Комментарий исходника

```
Queries playback range, frame rate, frame duration, from the player if available.
```

<a id="sym-471050"></a>

## UTmvMediaPlayerFrameProducer::TryUpdatePlaybackRange

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 74 · prototype

```
void UTmvMediaPlayerFrameProducer::TryUpdatePlaybackRange()
```

[Разбор связанной реализации](symbols-0472.md#sym-471540)

Комментарий исходника

```
Queries the player for the playback range, if it is available, will update local value.
```

<a id="sym-471051"></a>

## UTmvMediaPlayerFrameProducer::TryUpdateFrameDuration

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 77 · prototype

```
void UTmvMediaPlayerFrameProducer::TryUpdateFrameDuration()
```

[Разбор связанной реализации](symbols-0472.md#sym-471541)

Комментарий исходника

```
Queries the player for the frame duration, if it is available, will update local value.
```

<a id="sym-471052"></a>

## UTmvMediaPlayerFrameProducer::OnMediaClosed

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 81 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaClosed()
```

[Разбор связанной реализации](symbols-0472.md#sym-471543)

Комментарий исходника

```
Internal MediaPlayer's OnMediaClosed callback function.
```

<a id="sym-471053"></a>

## UTmvMediaPlayerFrameProducer::OnMediaOpened

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 85 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaOpened(FString InURL)
```

[Разбор связанной реализации](symbols-0472.md#sym-471544)

Комментарий исходника

```
Internal MediaPlayer's OnMediaOpened callback function.
```

<a id="sym-471054"></a>

## UTmvMediaPlayerFrameProducer::OnMediaOpenFailed

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 89 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaOpenFailed(FString InURL)
```

[Разбор связанной реализации](symbols-0472.md#sym-471545)

Комментарий исходника

```
Internal MediaPlayer's OnMediaOpenFailed callback function.
```

<a id="sym-471055"></a>

## UTmvMediaPlayerFrameProducer::OnMediaEndReached

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 93 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaEndReached()
```

[Разбор связанной реализации](symbols-0472.md#sym-471546)

Комментарий исходника

```
Internal MediaPlayer's OnEndReached callback function.
```

<a id="sym-471056"></a>

## UTmvMediaPlayerFrameProducer::OnMediaResumed

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 97 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaResumed()
```

[Разбор связанной реализации](symbols-0472.md#sym-471547)

Комментарий исходника

```
Internal MediaPlayer's OnPlaybackResumed callback function.
```

<a id="sym-471057"></a>

## UTmvMediaPlayerFrameProducer::OnMediaSuspended

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 101 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaSuspended()
```

[Разбор связанной реализации](symbols-0472.md#sym-471548)

Комментарий исходника

```
Internal MediaPlayer's OnPlaybackSuspended callback function.
```

<a id="sym-471058"></a>

## UTmvMediaPlayerFrameProducer::OnMediaSeekCompleted

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 105 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaSeekCompleted()
```

[Разбор связанной реализации](symbols-0472.md#sym-471549)

Комментарий исходника

```
Internal MediaPlayer's OnSeekCompleted callback function.
```

<a id="sym-471059"></a>

## UTmvMediaPlayerFrameProducer::OnMediaTrackChanged

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 109 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaTrackChanged()
```

[Разбор связанной реализации](symbols-0472.md#sym-471550)

Комментарий исходника

```
Internal MediaPlayer's OnTracksChanged callback function.
```

<a id="sym-471060"></a>

## UTmvMediaPlayerFrameProducer::OnMediaBuffering

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 113 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaBuffering()
```

[Разбор связанной реализации](symbols-0472.md#sym-471551)

Комментарий исходника

```
Internal MediaPlayer's OnBufferingStart callback function.
```

<a id="sym-471061"></a>

## UTmvMediaPlayerFrameProducer::OnMediaBufferingCompleted

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 117 · prototype

```
void UTmvMediaPlayerFrameProducer::OnMediaBufferingCompleted()
```

[Разбор связанной реализации](symbols-0472.md#sym-471552)

Комментарий исходника

```
Internal MediaPlayer's OnBufferingCompleted callback function.
```

<a id="sym-471062"></a>

## UTmvMediaPlayerFrameProducer::HandleMediaPlayerEvent

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaPlayerFrameProducer.h, строка 125 · prototype

```
void UTmvMediaPlayerFrameProducer::HandleMediaPlayerEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0472.md#sym-471553)

Комментарий исходника

```
Handler for the player's low-level event multicast (FOnMediaEvent). Unlike the UFUNCTION
OnMediaOpened, this fires early enough during media open processing that a Seek issued
here lands before any auto-emitted first sample. Mirrors the seek-on-open pattern used by
FMovieSceneMediaData::HandleMediaPlayerEvent.
```

<a id="sym-471063"></a>

## UTmvMediaTestFrameEncoder::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTestFrameEncoder.h, строка 19 · prototype

```
bool UTmvMediaTestFrameEncoder::Start(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471596)

Комментарий исходника

```
~ Begin UTmvMediaTranscodeStage
```

<a id="sym-471064"></a>

## UTmvMediaTestFrameEncoder::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTestFrameEncoder.h, строка 23 · prototype

```
void UTmvMediaTestFrameEncoder::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

[Разбор связанной реализации](symbols-0472.md#sym-471597)

Комментарий исходника

```
~ Begin UTmvMediaFrameEncoder
```

<a id="sym-471065"></a>

## UTmvMediaTmvFrameEncoder::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTmvFrameEncoder.h, строка 22 · prototype

```
bool UTmvMediaTmvFrameEncoder::Start(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471610)

Комментарий исходника

```
~ Begin UTmvMediaTranscodeStage
```

<a id="sym-471066"></a>

## UTmvMediaTmvFrameEncoder::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTmvFrameEncoder.h, строка 23 · prototype

```
void UTmvMediaTmvFrameEncoder::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471611)

<a id="sym-471067"></a>

## UTmvMediaTmvFrameEncoder::SetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTmvFrameEncoder.h, строка 27 · prototype

```
void UTmvMediaTmvFrameEncoder::SetEncoderOptions(const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

[Разбор связанной реализации](symbols-0472.md#sym-471612)

Комментарий исходника

```
~ Begin UTmvMediaFrameEncoder
```

<a id="sym-471068"></a>

## UTmvMediaTmvFrameEncoder::GetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTmvFrameEncoder.h, строка 28 · prototype

```
const FTmvMediaEncoderOptions * UTmvMediaTmvFrameEncoder::GetEncoderOptions() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471613)

<a id="sym-471069"></a>

## UTmvMediaTmvFrameEncoder::RequestMipInfos

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTmvFrameEncoder.h, строка 29 · prototype

```
bool UTmvMediaTmvFrameEncoder::RequestMipInfos(UTmvMediaTranscodeJob * InParentJob,const FTmvMediaFrameTimeInfo & InSourceTimeInfo,const FTmvMediaFrameMipInfo & InSourceMipInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471614)

<a id="sym-471070"></a>

## UTmvMediaTmvFrameEncoder::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTmvFrameEncoder.h, строка 30 · prototype

```
void UTmvMediaTmvFrameEncoder::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

[Разбор связанной реализации](symbols-0472.md#sym-471615)

<a id="sym-471071"></a>

## UE::TmvMedia::TranscodeSerialization::SerializeTranscodeJobSettingsToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTranscodeSerialization.h, строка 19 · prototype

```
UE_API bool UE::TmvMedia::TranscodeSerialization::SerializeTranscodeJobSettingsToJson(FArchive & InArchive,const FTmvMediaTranscodeJobSettings * InJobSettings,const TInstancedStruct<FTmvMediaEncoderOptions> & InEncoderOptions)
```

[Разбор связанной реализации](symbols-0472.md#sym-471714)

Комментарий исходника

```
Serialize the given job settings and options to the given archive in json format.
```

<a id="sym-471072"></a>

## UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeJobSettingsFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTranscodeSerialization.h, строка 25 · prototype

```
UE_API bool UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeJobSettingsFromJson(FArchive & InArchive,FTmvMediaTranscodeJobSettings * OutJobSettings,TInstancedStruct<FTmvMediaEncoderOptions> & OutEncoderOptions)
```

[Разбор связанной реализации](symbols-0472.md#sym-471715)

Комментарий исходника

```
Deserialize the given job settings and options from the given archive in json format.
```

<a id="sym-471073"></a>

## UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTranscodeSerialization.h, строка 31 · prototype

```
UE_API bool UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListToJson(FArchive & InArchive,const UTmvMediaTranscodeList & InTranscodeList)
```

[Разбор связанной реализации](symbols-0472.md#sym-471716)

Комментарий исходника

```
Serialize the given transcode list to the given archive in json format.
```

<a id="sym-471074"></a>

## UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTranscodeSerialization.h, строка 36 · prototype

```
UE_API bool UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListFromJson(FArchive & InArchive,UTmvMediaTranscodeList & OutTranscodeList)
```

[Разбор связанной реализации](symbols-0472.md#sym-471717)

Комментарий исходника

```
Deserialize the given transcode list from the given archive in json format.
```

<a id="sym-471075"></a>

## UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListItemsToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTranscodeSerialization.h, строка 41 · prototype

```
UE_API bool UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListItemsToJson(FArchive & InArchive,const TArray<FTmvMediaTranscodeListItem> & InTranscodeListItems)
```

[Разбор связанной реализации](symbols-0472.md#sym-471718)

Комментарий исходника

```
Serialize the given transcode list items to the given archive in json format.
```

<a id="sym-471076"></a>

## UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListItemsFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Transcoder/TmvMediaTranscodeSerialization.h, строка 46 · prototype

```
UE_API bool UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListItemsFromJson(FArchive & InArchive,TArray<FTmvMediaTranscodeListItem> & OutTranscodeListItems)
```

[Разбор связанной реализации](symbols-0472.md#sym-471719)

Комментарий исходника

```
Deserialize the given transcode list items from the given archive in json format.
```

<a id="sym-471077"></a>

## UE::TmvMedia::FrameUtils::GetYuvOffset

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 24 · prototype

```
UE_API FVector UE::TmvMedia::FrameUtils::GetYuvOffset(ETmvMediaFrameComponentType InType,ETmvMediaFrameColorMatrixRange InColorMatrixRange,uint8 InBitDepth)
```

[Разбор связанной реализации](symbols-0472.md#sym-471722)

Комментарий исходника

```
Returns the YUV offset to apply in YUV <-> RGB conversion.
@param InType Component type (float, int)
@param InColorMatrixRange Matrix coefficient range (full, limited)
@param InBitDepth Component bit depth
```

<a id="sym-471078"></a>

## UE::TmvMedia::FrameUtils::GetRgbToYuvMatrix

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 31 · prototype

```
UE_API FMatrix UE::TmvMedia::FrameUtils::GetRgbToYuvMatrix(ETmvMediaFrameColorMatrix InColorMatrix,ETmvMediaFrameColorMatrixRange InColorMatrixRange)
```

[Разбор связанной реализации](symbols-0472.md#sym-471723)

Комментарий исходника

```
Returns the RGB to YUV conversion matrix (without the YUV offset). Only 3x3 sub-matrix is populated.
@param InColorMatrix Specify Yuv matrix
@param InColorMatrixRange Specify coefficient range
```

<a id="sym-471079"></a>

## UE::TmvMedia::FrameUtils::GetYuvToRgbMatrix

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 38 · prototype

```
UE_API FMatrix UE::TmvMedia::FrameUtils::GetYuvToRgbMatrix(ETmvMediaFrameColorMatrix InColorMatrix,ETmvMediaFrameColorMatrixRange InColorMatrixRange)
```

[Разбор связанной реализации](symbols-0472.md#sym-471724)

Комментарий исходника

```
Returns the YUV to RGB conversion matrix (without the YUV offset). Only 3x3 sub-matrix is populated.
@param InColorMatrix Specify Yuv matrix
@param InColorMatrixRange Specify coefficient range
```

<a id="sym-471080"></a>

## UE::TmvMedia::FrameUtils::PopulateImageInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 47 · prototype

```
UE_API bool UE::TmvMedia::FrameUtils::PopulateImageInfo(const FTmvMediaFrameMipInfo & InMipInfo,FImageInfo & OutImageInfo,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471725)

Комментарий исходника

```
Utility function to populate an FImageInfo from the FrameMipInfo if the format allows, i.e. single plane packed format.
@param InMipInfo Source frame mip info.
@param OutImageInfo Populated image info.
@param OutError Optional string populated with the specific reason for the incompatibility.
@return true if the format is supported by FImage, false otherwise.
```

<a id="sym-471081"></a>

## UE::TmvMedia::FrameUtils::PopulateMipInfoFromImageInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 55 · prototype

```
UE_API void UE::TmvMedia::FrameUtils::PopulateMipInfoFromImageInfo(int32 InMipLevel,const FImageInfo & InImageInfo,FTmvMediaFrameMipInfo & OutMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471727)

Комментарий исходника

```
Utility function to populate a FrameMipInfo from an ImageInfo.
@param InMipLevel Mip level corresponding to this frame mip buffer
@param InImageInfo Source image info
@param OutMipInfo  Populated FrameMipInfo
```

<a id="sym-471082"></a>

## UE::TmvMedia::FrameUtils::GetPlanePixelFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 64 · prototype

```
UE_API EPixelFormat UE::TmvMedia::FrameUtils::GetPlanePixelFormat(const FTmvMediaFramePlaneInfo & InPlaneInfo,bool bInNormalized)
```

[Разбор связанной реализации](symbols-0472.md#sym-471731)

Комментарий исходника

```
Get the packed pixel format exactly matching the plane's memory layout.
Mostly support 1, 2 and 4 component(s) packed formats. Mainly validated against DXGI formats.
@param InPlaneInfo Plane configuration
@param bInNormalized In case of an integer format indicate if the format should be normalized or not.
@return Request pixel format if supported, PF_Unknown if not.
```

<a id="sym-471083"></a>

## UE::TmvMedia::FrameUtils::WriteMipBufferToFile

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 75 · prototype

```
UE_API bool UE::TmvMedia::FrameUtils::WriteMipBufferToFile(const FString & InFilepath,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

[Разбор связанной реализации](symbols-0472.md#sym-471732)

Комментарий исходника

```
Helper function to save mip buffers to file for inspection.
The file format to use is internally determined depending on the mip buffer memory layout and
color model.

@param InFilepath Destination file path, excluding extension.
@param InMipBuffer Mip Buffer to save.
@return true if operation succeeded.
```

<a id="sym-471084"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteHeader

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 82 · prototype

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteHeader(IFileHandle & InArchive,const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471739)

Комментарий исходника

```
Write Y4M header to the given archive.
```

<a id="sym-471085"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteFrameHeader

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 85 · prototype

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteFrameHeader(IFileHandle & InArchive)
```

[Разбор связанной реализации](symbols-0472.md#sym-471740)

Комментарий исходника

```
Write the Y4M frame header (marker) to the given archive.
```

<a id="sym-471086"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteFrameBody

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 88 · prototype

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteFrameBody(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

[Разбор связанной реализации](symbols-0472.md#sym-471741)

Комментарий исходника

```
Write the Y4M frame body to the given archive.
```

<a id="sym-471087"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteFrame

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 91 · prototype

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteFrame(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

[Разбор связанной реализации](symbols-0472.md#sym-471742)

Комментарий исходника

```
Write the Y4M frame (frame header + frame body) to the given archive.
```

<a id="sym-471088"></a>

## UE::TmvMedia::FrameUtils::Y4M::IsWriteFrameSupported

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 94 · prototype

```
bool UE::TmvMedia::FrameUtils::Y4M::IsWriteFrameSupported(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471743)

Комментарий исходника

```
Returns true if the given frame format is supported by Y4M writer.
```

<a id="sym-471089"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrame

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 105 · prototype

```
bool UE::TmvMedia::FrameUtils::Pfm::WriteFrame(IFileHandle & InArchive,const FImageView & InImageView)
```

[Разбор связанной реализации](symbols-0472.md#sym-471746)

Комментарий исходника

```
Write the frame to the given archive in PFM (portable float map) format.
@param InArchive file archive to write to.
@param InImageView image view to write.
```

<a id="sym-471090"></a>

## UE::TmvMedia::FrameUtils::Pfm::IsWriteFrameSupported

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 114 · prototype

```
bool UE::TmvMedia::FrameUtils::Pfm::IsWriteFrameSupported(const FTmvMediaFrameMipInfo & MipInfo,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471750)

Комментарий исходника

```
Validate if the WriteFrame supports the given mip buffer format.
@param MipInfo mip buffer format to validate.
@param OutError Optional string populated with specific reason why format is not supported.
@return true if the format is supported.
@see WriteFrame
```

<a id="sym-471091"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrame

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaFrameUtils.h, строка 125 · prototype

```
bool UE::TmvMedia::FrameUtils::Pfm::WriteFrame(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471751)

Комментарий исходника

```
Write the frame to the given archive in PFM (portable float map) format.
This function is extremely slow, use only for troubleshooting color conversions.

@param InArchive file archive to write to.
@param InMipBuffer Mip buffer to write.
@param OutError Optional parameter to be populated with an error message if the format is not supported.
@remark Not all possible formats are supported, only the ones that convert trivially to rgb float16 or float32.
```

<a id="sym-471092"></a>

## UE::TmvMedia::PathUtils::EnsureStartWithDotSlash

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaPathUtils.h, строка 21 · prototype

```
UE_API FString UE::TmvMedia::PathUtils::EnsureStartWithDotSlash(const FString & InPath)
```

[Разбор связанной реализации](symbols-0472.md#sym-471782)

Комментарий исходника

```
Utility function to ensure the path is starting with a "./".
This is the format of the img/file media source use for internal relative paths.
```

<a id="sym-471093"></a>

## UE::TmvMedia::PathUtils::GetDirectoryFullPath

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaPathUtils.h, строка 30 · prototype

```
UE_API FString UE::TmvMedia::PathUtils::GetDirectoryFullPath(const FString & InSanitizedPath)
```

[Разбор связанной реализации](symbols-0472.md#sym-471783)

Комментарий исходника

```
Utility function to extract the full directory path from a given sanitized file or directory path.
This function will work reliably for existing paths, otherwise, it will fall back to FPaths::GetPath.
@remark Relative paths are assumed to be relative to the project directory, unless using explicit tokens.

@param InSanitizedPath Can be a file or directory path in the sanitized format.
```

<a id="sym-471094"></a>

## UE::TmvMedia::PathUtils::GetSanitizedPath

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaPathUtils.h, строка 42 · prototype

```
UE_API FString UE::TmvMedia::PathUtils::GetSanitizedPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0472.md#sym-471784)

Комментарий исходника

```
Utility function to convert a given path (file or directory) to a sanitized version
according to the tmv media supported paths format:
- relative path under project folder (will start with ./)
- absolute path if outside of project folder.
- support path tokens, i.e. supported tokens will remain.

@param InPath Input path, can be a file or folder.
@return Sanitized path (file or folder).
```

<a id="sym-471095"></a>

## UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaPathUtils.h, строка 51 · prototype

```
UE_API FString UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(const FString & InSanitizedPath)
```

[Разбор связанной реализации](symbols-0472.md#sym-471785)

Комментарий исходника

```
Utility function to convert the given path (file or directory, relative or absolute) to
a full path. This is intended to be the inverse operation of GetSanitizedPath().

@param InSanitizedPath Path to convert to absolute, can be a directory or file, relative or absolute. Also support path tokens.
@return Absolute path
```

<a id="sym-471096"></a>

## UE::TmvMedia::PathUtils::MakeFrameFilename

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaPathUtils.h, строка 62 · prototype

```
UE_API FString UE::TmvMedia::PathUtils::MakeFrameFilename(const FString & InBaseName,int32 InFrameIndex,int32 InZeroPadFrameNumbers,const FString & InExtension)
```

[Разбор связанной реализации](symbols-0472.md#sym-471786)

Комментарий исходника

```
Utility function to make a filename from a given base name, possibly including tokens.

@param InBaseName Base name to use, may contain token {frame_number} (only token supported for now) 
@param InFrameIndex Frame index (or frame number) of the frame.
@param InZeroPadFrameNumbers Number of zeros to pad the frame number with.
@param InExtension file extension to append.
@return formatted filename with frame index and extension appended.
```

<a id="sym-471097"></a>

## UE::TmvMedia::PathUtils::GetMediaSourceMediaFullPath

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaPathUtils.h, строка 69 · prototype

```
UE_API FString UE::TmvMedia::PathUtils::GetMediaSourceMediaFullPath(const UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0472.md#sym-471787)

Комментарий исходника

```
Utility function to retrieve the path that a media source is pointing to.
@param InMediaSource Media source
@return cleaned up path to an existing file or folder, or empty string if not supported by the media source.
```

<a id="sym-471098"></a>

## UE::TmvMedia::SerializationUtils::DeserializeFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaSerializationUtils.h, строка 20 · prototype

```
UE_API bool UE::TmvMedia::SerializationUtils::DeserializeFromJson(const TSharedRef<FJsonObject> & InJsonObject,const UStruct * InStruct,void * InNativeObject,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0472.md#sym-471793)

Комментарий исходника

```
Utility function to deserialize a struct object from json which supports InstancedStruct fields.
```

<a id="sym-471099"></a>

## UE::TmvMedia::SerializationUtils::SerializeToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaSerializationUtils.h, строка 29 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::TmvMedia::SerializationUtils::SerializeToJson(const UStruct * InStruct,const void * InObject)
```

[Разбор связанной реализации](symbols-0472.md#sym-471792)

Комментарий исходника

```
Utility function to serialize a struct object to json which supports InstancedStruct fields.
```

<a id="sym-471100"></a>

## UE::TmvMedia::SerializationUtils::BytesToString

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaSerializationUtils.h, строка 32 · prototype

```
UE_API FString UE::TmvMedia::SerializationUtils::BytesToString(const TArray<uint8> & InValueAsBytes)
```

[Разбор связанной реализации](symbols-0472.md#sym-471794)

Комментарий исходника

```
Converts a serialized value stored as raw bytes into a string.
```

<a id="sym-471101"></a>

## UE::TmvMedia::SerializationUtils::ValueToConstBytesView

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaSerializationUtils.h, строка 35 · function

```
TArrayView<const uint8> UE::TmvMedia::SerializationUtils::ValueToConstBytesView(const FString & InValueAsString)
```

AST · строки 35–39

```
38 Возвращает TArrayView<const uint8>(reinterpret_cast<const uint8*>(*InValueAsString), InValueAsString.Len() * sizeof(TCHAR))
```

<a id="sym-471102"></a>

## UE::TmvMedia::TimeUtils::GetFrameRate

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaTimeUtils.h, строка 12 · function

```
FFrameRate UE::TmvMedia::TimeUtils::GetFrameRate(const double InFrameRate)
```

AST · строки 12–20

```
15 Если (FMath::Fractional(InFrameRate) > UE_KINDA_SMALL_NUMBER)
17   Возвращает FFrameRate(FMath::CeilToInt(InFrameRate) * 1000, 1001)
19 Возвращает FFrameRate(InFrameRate, 1)
```

<a id="sym-471103"></a>

## UE::TmvMedia::TimeUtils::ComputeFrameRateFromDuration

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaTimeUtils.h, строка 29 · function

```
FFrameRate UE::TmvMedia::TimeUtils::ComputeFrameRateFromDuration(const double InDurationInSeconds,const FFrameRate & InDefaultFrameRate)
```

AST · строки 29–36

```
31 Если (InDurationInSeconds > UE_DOUBLE_SMALL_NUMBER)
33   Возвращает GetFrameRate(1.0/InDurationInSeconds)
35 Возвращает InDefaultFrameRate
```

<a id="sym-471104"></a>

## UE::TmvMedia::TimeUtils::ComputeFrameRateFromDuration

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaTimeUtils.h, строка 46 · function

```
FFrameRate UE::TmvMedia::TimeUtils::ComputeFrameRateFromDuration(const FTimespan & InIntervalDuration,const FFrameRate & InDefaultFrameRate)
```

AST · строки 46–49

```
48 Возвращает ComputeFrameRateFromDuration(InIntervalDuration.GetTotalSeconds(), InDefaultFrameRate)
```

<a id="sym-471105"></a>

## UE::TmvMedia::TimeUtils::GetOrComputeFrameRate

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaTimeUtils.h, строка 57 · function

```
FFrameRate UE::TmvMedia::TimeUtils::GetOrComputeFrameRate(const FFrameRate & InMediaFrameRate,const FTimespan & InSampleDuration)
```

AST · строки 57–64

```
59 Если (InMediaFrameRate.IsValid())
61   Возвращает InMediaFrameRate
63 Возвращает ComputeFrameRateFromDuration(InSampleDuration.GetTotalSeconds(), FFrameRate(0,0))
```

<a id="sym-471106"></a>

## UE::TmvMedia::TimeUtils::RoundToFrameIndex

Plugins/Media/TmvMedia/Source/TmvMedia/Internal/Utils/TmvMediaTimeUtils.h, строка 74 · function

```
int32 UE::TmvMedia::TimeUtils::RoundToFrameIndex(const FFrameRate & InFrameRate,double InSeconds)
```

AST · строки 74–77

```
76 Возвращает InFrameRate.AsFrameTime(InSeconds).RoundToFrame().Value
```

<a id="sym-471107"></a>

## UE::TmvMedia::SplitPropertyPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 34 · function

```
bool UE::TmvMedia::SplitPropertyPath(FStringView InPath,FStringView & OutHead,FStringView & OutTail)
```

AST · строки 34–48

```
36 Цикл — for (int32 Index = 0; Index < InPath.Len(); ++Index)
38   Если (InPath[Index] == TEXT('.') || InPath[Index] == TEXT('/'))
40     Записывает в OutHead значение InPath.Left(Index)
41     Записывает в OutTail значение InPath.RightChop(Index + 1)
42     Возвращает true
45 Записывает в OutHead значение InPath
46 Записывает в OutTail значение FStringView()
47 Возвращает false
```

<a id="sym-471108"></a>

## UE::TmvMedia::ApplyParamPathToProperty

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 68 · function

```
EApplyParamResult UE::TmvMedia::ApplyParamPathToProperty(const UScriptStruct * InStructType,void * InStructData,FStringView InPath,const FString & InValue)
```

AST · строки 68–128

```
70 Если (!InStructType || !InStructData || InPath.IsEmpty())
72   Возвращает EApplyParamResult::NotFound
75 Объявляет — FStringView Head;
76 Объявляет — FStringView Tail;
77 Объявляет — const bool bHasNested = SplitPropertyPath(InPath, Head, Tail);
79 Объявляет — FProperty* Property = InStructType->FindPropertyByName(FName(Head));
80 Если (!Property)
82   Возвращает EApplyParamResult::NotFound
85 Объявляет — void* PropertyData = Property->ContainerPtrToValuePtr<void>(InStructData);
88 Если (bHasNested)
90   Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Property);
91   Если (!StructProp)
93     Возвращает EApplyParamResult::NotFound
95   Возвращает ApplyParamPathToProperty(StructProp->Struct, PropertyData, Tail, InValue)
99 Если (FStructProperty* StructProp = CastField<FStructProperty>(Property); StructProp && !InValue.StartsWith(TEXT("(")))
101   Объявляет — static const FName FilePathStructName(TEXT("FilePath"));
102   Объявляет — static const FName DirectoryPathStructName(TEXT("DirectoryPath"));
103   Объявляет — const FName StructName = StructProp->Struct->GetFName();
104   Объявляет — const FName InnerFieldName = (StructName == FilePathStructName) ? FName(TEXT("FilePath")) : (StructName == DirectoryPathStructName) ? FName(TEXT("Path")) : NAME_None;
109   Если (!InnerFieldName.IsNone())
111     Если (FProperty* InnerProp = StructProp->Struct->FindPropertyByName(InnerFieldName))
113       Объявляет — void* InnerData = InnerProp->ContainerPtrToValuePtr<void>(PropertyData);
114       Объявляет — FOutputDeviceNull NullOutput;
115       Если (InnerProp->ImportText_Direct(*InValue, InnerData, nullptr, PPF_None, &NullOutput) != nullptr)
117         Возвращает EApplyParamResult::Success
124 Объявляет — FOutputDeviceNull NullOutput;
125 Возвращает Property->ImportText_Direct(*InValue, PropertyData, nullptr, PPF_None, &NullOutput) != nullptr ? EApplyParamResult::Success : EApplyParamResult::ImportFailed
```

<a id="sym-471109"></a>

## UE::TmvMedia::ApplyParamsToStructProperties

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 143 · function

```
FApplyParamsStats UE::TmvMedia::ApplyParamsToStructProperties(const TMap<FString,FString> & InParams,const UScriptStruct * InStructType,void * InStructData)
```

AST · строки 143–169

```
145 Объявляет — FApplyParamsStats Stats;
146 Если (!InStructType || !InStructData)
148   Возвращает Stats
151 Перебор — for (const TPair<FString, FString>& Param : InParams)
153   Выбор ветви — switch (ApplyParamPathToProperty(InStructType, InStructData, Param.Key, Param.Value))
155     Ветка EApplyParamResult::Success
156       Вызывает UE_LOGF(LogTmvMedia, Log, "Applied CLI property %ls.%ls = \"%ls\"", *InStructType->GetName(), *Param.Key, *Param.Value)
157       Операция — ++Stats.NumSet
158       Выходит из ближайшего цикла или switch — break;
159     Ветка EApplyParamResult::ImportFailed
160       Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to import value \"%ls\" for property %ls.%ls.", *Param.Value, *InStructType->GetName(), *Param.Key)
161       Операция — ++Stats.NumImportFailed
162       Выходит из ближайшего цикла или switch — break;
163     Ветка EApplyParamResult::NotFound
165       Выходит из ближайшего цикла или switch — break;
168 Возвращает Stats
```

<a id="sym-471110"></a>

## UE::TmvMedia::FCommandLineArguments::FCommandLineArguments

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 177 · function

```
UE::TmvMedia::FCommandLineArguments::FCommandLineArguments(const FString & InParameters)
```

Передаёт управление UCommandlet::ParseCommandLine с аргументами *InParameters, Tokens, Switches, Params. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает UCommandlet::ParseCommandLine(*InParameters, Tokens, Switches, Params)
```

<a id="sym-471111"></a>

## UE::TmvMedia::FindEncoderFactoryByNameOrSubstring

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 184 · function

```
TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> UE::TmvMedia::FindEncoderFactoryByNameOrSubstring(ITmvMediaModule & InModule,const FString & InNameOrSubstring)
```

AST · строки 184–231

```
187 Если (TSharedPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe> Exact = InModule.FindEncoderFactory(FName(*InNameOrSubstring)))
189   Возвращает Exact
193 Объявляет — TArray<TWeakPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe>> Factories;
194 Вызывает InModule.GetEncoderFactories(Factories)
196 Объявляет — TArray<TSharedPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe>> Matches;
197 Перебор — for (const TWeakPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe>& FactoryWeak : Factories)
199   Если (TSharedPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe> Factory = FactoryWeak.Pin())
201     Если (Factory->GetName().ToString().Contains(InNameOrSubstring, ESearchCase::IgnoreCase))
203       Вызывает Matches.Add(Factory)
208 Если (Matches.Num() == 1)
211   Вызывает UE_LOGF(LogTmvMedia, Display, "Encoder \"%ls\" resolved to \"%ls\" via substring match.", *InNameOrSubstring, *Matches[0]->GetName().ToString())
213   Возвращает Matches[0]
216 Если (Matches.IsEmpty())
218   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't find an encoder factory matching \"%ls\".", *InNameOrSubstring)
220 Иначе
222   Объявляет — TArray<FString> MatchNames;
223   Вызывает MatchNames.Reserve(Matches.Num())
224   Перебор — for (const TSharedPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe>& Factory : Matches)
226     Вызывает MatchNames.Add(Factory->GetName().ToString())
228   Вызывает UE_LOGF(LogTmvMedia, Error, "Ambiguous encoder name \"%ls\": matches [%ls]. Please disambiguate.", *InNameOrSubstring, *FString::Join(MatchNames, TEXT(", ")))
230 Возвращает nullptr
```

<a id="sym-471112"></a>

## UE::TmvMedia::GetDefaultEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 239 · function

```
bool UE::TmvMedia::GetDefaultEncoderOptions(const FString & InEncoderName,TInstancedStruct<FTmvMediaEncoderOptions> & OutEncoderOptions)
```

AST · строки 239–262

```
241 Объявляет — ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get();
242 Если (!TmvMediaModule)
244   Вызывает UE_LOGF(LogTmvMedia, Error, "TmvMediaModule Pointer is null.")
245   Возвращает false
248 Объявляет — TSharedPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe> EncoderFactory = FindEncoderFactoryByNameOrSubstring(*TmvMediaModule, InEncoderName);
249 Если (!EncoderFactory)
251   Возвращает false
254 Вызывает EncoderFactory->GetEncoderOptions(OutEncoderOptions)
255 Если (!OutEncoderOptions.IsValid())
257   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't get encoder options from factory \"%ls\".", *EncoderFactory->GetName().ToString())
258   Возвращает false
260 Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Job Default Encoder Options \"%ls\" selected.", *EncoderFactory->GetName().ToString())
261 Возвращает true
```

<a id="sym-471113"></a>

## UE::TmvMedia::LoadJobListFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 265 · function

```
bool UE::TmvMedia::LoadJobListFromJson(const FString & InPath,UTmvMediaTranscodeList & OutList)
```

AST · строки 265–283

```
267 Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InPath));
268 Если (!FileReader)
270   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to open job list file \"%ls\".", *InPath)
271   Возвращает false
274 Объявляет — using namespace UE::TmvMedia::TranscodeSerialization;
275 Если (!DeserializeTranscodeListFromJson(*FileReader, OutList))
277   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to deserialize job list from \"%ls\".", *InPath)
278   Возвращает false
281 Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Job List loaded from \"%ls\".", *InPath)
282 Возвращает true
```

<a id="sym-471114"></a>

## UE::TmvMedia::LoadJobItemFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 286 · function

```
bool UE::TmvMedia::LoadJobItemFromJson(const FString & InPath,UTmvMediaTranscodeList & OutList)
```

AST · строки 286–315

```
288 Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InPath));
289 Если (!FileReader)
291   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to open job item file \"%ls\".", *InPath)
292   Возвращает false
295 Объявляет — using namespace UE::TmvMedia::TranscodeSerialization;
296 Объявляет — FTmvMediaTranscodeJobSettings JobSettings;
297 Объявляет — TInstancedStruct<FTmvMediaEncoderOptions> EncoderOptions;
299 Если (!DeserializeTranscodeJobSettingsFromJson(*FileReader, &JobSettings, EncoderOptions))
301   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to deserialize job item from \"%ls\".", *InPath)
302   Возвращает false
305 Вызывает OutList.InsertItemAt(0)
306 Если (FTmvMediaTranscodeListItem* Item = OutList.GetItemMutable(0))
308   Записывает в Item->Name значение FPaths::GetBaseFilename(InPath)
309   Записывает в Item->Settings значение MoveTemp(JobSettings)
310   Записывает в Item->EncoderOptions значение MoveTemp(EncoderOptions)
313 Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Job Item loaded from \"%ls\".", *InPath)
314 Возвращает true
```

<a id="sym-471115"></a>

## UE::TmvMedia::BuildJobItemFromCommandLine

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 318 · function

```
bool UE::TmvMedia::BuildJobItemFromCommandLine(const TMap<FString,FString> & InParams,UTmvMediaTranscodeList & OutList)
```

AST · строки 318–390

```
320 Объявляет — static const FString EncoderParam = TEXT("Encoder");
321 Объявляет — static const FString JobNameParam = TEXT("JobName");
323 Объявляет — const FString* EncoderValue = InParams.Find(EncoderParam);
324 Если (!EncoderValue)
326   Вызывает UE_LOGF(LogTmvMedia, Error, "Required parameter: \"%ls\" not specified.", *EncoderParam)
327   Возвращает false
331 Объявляет — TInstancedStruct<FTmvMediaEncoderOptions> EncoderOptions;
332 Если (!GetDefaultEncoderOptions(*EncoderValue, EncoderOptions))
334   Вызывает UE_LOGF(LogTmvMedia, Error, "Specified Encoder: \"%ls\" not found.", *(*EncoderValue))
335   Возвращает false
339 Объявляет — FTmvMediaTranscodeJobSettings JobSettings;
340 Объявляет — const FApplyParamsStats SettingsStats = ApplyParamsToStructProperties(InParams, FTmvMediaTranscodeJobSettings::StaticStruct(), &JobSettings);
343 Если (JobSettings.OutputFormat == ETmvMediaTranscodeOutputFormat::Container && JobSettings.Muxer.Name.IsNone())
345   Объявляет — static const FName DefaultContainerMuxerName(TEXT("Tmv"));
346   Записывает в JobSettings.Muxer.Name значение DefaultContainerMuxerName
350 Объявляет — FApplyParamsStats EncoderStats;
351 Если (const UScriptStruct* EncoderStruct = EncoderOptions.GetScriptStruct())
353   Записывает в EncoderStats значение ApplyParamsToStructProperties(InParams, EncoderStruct, EncoderOptions.GetMutableMemory())
358 Если (const int32 NumImportFailed = SettingsStats.NumImportFailed + EncoderStats.NumImportFailed; NumImportFailed > 0)
360   Вызывает UE_LOGF(LogTmvMedia, Error, "Refusing to build job from command line: %d parameter value(s) failed to import.", NumImportFailed)
361   Возвращает false
364 Вызывает OutList.InsertItemAt(0)
365 Объявляет — FTmvMediaTranscodeListItem* Item = OutList.GetItemMutable(0);
366 Если (!Item)
368   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to insert new job item in the transcode list.")
369   Возвращает false
372 Если (const FString* JobNameValue = InParams.Find(JobNameParam))
374   Записывает в Item->Name значение *JobNameValue
376 Иначе
378   Записывает в Item->Name значение TEXT("CommandLineJob")
380 Записывает в Item->Settings значение MoveTemp(JobSettings)
381 Записывает в Item->EncoderOptions значение MoveTemp(EncoderOptions)
383 Объявляет — FString ValidationError;
384 Если (!UTmvMediaTranscodeList::ValidateJobItem(*Item, &ValidationError))
386   Вызывает UE_LOGF(LogTmvMedia, Error, "Job item \"%ls\" is not configured to run:\n%ls", *Item->Name, *ValidationError)
387   Возвращает false
389 Возвращает true
```

<a id="sym-471116"></a>

## UE::TmvMedia::BuildTranscodeList

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 393 · function

```
bool UE::TmvMedia::BuildTranscodeList(const FCommandLineArguments & InArgs,UTmvMediaTranscodeList & OutList)
```

AST · строки 393–409

```
395 Объявляет — static const FString JobListParam = TEXT("JobList");
396 Объявляет — static const FString JobItemParam = TEXT("JobItem");
398 Если (const FString* JobListPath = InArgs.Params.Find(JobListParam))
400   Возвращает LoadJobListFromJson(*JobListPath, OutList)
403 Если (const FString* JobItemPath = InArgs.Params.Find(JobItemParam))
405   Возвращает LoadJobItemFromJson(*JobItemPath, OutList)
408 Возвращает BuildJobItemFromCommandLine(InArgs.Params, OutList)
```

<a id="sym-471117"></a>

## UTmvMediaTranscodeCommandlet::UTmvMediaTranscodeCommandlet

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 412 · function

```
UTmvMediaTranscodeCommandlet::UTmvMediaTranscodeCommandlet()
```

AST · строки 412–449

```
415 Записывает в HelpDescription значение TEXT("Execute one or more TmvMedia transcode jobs from a json list, a json item, or command line parameters.")
416 Записывает в HelpUsage значение TEXT("UnrealEditor.exe <Project.uproject> -run=TmvMediaTranscode -AllowCommandletRendering (-JobList=<path> | -JobItem=<path> | -Encoder=<name> [-<Property>=<Value> ...])")
418 Вызывает HelpParamNames.Add(TEXT("JobList"))
419 Вызывает HelpParamDescriptions.Add(TEXT("Path to a json file containing a serialized UTmvMediaTranscodeList (Using Tmv Transcoder UI). All items in the list are executed sequentially. Mutually exclusive with -JobItem and the command line job mode."))
421 Вызывает HelpParamNames.Add(TEXT("JobItem"))
422 Вызывает HelpParamDescriptions.Add(TEXT("Path to a json file containing a single serialized job item (settings + encoder options, using Tmv Transcoder UI, export job item). The item is wrapped in a one-item list and executed. Mutually exclusive with -JobList and the command line job mode."))
424 Вызывает HelpParamNames.Add(TEXT("Encoder"))
425 Вызывает HelpParamDescriptions.Add(TEXT("[Command line mode] Name or unique case-insensitive substring of a registered encoder factory (e.g. \"apv\", \"exr\"). Used to resolve the default encoder options. Required in command line mode."))
427 Вызывает HelpParamNames.Add(TEXT("JobName"))
428 Вызывает HelpParamDescriptions.Add(TEXT("[Command line mode] Optional display name assigned to the created job item. Defaults to \"CommandLineJob\"."))
430 Вызывает HelpParamNames.Add(TEXT("JobTimeoutSeconds"))
431 Вызывает HelpParamDescriptions.Add(TEXT("Optional per-job wall-clock timeout in seconds. When exceeded the job is cancelled and the runner proceeds to the next item. A non-zero value is required to enable the watchdog; 0 (default) disables it."))
433 Вызывает HelpParamNames.Add(TEXT("Debug"))
434 Вызывает HelpParamDescriptions.Add(TEXT("Raise the verbosity of selected media log categories (LogMediaAssets, LogMediaUtils) to VeryVerbose to aid debugging."))
436 Вызывает HelpParamNames.Add(TEXT("LoadModule"))
437 Вызывает HelpParamDescriptions.Add(TEXT("Comma-separated list of extra modules to load before executing the job (e.g. -LoadModule=\"Foo,Bar\"). Useful for pulling in additional encoder/muxer plugins that are not part of the default commandlet module set."))
439 Вызывает HelpParamNames.Add(TEXT("<Property>"))
440 Вызывает HelpParamDescriptions.Add(TEXT("[Command line mode] Any switch matching a property name of FTmvMediaTranscodeJobSettings or of the selected encoder options struct is imported via property reflection (e.g. -InputPath=<path>, -OutputPath=<path>, -OutputFormat=Container, -bUseMediaPlayer=false). Nested sub-fields are accessed with dot or slash notation (e.g. -Muxer.Name=Tmv, -StartTimecodeOverride.Hours=1). FFilePath and FDirectoryPath accept a bare string as a convenience."))
443 Записывает в IsClient значение false
444 Записывает в IsServer значение false
446 Записывает в LogToConsole значение true
447 Записывает в ShowErrorCount значение true
448 Записывает в ShowProgress значение true
```

<a id="sym-471118"></a>

## UTmvMediaTranscodeCommandlet::Main

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 454 · function

```
int32 UTmvMediaTranscodeCommandlet::Main(const FString & InParams)
```

AST · строки 454–686

```
456 Если (IsEngineExitRequested())
458   Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Commandlet: Engine exit requested.")
459   Возвращает 0
462 Объявляет — const UE::TmvMedia::FCommandLineArguments Arguments(InParams);
464 Если (Arguments.Switches.Contains(TEXT("help")) || Arguments.Switches.Contains(TEXT("?")))
466   Вызывает PrintUsage()
467   Возвращает 0
472 Записывает в PRIVATE_GAllowCommandletRendering значение true
480 Объявляет — auto LoadModuleOrWarn = [](const TCHAR* InModuleName) { if (!FModuleManager::Get().LoadModule(InModuleName)) { UE_LOGF(LogTmvMedia, Warning, "Transcode Commandlet: Failed to load required module \"%ls\".", InModuleName); } };
489 Вызывает LoadModuleOrWarn(TEXT("ElectraBase"))
490 Вызывает LoadModuleOrWarn(TEXT("ElectraSamples"))
493 Вызывает LoadModuleOrWarn(TEXT("ElectraDecoders"))
494 Вызывает LoadModuleOrWarn(TEXT("ElectraCodecFactory"))
500 Вызывает LoadModuleOrWarn(TEXT("ElectraPlayerRuntime"))
501 Вызывает LoadModuleOrWarn(TEXT("ElectraPlayerPlugin"))
502 Вызывает LoadModuleOrWarn(TEXT("ElectraPlayerFactory"))
503 Вызывает LoadModuleOrWarn(TEXT("ElectraProtron"))
504 Вызывает LoadModuleOrWarn(TEXT("ElectraProtronFactory"))
507 Вызывает LoadModuleOrWarn(TEXT("TmvMedia"))
508 Вызывает LoadModuleOrWarn(TEXT("ApvMedia"))
509 Вызывает LoadModuleOrWarn(TEXT("TmvMediaMp4Utils"))
512 Вызывает LoadModuleOrWarn(TEXT("ImgMedia"))
513 Вызывает LoadModuleOrWarn(TEXT("ImgMediaFactory"))
514 Вызывает LoadModuleOrWarn(TEXT("OpenExrWrapper"))
518 Если (const FString* ExtraModulesValue = Arguments.Params.Find(TEXT("LoadModule")))
520   Объявляет — TArray<FString> ExtraModules;
521   Вызывает ExtraModulesValue->ParseIntoArray(ExtraModules, TEXT(","), /*InCullEmpty*/ true)
522   Перебор — for (FString& ModuleName : ExtraModules)
524     Вызывает ModuleName.TrimStartAndEndInline()
525     Если (ModuleName.IsEmpty())
527       Переходит к следующей итерации — continue;
529     Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Commandlet: Loading extra module \"%ls\".", *ModuleName)
530     Если (!FModuleManager::Get().LoadModule(FName(*ModuleName)))
532       Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Commandlet: Failed to load module \"%ls\".", *ModuleName)
537 Если (IsEngineExitRequested())
539   Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Commandlet: Engine exit requested.")
540   Возвращает 0
543 Если (Arguments.Switches.Contains(TEXT("Debug")))
545   Если (GEngine)
547     Вызывает GEngine->Exec(nullptr, TEXT("log LogMediaAssets VeryVerbose"))
548     Вызывает GEngine->Exec(nullptr, TEXT("log LogMediaUtils VeryVerbose"))
550   Иначе
552     Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Commandlet: GEngine is null; -Debug verbosity overrides will not be applied.")
556 Ветка препроцессора — #if !UE_SERVER // not sure why this is compiled out on server.
557   Объявляет — static const FName MediaModuleName("Media");
558   Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>(MediaModuleName);
559   Если (MediaModule != nullptr)
561     Вызывает MediaModule->SetTimeSource(MakeShareable(new FAppMediaTimeSource))
563   Ветка препроцессора — #else
564     Объявляет — IMediaModule* MediaModule = nullptr;
567 Объявляет — using namespace UE::TmvMedia;
570 Объявляет — TStrongObjectPtr<UTmvMediaTranscodeList> TranscodeList(NewObject<UTmvMediaTranscodeList>(GetTransientPackage(), NAME_None));
571 Если (!BuildTranscodeList(Arguments, *TranscodeList))
573   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Commandlet: Failed to build job list.")
574   Возвращает 1
577 Если (TranscodeList->GetNumItems() == 0)
579   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Commandlet: No job items to execute.")
580   Возвращает 1
583 Объявляет — ITmvMediaTranscodeJobRunner* Runner = ITmvMediaTranscodeJobRunner::Get();
584 Если (!Runner)
586   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Commandlet: Job runner is unavailable.")
587   Возвращает 1
591 Объявляет — FTmvMediaTranscodeJobRunOptions RunOptions;
592 Если (const FString* TimeoutValue = Arguments.Params.Find(TEXT("JobTimeoutSeconds")))
594   Записывает в RunOptions.TimeoutSeconds значение FCString::Atod(**TimeoutValue)
595   Если (RunOptions.TimeoutSeconds > 0.0)
597     Вызывает UE_LOGF(LogTmvMedia, Display, "Transcode Commandlet: per-job timeout set to %.1fs.", RunOptions.TimeoutSeconds)
601 Цикл — for (int32 Index = 0; Index < TranscodeList->GetNumItems(); ++Index)
603   Объявляет — const FTmvMediaTranscodeListItem& Item = TranscodeList->GetItem(Index);
604   Объявляет — UTmvMediaTranscodeJob* NewJob = FTmvMediaTranscodeJobBuilder(Item).Build();
605   Если (!NewJob)
607     Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Commandlet: Failed to build job from item \"%ls\".", *Item.Name)
608     Переходит к следующей итерации — continue;
610   Вызывает Runner->EnqueueJob(NewJob, RunOptions)
614 Если (!Runner->HasActiveOrPendingJobs())
616   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Commandlet: No jobs successfully started - exiting.")
617   Возвращает 1
620 Вызывает UE_LOGF(LogTmvMedia, Log, "Transcode Commandlet: %d job(s) enqueued.", TranscodeList->GetNumItems())
626 Объявляет — const FDelegateHandle OnAllDoneHandle = Runner->GetOnAllJobsFinished().AddLambda([]() { UE_LOGF(LogTmvMedia, Display, "Transcode Job Runner: All jobs done - exiting."); RequestEngineExit(TEXT("TmvMediaTranscodeCommandlet: All jobs done.")); });
632 Записывает в GIsRunning значение true
636 Записывает в GIsClient значение true
638 Объявляет — double LastTime = FPlatformTime::Seconds();
641 Объявляет — constexpr float IdealFrameRate = 120.0;
642 Объявляет — constexpr float IdealFrameTime = 1.0f / IdealFrameRate;
645 Цикл с условием — while (GIsRunning && !IsEngineExitRequested())
647   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
648   Объявляет — const double DeltaTime = CurrentTime - LastTime;
650   Если (MediaModule != nullptr)
652     Вызывает MediaModule->TickPreEngine()
655   Вызывает FApp::SetDeltaTime(DeltaTime)
656   Если (GEngine)
658     Вызывает GEngine->UpdateTimeAndHandleMaxTickRate()
661   Вызывает CommandletHelpers::TickEngine(nullptr, DeltaTime)
664   Вызывает IncrementalPurgeGarbage(true, FMath::Max<float>(0.002f, IdealFrameTime - (FPlatformTime::Seconds() - LastTime)))
666   Если (MediaModule != nullptr)
668     Вызывает MediaModule->TickPostEngine()
669     Вызывает MediaModule->TickPostRender()
672   Вызывает FCoreDelegates::OnEndFrame.Broadcast()
675   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, IdealFrameTime - (FPlatformTime::Seconds() - LastTime)))
677   Записывает в LastTime значение CurrentTime
680 Записывает в GIsRunning значение false
681 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
683 Вызывает Runner->GetOnAllJobsFinished().Remove(OnAllDoneHandle)
685 Возвращает GWarn->GetNumErrors() == 0 ? 0 : 1
```

<a id="sym-471119"></a>

## UTmvMediaTranscodeCommandlet::Main::__anon00a7eb100102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 481 · function

```
UTmvMediaTranscodeCommandlet::Main::__anon00a7eb100102(const TCHAR* InModuleName)
```

Лямбда AST · строки 481–486

```
480 Захват лямбды — []
482 Если (!FModuleManager::Get().LoadModule(InModuleName))
484   Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Commandlet: Failed to load required module \"%ls\".", InModuleName)
```

<a id="sym-471120"></a>

## UTmvMediaTranscodeCommandlet::Main::__anon00a7eb100202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 627 · function

```
UTmvMediaTranscodeCommandlet::Main::__anon00a7eb100202()
```

Лямбда AST · строки 627–630

```
626 Захват лямбды — []
628 Вызывает UE_LOGF(LogTmvMedia, Display, "Transcode Job Runner: All jobs done - exiting.")
629 Вызывает RequestEngineExit(TEXT("TmvMediaTranscodeCommandlet: All jobs done."))
```

<a id="sym-471121"></a>

## UTmvMediaTranscodeCommandlet::PrintUsage

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.cpp, строка 688 · function

```
void UTmvMediaTranscodeCommandlet::PrintUsage() const
```

AST · строки 688–697

```
690 Вызывает UE_LOGF(LogTmvMedia, Display, "%ls", *HelpDescription)
691 Вызывает UE_LOGF(LogTmvMedia, Display, "%ls", *HelpUsage)
692 Объявляет — const int32 NumOptions = HelpParamNames.Num();
693 Цикл — for (int32 Idx = 0; Idx < NumOptions; ++Idx)
695   Вызывает UE_LOGF(LogTmvMedia, Display, "-%ls\t%ls", *HelpParamNames[Idx], *HelpParamDescriptions[Idx])
```

<a id="sym-471122"></a>

## UTmvMediaTranscodeCommandlet::UTmvMediaTranscodeCommandlet

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.h, строка 46 · prototype

```
UTmvMediaTranscodeCommandlet::UTmvMediaTranscodeCommandlet()
```

[Разбор связанной реализации](symbols-0472.md#sym-471117)

Комментарий исходника

```
Default Constructor
```

<a id="sym-471123"></a>

## UTmvMediaTranscodeCommandlet::Main

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.h, строка 49 · prototype

```
int32 UTmvMediaTranscodeCommandlet::Main(const FString & InParams)
```

[Разбор связанной реализации](symbols-0472.md#sym-471118)

Комментарий исходника

```
~ Begin UCommandlet
```

<a id="sym-471124"></a>

## UTmvMediaTranscodeCommandlet::PrintUsage

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Commandlets/TmvMediaTranscodeCommandlet.h, строка 53 · prototype

```
void UTmvMediaTranscodeCommandlet::PrintUsage() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471121)

<a id="sym-471125"></a>

## __anona8de9c490111::FTmvSparseOutputBackendD3D12AutoRegister::FTmvSparseOutputBackendD3D12AutoRegister

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 18 · function

```
__anona8de9c490111::FTmvSparseOutputBackendD3D12AutoRegister::FTmvSparseOutputBackendD3D12AutoRegister()
```

AST · строки 18–23

```
20 Вызывает FTmvSparseOutputBackendFactory::Get()->RegisterBackendForRhi( ERHIInterfaceType::D3D12, &FTmvSparseOutputBackendD3D12::CreateInstance)
```

<a id="sym-471126"></a>

## FTmvSparseOutputBackendD3D12::CreateInstance

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 39 · function

```
TSharedPtr<FTmvSparseOutputBackend,ESPMode::ThreadSafe> FTmvSparseOutputBackendD3D12::CreateInstance()
```

AST · строки 39–42

```
41 Возвращает MakeShared<FTmvSparseOutputBackendD3D12, ESPMode::ThreadSafe>()
```

<a id="sym-471127"></a>

## FTmvSparseOutputBackendD3D12::FTmvSparseOutputBackendD3D12

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 44 · prototype

```
FTmvSparseOutputBackendD3D12::FTmvSparseOutputBackendD3D12()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471128"></a>

## FTmvSparseOutputBackendD3D12::~FTmvSparseOutputBackendD3D12

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 45 · prototype

```
FTmvSparseOutputBackendD3D12::~FTmvSparseOutputBackendD3D12()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471129"></a>

## FTmvSparseOutputBackendD3D12::IsRenderTargetOrDepthStencil

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 47 · function

```
bool FTmvSparseOutputBackendD3D12::IsRenderTargetOrDepthStencil(FRHITexture * Texture) const
```

AST · строки 47–55

```
49 Если (!Texture)
51   Возвращает false
53 Объявляет — const ETextureCreateFlags Flags = Texture->GetDesc().Flags;
54 Возвращает EnumHasAnyFlags(Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::DepthStencilTargetable)
```

<a id="sym-471130"></a>

## FTmvSparseOutputBackendD3D12::AllocateHeap_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 57 · function

```
int32 FTmvSparseOutputBackendD3D12::AllocateHeap_NoLock(int32 MinTiles,bool bRenderTargetable,bool bForceAllocation)
```

AST · строки 57–144

```
59 Если (!IsRHID3D12())
61   Возвращает INDEX_NONE
64 Объявляет — ID3D12Device* Device = GetID3D12DynamicRHI()->RHIGetDevice(0);
65 Если (!Device)
67   Возвращает INDEX_NONE
71 Объявляет — const int32 StepIdx = FMath::Min(NextHeapGrowthStep, static_cast<int32>(UE_ARRAY_COUNT(GHeapGrowthStepsMB)) - 1);
72 Объявляет — const int32 SizeMB = (NextHeapGrowthStep < UE_ARRAY_COUNT(GHeapGrowthStepsMB)) ? GHeapGrowthStepsMB[StepIdx] : GMaxHeapSizeMB;
75 Объявляет — int64 HeapBytes = static_cast<int64>(SizeMB) * 1024ll * 1024ll;
79 Объявляет — const int64 RequiredBytes = static_cast<int64>(MinTiles) * TileSizeInBytes;
80 Записывает в HeapBytes значение FMath::Max(HeapBytes, RequiredBytes)
86 Если (!bForceAllocation)
88   Объявляет — const int64 BudgetBytes = static_cast<int64>(UE::TmvMedia::GetSparseOutputMipBudgetMB()) * 1024ll * 1024ll;
89   Если (BudgetBytes > 0)
91     Объявляет — int64 ExistingPoolBytes = 0;
92     Перебор — for (const FHeapEntry& H : HeapPool)
94       Обновляет ExistingPoolBytes операцией += с static_cast<int64>(H.TilesInHeap) * TileSizeInBytes
96     Если (ExistingPoolBytes + HeapBytes > BudgetBytes)
98       Возвращает INDEX_NONE
102 Объявляет — const int32 TilesInHeap = static_cast<int32>(HeapBytes / TileSizeInBytes);
104 Объявляет — D3D12_HEAP_PROPERTIES Props = {};
105 Записывает в Props.Type значение D3D12_HEAP_TYPE_DEFAULT
106 Записывает в Props.CPUPageProperty значение D3D12_CPU_PAGE_PROPERTY_UNKNOWN
107 Записывает в Props.MemoryPoolPreference значение D3D12_MEMORY_POOL_UNKNOWN
108 Записывает в Props.CreationNodeMask значение 0
109 Записывает в Props.VisibleNodeMask значение 0
111 Объявляет — D3D12_HEAP_DESC Desc = {};
112 Записывает в Desc.SizeInBytes значение static_cast<UINT64>(HeapBytes)
113 Записывает в Desc.Properties значение Props
114 Записывает в Desc.Alignment значение D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
120 Записывает в Desc.Flags значение bRenderTargetable ? D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES : D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES
124 Объявляет — ID3D12Heap* RawHeap = nullptr;
125 Объявляет — const HRESULT Hr = Device->CreateHeap(&Desc, IID_PPV_ARGS(&RawHeap));
126 Если (FAILED(Hr) || !RawHeap)
128   Вызывает UE_LOGF(LogTmvMedia, Warning, "FTmvSparseOutputBackendD3D12: CreateHeap failed (size=%lld bytes, hr=0x%08x)", HeapBytes, static_cast<uint32>(Hr))
131   Возвращает INDEX_NONE
134 Объявляет — FHeapEntry Entry;
135 Записывает в Entry.Heap значение RawHeap
136 Вызывает RawHeap->Release()
137 Записывает в Entry.TilesInHeap значение TilesInHeap
138 Записывает в Entry.NumFreeTiles значение TilesInHeap
139 Вызывает Entry.FreeTiles.Init(true, TilesInHeap)
140 Объявляет — const int32 NewIdx = HeapPool.Add(MoveTemp(Entry));
142 Операция — ++NextHeapGrowthStep
143 Возвращает NewIdx
```

<a id="sym-471131"></a>

## FTmvSparseOutputBackendD3D12::AllocateSpans_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 146 · function

```
bool FTmvSparseOutputBackendD3D12::AllocateSpans_NoLock(int32 NumTiles,bool bRenderTargetable,TArray<FMipHeapSpan> & OutSpans,bool bForceAllocation)
```

AST · строки 146–251

```
148 Если (NumTiles <= 0)
150   Возвращает true
159 Объявляет — int32 Remaining = NumTiles;
160 Цикл с условием — while (Remaining > 0)
163   Объявляет — int32 BestHeap = INDEX_NONE;
164   Объявляет — int32 BestStart = 0;
165   Объявляет — int32 BestLen = 0;
166   Цикл — for (int32 hi = 0; hi < HeapPool.Num(); ++hi)
168     Объявляет — FHeapEntry& Heap = HeapPool[hi];
169     Если (Heap.NumFreeTiles == 0)
171       Переходит к следующей итерации — continue;
173     Объявляет — int32 BestRunStart = 0;
174     Объявляет — int32 BestRunLen = 0;
175     Объявляет — int32 RunStart = -1;
176     Цикл — for (int32 ti = 0; ti < Heap.TilesInHeap; ++ti)
178       Если (Heap.FreeTiles[ti])
180         Если (RunStart < 0)
182           Записывает в RunStart значение ti
184         Объявляет — const int32 RunLen = ti - RunStart + 1;
185         Если (RunLen > BestRunLen)
187           Записывает в BestRunLen значение RunLen
188           Записывает в BestRunStart значение RunStart
189           Если (BestRunLen >= Remaining)
191             Выходит из ближайшего цикла или switch — break;
195       Иначе
197         Записывает в RunStart значение -1
200     Если (BestRunLen > BestLen)
202       Записывает в BestLen значение BestRunLen
203       Записывает в BestStart значение BestRunStart
204       Записывает в BestHeap значение hi
205       Если (BestLen >= Remaining)
207         Выходит из ближайшего цикла или switch — break;
212   Если (BestHeap == INDEX_NONE)
215     Объявляет — const int32 NewHeapIdx = AllocateHeap_NoLock(Remaining, bRenderTargetable, bForceAllocation);
216     Если (NewHeapIdx == INDEX_NONE)
220       Перебор — for (const FMipHeapSpan& Span : OutSpans)
222         Объявляет — FHeapEntry& H = HeapPool[Span.HeapIndex];
223         Цикл — for (int32 ti = Span.HeapStartTile; ti < Span.HeapStartTile + Span.TileCount; ++ti)
225           Записывает в H.FreeTiles[ti] значение true
227         Обновляет H.NumFreeTiles операцией += с Span.TileCount
229       Вызывает OutSpans.Reset()
230       Возвращает false
232     Переходит к следующей итерации — continue;
235   Объявляет — const int32 TakeCount = FMath::Min(BestLen, Remaining);
236   Объявляет — FHeapEntry& Heap = HeapPool[BestHeap];
237   Цикл — for (int32 ti = BestStart; ti < BestStart + TakeCount; ++ti)
239     Записывает в Heap.FreeTiles[ti] значение false
241   Обновляет Heap.NumFreeTiles операцией -= с TakeCount
243   Объявляет — FMipHeapSpan Span;
244   Записывает в Span.HeapIndex значение BestHeap
245   Записывает в Span.HeapStartTile значение BestStart
246   Записывает в Span.TileCount значение TakeCount
247   Вызывает OutSpans.Add(Span)
248   Обновляет Remaining операцией -= с TakeCount
250 Возвращает true
```

<a id="sym-471132"></a>

## FTmvSparseOutputBackendD3D12::FreeSpans_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 253 · function

```
void FTmvSparseOutputBackendD3D12::FreeSpans_NoLock(TConstArrayView<FMipHeapSpan> Spans)
```

AST · строки 253–274

```
255 Перебор — for (const FMipHeapSpan& Span : Spans)
257   Если (!HeapPool.IsValidIndex(Span.HeapIndex))
259     Переходит к следующей итерации — continue;
261   Объявляет — FHeapEntry& Heap = HeapPool[Span.HeapIndex];
262   Цикл — for (int32 ti = Span.HeapStartTile; ti < Span.HeapStartTile + Span.TileCount; ++ti)
264     Если (Heap.FreeTiles.IsValidIndex(ti))
266       Записывает в Heap.FreeTiles[ti] значение true
269   Обновляет Heap.NumFreeTiles операцией += с Span.TileCount
```

<a id="sym-471133"></a>

## FTmvSparseOutputBackendD3D12::ReleaseEmptyTrailingHeaps_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 276 · function

```
void FTmvSparseOutputBackendD3D12::ReleaseEmptyTrailingHeaps_NoLock()
```

AST · строки 276–286

```
278 Цикл с условием — while (HeapPool.Num() > 0 && HeapPool.Last().NumFreeTiles == HeapPool.Last().TilesInHeap)
280   Вызывает HeapPool.Pop()
281   Если (NextHeapGrowthStep > 0)
283     Операция — --NextHeapGrowthStep
```

<a id="sym-471134"></a>

## FTmvSparseOutputBackendD3D12::SubmitMappingForSpan

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 288 · function

```
void FTmvSparseOutputBackendD3D12::SubmitMappingForSpan(ID3D12Resource * Resource,uint32 Subresource,uint32 MipStartTileOffset,uint32 MipWidthInTiles,uint32 MipHeightInTiles,ID3D12Heap * Heap,uint32 HeapStartTile,uint32 TileCount,bool bCommit)
```

AST · строки 288–357

```
299 Если (!IsRHID3D12() || !Resource || TileCount == 0)
301   Завершает вызов без значения
304 Объявляет — D3D12_TILED_RESOURCE_COORDINATE Coord = {};
305 Записывает в Coord.Subresource значение Subresource
307 Если (MipWidthInTiles > 0)
309   Записывает в Coord.X значение MipStartTileOffset % MipWidthInTiles
310   Объявляет — const uint32 RowsTraversed = MipStartTileOffset / MipWidthInTiles;
311   Записывает в Coord.Y значение (MipHeightInTiles > 0) ? (RowsTraversed % MipHeightInTiles) : 0
312   Записывает в Coord.Z значение (MipHeightInTiles > 0) ? (RowsTraversed / MipHeightInTiles) : 0
314 Иначе
317   Записывает в Coord.X значение 0
318   Записывает в Coord.Y значение 0
319   Записывает в Coord.Z значение 0
322 Объявляет — D3D12_TILE_REGION_SIZE RegionSize = {};
323 Записывает в RegionSize.NumTiles значение TileCount
324 Записывает в RegionSize.UseBox значение false
326 Объявляет — const D3D12_TILE_RANGE_FLAGS Flag = bCommit ? D3D12_TILE_RANGE_FLAG_NONE : D3D12_TILE_RANGE_FLAG_NULL;
327 Объявляет — const UINT HeapOffset = HeapStartTile;
328 Объявляет — const UINT RangeCount = TileCount;
333 Объявляет — TRefCountPtr<ID3D12Resource> ResourceRef(Resource);
334 Объявляет — TRefCountPtr<ID3D12Heap> HeapRef(Heap);
336 Вызывает GetID3D12DynamicRHI()->RHIRunOnQueue( ED3D12RHIRunOnQueueType::Graphics, [ResourceRef, Coord, RegionSize, HeapRef, Flag, HeapOffset, RangeCount, bCommit](ID3D12CommandQueue* Queue) { if (!Queue) { return; } Queue->UpdateTileMappings( ResourceRef, 1, /*NumResourceRegions*/ &Coord, &RegionSize, bCommit ? HeapRef.GetReference() : nullptr, 1, /*NumRanges*/ &Flag, &HeapOffset, &RangeCount, D3D12_TILE_MAPPING_FLAG_NONE); }, /*bWaitForSubmission*/ false)
```

<a id="sym-471135"></a>

## FTmvSparseOutputBackendD3D12::SubmitMappingForSpan::__anona8de9c490202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 339 · function

```
FTmvSparseOutputBackendD3D12::SubmitMappingForSpan::__anona8de9c490202(ID3D12CommandQueue* Queue)
```

Лямбда AST · строки 339–355

```
338 Захват лямбды — [ResourceRef, Coord, RegionSize, HeapRef, Flag, HeapOffset, RangeCount, bCommit]
340 Если (!Queue)
342   Завершает вызов без значения
344 Вызывает Queue->UpdateTileMappings( ResourceRef, 1, /*NumResourceRegions*/ &Coord, &RegionSize, bCommit ? HeapRef.GetReference() : nullptr, 1, /*NumRanges*/ &Flag, &HeapOffset, &RangeCount, D3D12_TILE_MAPPING_FLAG_NONE)
```

<a id="sym-471136"></a>

## FTmvSparseOutputBackendD3D12::RegisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 359 · function

```
bool FTmvSparseOutputBackendD3D12::RegisterOutput(FRHITexture * Texture,const FTmvSparseOutputLayout & Layout)
```

AST · строки 359–529

```
361 Если (!Texture || !IsRHID3D12())
363   Возвращает false
375 Если (!IsRenderTargetOrDepthStencil(Texture))
377   Вызывает UE_LOGF(LogTmvMedia, Warning, "FTmvSparseOutputBackendD3D12: refusing to register non-RT/DS reserved texture; " "the shared heap pool assumes a single (RT/DS) heap kind. Texture stays non-sparse.")
380   Возвращает false
383 Объявляет — ID3D12DynamicRHI* DynRHI = GetID3D12DynamicRHI();
384 Объявляет — ID3D12Device* Device = DynRHI->RHIGetDevice(0);
385 Объявляет — ID3D12Resource* Resource = DynRHI->RHIGetResource(Texture);
386 Если (!Device || !Resource)
388   Возвращает false
392 Объявляет — UINT D3DResourceNumTiles = 0;
393 Объявляет — D3D12_PACKED_MIP_INFO PackedMipInfo = {};
394 Объявляет — D3D12_TILE_SHAPE TileShape = {};
395 Объявляет — UINT NumSubresourceTilings = static_cast<UINT>(Layout.NumMips);
396 Объявляет — TArray<D3D12_SUBRESOURCE_TILING, TInlineAllocator<16>> SubTilings;
397 Вызывает SubTilings.SetNum(NumSubresourceTilings)
399 Вызывает Device->GetResourceTiling( Resource, &D3DResourceNumTiles, &PackedMipInfo, &TileShape, &NumSubresourceTilings, 0, SubTilings.GetData())
408 Если (NumSubresourceTilings == 0)
410   Возвращает false
413 Объявляет — FScopeLock ScopeLock(&Lock);
414 Объявляет — FTextureEntry Entry;
415 Записывает в Entry.Texture значение Texture
416 Записывает в Entry.Resource значение Resource
417 Записывает в Entry.Layout значение Layout
418 Записывает в Entry.NumStandardMips значение PackedMipInfo.NumStandardMips
419 Записывает в Entry.NumPackedMips значение PackedMipInfo.NumPackedMips
420 Записывает в Entry.NumTilesForPackedMips значение PackedMipInfo.NumTilesForPackedMips
421 Записывает в Entry.PackedMipStartTileIndex значение PackedMipInfo.StartTileIndexInOverallResource
422 Вызывает Entry.Mips.SetNum(Layout.NumMips)
424 Цикл — for (int32 MipIndex = 0; MipIndex < Layout.NumMips; ++MipIndex)
426   Объявляет — FMipMapping& Mip = Entry.Mips[MipIndex];
427   Если (static_cast<uint32>(MipIndex) < PackedMipInfo.NumStandardMips)
429     Объявляет — const D3D12_SUBRESOURCE_TILING& Tiling = SubTilings[MipIndex];
430     Записывает в Mip.WidthInTiles значение static_cast<int32>(Tiling.WidthInTiles)
431     Записывает в Mip.HeightInTiles значение static_cast<int32>(Tiling.HeightInTiles)
432     Записывает в Mip.DepthInTiles значение static_cast<int32>(Tiling.DepthInTiles)
433     Записывает в Mip.NumTiles значение Mip.WidthInTiles * Mip.HeightInTiles * Mip.DepthInTiles
434     Записывает в Mip.bPackedMip значение false
436   Иначе
438     Записывает в Mip.bPackedMip значение true
444 Объявляет — const bool bRenderTargetable = IsRenderTargetOrDepthStencil(Texture);
445 Если (PackedMipInfo.NumPackedMips > 0 && PackedMipInfo.NumTilesForPackedMips > 0)
447   Объявляет — FMipMapping& FirstPacked = Entry.Mips[PackedMipInfo.NumStandardMips];
448   Записывает в FirstPacked.NumTiles значение static_cast<int32>(PackedMipInfo.NumTilesForPackedMips)
449   Если (!AllocateSpans_NoLock(FirstPacked.NumTiles, bRenderTargetable, FirstPacked.Spans, /*bForceAllocation=*/true))
451     Вызывает UE_LOGF(LogTmvMedia, Warning, "FTmvSparseOutputBackendD3D12: failed to allocate packed-mip backing (%d tiles).", FirstPacked.NumTiles)
454     Возвращает false
456   Записывает в FirstPacked.bCommitted значение true
457   Записывает в FirstPacked.bAlwaysResident значение true
458   Записывает в FirstPacked.CommittedBytes значение static_cast<int64>(FirstPacked.NumTiles) * TileSizeInBytes
459   Обновляет TotalCommittedBytes операцией += с FirstPacked.CommittedBytes
465   Объявляет — uint32 Offset = 0;
466   Перебор — for (const FMipHeapSpan& Span : FirstPacked.Spans)
468     Объявляет — const FHeapEntry& Heap = HeapPool[Span.HeapIndex];
469     Вызывает SubmitMappingForSpan( Resource, PackedMipInfo.NumStandardMips, Offset, /*MipWidthInTiles=*/0, /*MipHeightInTiles=*/0, Heap.Heap.GetReference(), static_cast<uint32>(Span.HeapStartTile), static_cast<uint32>(Span.TileCount), /*bCommit=*/true)
479     Обновляет Offset операцией += с static_cast<uint32>(Span.TileCount)
487 Цикл — for (int32 MipIndex = 0; MipIndex < static_cast<int32>(PackedMipInfo.NumStandardMips); ++MipIndex)
489   Если (!Layout.IsMipSparseEligible(MipIndex))
491     Объявляет — FMipMapping& Mip = Entry.Mips[MipIndex];
492     Если (Mip.NumTiles == 0)
494       Переходит к следующей итерации — continue;
496     Если (!AllocateSpans_NoLock(Mip.NumTiles, bRenderTargetable, Mip.Spans, /*bForceAllocation=*/true))
498       Вызывает UE_LOGF(LogTmvMedia, Warning, "FTmvSparseOutputBackendD3D12: failed to allocate always-resident mip %d (%d tiles).", MipIndex, Mip.NumTiles)
501       Переходит к следующей итерации — continue;
503     Записывает в Mip.bCommitted значение true
504     Записывает в Mip.bAlwaysResident значение true
505     Записывает в Mip.CommittedBytes значение static_cast<int64>(Mip.NumTiles) * TileSizeInBytes
506     Обновляет TotalCommittedBytes операцией += с Mip.CommittedBytes
508     Объявляет — uint32 Offset = 0;
509     Перебор — for (const FMipHeapSpan& Span : Mip.Spans)
511       Объявляет — const FHeapEntry& Heap = HeapPool[Span.HeapIndex];
512       Вызывает SubmitMappingForSpan( Resource, static_cast<uint32>(MipIndex), Offset, static_cast<uint32>(Mip.WidthInTiles), static_cast<uint32>(Mip.HeightInTiles), Heap.Heap.GetReference(), static_cast<uint32>(Span.HeapStartTile), static_cast<uint32>(Span.TileCount), /*bCommit=*/true)
522       Обновляет Offset операцией += с static_cast<uint32>(Span.TileCount)
527 Вызывает Entries.Add(Texture, MoveTemp(Entry))
528 Возвращает true
```

<a id="sym-471137"></a>

## FTmvSparseOutputBackendD3D12::UnregisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 531 · function

```
void FTmvSparseOutputBackendD3D12::UnregisterOutput(FRHITexture * Texture)
```

AST · строки 531–591

```
533 Если (!Texture)
535   Завершает вызов без значения
538 Объявляет — FScopeLock ScopeLock(&Lock);
539 Объявляет — FTextureEntry* Entry = Entries.Find(Texture);
540 Если (!Entry)
542   Завершает вызов без значения
551 Цикл — for (int32 MipIndex = 0; MipIndex < Entry->Mips.Num(); ++MipIndex)
553   Объявляет — FMipMapping& Mip = Entry->Mips[MipIndex];
554   Если (!Mip.bCommitted)
556     Переходит к следующей итерации — continue;
558   Объявляет — uint32 Offset = 0;
559   Перебор — for (const FMipHeapSpan& Span : Mip.Spans)
561     Если (!HeapPool.IsValidIndex(Span.HeapIndex))
563       Переходит к следующей итерации — continue;
565     Объявляет — const FHeapEntry& Heap = HeapPool[Span.HeapIndex];
566     Вызывает SubmitMappingForSpan( Entry->Resource, static_cast<uint32>(MipIndex), Offset, static_cast<uint32>(Mip.WidthInTiles), static_cast<uint32>(Mip.HeightInTiles), Heap.Heap.GetReference(), static_cast<uint32>(Span.HeapStartTile), static_cast<uint32>(Span.TileCount), /*bCommit=*/false)
576     Обновляет Offset операцией += с static_cast<uint32>(Span.TileCount)
578   Вызывает FreeSpans_NoLock(Mip.Spans)
579   Обновляет TotalCommittedBytes операцией -= с Mip.CommittedBytes
580   Вызывает Mip.Spans.Reset()
581   Записывает в Mip.CommittedBytes значение 0
582   Записывает в Mip.bCommitted значение false
585 Вызывает Entries.Remove(Texture)
590 Вызывает ReleaseEmptyTrailingHeaps_NoLock()
```

<a id="sym-471138"></a>

## FTmvSparseOutputBackendD3D12::FindStealableMip_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 593 · function

```
FTmvSparseOutputBackendD3D12::FStealTarget FTmvSparseOutputBackendD3D12::FindStealableMip_NoLock(FRHITexture * RequestingTexture,int32 RequestingMipIndex,int32 RequiredTiles,double NowSeconds,bool bIgnoreHysteresis) const
```

AST · строки 593–640

```
600 Объявляет — const double HysteresisSeconds = static_cast<double>(UE::TmvMedia::GetSparseOutputMipHysteresisSeconds());
602 Объявляет — FStealTarget Best;
603 Объявляет — double OldestUsed = TNumericLimits<double>::Max();
605 Перебор — for (const TPair<FRHITexture*, FTextureEntry>& Pair : Entries)
607   Объявляет — const FTextureEntry& CandEntry = Pair.Value;
608   Если (CandEntry.bPinned)
610     Переходит к следующей итерации — continue;
612   Цикл — for (int32 CandMipIdx = 0; CandMipIdx < CandEntry.Mips.Num(); ++CandMipIdx)
614     Если (Pair.Key == RequestingTexture && CandMipIdx == RequestingMipIndex)
616       Переходит к следующей итерации — continue;
618     Объявляет — const FMipMapping& Cand = CandEntry.Mips[CandMipIdx];
619     Если (!Cand.bCommitted || Cand.bAlwaysResident || Cand.bPackedMip)
621       Переходит к следующей итерации — continue;
623     Если (Cand.NumTiles != RequiredTiles)
625       Переходит к следующей итерации — continue;
627     Если (!bIgnoreHysteresis && (NowSeconds - Cand.LastUsedTime) < HysteresisSeconds)
629       Переходит к следующей итерации — continue;
631     Если (Cand.LastUsedTime < OldestUsed)
633       Записывает в OldestUsed значение Cand.LastUsedTime
634       Записывает в Best.OwnerTexture значение Pair.Key
635       Записывает в Best.MipIndex значение CandMipIdx
639 Возвращает Best
```

<a id="sym-471139"></a>

## FTmvSparseOutputBackendD3D12::RebindChunk_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 642 · function

```
void FTmvSparseOutputBackendD3D12::RebindChunk_NoLock(FTextureEntry & FromEntry,int32 FromMipIndex,FTextureEntry & ToEntry,int32 ToMipIndex)
```

AST · строки 642–719

```
648 Объявляет — FMipMapping& FromMip = FromEntry.Mips[FromMipIndex];
649 Объявляет — FMipMapping& ToMip = ToEntry.Mips[ToMipIndex];
659 Объявляет — uint32 Offset = 0;
660 Перебор — for (const FMipHeapSpan& Span : FromMip.Spans)
662   Если (!HeapPool.IsValidIndex(Span.HeapIndex))
664     Переходит к следующей итерации — continue;
666   Объявляет — const FHeapEntry& Heap = HeapPool[Span.HeapIndex];
667   Вызывает SubmitMappingForSpan( FromEntry.Resource, static_cast<uint32>(FromMipIndex), Offset, static_cast<uint32>(FromMip.WidthInTiles), static_cast<uint32>(FromMip.HeightInTiles), Heap.Heap.GetReference(), static_cast<uint32>(Span.HeapStartTile), static_cast<uint32>(Span.TileCount), /*bCommit=*/false)
677   Обновляет Offset операцией += с static_cast<uint32>(Span.TileCount)
681 Объявляет — uint32 Offset = 0;
682 Перебор — for (const FMipHeapSpan& Span : FromMip.Spans)
684   Если (!HeapPool.IsValidIndex(Span.HeapIndex))
686     Переходит к следующей итерации — continue;
688   Объявляет — const FHeapEntry& Heap = HeapPool[Span.HeapIndex];
689   Вызывает SubmitMappingForSpan( ToEntry.Resource, static_cast<uint32>(ToMipIndex), Offset, static_cast<uint32>(ToMip.WidthInTiles), static_cast<uint32>(ToMip.HeightInTiles), Heap.Heap.GetReference(), static_cast<uint32>(Span.HeapStartTile), static_cast<uint32>(Span.TileCount), /*bCommit=*/true)
699   Обновляет Offset операцией += с static_cast<uint32>(Span.TileCount)
704 Записывает в ToMip.Spans значение MoveTemp(FromMip.Spans)
705 Записывает в ToMip.bCommitted значение true
706 Записывает в ToMip.CommittedBytes значение static_cast<int64>(ToMip.NumTiles) * TileSizeInBytes
707 Записывает в ToMip.LastUsedTime значение FPlatformTime::Seconds()
713 Вызывает FromMip.Spans.Reset()
714 Обновляет TotalCommittedBytes операцией -= с FromMip.CommittedBytes
715 Записывает в FromMip.CommittedBytes значение 0
716 Записывает в FromMip.bCommitted значение false
717 Записывает в FromMip.LastUsedTime значение 0.0
718 Обновляет TotalCommittedBytes операцией += с ToMip.CommittedBytes
```

<a id="sym-471140"></a>

## FTmvSparseOutputBackendD3D12::CommitMip

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 721 · function

```
FTmvSparseMipCommitResult FTmvSparseOutputBackendD3D12::CommitMip(FRHITexture * Texture,int32 MipIndex)
```

AST · строки 721–820

```
723 Объявляет — FTmvSparseMipCommitResult Result;
724 Если (!Texture)
726   Возвращает Result
729 Объявляет — FScopeLock ScopeLock(&Lock);
730 Объявляет — FTextureEntry* Entry = Entries.Find(Texture);
731 Если (!Entry || !Entry->Mips.IsValidIndex(MipIndex))
733   Возвращает Result
735 Объявляет — FMipMapping& Mip = Entry->Mips[MipIndex];
736 Если (Mip.bPackedMip || Mip.NumTiles == 0)
738   Возвращает Result
741 Объявляет — const double NowSeconds = FPlatformTime::Seconds();
744 Если (Mip.bCommitted)
746   Записывает в Mip.LastUsedTime значение NowSeconds
747   Возвращает Result
754 Объявляет — const FStealTarget Steal = FindStealableMip_NoLock( Texture, MipIndex, Mip.NumTiles, NowSeconds, /*bIgnoreHysteresis=*/false);
756 Если (Steal.OwnerTexture && Steal.OwnerTexture != Texture)
758   Если (FTextureEntry* FromEntry = Entries.Find(Steal.OwnerTexture))
760     Вызывает RebindChunk_NoLock(*FromEntry, Steal.MipIndex, *Entry, MipIndex)
761     Записывает в Result.StolenFromTexture значение Steal.OwnerTexture
762     Записывает в Result.StolenFromMip значение Steal.MipIndex
763     Возвращает Result
773 Объявляет — const bool bRenderTargetable = IsRenderTargetOrDepthStencil(Texture);
774 Если (AllocateSpans_NoLock(Mip.NumTiles, bRenderTargetable, Mip.Spans))
776   Объявляет — uint32 Offset = 0;
777   Перебор — for (const FMipHeapSpan& Span : Mip.Spans)
779     Объявляет — const FHeapEntry& Heap = HeapPool[Span.HeapIndex];
780     Вызывает SubmitMappingForSpan( Entry->Resource, static_cast<uint32>(MipIndex), Offset, static_cast<uint32>(Mip.WidthInTiles), static_cast<uint32>(Mip.HeightInTiles), Heap.Heap.GetReference(), static_cast<uint32>(Span.HeapStartTile), static_cast<uint32>(Span.TileCount), /*bCommit=*/true)
790     Обновляет Offset операцией += с static_cast<uint32>(Span.TileCount)
792   Записывает в Mip.bCommitted значение true
793   Записывает в Mip.CommittedBytes значение static_cast<int64>(Mip.NumTiles) * TileSizeInBytes
794   Записывает в Mip.LastUsedTime значение NowSeconds
795   Обновляет TotalCommittedBytes операцией += с Mip.CommittedBytes
796   Возвращает Result
802 Объявляет — const FStealTarget Steal = FindStealableMip_NoLock( Texture, MipIndex, Mip.NumTiles, NowSeconds, /*bIgnoreHysteresis=*/true);
804 Если (Steal.OwnerTexture && Steal.OwnerTexture != Texture)
806   Если (FTextureEntry* FromEntry = Entries.Find(Steal.OwnerTexture))
808     Вызывает RebindChunk_NoLock(*FromEntry, Steal.MipIndex, *Entry, MipIndex)
809     Записывает в Result.StolenFromTexture значение Steal.OwnerTexture
810     Записывает в Result.StolenFromMip значение Steal.MipIndex
811     Возвращает Result
816 Вызывает UE_LOGF(LogTmvMedia, Warning, "FTmvSparseOutputBackendD3D12: CommitMip(%d) failed: pool full, no stealable chunk (%d tiles requested).", MipIndex, Mip.NumTiles)
819 Возвращает Result
```

<a id="sym-471141"></a>

## FTmvSparseOutputBackendD3D12::SetTexturePinned

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 822 · function

```
void FTmvSparseOutputBackendD3D12::SetTexturePinned(FRHITexture * Texture,bool bPinned)
```

AST · строки 822–833

```
824 Если (!Texture)
826   Завершает вызов без значения
828 Объявляет — FScopeLock ScopeLock(&Lock);
829 Если (FTextureEntry* Entry = Entries.Find(Texture))
831   Записывает в Entry->bPinned значение bPinned
```

<a id="sym-471142"></a>

## FTmvSparseOutputBackendD3D12::IsMipCommitted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 835 · function

```
bool FTmvSparseOutputBackendD3D12::IsMipCommitted(FRHITexture * Texture,int32 MipIndex) const
```

AST · строки 835–846

```
837 Объявляет — FScopeLock ScopeLock(&Lock);
838 Если (const FTextureEntry* Entry = Entries.Find(Texture))
840   Если (Entry->Mips.IsValidIndex(MipIndex))
842     Возвращает Entry->Mips[MipIndex].bCommitted
845 Возвращает false
```

<a id="sym-471143"></a>

## FTmvSparseOutputBackendD3D12::GetCommittedBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 848 · function

```
int64 FTmvSparseOutputBackendD3D12::GetCommittedBytes(FRHITexture * Texture,int32 MipIndex) const
```

AST · строки 848–859

```
850 Объявляет — FScopeLock ScopeLock(&Lock);
851 Если (const FTextureEntry* Entry = Entries.Find(Texture))
853   Если (Entry->Mips.IsValidIndex(MipIndex))
855     Возвращает Entry->Mips[MipIndex].CommittedBytes
858 Возвращает 0
```

<a id="sym-471144"></a>

## FTmvSparseOutputBackendD3D12::GetTotalCommittedBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 861 · function

```
int64 FTmvSparseOutputBackendD3D12::GetTotalCommittedBytes() const
```

AST · строки 861–865

```
863 Объявляет — FScopeLock ScopeLock(&Lock);
864 Возвращает TotalCommittedBytes
```

<a id="sym-471145"></a>

## FTmvSparseOutputBackendD3D12::Dump

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.cpp, строка 867 · function

```
void FTmvSparseOutputBackendD3D12::Dump(FOutputDevice & Ar) const
```

AST · строки 867–908

```
869 Объявляет — FScopeLock ScopeLock(&Lock);
870 Объявляет — int64 PoolBytes = 0;
871 Перебор — for (const FHeapEntry& H : HeapPool)
873   Обновляет PoolBytes операцией += с static_cast<int64>(H.TilesInHeap) * TileSizeInBytes
875 Вызывает Ar.Logf(TEXT("FTmvSparseOutputBackendD3D12: %d textures, %lld committed bytes, %lld pool bytes across %d heaps."), Entries.Num(), TotalCommittedBytes, PoolBytes, HeapPool.Num())
877 Цикл — for (int32 hi = 0; hi < HeapPool.Num(); ++hi)
879   Объявляет — const FHeapEntry& Heap = HeapPool[hi];
880   Объявляет — const int64 HeapBytes = static_cast<int64>(Heap.TilesInHeap) * TileSizeInBytes;
881   Объявляет — const int64 UsedBytes = static_cast<int64>(Heap.TilesInHeap - Heap.NumFreeTiles) * TileSizeInBytes;
882   Вызывает Ar.Logf(TEXT("  Heap[%d]: %lld bytes total, %lld used (%d/%d tiles)"), hi, HeapBytes, UsedBytes, Heap.TilesInHeap - Heap.NumFreeTiles, Heap.TilesInHeap)
885 Объявляет — const double NowSeconds = FPlatformTime::Seconds();
886 Перебор — for (const TPair<FRHITexture*, FTextureEntry>& Pair : Entries)
888   Объявляет — const FTextureEntry& Entry = Pair.Value;
889   Вызывает Ar.Logf(TEXT("  Texture %p: %dx%d %dmips, packed=%u standard=%u, pinned=%s"), Pair.Key, Entry.Layout.Dim.X, Entry.Layout.Dim.Y, Entry.Layout.NumMips, Entry.NumPackedMips, Entry.NumStandardMips, Entry.bPinned ? TEXT("yes") : TEXT("no"))
893   Цикл — for (int32 MipIndex = 0; MipIndex < Entry.Mips.Num(); ++MipIndex)
895     Объявляет — const FMipMapping& Mip = Entry.Mips[MipIndex];
896     Объявляет — const double AgeSeconds = (Mip.bCommitted && !Mip.bAlwaysResident && Mip.LastUsedTime > 0.0) ? (NowSeconds - Mip.LastUsedTime) : 0.0;
899     Вызывает Ar.Logf(TEXT("    mip %d: %dx%d tiles, committed=%s, bytes=%lld, packed=%s, alwaysResident=%s, ageSec=%.2f"), MipIndex, Mip.WidthInTiles, Mip.HeightInTiles, Mip.bCommitted ? TEXT("yes") : TEXT("no"), Mip.CommittedBytes, Mip.bPackedMip ? TEXT("yes") : TEXT("no"), Mip.bAlwaysResident ? TEXT("yes") : TEXT("no"), AgeSeconds)
```

<a id="sym-471146"></a>

## FTmvSparseOutputBackendD3D12::FTmvSparseOutputBackendD3D12

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 49 · prototype

```
FTmvSparseOutputBackendD3D12::FTmvSparseOutputBackendD3D12()
```

[Разбор связанной реализации](symbols-0472.md#sym-471127)

<a id="sym-471147"></a>

## FTmvSparseOutputBackendD3D12::RegisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 53 · prototype

```
bool FTmvSparseOutputBackendD3D12::RegisterOutput(FRHITexture * Texture,const FTmvSparseOutputLayout & Layout)
```

[Разбор связанной реализации](symbols-0472.md#sym-471136)

Комментарий исходника

```
~ FTmvSparseOutputBackend interface
```

<a id="sym-471148"></a>

## FTmvSparseOutputBackendD3D12::UnregisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 54 · prototype

```
void FTmvSparseOutputBackendD3D12::UnregisterOutput(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-0472.md#sym-471137)

<a id="sym-471149"></a>

## FTmvSparseOutputBackendD3D12::CommitMip

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 55 · prototype

```
FTmvSparseMipCommitResult FTmvSparseOutputBackendD3D12::CommitMip(FRHITexture * Texture,int32 MipIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471140)

<a id="sym-471150"></a>

## FTmvSparseOutputBackendD3D12::SetTexturePinned

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 56 · prototype

```
void FTmvSparseOutputBackendD3D12::SetTexturePinned(FRHITexture * Texture,bool bPinned)
```

[Разбор связанной реализации](symbols-0472.md#sym-471141)

<a id="sym-471151"></a>

## FTmvSparseOutputBackendD3D12::IsMipCommitted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 57 · prototype

```
bool FTmvSparseOutputBackendD3D12::IsMipCommitted(FRHITexture * Texture,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471142)

<a id="sym-471152"></a>

## FTmvSparseOutputBackendD3D12::GetCommittedBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 58 · prototype

```
int64 FTmvSparseOutputBackendD3D12::GetCommittedBytes(FRHITexture * Texture,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471143)

<a id="sym-471153"></a>

## FTmvSparseOutputBackendD3D12::GetTotalCommittedBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 59 · prototype

```
int64 FTmvSparseOutputBackendD3D12::GetTotalCommittedBytes() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471144)

<a id="sym-471154"></a>

## FTmvSparseOutputBackendD3D12::Dump

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 60 · prototype

```
void FTmvSparseOutputBackendD3D12::Dump(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471145)

<a id="sym-471155"></a>

## FTmvSparseOutputBackendD3D12::CreateInstance

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 64 · prototype

```
TSharedPtr<FTmvSparseOutputBackend,ESPMode::ThreadSafe> FTmvSparseOutputBackendD3D12::CreateInstance()
```

[Разбор связанной реализации](symbols-0472.md#sym-471126)

Комментарий исходника

```
Creator registered with FTmvSparseOutputBackendFactory at static init.
```

<a id="sym-471156"></a>

## FTmvSparseOutputBackendD3D12::IsRenderTargetOrDepthStencil

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 118 · prototype

```
bool FTmvSparseOutputBackendD3D12::IsRenderTargetOrDepthStencil(FRHITexture * Texture) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471129)

Комментарий исходника

```
Returns true if the entry's referenced texture has render-target or
depth-stencil flags; controls heap-flag selection.
```

<a id="sym-471157"></a>

## FTmvSparseOutputBackendD3D12::AllocateSpans_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 125 · prototype

```
bool FTmvSparseOutputBackendD3D12::AllocateSpans_NoLock(int32 NumTiles,bool bRenderTargetable,TArray<FMipHeapSpan> & OutSpans,bool bForceAllocation=false)
```

[Разбор связанной реализации](symbols-0472.md#sym-471131)

Комментарий исходника

```
Allocate K tiles, possibly across multiple heaps. Appends spans to OutSpans
and returns true on success. Holds Lock; assumes caller already holds it.
bForceAllocation = true bypasses the budget cap - used for always-resident
commits at RegisterOutput that have no stealable fallback. Sparse-mip
commits leave it false so the budget cap forces a steal-or-fail.
```

<a id="sym-471158"></a>

## FTmvSparseOutputBackendD3D12::FreeSpans_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 128 · prototype

```
void FTmvSparseOutputBackendD3D12::FreeSpans_NoLock(TConstArrayView<FMipHeapSpan> Spans)
```

[Разбор связанной реализации](symbols-0472.md#sym-471132)

Комментарий исходника

```
Mark spans free. Holds Lock; assumes caller already holds it.
```

<a id="sym-471159"></a>

## FTmvSparseOutputBackendD3D12::AllocateHeap_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 134 · prototype

```
int32 FTmvSparseOutputBackendD3D12::AllocateHeap_NoLock(int32 MinTiles,bool bRenderTargetable,bool bForceAllocation=false)
```

[Разбор связанной реализации](symbols-0472.md#sym-471130)

Комментарий исходника

```
Allocate a new heap large enough to hold at least MinTiles tiles, capped
at MaxHeapSizeInBytes. Returns new heap index, or INDEX_NONE on failure
(CreateHeap failed, or would exceed budget). bForceAllocation = true
bypasses the budget cap for callers that must succeed.
```

<a id="sym-471160"></a>

## FTmvSparseOutputBackendD3D12::ReleaseEmptyTrailingHeaps_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 137 · prototype

```
void FTmvSparseOutputBackendD3D12::ReleaseEmptyTrailingHeaps_NoLock()
```

[Разбор связанной реализации](symbols-0472.md#sym-471133)

Комментарий исходника

```
Drop trailing fully-empty heaps. Holds Lock; assumes caller already holds it.
```

<a id="sym-471161"></a>

## FTmvSparseOutputBackendD3D12::FindStealableMip_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 150 · prototype

```
FStealTarget FTmvSparseOutputBackendD3D12::FindStealableMip_NoLock(FRHITexture * RequestingTexture,int32 RequestingMipIndex,int32 RequiredTiles,double NowSeconds,bool bIgnoreHysteresis) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471138)

<a id="sym-471162"></a>

## FTmvSparseOutputBackendD3D12::RebindChunk_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 162 · prototype

```
void FTmvSparseOutputBackendD3D12::RebindChunk_NoLock(FTextureEntry & FromEntry,int32 FromMipIndex,FTextureEntry & ToEntry,int32 ToMipIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471139)

Комментарий исходника

```
Move the existing chunk owned by (FromTex, FromMip) to back (ToTex, ToMip).
Issues unmap from FromTex's VA then map to ToTex's VA on the GPU queue;
the ExecuteCommandLists ordering against subsequent draws ensures mappings
are live before sampling. Caller must have raised FromTex's residency
floor (or be about to) before any draw that samples FromTex's now-stale mip.
```

<a id="sym-471163"></a>

## FTmvSparseOutputBackendD3D12::SubmitMappingForSpan

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Platforms/Windows/TmvSparseOutputBackendD3D12.h, строка 169 · prototype

```
void FTmvSparseOutputBackendD3D12::SubmitMappingForSpan(ID3D12Resource * Resource,uint32 Subresource,uint32 MipStartTileOffset,uint32 MipWidthInTiles,uint32 MipHeightInTiles,ID3D12Heap * Heap,uint32 HeapStartTile,uint32 TileCount,bool bCommit)
```

[Разбор связанной реализации](symbols-0472.md#sym-471134)

Комментарий исходника

```
Submit one UpdateTileMappings call for a single span. Issued via RHIRunOnQueue.
```

<a id="sym-471164"></a>

## FTmvSparseOutputLayout::ComputeMipBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 31 · function

```
int64 FTmvSparseOutputLayout::ComputeMipBytes(int32 MipIndex) const
```

AST · строки 31–40

```
33 Если (MipIndex < 0 || MipIndex >= NumMips)
35   Возвращает 0
37 Объявляет — const int64 W = FMath::Max<int64>(1, static_cast<int64>(Dim.X) >> MipIndex);
38 Объявляет — const int64 H = FMath::Max<int64>(1, static_cast<int64>(Dim.Y) >> MipIndex);
39 Возвращает W * H * static_cast<int64>(BytesPerPixel)
```

<a id="sym-471165"></a>

## FTmvSparseOutputLayout::IsMipSparseEligible

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 42 · function

```
bool FTmvSparseOutputLayout::IsMipSparseEligible(int32 MipIndex) const
```

AST · строки 42–45

```
44 Возвращает ComputeMipBytes(MipIndex) >= MinSparseBytes
```

<a id="sym-471166"></a>

## FTmvSparseOutputBackend::~FTmvSparseOutputBackend

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 85 · prototype

```
FTmvSparseOutputBackend::~FTmvSparseOutputBackend()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471167"></a>

## FTmvSparseOutputBackend::RegisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 93 · prototype

```
bool FTmvSparseOutputBackend::RegisterOutput(FRHITexture * Texture,const FTmvSparseOutputLayout & Layout)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471168"></a>

## FTmvSparseOutputBackend::UnregisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 96 · prototype

```
void FTmvSparseOutputBackend::UnregisterOutput(FRHITexture * Texture)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471169"></a>

## FTmvSparseOutputBackend::CommitMip

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 107 · prototype

```
FTmvSparseMipCommitResult FTmvSparseOutputBackend::CommitMip(FRHITexture * Texture,int32 MipIndex)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471170"></a>

## FTmvSparseOutputBackend::SetTexturePinned

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 115 · prototype

```
void FTmvSparseOutputBackend::SetTexturePinned(FRHITexture * Texture,bool bPinned)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471171"></a>

## FTmvSparseOutputBackend::IsMipCommitted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 118 · prototype

```
bool FTmvSparseOutputBackend::IsMipCommitted(FRHITexture * Texture,int32 MipIndex) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471172"></a>

## FTmvSparseOutputBackend::GetCommittedBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 125 · prototype

```
int64 FTmvSparseOutputBackend::GetCommittedBytes(FRHITexture * Texture,int32 MipIndex) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471173"></a>

## FTmvSparseOutputBackend::GetTotalCommittedBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 128 · prototype

```
int64 FTmvSparseOutputBackend::GetTotalCommittedBytes() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471174"></a>

## FTmvSparseOutputBackend::Dump

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 131 · prototype

```
void FTmvSparseOutputBackend::Dump(FOutputDevice & Ar) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471175"></a>

## FTmvSparseOutputBackendFactory::RegisterBackendForRhi

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 146 · prototype

```
bool FTmvSparseOutputBackendFactory::RegisterBackendForRhi(ERHIInterfaceType RhiType,FCreator Creator)
```

[Разбор связанной реализации](symbols-0472.md#sym-471179)

<a id="sym-471176"></a>

## FTmvSparseOutputBackendFactory::CreateInstanceForRhi

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 147 · prototype

```
TSharedPtr<FTmvSparseOutputBackend,ESPMode::ThreadSafe> FTmvSparseOutputBackendFactory::CreateInstanceForRhi(ERHIInterfaceType RhiType)
```

[Разбор связанной реализации](symbols-0472.md#sym-471180)

<a id="sym-471177"></a>

## FTmvSparseOutputBackendFactory::HasBackendForRhi

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 148 · prototype

```
bool FTmvSparseOutputBackendFactory::HasBackendForRhi(ERHIInterfaceType RhiType) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471181)

<a id="sym-471178"></a>

## FTmvSparseOutputBackendFactory::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackend.h, строка 150 · prototype

```
FTmvSparseOutputBackendFactory * FTmvSparseOutputBackendFactory::Get()
```

[Разбор связанной реализации](symbols-0472.md#sym-471182)

<a id="sym-471179"></a>

## FTmvSparseOutputBackendFactory::RegisterBackendForRhi

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackendFactory.cpp, строка 5 · function

```
bool FTmvSparseOutputBackendFactory::RegisterBackendForRhi(ERHIInterfaceType RhiType,FCreator Creator)
```

AST · строки 5–13

```
7 Если (!Creator)
9   Возвращает false
11 Вызывает BackendCreators.Add(RhiType, Creator)
12 Возвращает true
```

<a id="sym-471180"></a>

## FTmvSparseOutputBackendFactory::CreateInstanceForRhi

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackendFactory.cpp, строка 15 · function

```
TSharedPtr<FTmvSparseOutputBackend,ESPMode::ThreadSafe> FTmvSparseOutputBackendFactory::CreateInstanceForRhi(ERHIInterfaceType RhiType)
```

AST · строки 15–22

```
17 Если (const FCreator* Creator = BackendCreators.Find(RhiType))
19   Возвращает (*Creator)()
21 Возвращает nullptr
```

<a id="sym-471181"></a>

## FTmvSparseOutputBackendFactory::HasBackendForRhi

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackendFactory.cpp, строка 24 · function

```
bool FTmvSparseOutputBackendFactory::HasBackendForRhi(ERHIInterfaceType RhiType) const
```

Возвращает результат BackendCreators.Contains с аргументами RhiType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает BackendCreators.Contains(RhiType)
```

<a id="sym-471182"></a>

## FTmvSparseOutputBackendFactory::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputBackendFactory.cpp, строка 29 · function

```
FTmvSparseOutputBackendFactory * FTmvSparseOutputBackendFactory::Get()
```

AST · строки 29–33

```
31 Объявляет — static FTmvSparseOutputBackendFactory Instance;
32 Возвращает &Instance
```

<a id="sym-471183"></a>

## FTmvSparseOutputManager::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 20 · function

```
FTmvSparseOutputManager & FTmvSparseOutputManager::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FTmvSparseOutputManager Instance;
23 Возвращает Instance
```

<a id="sym-471184"></a>

## FTmvSparseOutputManager::FTmvSparseOutputManager

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 26 · function

```
FTmvSparseOutputManager::FTmvSparseOutputManager()
```

AST · строки 26–65

```
28 Если (GDynamicRHI)
30   Объявляет — const ERHIInterfaceType RhiType = GDynamicRHI->GetInterfaceType();
31   Записывает в Backend значение FTmvSparseOutputBackendFactory::Get()->CreateInstanceForRhi(RhiType)
46 Записывает в OnEnginePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddLambda([this]() { FlushRenderingCommands(); ENQUEUE_RENDER_COMMAND(TmvSparseOutputManagerShutdownGpuSync)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.SubmitAndBlockUntilGPUIdle(); }); FlushRenderingCommands(); FScopeLock ScopeLock(&Lock); DrainAll_NoLock(); })
63 Записывает в OnMediaTextureReleasedHandle значение FMediaDelegates::OnMediaTextureResourceReleased_RenderThread.AddRaw( this, &FTmvSparseOutputManager::HandleMediaTextureReleased)
```

<a id="sym-471185"></a>

## FTmvSparseOutputManager::FTmvSparseOutputManager::__anona81dd05a0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 47 · function

```
FTmvSparseOutputManager::FTmvSparseOutputManager::__anona81dd05a0102()
```

Лямбда AST · строки 47–57

```
46 Захват лямбды — [this]
48 Вызывает FlushRenderingCommands()
49 Вызывает ENQUEUE_RENDER_COMMAND(TmvSparseOutputManagerShutdownGpuSync)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.SubmitAndBlockUntilGPUIdle(); })
54 Вызывает FlushRenderingCommands()
55 Объявляет — FScopeLock ScopeLock(&Lock);
56 Вызывает DrainAll_NoLock()
```

<a id="sym-471186"></a>

## FTmvSparseOutputManager::FTmvSparseOutputManager::__anona81dd05a0102::__anona81dd05a0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 51 · function

```
FTmvSparseOutputManager::FTmvSparseOutputManager::__anona81dd05a0102::__anona81dd05a0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — []
52 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-471187"></a>

## FTmvSparseOutputManager::~FTmvSparseOutputManager

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 67 · function

```
FTmvSparseOutputManager::~FTmvSparseOutputManager()
```

AST · строки 67–79

```
69 Если (OnMediaTextureReleasedHandle.IsValid())
71   Вызывает FMediaDelegates::OnMediaTextureResourceReleased_RenderThread.Remove(OnMediaTextureReleasedHandle)
73 Если (OnEnginePreExitHandle.IsValid())
75   Вызывает FCoreDelegates::OnEnginePreExit.Remove(OnEnginePreExitHandle)
77 Объявляет — FScopeLock ScopeLock(&Lock);
78 Вызывает DrainAll_NoLock()
```

<a id="sym-471188"></a>

## FTmvSparseOutputManager::HandleMediaTextureReleased

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 81 · function

```
void FTmvSparseOutputManager::HandleMediaTextureReleased(FRHITexture * Texture)
```

Передаёт управление UnregisterOutput с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает UnregisterOutput(Texture)
```

<a id="sym-471189"></a>

## FTmvSparseOutputManager::DrainAll_NoLock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 86 · function

```
void FTmvSparseOutputManager::DrainAll_NoLock()
```

AST · строки 86–107

```
88 Если (!Backend.IsValid())
90   Вызывает States.Reset()
91   Вызывает Lru.Reset()
92   Завершает вызов без значения
95 Объявляет — TArray<FRHITexture*> AllKeys;
96 Вызывает AllKeys.Reserve(States.Num())
97 Перебор — for (const TPair<FRHITexture*, FTextureState>& Pair : States)
99   Вызывает AllKeys.Add(Pair.Key)
101 Перебор — for (FRHITexture* Key : AllKeys)
103   Вызывает Backend->UnregisterOutput(Key)
105 Вызывает States.Reset()
106 Вызывает Lru.Reset()
```

<a id="sym-471190"></a>

## FTmvSparseOutputManager::RegisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 109 · function

```
bool FTmvSparseOutputManager::RegisterOutput(FRHITexture * Texture,const FTmvSparseOutputLayout & Layout)
```

AST · строки 109–160

```
111 Если (!Backend.IsValid() || !Texture)
113   Возвращает false
123 Объявляет — FScopeLock ScopeLock(&Lock);
124 Если (FTextureState* Existing = States.Find(Texture))
126   Если (Existing->NumMips == Layout.NumMips)
128     Возвращает true
132 Вызывает UnregisterOutput(Texture)
134 Если (!Backend->RegisterOutput(Texture, Layout))
136   Возвращает false
139 Объявляет — FScopeLock ScopeLock(&Lock);
141 Объявляет — FTextureState State;
142 Записывает в State.NumMips значение Layout.NumMips
143 Вызывает State.SparseEligible.Init(false, Layout.NumMips)
145 Объявляет — int32 MaxSparse = -1;
146 Цикл — for (int32 MipIndex = 0; MipIndex < Layout.NumMips; ++MipIndex)
148   Если (Layout.IsMipSparseEligible(MipIndex))
150     Записывает в State.SparseEligible[MipIndex] значение true
151     Записывает в MaxSparse значение FMath::Max(MaxSparse, MipIndex)
154 Записывает в State.MaxSparseMipIndex значение MaxSparse
155 Записывает в State.ResidentFloor значение (MaxSparse < 0) ? 0 : MaxSparse + 1
157 Вызывает States.Add(Texture, MoveTemp(State))
158 Вызывает Lru.Add(Texture)
159 Возвращает true
```

<a id="sym-471191"></a>

## FTmvSparseOutputManager::UnregisterOutput

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 162 · function

```
void FTmvSparseOutputManager::UnregisterOutput(FRHITexture * Texture)
```

AST · строки 162–177

```
164 Если (!Texture)
166   Завершает вызов без значения
169 Если (Backend.IsValid())
171   Вызывает Backend->UnregisterOutput(Texture)
174 Объявляет — FScopeLock ScopeLock(&Lock);
175 Вызывает States.Remove(Texture)
176 Вызывает Lru.RemoveSingle(Texture)
```

<a id="sym-471192"></a>

## FTmvSparseOutputManager::RequestFloor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 179 · function

```
void FTmvSparseOutputManager::RequestFloor(const FTmvSparseOutputFrameRequest & Request)
```

AST · строки 179–237

```
181 Если (!Backend.IsValid() || !Request.Texture)
183   Завершает вызов без значения
186 Объявляет — FScopeLock ScopeLock(&Lock);
187 Объявляет — FTextureState* State = States.Find(Request.Texture);
188 Если (!State || State->MaxSparseMipIndex < 0)
190   Завершает вызов без значения
194 Вызывает Lru.RemoveSingle(Request.Texture)
195 Вызывает Lru.Add(Request.Texture)
197 Объявляет — const int32 DebugForceFloor = UE::TmvMedia::GetSparseOutputMipDebugForceFloor();
198 Объявляет — const int32 EffectiveTarget = (DebugForceFloor >= 0) ? FMath::Clamp(DebugForceFloor, 0, State->NumMips - 1) : FMath::Clamp(Request.TargetFloor, 0, State->MaxSparseMipIndex + 1);
207 Цикл — for (int32 MipIndex = EffectiveTarget; MipIndex <= State->MaxSparseMipIndex; ++MipIndex)
209   Если (!State->SparseEligible[MipIndex])
211     Переходит к следующей итерации — continue;
213   Объявляет — const FTmvSparseMipCommitResult CommitResult = Backend->CommitMip(Request.Texture, MipIndex);
214   Если (CommitResult.StolenFromTexture && CommitResult.StolenFromTexture != Request.Texture)
216     Если (FTextureState* VictimState = States.Find(CommitResult.StolenFromTexture))
221       Записывает в VictimState->ResidentFloor значение FMath::Max(VictimState->ResidentFloor, CommitResult.StolenFromMip + 1)
227 Объявляет — int32 NewFloor = State->NumMips;
228 Цикл — for (int32 MipIndex = 0; MipIndex < State->NumMips; ++MipIndex)
230   Если (Backend->IsMipCommitted(Request.Texture, MipIndex))
232     Записывает в NewFloor значение MipIndex
233     Выходит из ближайшего цикла или switch — break;
236 Записывает в State->ResidentFloor значение NewFloor
```

<a id="sym-471193"></a>

## FTmvSparseOutputManager::RequestFullResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 239 · function

```
void FTmvSparseOutputManager::RequestFullResidency(FRHITexture * Texture)
```

AST · строки 239–267

```
241 Если (!Backend.IsValid() || !Texture)
243   Завершает вызов без значения
245 Объявляет — FScopeLock ScopeLock(&Lock);
246 Объявляет — FTextureState* State = States.Find(Texture);
247 Если (!State)
249   Завершает вызов без значения
251 Объявляет — const bool bWasPinned = (State->FullResidencyRefCount > 0);
252 Операция — ++State->FullResidencyRefCount
253 Если (!bWasPinned)
257   Вызывает Backend->SetTexturePinned(Texture, true)
259 Цикл — for (int32 MipIndex = 0; MipIndex <= State->MaxSparseMipIndex; ++MipIndex)
261   Если (State->SparseEligible[MipIndex])
263     Вызывает Backend->CommitMip(Texture, MipIndex)
266 Записывает в State->ResidentFloor значение 0
```

<a id="sym-471194"></a>

## FTmvSparseOutputManager::ReleaseFullResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 269 · function

```
void FTmvSparseOutputManager::ReleaseFullResidency(FRHITexture * Texture)
```

AST · строки 269–288

```
271 Если (!Texture)
273   Завершает вызов без значения
275 Объявляет — FScopeLock ScopeLock(&Lock);
276 Объявляет — FTextureState* State = States.Find(Texture);
277 Если (!State || State->FullResidencyRefCount == 0)
279   Завершает вызов без значения
281 Операция — --State->FullResidencyRefCount
282 Если (State->FullResidencyRefCount == 0 && Backend.IsValid())
286   Вызывает Backend->SetTexturePinned(Texture, false)
```

<a id="sym-471195"></a>

## FTmvSparseOutputManager::GetResidentFloor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 290 · function

```
int32 FTmvSparseOutputManager::GetResidentFloor(FRHITexture * Texture) const
```

AST · строки 290–298

```
292 Объявляет — FScopeLock ScopeLock(&Lock);
293 Если (const FTextureState* State = States.Find(Texture))
295   Возвращает State->ResidentFloor
297 Возвращает 0
```

<a id="sym-471196"></a>

## FTmvSparseOutputManager::Dump

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 300 · function

```
void FTmvSparseOutputManager::Dump(FOutputDevice & Ar) const
```

AST · строки 300–326

```
302 Объявляет — FScopeLock ScopeLock(&Lock);
303 Объявляет — const TCHAR* RhiName = GDynamicRHI ? GDynamicRHI->GetName() : TEXT("(null)");
304 Вызывает Ar.Logf(TEXT("FTmvSparseOutputManager: RHI=%s, IsSparseOutputMipEnabled=%s, BudgetMB=%d, MinBytesMB=%d, HysteresisSeconds=%d, DebugForceFloor=%d"), RhiName, UE::TmvMedia::IsSparseOutputMipEnabled() ? TEXT("true") : TEXT("false"), UE::TmvMedia::GetSparseOutputMipBudgetMB(), UE::TmvMedia::GetSparseOutputMipMinBytesMB(), UE::TmvMedia::GetSparseOutputMipHysteresisSeconds(), UE::TmvMedia::GetSparseOutputMipDebugForceFloor())
312 Если (!Backend.IsValid())
314   Вызывает Ar.Logf(TEXT("FTmvSparseOutputManager: no backend registered for running RHI; sparse-output path disabled."))
315   Завершает вызов без значения
317 Вызывает Ar.Logf(TEXT("FTmvSparseOutputManager: %d tracked textures, total committed bytes = %lld."), States.Num(), Backend->GetTotalCommittedBytes())
319 Перебор — for (const TPair<FRHITexture*, FTextureState>& Pair : States)
321   Объявляет — const FTextureState& State = Pair.Value;
322   Вызывает Ar.Logf(TEXT("  Texture %p: floor=%d, maxSparse=%d, fullResidencyRefs=%d"), Pair.Key, State.ResidentFloor, State.MaxSparseMipIndex, State.FullResidencyRefCount)
325 Вызывает Backend->Dump(Ar)
```

<a id="sym-471197"></a>

## __anona81dd05a0302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/SparseOutputMip/TmvSparseOutputManager.cpp, строка 336 · function

```
__anona81dd05a0302()
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Вызывает FTmvSparseOutputManager::Get().Dump(*GLog)
```

<a id="sym-471198"></a>

## FTmvMediaFrameMipBuffer::IsAllocatedVirtualized

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBuffer.cpp, строка 7 · function

```
bool FTmvMediaFrameMipBuffer::IsAllocatedVirtualized() const
```

AST · строки 7–11

```
9 Объявляет — const FTmvMediaTileResidency* Res = GetResidency();
10 Возвращает Res != nullptr && (Res->Capacity > 0 || Res->IsShared())
```

<a id="sym-471199"></a>

## UE::TmvMedia::IsVirtualizationEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 241 · function

```
bool UE::TmvMedia::IsVirtualizationEnabled()
```

Результат определяет оператор != для левого операнда GTmvVirtualizeMipBuffers и правого операнда 0.

AST · строки 241–244

```
243 Возвращает GTmvVirtualizeMipBuffers != 0
```

<a id="sym-471200"></a>

## UE::TmvMedia::GetMipBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 246 · function

```
int32 UE::TmvMedia::GetMipBudget(int32 MipLevel)
```

AST · строки 246–265

```
248 Объявляет — const int32 Base = GTmvMipBudgetBase;
253 Если (Base <= 0)
255   Возвращает 0
257 Если (MipLevel < 0)
259   Возвращает FMath::Max(GTmvMipBudgetMin, Base)
262 Объявляет — const int32 Shift = FMath::Min(MipLevel, 30);
263 Объявляет — const int32 Computed = (Base >> Shift);
264 Возвращает FMath::Max(GTmvMipBudgetMin, Computed)
```

<a id="sym-471201"></a>

## UE::TmvMedia::ComputeHeuristicMipBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 267 · function

```
int32 UE::TmvMedia::ComputeHeuristicMipBudget(int32 TileWidth,int32 TileHeight)
```

AST · строки 267–293

```
278 Объявляет — constexpr int64 UhdWidth = 3840;
279 Объявляет — constexpr int64 UhdHeight = 2160;
280 Если (TileWidth <= 0 || TileHeight <= 0)
282   Возвращает GTmvMipBudgetMin
284 Объявляет — const int64 ViewportArea = UhdWidth * UhdHeight;
285 Объявляет — const int64 TileArea = static_cast<int64>(TileWidth) * static_cast<int64>(TileHeight);
286 Объявляет — const int64 K = static_cast<int64>(FMath::Max(1, GTmvMipBudgetK));
290 Объявляет — const int64 Computed = (K * ViewportArea) / TileArea;
291 Объявляет — const int64 Clamped = FMath::Clamp<int64>(Computed, GTmvMipBudgetMin, static_cast<int64>(MAX_int32));
292 Возвращает static_cast<int32>(Clamped)
```

<a id="sym-471202"></a>

## UE::TmvMedia::IsGrowOnDemandEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 295 · function

```
bool UE::TmvMedia::IsGrowOnDemandEnabled()
```

Результат определяет оператор != для левого операнда GTmvGrowMipBuffersOnDemand и правого операнда 0.

AST · строки 295–298

```
297 Возвращает GTmvGrowMipBuffersOnDemand != 0
```

<a id="sym-471203"></a>

## UE::TmvMedia::GetMipBudgetMax

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 300 · function

```
int32 UE::TmvMedia::GetMipBudgetMax()
```

AST · строки 300–305

```
304 Возвращает GTmvMipBudgetMax
```

<a id="sym-471204"></a>

## UE::TmvMedia::IsSharedTilePoolEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 307 · function

```
bool UE::TmvMedia::IsSharedTilePoolEnabled()
```

Результат определяет оператор != для левого операнда GTmvUseSharedTilePool и правого операнда 0.

AST · строки 307–310

```
309 Возвращает GTmvUseSharedTilePool != 0
```

<a id="sym-471205"></a>

## UE::TmvMedia::IsSparseOutputMipEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 312 · function

```
bool UE::TmvMedia::IsSparseOutputMipEnabled()
```

Результат определяет оператор != для левого операнда GTmvSparseOutputMip и правого операнда 0.

AST · строки 312–315

```
314 Возвращает GTmvSparseOutputMip != 0
```

<a id="sym-471206"></a>

## UE::TmvMedia::GetSparseOutputMipMinBytesMB

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 317 · function

```
int32 UE::TmvMedia::GetSparseOutputMipMinBytesMB()
```

Возвращает результат FMath::Max с аргументами 0, GTmvSparseOutputMipMinBytesMB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает FMath::Max(0, GTmvSparseOutputMipMinBytesMB)
```

<a id="sym-471207"></a>

## UE::TmvMedia::GetSparseOutputMipBudgetMB

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 322 · function

```
int32 UE::TmvMedia::GetSparseOutputMipBudgetMB()
```

Возвращает результат FMath::Max с аргументами 0, GTmvSparseOutputMipBudgetMB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает FMath::Max(0, GTmvSparseOutputMipBudgetMB)
```

<a id="sym-471208"></a>

## UE::TmvMedia::GetSparseOutputMipHysteresisSeconds

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 327 · function

```
int32 UE::TmvMedia::GetSparseOutputMipHysteresisSeconds()
```

Возвращает результат FMath::Max с аргументами 0, GTmvSparseOutputMipHysteresisSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает FMath::Max(0, GTmvSparseOutputMipHysteresisSeconds)
```

<a id="sym-471209"></a>

## UE::TmvMedia::GetSparseOutputMipDebugForceFloor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 332 · function

```
int32 UE::TmvMedia::GetSparseOutputMipDebugForceFloor()
```

AST · строки 332–336

```
335 Возвращает GTmvSparseOutputMipDebugForceFloor
```

<a id="sym-471210"></a>

## UE::TmvMediaMipBufferStats::Private::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 347 · function

```
FRegistry & UE::TmvMediaMipBufferStats::Private::Get()
```

Границы Ctags · строки 347–351

```
349 Объявляет — static FRegistry R;
350 Возвращает R
```

<a id="sym-471211"></a>

## UE::TmvMediaMipBufferStats::Private::RegisterAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 353 · function

```
void UE::TmvMediaMipBufferStats::Private::RegisterAllocation(const FTmvMediaFrameMipBuffer * InBuffer,const FTmvMediaFrameMipInfo & InMipInfo,SIZE_T AllocSize)
```

AST · строки 353–376

```
355 Если (!InBuffer)
357   Завершает вызов без значения
359 Объявляет — FRegistry& R = Get();
360 Объявляет — int32 NewCount = 0;
362 Объявляет — FScopeLock Lock(&R.Cs);
363 Вызывает R.Live.Add(InBuffer)
364 Записывает в NewCount значение R.Live.Num()
366 Если (GTmvLogMipBufferStats)
368   Вызывает UE_LOGF(LogTmvMedia, Display, "TmvMipBuffer.Alloc layout=%ls mip=%d res=%dx%d tiles=%dx%d size=%.2fMB live=%d", InMipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled ? TEXT("Tiled") : TEXT("ScanLine"), InMipInfo.MipLevel, InMipInfo.Width, InMipInfo.Height, InMipInfo.NumTiles.X, InMipInfo.NumTiles.Y, double(AllocSize) / (1024.0 * 1024.0), NewCount)
```

<a id="sym-471212"></a>

## UE::TmvMediaMipBufferStats::Private::DeregisterAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 378 · function

```
void UE::TmvMediaMipBufferStats::Private::DeregisterAllocation(const FTmvMediaFrameMipBuffer * InBuffer)
```

AST · строки 378–399

```
380 Если (!InBuffer)
382   Завершает вызов без значения
384 Объявляет — const SIZE_T Size = InBuffer->GetAllocatedBufferSize();
385 Объявляет — const int32 Mip = InBuffer->GetMipInfoRef().MipLevel;
386 Объявляет — FRegistry& R = Get();
387 Объявляет — int32 NewCount = 0;
389 Объявляет — FScopeLock Lock(&R.Cs);
390 Вызывает R.Live.Remove(InBuffer)
391 Записывает в NewCount значение R.Live.Num()
393 Если (GTmvLogMipBufferStats)
395   Вызывает UE_LOGF(LogTmvMedia, Display, "TmvMipBuffer.Free mip=%d size=%.2fMB live=%d", Mip, double(Size) / (1024.0 * 1024.0), NewCount)
```

<a id="sym-471213"></a>

## UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 401 · function

```
void UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(FTmvMediaFrameMipBuffer * InBuffer)
```

AST · строки 401–408

```
406 Вызывает DeregisterAllocation(InBuffer)
407 Операция — delete InBuffer
```

<a id="sym-471214"></a>

## UE::TmvMediaMipBufferStats::Private::__anon9b397ab10102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 414 · function

```
UE::TmvMediaMipBufferStats::Private::__anon9b397ab10102()
```

Лямбда AST · строки 414–493

```
413 Захват лямбды — []
415 Объявляет — FRegistry& R = Get();
416 Объявляет — FScopeLock Lock(&R.Cs);
418 Объявляет — int64 TotalBytes = 0;
419 Объявляет — int64 SharedPoolBytes = 0;
420 Объявляет — TMap<int32, int64> BytesByMip;
421 Объявляет — TMap<int32, int32> CountByMip;
422 Объявляет — TMap<ETmvMediaFrameBufferLayout, int64> BytesByLayout;
423 Объявляет — TSet<const void*> CountedSharedPools;
424 Перебор — for (const FTmvMediaFrameMipBuffer* B : R.Live)
426   Если (!B)
428     Переходит к следующей итерации — continue;
430   Объявляет — SIZE_T S = B->GetAllocatedBufferSize();
431   Объявляет — const FTmvMediaFrameMipInfo& MI = B->GetMipInfoRef();
435   Объявляет — const FTmvMediaTileResidency* Residency = B->GetResidency();
436   Если (S == 0 && Residency && Residency->IsShared() && Residency->SharedPool.IsValid())
438     Объявляет — const void* PoolPtr = Residency->SharedPool.Get();
439     Если (!CountedSharedPools.Contains(PoolPtr))
441       Вызывает CountedSharedPools.Add(PoolPtr)
442       Объявляет — const SIZE_T PoolBytes = Residency->SharedPool->GetAllocatedBufferSize();
443       Обновляет SharedPoolBytes операцией += с PoolBytes
444       Обновляет TotalBytes операцией += с PoolBytes
445       Обновляет BytesByMip.FindOrAdd(MI.MipLevel) операцией += с PoolBytes
447     Операция — CountByMip.FindOrAdd(MI.MipLevel)++
448     Обновляет BytesByLayout.FindOrAdd(MI.Layout) операцией += с 0
449     Переходит к следующей итерации — continue;
452   Обновляет TotalBytes операцией += с S
453   Обновляет BytesByMip.FindOrAdd(MI.MipLevel) операцией += с S
454   Операция — CountByMip.FindOrAdd(MI.MipLevel)++
455   Обновляет BytesByLayout.FindOrAdd(MI.Layout) операцией += с S
458 Вызывает UE_LOGF(LogTmvMedia, Display, "=== TmvMedia mip buffer stats ===")
459 Вызывает UE_LOGF(LogTmvMedia, Display, "Live buffers: %d, total: %.2f MB (%.3f GB) [shared pools: %.2f MB]", R.Live.Num(), double(TotalBytes) / (1024.0 * 1024.0), double(TotalBytes) / (1024.0 * 1024.0 * 1024.0), double(SharedPoolBytes) / (1024.0 * 1024.0))
465 Объявляет — const int64 TiledBytes = BytesByLayout.FindRef(ETmvMediaFrameBufferLayout::Tiled);
466 Объявляет — const int64 ScanLineBytes = BytesByLayout.FindRef(ETmvMediaFrameBufferLayout::ScanLine);
467 Вызывает UE_LOGF(LogTmvMedia, Display, "  Tiled: %.2f MB, ScanLine: %.2f MB", double(TiledBytes) / (1024.0 * 1024.0), double(ScanLineBytes) / (1024.0 * 1024.0))
471 Объявляет — TArray<int32> Mips;
472 Вызывает BytesByMip.GetKeys(Mips)
473 Вызывает Mips.Sort()
474 Перебор — for (int32 M : Mips)
476   Объявляет — const int64 Bytes = BytesByMip[M];
477   Объявляет — const int32 Count = CountByMip[M];
478   Вызывает UE_LOGF(LogTmvMedia, Display, "  mip %d: %.2f MB across %d buffers (avg %.2f MB each)", M, double(Bytes) / (1024.0 * 1024.0), Count, double(Bytes) / FMath::Max(1, Count) / (1024.0 * 1024.0))
491 Вызывает UE_LOGF(LogTmvMedia, Display, "=== TmvMedia sparse-output residency ===")
492 Вызывает FTmvSparseOutputManager::Get().Dump(*GLog)
```

<a id="sym-471215"></a>

## FTmvMediaFrameMipBufferPool::~FTmvMediaFrameMipBufferPool

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 496 · function

```
FTmvMediaFrameMipBufferPool::~FTmvMediaFrameMipBufferPool()
```

AST · строки 496–516

```
498 Объявляет — FScopeLock ScopeLock(&MemoryPoolCriticalSection);
501 Вызывает ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([InMemoryPool = MemoryPool](FRHICommandListImmediate& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, FTmvMediaFrameMipBuffer_ReleaseMemoryPool); TArray<SIZE_T> KeysForIteration; InMemoryPool.GetKeys(KeysForIteration); for (SIZE_T Key : KeysForIteration) { TArray<FTmvMediaFrameMipBuffer*> AllValues; InMemoryPool.MultiFind(Key, AllValues); for (FTmvMediaFrameMipBuffer* MemoryPoolItem : AllValues) { UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(MemoryPoolItem); } } })
```

<a id="sym-471216"></a>

## FTmvMediaFrameMipBufferPool::~FTmvMediaFrameMipBufferPool::__anon9b397ab10202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 502 · function

```
FTmvMediaFrameMipBufferPool::~FTmvMediaFrameMipBufferPool::__anon9b397ab10202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 502–515

```
501 Захват лямбды — [InMemoryPool = MemoryPool]
503 Вызывает SCOPED_DRAW_EVENT(RHICmdList, FTmvMediaFrameMipBuffer_ReleaseMemoryPool)
504 Объявляет — TArray<SIZE_T> KeysForIteration;
505 Вызывает InMemoryPool.GetKeys(KeysForIteration)
506 Перебор — for (SIZE_T Key : KeysForIteration)
508   Объявляет — TArray<FTmvMediaFrameMipBuffer*> AllValues;
509   Вызывает InMemoryPool.MultiFind(Key, AllValues)
510   Перебор — for (FTmvMediaFrameMipBuffer* MemoryPoolItem : AllValues)
512     Вызывает UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(MemoryPoolItem)
```

<a id="sym-471217"></a>

## FTmvMediaFrameMipBufferPool::AcquireBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 518 · function

```
FTmvMediaFrameMipBufferHandle FTmvMediaFrameMipBufferPool::AcquireBuffer(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 518–630

```
524 Объявляет — const SIZE_T AllocSize = InMipInfo.GetBudgetedMemorySizeInBytes();
526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TmvConverter.AllocBuffer %llu"), static_cast<uint64>(AllocSize)))
527 Объявляет — TWeakPtr<FTmvMediaFrameMipBufferPool, ESPMode::ThreadSafe> BufferPoolWeak = AsWeak();
534 Объявляет — auto BufferDeleter = [BufferPoolWeak](FTmvMediaFrameMipBuffer* InBufferToRelease) { if (TSharedPtr<FTmvMediaFrameMipBufferPool, ESPMode::ThreadSafe> BufferPool = BufferPoolWeak.Pin()) { const SIZE_T CurrentSize = InBufferToRelease ? InBufferToRelease->GetAllocatedBufferSize() : 0; BufferPool->ReleaseBuffer(CurrentSize, InBufferToRelease); } else { ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([InBufferToRelease](FRHICommandListImmediate& RHICmdList) { UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(InBufferToRelease); }); } };
553 Объявляет — const bool bWantStructured = InMipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled || (InMipInfo.Layout == ETmvMediaFrameBufferLayout::ScanLine && GTmvUseStructuredBufferForScanline != 0);
559 Объявляет — FTmvMediaFrameMipBufferHandle AllocatedBuffer;
565 Объявляет — FTmvMediaFrameMipBuffer* BufferToDiscard = nullptr;
567 Объявляет — FScopeLock ScopeLock(&MemoryPoolCriticalSection);
568 Если (FTmvMediaFrameMipBuffer** FoundBuffer = MemoryPool.Find(AllocSize))
574   Объявляет — const bool bVariantMatches = ((*FoundBuffer)->IsStructuredBuffer() == bWantStructured);
575   Если (bVariantMatches && (*FoundBuffer)->TryUpdateMipInfo(InMipInfo))
577     Записывает в AllocatedBuffer значение MakeShareable(*FoundBuffer, MoveTemp(BufferDeleter))
579   Иначе
581     Записывает в BufferToDiscard значение *FoundBuffer
583   Вызывает MemoryPool.Remove(AllocSize, *FoundBuffer)
587 Если (BufferToDiscard)
589   Вызывает ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([BufferToDiscard](FRHICommandListImmediate& RHICmdList) { UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(BufferToDiscard); })
595 Если (!AllocatedBuffer)
597   Объявляет — FTmvMediaFrameMipBuffer* NewBuffer;
599   Если (bWantStructured)
601     Записывает в NewBuffer значение new FTmvMediaFrameMipStructuredBuffer()
603   Иначе
605     Записывает в NewBuffer значение new FTmvMediaFrameMipTextureBuffer()
608   Если (!NewBuffer->RequestAllocation(InMipInfo))
610     Операция — delete NewBuffer
611     Возвращает nullptr
614   Вызывает UE::TmvMediaMipBufferStats::Private::RegisterAllocation(NewBuffer, InMipInfo, AllocSize)
617   Записывает в AllocatedBuffer значение MakeShareable(NewBuffer, MoveTemp(BufferDeleter))
624 Если (AllocatedBuffer)
626   Вызывает AllocatedBuffer->ResetUploadTracking()
629 Возвращает AllocatedBuffer
```

<a id="sym-471218"></a>

## FTmvMediaFrameMipBufferPool::AcquireBuffer::__anon9b397ab10302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 535 · function

```
FTmvMediaFrameMipBufferPool::AcquireBuffer::__anon9b397ab10302(FTmvMediaFrameMipBuffer* InBufferToRelease)
```

Лямбда AST · строки 535–548

```
534 Захват лямбды — [BufferPoolWeak]
536 Если (TSharedPtr<FTmvMediaFrameMipBufferPool, ESPMode::ThreadSafe> BufferPool = BufferPoolWeak.Pin())
538   Объявляет — const SIZE_T CurrentSize = InBufferToRelease ? InBufferToRelease->GetAllocatedBufferSize() : 0;
539   Вызывает BufferPool->ReleaseBuffer(CurrentSize, InBufferToRelease)
541 Иначе
543   Вызывает ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([InBufferToRelease](FRHICommandListImmediate& RHICmdList) { UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(InBufferToRelease); })
```

<a id="sym-471219"></a>

## FTmvMediaFrameMipBufferPool::AcquireBuffer::__anon9b397ab10302::__anon9b397ab10402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 544 · function

```
FTmvMediaFrameMipBufferPool::AcquireBuffer::__anon9b397ab10302::__anon9b397ab10402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [InBufferToRelease]
545 Вызывает UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(InBufferToRelease)
```

<a id="sym-471220"></a>

## FTmvMediaFrameMipBufferPool::AcquireBuffer::__anon9b397ab10502

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 590 · function

```
FTmvMediaFrameMipBufferPool::AcquireBuffer::__anon9b397ab10502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 590–592

```
589 Захват лямбды — [BufferToDiscard]
591 Вызывает UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(BufferToDiscard)
```

<a id="sym-471221"></a>

## FTmvMediaFrameMipBufferPool::ReleaseBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 632 · function

```
void FTmvMediaFrameMipBufferPool::ReleaseBuffer(SIZE_T InAllocSize,FTmvMediaFrameMipBuffer * InBuffer)
```

AST · строки 632–658

```
634 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.ReturnPoolItem")
640 Объявляет — bool bAcceptIntoPool = false;
642 Объявляет — FScopeLock ScopeLock(&MemoryPoolCriticalSection);
643 Объявляет — const int32 ExistingForSize = MemoryPool.Num(InAllocSize);
644 Если (GTmvMaxPooledBuffersPerSize > 0 && ExistingForSize < GTmvMaxPooledBuffersPerSize)
646   Вызывает MemoryPool.Add(InAllocSize, InBuffer)
647   Записывает в bAcceptIntoPool значение true
651 Если (!bAcceptIntoPool)
653   Вызывает ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([InBuffer](FRHICommandListImmediate& RHICmdList) { UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(InBuffer); })
```

<a id="sym-471222"></a>

## FTmvMediaFrameMipBufferPool::ReleaseBuffer::__anon9b397ab10602

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipBufferPool.cpp, строка 654 · function

```
FTmvMediaFrameMipBufferPool::ReleaseBuffer::__anon9b397ab10602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [InBuffer]
655 Вызывает UE::TmvMediaMipBufferStats::Private::DeletePooledBuffer(InBuffer)
```

<a id="sym-471223"></a>

## FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 9 · prototype

```
FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471224"></a>

## FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 11 · function

```
FTmvMediaFrameMipImageBuffer::FTmvMediaFrameMipImageBuffer(const TSharedPtr<FImage> & InImage,int32 InMipLevel)
```

AST · строки 11–19

```
13 Если (InImage)
15   Записывает в AllocatedBufferSize значение InImage->GetImageSizeBytes()
16   Вызывает UE::TmvMedia::FrameUtils::PopulateMipInfoFromImageInfo(InMipLevel, *InImage, MipInfo)
17   Вызывает PlaneImages.Add(InImage)
```

<a id="sym-471225"></a>

## FTmvMediaFrameMipImageBuffer::~FTmvMediaFrameMipImageBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 21 · prototype

```
FTmvMediaFrameMipImageBuffer::~FTmvMediaFrameMipImageBuffer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471226"></a>

## FTmvMediaFrameMipImageBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 23 · function

```
bool FTmvMediaFrameMipImageBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 23–28

```
26 Вызывает ensureMsgf(false, TEXT("FTmvMediaFrameMipImageBuffer::RequestAllocation is not implemented."))
27 Возвращает false
```

<a id="sym-471227"></a>

## FTmvMediaFrameMipImageBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 30 · function

```
void * FTmvMediaFrameMipImageBuffer::GetMappedBuffer()
```

AST · строки 30–39

```
34 Если (PlaneImages.Num() == 1 && PlaneImages.IsValidIndex(0) && PlaneImages[0])
36   Возвращает PlaneImages[0]->GetPixelPointer(0,0)
38 Возвращает nullptr
```

<a id="sym-471228"></a>

## FTmvMediaFrameMipImageBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 41 · function

```
void * FTmvMediaFrameMipImageBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

AST · строки 41–50

```
44 Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(InComponentIndex);
45 Если (PlaneImages.IsValidIndex(PlaneIndex) && PlaneImages[PlaneIndex])
47   Возвращает PlaneImages[PlaneIndex]->GetPixelPointer(0,0)
49 Возвращает nullptr
```

<a id="sym-471229"></a>

## FTmvMediaFrameMipImageBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipImageBuffer.cpp, строка 52 · function

```
FShaderResourceViewRHIRef FTmvMediaFrameMipImageBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–55

```
54 Возвращает nullptr
```

<a id="sym-471230"></a>

## FTmvMediaFrameMipMemoryBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.cpp, строка 8 · function

```
bool FTmvMediaFrameMipMemoryBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 8–37

```
11 Объявляет — TArray<TSharedPtr<FPlaneTextureBuffer>> NewPlaneBuffers;
12 Вызывает NewPlaneBuffers.Reserve(InMipInfo.Planes.Num())
14 Перебор — for (const FTmvMediaFramePlaneInfo& PlaneInfo : InMipInfo.Planes)
17   Если (PlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Interleaved)
19     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Failed to allocate a buffer for plane: interleaved layouts are not implemented yet.")
20     Возвращает false
24   Объявляет — const uint64 CpuBufferSize = static_cast<uint64>(PlaneInfo.Stride) * static_cast<uint64>(PlaneInfo.NumLines);
26   Объявляет — TSharedPtr<FPlaneTextureBuffer> NewPlaneBuffer = MakeShared<FPlaneTextureBuffer>();
27   Вызывает NewPlaneBuffer->Buffer.SetNum(CpuBufferSize)
28   Записывает в NewPlaneBuffer->Pitch значение PlaneInfo.Stride
29   Вызывает NewPlaneBuffers.Add(NewPlaneBuffer)
33 Записывает в MipInfo значение InMipInfo
34 Записывает в AllocatedBufferSize значение InMipInfo.GetMemorySizeInBytes()
35 Записывает в PlaneBuffers значение NewPlaneBuffers
36 Возвращает true
```

<a id="sym-471231"></a>

## FTmvMediaFrameMipMemoryBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.cpp, строка 39 · function

```
void * FTmvMediaFrameMipMemoryBuffer::GetMappedBuffer()
```

AST · строки 39–48

```
43 Если (PlaneBuffers.Num() == 1 && PlaneBuffers.IsValidIndex(0) && PlaneBuffers[0])
45   Возвращает PlaneBuffers[0]->Buffer.GetData()
47 Возвращает nullptr
```

<a id="sym-471232"></a>

## FTmvMediaFrameMipMemoryBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.cpp, строка 50 · function

```
void * FTmvMediaFrameMipMemoryBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

AST · строки 50–59

```
53 Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(InComponentIndex);
54 Если (PlaneBuffers.IsValidIndex(PlaneIndex) && PlaneBuffers[PlaneIndex])
56   Возвращает PlaneBuffers[PlaneIndex]->Buffer.GetData()
58 Возвращает nullptr
```

<a id="sym-471233"></a>

## FTmvMediaFrameMipMemoryBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.cpp, строка 61 · function

```
FShaderResourceViewRHIRef FTmvMediaFrameMipMemoryBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–64

```
63 Возвращает nullptr
```

<a id="sym-471234"></a>

## FTmvMediaFrameMipMemoryBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 18 · prototype

```
bool FTmvMediaFrameMipMemoryBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471230)

Комментарий исходника

```
~ Begin FTmvMediaFrameMipBuffer
```

<a id="sym-471235"></a>

## FTmvMediaFrameMipMemoryBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 19 · function

```
void FTmvMediaFrameMipMemoryBuffer::WaitAllocation()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-471236"></a>

## FTmvMediaFrameMipMemoryBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 20 · function

```
bool FTmvMediaFrameMipMemoryBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-471237"></a>

## FTmvMediaFrameMipMemoryBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 21 · prototype

```
void * FTmvMediaFrameMipMemoryBuffer::GetMappedBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471231)

<a id="sym-471238"></a>

## FTmvMediaFrameMipMemoryBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 22 · prototype

```
void * FTmvMediaFrameMipMemoryBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471232)

<a id="sym-471239"></a>

## FTmvMediaFrameMipMemoryBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 23 · prototype

```
FShaderResourceViewRHIRef FTmvMediaFrameMipMemoryBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471233)

<a id="sym-471240"></a>

## FTmvMediaFrameMipMemoryBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 24 · function

```
void FTmvMediaFrameMipMemoryBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-471241"></a>

## FTmvMediaFrameMipMemoryBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipMemoryBuffer.h, строка 25 · function

```
bool FTmvMediaFrameMipMemoryBuffer::IsValidForRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-471242"></a>

## FTmvMediaFrameMipStructuredBuffer::FTmvMediaFrameMipStructuredBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 54 · function

```
FTmvMediaFrameMipStructuredBuffer::FTmvMediaFrameMipStructuredBuffer()
```

AST · строки 54–59

```
56 Объявляет — constexpr bool bIsManualReset = true;
57 Записывает в AllocationReadyEvent значение FPlatformProcess::GetSynchEventFromPool(bIsManualReset)
58 Вызывает check(AllocationReadyEvent)
```

<a id="sym-471243"></a>

## FTmvMediaFrameMipStructuredBuffer::~FTmvMediaFrameMipStructuredBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 61 · function

```
FTmvMediaFrameMipStructuredBuffer::~FTmvMediaFrameMipStructuredBuffer()
```

AST · строки 61–88

```
69 Если (IsSharedMode())
71   Если (SharedPool.IsValid() && SharedOwnerHandle.IsValid())
73     Вызывает FTmvSharedTilePoolManager::Get().ReleaseOwner(SharedPool, SharedOwnerHandle)
75   Вызывает FPlatformProcess::ReturnSynchEventToPool(AllocationReadyEvent)
76   Завершает вызов без значения
80 Если (UploadBufferRef && UploadBufferMapped)
82   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.ReleasePoolItem")
83   Вызывает FRHICommandListImmediate::Get().UnlockBuffer(UploadBufferRef)
84   Записывает в UploadBufferMapped значение nullptr
87 Вызывает FPlatformProcess::ReturnSynchEventToPool(AllocationReadyEvent)
```

<a id="sym-471244"></a>

## FTmvMediaFrameMipStructuredBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 90 · function

```
bool FTmvMediaFrameMipStructuredBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 90–190

```
92 Записывает в MipInfo значение InMipInfo
97 Если (InMipInfo.IsVirtualized() && InMipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled && UE::TmvMedia::IsSharedTilePoolEnabled())
101   Объявляет — const int32 InitialBudget = InMipInfo.GetBudgetedSlotCount();
102   Записывает в SharedPool значение FTmvSharedTilePoolManager::Get().GetOrCreatePool(InMipInfo, InitialBudget)
103   Если (SharedPool.IsValid())
105     Записывает в SharedOwnerHandle значение SharedPool->RegisterOwner()
106     Вызывает Residency.InitializeShared(SharedPool, SharedOwnerHandle)
107     Записывает в AllocatedBufferSize значение 0
108     Вызывает AllocationReadyEvent->Trigger()
109     Возвращает true
118 Записывает в AllocatedBufferSize значение InMipInfo.GetBudgetedMemorySizeInBytes()
119 Если (InMipInfo.IsVirtualized())
121   Вызывает Residency.Initialize(InMipInfo.GetBudgetedSlotCount())
123 Иначе
125   Вызывает Residency.Initialize(0)
129 Если (AllocatedBufferSize > MAX_uint32)
131   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Mip Structured Buffers larger than 4 Gb are not supported. Requested size: %llu", static_cast<uint64>(AllocatedBufferSize))
134   Возвращает false
138 Если (InMipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled && InMipInfo.GetAllPlaneMemorySizeInBytes() > static_cast<SIZE_T>(MAX_int32))
140   Вызывает UE_LOGF(LogTmvMedia, Error, "The tile buffer stride (%llu bytes) exceed 2 GB limit. This is not supported by the conversion shader.", static_cast<uint64>(InMipInfo.GetAllPlaneMemorySizeInBytes()))
143   Возвращает false
147 Вызывает ENQUEUE_RENDER_COMMAND(CreatePooledBuffer)([this, AllocSize = AllocatedBufferSize](FRHICommandListImmediate& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TmvConverter.AllocBuffer_RenderThread %llu"), static_cast<uint64>(AllocSize))); RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvConverter_AllocateBuffer, "TmvConverter.MipRender.AllocateBuffer"); constexpr uint32 Stride = sizeof(uint16) * 2; // Distance in bytes between the elements of the buffer. { const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.UploadBuffer"), AllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); UploadBufferRef = RHICmdList.CreateBuffer(CreateDesc); UploadBufferMapped = RHICmdList.LockBuffer(UploadBufferRef, 0, AllocSize, RLM_WriteOnly); if (bTmvConverterUseUploadHeap) { // The upload buffer will remain in CopySrc state. RHICmdList.Transition(FRHITransitionInfo(UploadBufferRef, CreateDesc.InitialState, ERHIAccess::CopySrc)); } } if (bTmvConverterUseUploadHeap) { const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.DestBuffer"), AllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); ShaderAccessBufferRef = RHICmdList.CreateBuffer(CreateDesc); ShaderResourceView = RHICmdList.CreateShaderResourceView(ShaderAccessBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(ShaderAccessBufferRef)); } else { // Creating a ShaderResourceView (SRV) from a buffer that remains locked (mapped) on the CPU can be invalid. // Buffers should typically be unlocked before being used by the GPU as SRVs to avoid synchronization and undefined behavior issues. ShaderResourceView = RHICmdList.CreateShaderResourceView(UploadBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(UploadBufferRef)); } AllocationReadyEvent->Trigger(); })
189 Возвращает true
```

<a id="sym-471245"></a>

## FTmvMediaFrameMipStructuredBuffer::RequestAllocation::__anon4e9ea8ac0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 148 · function

```
FTmvMediaFrameMipStructuredBuffer::RequestAllocation::__anon4e9ea8ac0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 148–188

```
147 Захват лямбды — [this, AllocSize = AllocatedBufferSize]
149 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TmvConverter.AllocBuffer_RenderThread %llu"), static_cast<uint64>(AllocSize)))
151 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvConverter_AllocateBuffer, "TmvConverter.MipRender.AllocateBuffer")
153 Объявляет — constexpr uint32 Stride = sizeof(uint16) * 2;
156 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.UploadBuffer"), AllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
160 Записывает в UploadBufferRef значение RHICmdList.CreateBuffer(CreateDesc)
161 Записывает в UploadBufferMapped значение RHICmdList.LockBuffer(UploadBufferRef, 0, AllocSize, RLM_WriteOnly)
163 Если (bTmvConverterUseUploadHeap)
166   Вызывает RHICmdList.Transition(FRHITransitionInfo(UploadBufferRef, CreateDesc.InitialState, ERHIAccess::CopySrc))
170 Если (bTmvConverterUseUploadHeap)
172   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.DestBuffer"), AllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
177   Записывает в ShaderAccessBufferRef значение RHICmdList.CreateBuffer(CreateDesc)
178   Записывает в ShaderResourceView значение RHICmdList.CreateShaderResourceView(ShaderAccessBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(ShaderAccessBufferRef))
180 Иначе
184   Записывает в ShaderResourceView значение RHICmdList.CreateShaderResourceView(UploadBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(UploadBufferRef))
187 Вызывает AllocationReadyEvent->Trigger()
```

<a id="sym-471246"></a>

## FTmvMediaFrameMipStructuredBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 192 · function

```
void FTmvMediaFrameMipStructuredBuffer::WaitAllocation()
```

AST · строки 192–211

```
205 Если (SharedPool.IsValid())
207   Вызывает SharedPool->WaitForReady()
208   Завершает вызов без значения
210 Вызывает AllocationReadyEvent->Wait()
```

<a id="sym-471247"></a>

## FTmvMediaFrameMipStructuredBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 213 · function

```
bool FTmvMediaFrameMipStructuredBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 213–257

```
219 Если (IsSharedMode())
221   Возвращает false
229 Если (MipInfo.Layout != InMipInfo.Layout || InMipInfo.GetBudgetedMemorySizeInBytes() > AllocatedBufferSize)
231   Возвращает false
234 Объявляет — const bool bWasVirtualized = MipInfo.IsVirtualized();
235 Объявляет — const bool bNowVirtualized = InMipInfo.IsVirtualized();
236 Записывает в MipInfo значение InMipInfo
240 Если (bNowVirtualized)
242   Объявляет — const int32 NewCapacity = InMipInfo.GetBudgetedSlotCount();
243   Если (!bWasVirtualized || Residency.Capacity != NewCapacity)
245     Вызывает Residency.Initialize(NewCapacity)
247   Иначе
249     Вызывает Residency.Reset()
252 Иначе
252   Если (bWasVirtualized)
254     Вызывает Residency.Initialize(0)
256 Возвращает true
```

<a id="sym-471248"></a>

## FTmvMediaFrameMipStructuredBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 259 · function

```
void * FTmvMediaFrameMipStructuredBuffer::GetMappedBuffer()
```

AST · строки 259–266

```
261 Если (IsSharedMode())
263   Возвращает SharedPool.IsValid() ? SharedPool->GetMappedBuffer() : nullptr
265 Возвращает UploadBufferMapped
```

<a id="sym-471249"></a>

## FTmvMediaFrameMipStructuredBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 268 · function

```
void * FTmvMediaFrameMipStructuredBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

AST · строки 268–299

```
276 Объявляет — void* MappedBase = IsSharedMode() ? (SharedPool.IsValid() ? SharedPool->GetMappedBuffer() : nullptr) : UploadBufferMapped;
279 Если (!MappedBase)
286   Вызывает UE_LOGF(LogTmvMedia, Warning, "FTmvMediaFrameMipStructuredBuffer.GetPlaneBufferForComponent[%d] mip=%d: MappedBase=null shared=%d poolReady=%d", InComponentIndex, MipInfo.MipLevel, (int32)IsSharedMode(), IsSharedMode() && SharedPool.IsValid() ? (int32)SharedPool->IsReady() : -1)
290   Возвращает nullptr
292 Объявляет — SIZE_T PlaneBufferOffset = 0;
293 Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(InComponentIndex);
294 Если (MipInfo.GetPlaneBufferOffset(PlaneIndex, PlaneBufferOffset))
296   Возвращает static_cast<uint8*>(MappedBase) + PlaneBufferOffset
298 Возвращает nullptr
```

<a id="sym-471250"></a>

## FTmvMediaFrameMipStructuredBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 301 · function

```
FShaderResourceViewRHIRef FTmvMediaFrameMipStructuredBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

AST · строки 301–308

```
303 Если (IsSharedMode())
305   Возвращает SharedPool.IsValid() ? SharedPool->GetShaderResourceView() : FShaderResourceViewRHIRef()
307 Возвращает ShaderResourceView
```

<a id="sym-471251"></a>

## UE::TmvMediaFrameMipStructuredBuffer::Private::CalculateScanLineBufferRegionsToCopy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 332 · function

```
TArray<FBufferRegion> UE::TmvMediaFrameMipStructuredBuffer::Private::CalculateScanLineBufferRegionsToCopy(const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,bool bXClipPerRow)
```

AST · строки 332–431

```
337 Объявляет — TArray<FBufferRegion> BufferRegionsToCopy;
338 Если (InTileRegions.IsEmpty() || InTmvMipInfo.Planes.IsEmpty())
340   Возвращает BufferRegionsToCopy
343 Объявляет — const int32 TileWidth = InTmvMipInfo.TileWidth;
344 Объявляет — const int32 TileHeight = InTmvMipInfo.TileHeight;
345 Если (TileHeight <= 0 || TileWidth <= 0)
347   Возвращает BufferRegionsToCopy
352 Вызывает BufferRegionsToCopy.Reserve(InTileRegions.Num() * InTmvMipInfo.Planes.Num())
354 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InTmvMipInfo.Planes.Num(); ++PlaneIndex)
356   Объявляет — const FTmvMediaFramePlaneInfo& PlaneInfo = InTmvMipInfo.Planes[PlaneIndex];
357   Объявляет — SIZE_T PlaneBufferOffset = 0;
358   Если (!InTmvMipInfo.GetPlaneBufferOffset(PlaneIndex, PlaneBufferOffset))
360     Переходит к следующей итерации — continue;
362   Объявляет — const int32 WidthRatio = PlaneInfo.WidthRatio > 0 ? PlaneInfo.WidthRatio : 1;
363   Объявляет — const int32 HeightRatio = PlaneInfo.HeightRatio > 0 ? PlaneInfo.HeightRatio : 1;
364   Объявляет — const int64 Stride = PlaneInfo.Stride;
365   Объявляет — const int32 NumLines = PlaneInfo.NumLines;
366   Объявляет — const int32 PlaneWidth = static_cast<int32>(PlaneInfo.Width);
371   Объявляет — const bool bPlaneCanXClip = bXClipPerRow && PlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Packed && PlaneInfo.NumComponents > 0 && PlaneWidth > 0;
377   Объявляет — const int64 BytesPerSample = bPlaneCanXClip ? static_cast<int64>(PlaneInfo.NumComponents) * static_cast<int64>(PlaneInfo.GetBytesPerComponent()) : 0;
381   Перебор — for (const FIntRect& TileRegion : InTileRegions)
383     Объявляет — const int32 PixelYMin = TileRegion.Min.Y * TileHeight;
384     Объявляет — const int32 PixelYMax = TileRegion.Max.Y * TileHeight;
386     Объявляет — const int32 PlaneYMin = FMath::Clamp(PixelYMin / HeightRatio, 0, NumLines);
387     Объявляет — const int32 PlaneYMax = FMath::Clamp(PixelYMax / HeightRatio, 0, NumLines);
388     Если (PlaneYMax <= PlaneYMin)
390       Переходит к следующей итерации — continue;
393     Если (bPlaneCanXClip)
395       Объявляет — const int32 PixelXMin = TileRegion.Min.X * TileWidth;
396       Объявляет — const int32 PixelXMax = TileRegion.Max.X * TileWidth;
397       Объявляет — const int32 PlaneXMin = FMath::Clamp(PixelXMin / WidthRatio, 0, PlaneWidth);
398       Объявляет — const int32 PlaneXMax = FMath::Clamp(PixelXMax / WidthRatio, 0, PlaneWidth);
399       Если (PlaneXMax <= PlaneXMin)
401         Переходит к следующей итерации — continue;
404       Объявляет — const int64 RowStartByte = static_cast<int64>(PlaneXMin) * BytesPerSample;
405       Объявляет — const int64 RowSize = static_cast<int64>(PlaneXMax - PlaneXMin) * BytesPerSample;
406       Если (RowSize <= 0)
408         Переходит к следующей итерации — continue;
411       Цикл — for (int32 Y = PlaneYMin; Y < PlaneYMax; ++Y)
413         Объявляет — const int64 RegionOffset = static_cast<int64>(PlaneBufferOffset) + static_cast<int64>(Y) * Stride + RowStartByte;
416         Вызывает BufferRegionsToCopy.Add({RegionOffset, RowSize})
419     Иначе
421       Объявляет — const int64 RegionOffset = static_cast<int64>(PlaneBufferOffset) + static_cast<int64>(PlaneYMin) * Stride;
422       Объявляет — const int64 RegionSize = static_cast<int64>(PlaneYMax - PlaneYMin) * Stride;
423       Если (RegionSize > 0)
425         Вызывает BufferRegionsToCopy.Add({RegionOffset, RegionSize})
430 Возвращает BufferRegionsToCopy
```

<a id="sym-471252"></a>

## UE::TmvMediaFrameMipStructuredBuffer::Private::CalculateBufferRegionsToCopy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 442 · function

```
TArray<FBufferRegion> UE::TmvMediaFrameMipStructuredBuffer::Private::CalculateBufferRegionsToCopy(const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

AST · строки 442–536

```
444 Объявляет — TArray<FBufferRegion> BufferRegionsToCopy;
446 Если (InTmvMipInfo.Layout != ETmvMediaFrameBufferLayout::Tiled)
448   Возвращает BufferRegionsToCopy
451 Объявляет — const int32 NumTilesX = InTmvMipInfo.NumTiles.X;
452 Объявляет — const int32 NumTilesY = InTmvMipInfo.NumTiles.Y;
453 Если (NumTilesX <= 0 || NumTilesY <= 0 || InTileInfos.Num() == 0 || InTileRegions.Num() == 0)
457   Возвращает BufferRegionsToCopy
460 Объявляет — const int64 TileSizeBytes = static_cast<int64>(InTmvMipInfo.GetAllPlaneMemorySizeInBytes());
461 Если (TileSizeBytes <= 0)
463   Возвращает BufferRegionsToCopy
467 Объявляет — int32 ReserveCount = 0;
468 Перебор — for (const FIntRect& Region : InTileRegions)
470   Объявляет — const int32 W = FMath::Max(0, FMath::Min(Region.Max.X, NumTilesX) - FMath::Max(Region.Min.X, 0));
471   Объявляет — const int32 H = FMath::Max(0, FMath::Min(Region.Max.Y, NumTilesY) - FMath::Max(Region.Min.Y, 0));
472   Обновляет ReserveCount операцией += с W * H
474 Вызывает BufferRegionsToCopy.Reserve(ReserveCount)
476 Перебор — for (const FIntRect& RawRegion : InTileRegions)
478   Объявляет — const int32 MinX = FMath::Max(RawRegion.Min.X, 0);
479   Объявляет — const int32 MaxX = FMath::Min(RawRegion.Max.X, NumTilesX);
480   Объявляет — const int32 MinY = FMath::Max(RawRegion.Min.Y, 0);
481   Объявляет — const int32 MaxY = FMath::Min(RawRegion.Max.Y, NumTilesY);
483   Цикл — for (int32 TileY = MinY; TileY < MaxY; ++TileY)
485     Цикл — for (int32 TileX = MinX; TileX < MaxX; ++TileX)
487       Объявляет — const int32 TileIdx = TileY * NumTilesX + TileX;
488       Если (!InTileInfos.IsValidIndex(TileIdx))
490         Переходит к следующей итерации — continue;
495       Объявляет — const int64 TileStart = static_cast<int64>(InTileInfos[TileIdx].Offsets[0]) * 2;
496       Вызывает BufferRegionsToCopy.Add({TileStart, TileSizeBytes})
501 Если (BufferRegionsToCopy.Num() <= 1)
503   Возвращает BufferRegionsToCopy
507 Вызывает BufferRegionsToCopy.Sort([](const FBufferRegion& A, const FBufferRegion& B) { return A.Offset < B.Offset; })
512 Объявляет — TArray<FBufferRegion> Coalesced;
513 Вызывает Coalesced.Reserve(BufferRegionsToCopy.Num())
514 Вызывает Coalesced.Add(BufferRegionsToCopy[0])
515 Цикл — for (int32 i = 1; i < BufferRegionsToCopy.Num(); ++i)
517   Объявляет — FBufferRegion& Last = Coalesced.Last();
518   Объявляет — const FBufferRegion& Next = BufferRegionsToCopy[i];
519   Объявляет — const int64 LastEnd = Last.Offset + Last.Size;
520   Если (Next.Offset <= LastEnd)
523     Объявляет — const int64 NextEnd = Next.Offset + Next.Size;
524     Если (NextEnd > LastEnd)
526       Записывает в Last.Size значение NextEnd - Last.Offset
529   Иначе
531     Вызывает Coalesced.Add(Next)
535 Возвращает Coalesced
```

<a id="sym-471253"></a>

## UE::TmvMediaFrameMipStructuredBuffer::Private::CalculateBufferRegionsToCopy::__anon4e9ea8ac0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 508 · function

```
UE::TmvMediaFrameMipStructuredBuffer::Private::CalculateBufferRegionsToCopy::__anon4e9ea8ac0202(const FBufferRegion& A, const FBufferRegion& B)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — []
509 Возвращает A.Offset < B.Offset
```

<a id="sym-471254"></a>

## FTmvMediaFrameMipStructuredBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 539 · function

```
void FTmvMediaFrameMipStructuredBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

AST · строки 539–658

```
541 Объявляет — using namespace UE::TmvMediaFrameMipStructuredBuffer::Private;
543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvCopyTileRegions.Structured")
546 Если (!bTmvConverterUseUploadHeap)
548   Завершает вызов без значения
554 Объявляет — TArray<FBufferRegion> TmpBufferRegionsToCopy;
555 Если (InTmvMipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled)
557   Записывает в TmpBufferRegionsToCopy значение CalculateBufferRegionsToCopy(InTmvMipInfo, InTileRegions, InTileInfos)
559 Иначе
559   Если (InTmvMipInfo.Layout == ETmvMediaFrameBufferLayout::ScanLine)
561     Объявляет — const bool bXClip = (GTmvScanlineXClipRegions != 0);
562     Записывает в TmpBufferRegionsToCopy значение CalculateScanLineBufferRegionsToCopy(InTmvMipInfo, InTileRegions, bXClip)
565 Объявляет — const int32 NumRegionsIn = InTileRegions.Num();
566 Объявляет — const int32 NumRegionsOut = TmpBufferRegionsToCopy.Num();
567 Объявляет — int64 TotalBytes = 0;
568 Перебор — for (const FBufferRegion& R : TmpBufferRegionsToCopy)
570   Обновляет TotalBytes операцией += с R.Size
572 Объявляет — const uint32 PlayerId = static_cast<uint32>(reinterpret_cast<UPTRINT>(this) >> 4) & 0xFFFFu;
573 Объявляет — const TCHAR* Path = TmpBufferRegionsToCopy.IsEmpty() ? TEXT("WHOLE") : TEXT("PARTIAL");
574 Вызывает UE_LOGF(LogTmvMedia, Verbose, "TmvCopyTileRegions.Structured %ls player=%04x mip=%d frame=%d engFrame=%llu xclip=%d inRegs=%d outRegs=%d bytesKB=%lld", Path, PlayerId, InTmvMipInfo.MipLevel, InFrameId, static_cast<unsigned long long>(GFrameCounter), GTmvScanlineXClipRegions, NumRegionsIn, NumRegionsOut, TotalBytes / 1024)
581 Объявляет — TSharedPtr<FTmvMediaFrameMipBuffer> BufferData = AsShared();
591 Объявляет — FBufferRHIRef SrcUploadAtQueue = CapturedUploadBuffer.IsValid() ? CapturedUploadBuffer : (IsSharedMode() && SharedPool.IsValid() ? SharedPool->GetUploadBuffer() : UploadBufferRef);
595 Объявляет — FBufferRHIRef DstShaderAccessAtQueue = CapturedShaderAccessBuffer.IsValid() ? CapturedShaderAccessBuffer : (IsSharedMode() && SharedPool.IsValid() ? SharedPool->GetShaderAccessBuffer() : ShaderAccessBufferRef);
603 Вызывает CapturedUploadBuffer.SafeRelease()
604 Вызывает CapturedShaderAccessBuffer.SafeRelease()
610 Объявляет — const uint64 UploadSeq = BeginUpload();
612 Вызывает ENQUEUE_RENDER_COMMAND(CopyFromUploadBuffer)([BufferData, UploadSeq, SrcUpload = MoveTemp(SrcUploadAtQueue), DstShaderAccess = MoveTemp(DstShaderAccessAtQueue), BufferRegionsToCopy = MoveTemp(TmpBufferRegionsToCopy), FrameId = InFrameId, MipLevel = InTmvMipInfo.MipLevel, PlayerId](FRHICommandListImmediate& InRHICmdList) { RHI_BREADCRUMB_EVENT_STAT_F(InRHICmdList, TmvConverter_UploadBufferRegions, "TmvMediaConverter.StartCopy", "TmvMediaConverter.StartCopy %d", FrameId); SCOPE_CYCLE_COUNTER(STAT_TmvMedia_UploadBufferRegions); TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.RecordCopyBufferRegion"); if (!SrcUpload.IsValid() || !DstShaderAccess.IsValid()) { // No copy possible - still mark the seq recorded so the gate doesn't
			// pin this mip as permanently pending.
			BufferData->RecordUploadExecuted(UploadSeq);
			return;
		}

		InRHICmdList.Transition(FRHITransitionInfo(DstShaderAccess, ERHIAccess::SRVMask, ERHIAccess::CopyDest));

		int32 NumCopies = 0;
		if (!BufferRegionsToCopy.IsEmpty())
		{
			TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.CopyBufferRegion.Partial");
			for (const FBufferRegion& Region : BufferRegionsToCopy)
			{
				InRHICmdList.CopyBufferRegion(DstShaderAccess, Region.Offset, SrcUpload, Region.Offset, Region.Size);
				NumCopies++;
			}
		}
		else
		{
			TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.CopyBufferRegion.Whole");
			// Copy the whole buffer.
			InRHICmdList.CopyBufferRegion(DstShaderAccess, 0, SrcUpload, 0, DstShaderAccess->GetSize());
			NumCopies++;
		}

		// Make sure resource is in SRV mode again.
		InRHICmdList.Transition(FRHITransitionInfo(DstShaderAccess, ERHIAccess::CopyDest, ERHIAccess::SRVMask));

		// Render gate: this upload's GPU copy is now recorded on the render thread, // so the converter knows it ran before it samples the buffer. BufferData->RecordUploadExecuted(UploadSeq); UE_LOGF(LogTmvMedia, Verbose, "TmvCopyTileRegions.Structured.Recorded player=%04x mip=%d frame=%d engFrameRT=%llu copies=%d", PlayerId, MipLevel, FrameId, static_cast<unsigned long long>(GFrameCounterRenderThread), NumCopies); })
```

<a id="sym-471255"></a>

## FTmvMediaFrameMipStructuredBuffer::CopyTileRegions::__anon4e9ea8ac0302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 613 · function

```
FTmvMediaFrameMipStructuredBuffer::CopyTileRegions::__anon4e9ea8ac0302(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 613–657

```
612 Захват лямбды — [BufferData, UploadSeq, SrcUpload = MoveTemp(SrcUploadAtQueue), DstShaderAccess = MoveTemp(DstShaderAccessAtQueue), BufferRegionsToCopy = MoveTemp(TmpBufferRegionsToCopy), FrameId = InFrameId, MipLevel = InTmvMipInfo.MipLevel, PlayerId]
614 Вызывает RHI_BREADCRUMB_EVENT_STAT_F(InRHICmdList, TmvConverter_UploadBufferRegions, "TmvMediaConverter.StartCopy", "TmvMediaConverter.StartCopy %d", FrameId)
615 Вызывает SCOPE_CYCLE_COUNTER(STAT_TmvMedia_UploadBufferRegions)
616 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.RecordCopyBufferRegion")
618 Если (!SrcUpload.IsValid() || !DstShaderAccess.IsValid())
622   Вызывает BufferData->RecordUploadExecuted(UploadSeq)
623   Завершает вызов без значения
626 Вызывает InRHICmdList.Transition(FRHITransitionInfo(DstShaderAccess, ERHIAccess::SRVMask, ERHIAccess::CopyDest))
628 Объявляет — int32 NumCopies = 0;
629 Если (!BufferRegionsToCopy.IsEmpty())
631   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.CopyBufferRegion.Partial")
632   Перебор — for (const FBufferRegion& Region : BufferRegionsToCopy)
634     Вызывает InRHICmdList.CopyBufferRegion(DstShaderAccess, Region.Offset, SrcUpload, Region.Offset, Region.Size)
635     Операция — NumCopies++
638 Иначе
640   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.CopyBufferRegion.Whole")
642   Вызывает InRHICmdList.CopyBufferRegion(DstShaderAccess, 0, SrcUpload, 0, DstShaderAccess->GetSize())
643   Операция — NumCopies++
647 Вызывает InRHICmdList.Transition(FRHITransitionInfo(DstShaderAccess, ERHIAccess::CopyDest, ERHIAccess::SRVMask))
651 Вызывает BufferData->RecordUploadExecuted(UploadSeq)
653 Вызывает UE_LOGF(LogTmvMedia, Verbose, "TmvCopyTileRegions.Structured.Recorded player=%04x mip=%d frame=%d engFrameRT=%llu copies=%d", PlayerId, MipLevel, FrameId, static_cast<unsigned long long>(GFrameCounterRenderThread), NumCopies)
```

<a id="sym-471256"></a>

## FTmvMediaFrameMipStructuredBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 660 · function

```
bool FTmvMediaFrameMipStructuredBuffer::IsValidForRendering() const
```

AST · строки 660–676

```
662 Если (IsSharedMode())
664   Объявляет — const FShaderResourceViewRHIRef SRV = SharedPool.IsValid() ? SharedPool->GetShaderResourceView() : FShaderResourceViewRHIRef();
665   Возвращает SRV.IsValid()
667 Если (!UploadBufferRef.IsValid())
669   Возвращает false
671 Если (bTmvConverterUseUploadHeap && (!ShaderAccessBufferRef.IsValid() || !ShaderAccessBufferRef->IsValid()))
673   Возвращает false
675 Возвращает true
```

<a id="sym-471257"></a>

## FTmvMediaFrameMipStructuredBuffer::CaptureWriteState

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 678 · function

```
void FTmvMediaFrameMipStructuredBuffer::CaptureWriteState()
```

AST · строки 678–691

```
680 Если (!IsSharedMode() || !SharedPool.IsValid())
682   Завершает вызов без значения
689 Записывает в CapturedUploadBuffer значение SharedPool->GetUploadBuffer()
690 Записывает в CapturedShaderAccessBuffer значение SharedPool->GetShaderAccessBuffer()
```

<a id="sym-471258"></a>

## FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 693 · function

```
bool FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor(int32 InMinCapacity)
```

AST · строки 693–876

```
697 Если (IsSharedMode())
699   Если (!SharedPool.IsValid())
701     Возвращает false
703   Объявляет — const bool bGrew = SharedPool->EnsureCapacityFor(InMinCapacity);
706   Записывает в Residency.Capacity значение SharedPool->GetCapacity()
707   Возвращает bGrew
710 Если (InMinCapacity <= Residency.Capacity)
712   Возвращает true
715 Если (!MipInfo.IsVirtualized())
719   Возвращает false
726 Объявляет — const int32 MaxCapacity = MipInfo.GetMaxGrowSlotCount();
727 Если (Residency.Capacity >= MaxCapacity)
731   Возвращает false
734 Объявляет — const int32 Doubled = FMath::Min(MaxCapacity, FMath::Max(1, Residency.Capacity) * 2);
735 Объявляет — const int32 NewCapacity = FMath::Min(MaxCapacity, FMath::Max(Doubled, InMinCapacity));
736 Если (NewCapacity <= Residency.Capacity)
738   Возвращает false
741 Объявляет — const SIZE_T PerTileBytes = static_cast<SIZE_T>(MipInfo.GetAllPlaneMemorySizeInBytes());
742 Объявляет — const SIZE_T NewAllocSize = PerTileBytes * static_cast<SIZE_T>(NewCapacity);
743 Объявляет — const SIZE_T OldAllocSize = AllocatedBufferSize;
745 Если (NewAllocSize > MAX_uint32)
747   Вызывает UE_LOGF(LogTmvMedia, Error, "FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor: grown buffer (%llu bytes) exceeds 4 GB RHI limit; staying at current capacity %d.", static_cast<uint64>(NewAllocSize), Residency.Capacity)
750   Возвращает false
753 Вызывает UE_LOGF(LogTmvMedia, Verbose, "TmvMipBuffer.Grow mip=%d %d -> %d slots (%.2f MB -> %.2f MB)", MipInfo.MipLevel, Residency.Capacity, NewCapacity, double(OldAllocSize) / (1024.0 * 1024.0), double(NewAllocSize) / (1024.0 * 1024.0))
765 Операция — struct FGrowResult { FBufferRHIRef NewUpload; void* NewMapped = nullptr; FBufferRHIRef NewShaderAccess; FShaderResourceViewRHIRef NewSRV; }
772 Объявляет — FGrowResult Result;
774 Объявляет — FBufferRHIRef OldUploadRef = UploadBufferRef;
775 Объявляет — void* OldUploadMapped = UploadBufferMapped;
776 Объявляет — FBufferRHIRef OldShaderAccessRef = ShaderAccessBufferRef;
782 Объявляет — FEventRef GrowDoneEvent(EEventMode::ManualReset);
783 Объявляет — FEvent* const GrowDoneEventPtr = GrowDoneEvent.Get();
785 Вызывает ENQUEUE_RENDER_COMMAND(GrowMipBuffer)( [OldUploadRef, OldUploadMapped, OldShaderAccessRef, OldAllocSize, NewAllocSize, &Result, GrowDoneEventPtr] (FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvConverter_AllocateBuffer, "TmvConverter.MipRender.Grow"); TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.GrowBuffer_RenderThread"); constexpr uint32 Stride = sizeof(uint16) * 2; // Allocate the new upload heap (mirrors RequestAllocation). const FRHIBufferCreateDesc UploadDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.UploadBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); Result.NewUpload = RHICmdList.CreateBuffer(UploadDesc); Result.NewMapped = RHICmdList.LockBuffer(Result.NewUpload, 0, NewAllocSize, RLM_WriteOnly); if (bTmvConverterUseUploadHeap) { RHICmdList.Transition(FRHITransitionInfo(Result.NewUpload, UploadDesc.InitialState, ERHIAccess::CopySrc)); // Allocate the new shader-access buffer. const FRHIBufferCreateDesc DestDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.DestBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); Result.NewShaderAccess = RHICmdList.CreateBuffer(DestDesc); Result.NewSRV = RHICmdList.CreateShaderResourceView(Result.NewShaderAccess, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Result.NewShaderAccess)); // Copy the previously-decoded slot bytes from the old shader-access // buffer to the new one. Only the first OldAllocSize bytes hold // valid data; the remainder is uninitialized and will be filled // by future per-tile decodes. if (OldShaderAccessRef.IsValid() && OldAllocSize > 0) { RHICmdList.Transition(FRHITransitionInfo(Result.NewShaderAccess, ERHIAccess::SRVMask, ERHIAccess::CopyDest)); RHICmdList.CopyBufferRegion(Result.NewShaderAccess, 0, OldShaderAccessRef, 0, OldAllocSize); RHICmdList.Transition(FRHITransitionInfo(Result.NewShaderAccess, ERHIAccess::CopyDest, ERHIAccess::SRVMask)); } } else { // No upload heap: SRV comes off the upload buffer directly. Result.NewSRV = RHICmdList.CreateShaderResourceView(Result.NewUpload, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Result.NewUpload)); } // Mirror the still-locked CPU bytes from old upload heap into the // new one so newly-decoded tiles writing past OldAllocSize coexist // with the previously-decoded slots that callers will retain via // the Residency map. if (OldUploadMapped && Result.NewMapped && OldAllocSize > 0) { FMemory::Memcpy(Result.NewMapped, OldUploadMapped, OldAllocSize); } // Unlock the old upload buffer; we hold the last ref via // OldUploadRef in this lambda, so the buffer is released when this // lambda returns. if (OldUploadRef && OldUploadMapped) { RHICmdList.UnlockBuffer(OldUploadRef); } GrowDoneEventPtr->Trigger(); })
852 Вызывает GrowDoneEvent->Wait()
857 Записывает в UploadBufferRef значение Result.NewUpload
858 Записывает в UploadBufferMapped значение Result.NewMapped
859 Записывает в ShaderAccessBufferRef значение Result.NewShaderAccess
860 Записывает в ShaderResourceView значение Result.NewSRV
861 Записывает в AllocatedBufferSize значение NewAllocSize
866 Объявляет — const int32 OldCapacity = Residency.Capacity;
867 Вызывает Residency.SlotToTile.SetNum(NewCapacity)
868 Цикл — for (int32 i = OldCapacity; i < NewCapacity; ++i)
870   Записывает в Residency.SlotToTile[i] значение FTmvMediaTileResidency::InvalidTile()
872 Вызывает Residency.LruOrder.Reserve(NewCapacity)
873 Записывает в Residency.Capacity значение NewCapacity
875 Возвращает true
```

<a id="sym-471259"></a>

## FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor::__anon4e9ea8ac0402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.cpp, строка 788 · function

```
FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor::__anon4e9ea8ac0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 788–849

```
786 Захват лямбды — [OldUploadRef, OldUploadMapped, OldShaderAccessRef, OldAllocSize, NewAllocSize, &Result, GrowDoneEventPtr]
789 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvConverter_AllocateBuffer, "TmvConverter.MipRender.Grow")
790 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.GrowBuffer_RenderThread")
792 Объявляет — constexpr uint32 Stride = sizeof(uint16) * 2;
795 Объявляет — const FRHIBufferCreateDesc UploadDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.UploadBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
799 Записывает в Result.NewUpload значение RHICmdList.CreateBuffer(UploadDesc)
800 Записывает в Result.NewMapped значение RHICmdList.LockBuffer(Result.NewUpload, 0, NewAllocSize, RLM_WriteOnly)
802 Если (bTmvConverterUseUploadHeap)
804   Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.NewUpload, UploadDesc.InitialState, ERHIAccess::CopySrc))
807   Объявляет — const FRHIBufferCreateDesc DestDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvConverter.DestBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
811   Записывает в Result.NewShaderAccess значение RHICmdList.CreateBuffer(DestDesc)
812   Записывает в Result.NewSRV значение RHICmdList.CreateShaderResourceView(Result.NewShaderAccess, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Result.NewShaderAccess))
818   Если (OldShaderAccessRef.IsValid() && OldAllocSize > 0)
820     Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.NewShaderAccess, ERHIAccess::SRVMask, ERHIAccess::CopyDest))
821     Вызывает RHICmdList.CopyBufferRegion(Result.NewShaderAccess, 0, OldShaderAccessRef, 0, OldAllocSize)
822     Вызывает RHICmdList.Transition(FRHITransitionInfo(Result.NewShaderAccess, ERHIAccess::CopyDest, ERHIAccess::SRVMask))
825 Иначе
828   Записывает в Result.NewSRV значение RHICmdList.CreateShaderResourceView(Result.NewUpload, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Result.NewUpload))
835 Если (OldUploadMapped && Result.NewMapped && OldAllocSize > 0)
837   Вызывает FMemory::Memcpy(Result.NewMapped, OldUploadMapped, OldAllocSize)
843 Если (OldUploadRef && OldUploadMapped)
845   Вызывает RHICmdList.UnlockBuffer(OldUploadRef)
848 Вызывает GrowDoneEventPtr->Trigger()
```

<a id="sym-471260"></a>

## FTmvMediaFrameMipStructuredBuffer::FTmvMediaFrameMipStructuredBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 16 · prototype

```
FTmvMediaFrameMipStructuredBuffer::FTmvMediaFrameMipStructuredBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471242)

Комментарий исходника

```
Constructor
```

<a id="sym-471261"></a>

## FTmvMediaFrameMipStructuredBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 22 · prototype

```
bool FTmvMediaFrameMipStructuredBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471244)

Комментарий исходника

```
~ Begin FTmvMediaFrameMipBuffer
```

<a id="sym-471262"></a>

## FTmvMediaFrameMipStructuredBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 23 · prototype

```
void FTmvMediaFrameMipStructuredBuffer::WaitAllocation()
```

[Разбор связанной реализации](symbols-0472.md#sym-471246)

<a id="sym-471263"></a>

## FTmvMediaFrameMipStructuredBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 24 · prototype

```
bool FTmvMediaFrameMipStructuredBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471247)

<a id="sym-471264"></a>

## FTmvMediaFrameMipStructuredBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 25 · prototype

```
void * FTmvMediaFrameMipStructuredBuffer::GetMappedBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471248)

<a id="sym-471265"></a>

## FTmvMediaFrameMipStructuredBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 26 · prototype

```
void * FTmvMediaFrameMipStructuredBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471249)

<a id="sym-471266"></a>

## FTmvMediaFrameMipStructuredBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 27 · prototype

```
FShaderResourceViewRHIRef FTmvMediaFrameMipStructuredBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471250)

<a id="sym-471267"></a>

## FTmvMediaFrameMipStructuredBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 28 · prototype

```
void FTmvMediaFrameMipStructuredBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

[Разбор связанной реализации](symbols-0472.md#sym-471254)

<a id="sym-471268"></a>

## FTmvMediaFrameMipStructuredBuffer::CaptureWriteState

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 29 · prototype

```
void FTmvMediaFrameMipStructuredBuffer::CaptureWriteState()
```

[Разбор связанной реализации](symbols-0472.md#sym-471257)

<a id="sym-471269"></a>

## FTmvMediaFrameMipStructuredBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 30 · prototype

```
bool FTmvMediaFrameMipStructuredBuffer::IsValidForRendering() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471256)

<a id="sym-471270"></a>

## FTmvMediaFrameMipStructuredBuffer::IsStructuredBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 31 · function

```
bool FTmvMediaFrameMipStructuredBuffer::IsStructuredBuffer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-471271"></a>

## FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 35 · prototype

```
bool FTmvMediaFrameMipStructuredBuffer::EnsureCapacityFor(int32 InMinCapacity)
```

[Разбор связанной реализации](symbols-0472.md#sym-471258)

<a id="sym-471272"></a>

## FTmvMediaFrameMipStructuredBuffer::GetResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 36 · function

```
FTmvMediaTileResidency * FTmvMediaFrameMipStructuredBuffer::GetResidency()
```

Применяет унарный оператор & к Residency и возвращает результат.

AST · строки 36–36

```
36 Возвращает &Residency
```

<a id="sym-471273"></a>

## FTmvMediaFrameMipStructuredBuffer::GetResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 37 · function

```
const FTmvMediaTileResidency * FTmvMediaFrameMipStructuredBuffer::GetResidency() const
```

Применяет унарный оператор & к Residency и возвращает результат.

AST · строки 37–37

```
37 Возвращает &Residency
```

<a id="sym-471274"></a>

## FTmvMediaFrameMipStructuredBuffer::IsSharedMode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipStructuredBuffer.h, строка 41 · function

```
bool FTmvMediaFrameMipStructuredBuffer::IsSharedMode() const
```

Возвращает результат SharedPool.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает SharedPool.IsValid()
```

<a id="sym-471275"></a>

## FTmvMediaFrameMipTextureBuffer::FTmvMediaFrameMipTextureBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 17 · function

```
FTmvMediaFrameMipTextureBuffer::FTmvMediaFrameMipTextureBuffer()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-471276"></a>

## FTmvMediaFrameMipTextureBuffer::~FTmvMediaFrameMipTextureBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 21 · function

```
FTmvMediaFrameMipTextureBuffer::~FTmvMediaFrameMipTextureBuffer()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-471277"></a>

## UE::TmvMedia::GetPlaneTextureExtent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 34 · function

```
FIntPoint UE::TmvMedia::GetPlaneTextureExtent(const FTmvMediaFramePlaneInfo & InPlaneInfo)
```

AST · строки 34–63

```
36 Если (InPlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Packed)
38   Возвращает FIntPoint(InPlaneInfo.Width, InPlaneInfo.Height)
43 Если (InPlaneInfo.NumComponents == 0)
45   Вызывает UE_LOGF(LogTmvMedia, Verbose, "GetPlaneTextureExtent: Invalid NumComponents=%d for interleaved plane.", InPlaneInfo.NumComponents)
46   Возвращает FIntPoint::ZeroValue
49 Объявляет — const int32 BytesPerComponent = InPlaneInfo.GetBytesPerComponent();
50 Если (BytesPerComponent <= 0)
52   Вызывает UE_LOGF(LogTmvMedia, Verbose, "GetPlaneTextureExtent: Invalid BytesPerComponent=%d for interleaved plane (BitDepth=%d).", BytesPerComponent, InPlaneInfo.BitDepth)
53   Возвращает FIntPoint::ZeroValue
56 Объявляет — int32 ComponentStride = InPlaneInfo.Width * BytesPerComponent;
57 Объявляет — int32 ComponentStrideWithPadding = InPlaneInfo.NumComponents ? InPlaneInfo.Stride / InPlaneInfo.NumComponents : InPlaneInfo.Stride;
58 Объявляет — int32 ComponentPadding = ComponentStrideWithPadding - ComponentStride;
62 Возвращает FIntPoint((InPlaneInfo.Stride - ComponentPadding) / BytesPerComponent, InPlaneInfo.Height)
```

<a id="sym-471278"></a>

## UE::TmvMedia::WouldPlaneTexturesBeCompatible

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 69 · function

```
bool UE::TmvMedia::WouldPlaneTexturesBeCompatible(const FTmvMediaFramePlaneInfo & InPlaneInfo0,const FTmvMediaFramePlaneInfo & InPlaneInfo1)
```

AST · строки 69–80

```
71 Если (GetPlaneTextureExtent(InPlaneInfo0) != GetPlaneTextureExtent(InPlaneInfo1))
73   Возвращает false
75 Если (FrameUtils::GetPlanePixelFormat(InPlaneInfo0, /*Normalized*/ true) != FrameUtils::GetPlanePixelFormat(InPlaneInfo1, /*Normalized*/ true))
77   Возвращает false
79 Возвращает true
```

<a id="sym-471279"></a>

## UE::TmvMedia::ShouldShaderSwizzleComponents

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 86 · function

```
bool UE::TmvMedia::ShouldShaderSwizzleComponents(EPixelFormat InPixelFormat)
```

AST · строки 86–98

```
88 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
89 Выбор ветви — switch (InPixelFormat)
91   Ветка PF_G16R16
92   Ветка PF_G16R16F
93   Ветка PF_G32R32F
94     Возвращает true
96 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
97 Возвращает false
```

<a id="sym-471280"></a>

## UE::TmvMedia::ToString

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 100 · function

```
const TCHAR * UE::TmvMedia::ToString(ETmvMediaFrameComponentLayout InLayout)
```

AST · строки 100–111

```
102 Выбор ветви — switch (InLayout)
104   Ветка ETmvMediaFrameComponentLayout::Packed
105     Возвращает TEXT("Packed")
106   Ветка ETmvMediaFrameComponentLayout::Interleaved
107     Возвращает TEXT("Interleaved")
108   Ветка default
109     Возвращает TEXT("Unknown")
```

<a id="sym-471281"></a>

## UE::TmvMedia::GetFormatInfoForLogs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 113 · function

```
FString UE::TmvMedia::GetFormatInfoForLogs(const FTmvMediaFramePlaneInfo & InPlaneInfo)
```

AST · строки 113–117

```
115 Возвращает FString::Printf(TEXT("Components: %d, Component Size: %d bytes (%d bits), Layout: %s"), InPlaneInfo.NumComponents, InPlaneInfo.GetBytesPerComponent(), InPlaneInfo.BitDepth, ToString(InPlaneInfo.ComponentLayout))
```

<a id="sym-471282"></a>

## UE::TmvMedia::CalculateBufferRegionsToCopy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 125 · function

```
TArray<FBufferRegion> UE::TmvMedia::CalculateBufferRegionsToCopy(const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions)
```

AST · строки 125–142

```
127 Объявляет — FIntPoint TileSize(InTmvMipInfo.TileWidth, InTmvMipInfo.TileHeight);
128 Объявляет — TArray<FBufferRegion> BufferRegionsToCopy;
129 Вызывает BufferRegionsToCopy.Reserve(InTileRegions.Num())
130 Перебор — for (const FIntRect& TileRegion : InTileRegions)
133   Объявляет — FIntPoint StartRegion = TileRegion.Min * TileSize;
134   Объявляет — FIntPoint EndRegion = TileRegion.Max * TileSize;
135   Записывает в StartRegion.X значение FMath::Clamp(StartRegion.X, 0, InTmvMipInfo.Width)
136   Записывает в StartRegion.Y значение FMath::Clamp(StartRegion.Y, 0, InTmvMipInfo.Height)
137   Записывает в EndRegion.X значение FMath::Clamp(EndRegion.X, 0, InTmvMipInfo.Width)
138   Записывает в EndRegion.Y значение FMath::Clamp(EndRegion.Y, 0, InTmvMipInfo.Height)
139   Вызывает BufferRegionsToCopy.Add({StartRegion, EndRegion - StartRegion})
141 Возвращает BufferRegionsToCopy
```

<a id="sym-471283"></a>

## UE::TmvMedia::CalculateTextureRegion

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 144 · function

```
FUpdateTextureRegion2D UE::TmvMedia::CalculateTextureRegion(const FIntPoint & InOffset,const FIntPoint & InSize,const FTmvMediaFramePlaneInfo & InPlaneInfo)
```

AST · строки 144–154

```
147 Объявляет — const int32 WidthRatio = InPlaneInfo.WidthRatio != 0 ? InPlaneInfo.WidthRatio : 1;
148 Объявляет — const int32 HeightRatio = InPlaneInfo.HeightRatio != 0 ? InPlaneInfo.HeightRatio : 1;
149 Объявляет — const int32 StartX = FMath::Clamp(InOffset.X / WidthRatio, 0, InPlaneInfo.Width);
150 Объявляет — const int32 StartY = FMath::Clamp(InOffset.Y / HeightRatio, 0, InPlaneInfo.Height);
151 Объявляет — const int32 EndX = FMath::Clamp((InOffset.X + InSize.X) / WidthRatio, 0, InPlaneInfo.Width);
152 Объявляет — const int32 EndY = FMath::Clamp((InOffset.Y + InSize.Y) / HeightRatio, 0, InPlaneInfo.Height);
153 Возвращает FUpdateTextureRegion2D(StartX, StartY, StartX, StartY, EndX - StartX, EndY - StartY)
```

<a id="sym-471284"></a>

## FTmvMediaFrameMipTextureBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 157 · function

```
bool FTmvMediaFrameMipTextureBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 157–266

```
159 Объявляет — using namespace UE::TmvMedia;
161 Записывает в MipInfo значение InMipInfo
162 Записывает в AllocatedBufferSize значение InMipInfo.GetMemorySizeInBytes()
164 Вызывает PlaneBuffers.Reset()
165 Вызывает PlaneBuffers.Reserve(InMipInfo.Planes.Num())
167 Объявляет — TSharedPtr<FPlaneTextureResources> NewPlaneTextureResources = MakeShared<FPlaneTextureResources>();
168 Вызывает NewPlaneTextureResources->PlaneTextures.Reserve(InMipInfo.Planes.Num())
170 Перебор — for (const FTmvMediaFramePlaneInfo& PlaneInfo : InMipInfo.Planes)
173   Если (PlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Interleaved)
175     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Failed to allocate a texture for plane: interleaved layouts are not implemented yet.")
176     Возвращает false
180   Объявляет — const uint64 CpuBufferSize = static_cast<uint64>(PlaneInfo.Stride) * static_cast<uint64>(PlaneInfo.NumLines);
182   Объявляет — TSharedPtr<FPlaneTextureBuffer> NewPlaneBuffer = MakeShared<FPlaneTextureBuffer>();
183   Вызывает NewPlaneBuffer->Buffer.SetNum(CpuBufferSize)
184   Записывает в NewPlaneBuffer->Pitch значение PlaneInfo.Stride
185   Вызывает PlaneBuffers.Add(NewPlaneBuffer)
187   Объявляет — TSharedPtr<FPlaneTextureResource> NewPlaneTexture = MakeShared<FPlaneTextureResource>();
188   Записывает в NewPlaneTexture->Info значение PlaneInfo
190   Записывает в NewPlaneTexture->PixelFormat значение FrameUtils::GetPlanePixelFormat(PlaneInfo, /*Normalized*/ true)
192   Если (NewPlaneTexture->PixelFormat == PF_Unknown)
194     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Failed to allocate a texture for plane: no defined pixel format can accomodate the plane layout: %ls.", *GetFormatInfoForLogs(PlaneInfo))
197     Возвращает false
201   Если (!GPixelFormats[NewPlaneTexture->PixelFormat].Supported)
203     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Failed to allocate a texture for plane: requested pixel format \"%ls\" is not supported on platform.", GPixelFormats[NewPlaneTexture->PixelFormat].Name)
206     Возвращает false
210   Если (ShouldShaderSwizzleComponents(NewPlaneTexture->PixelFormat))
214     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Requested pixel format for texture plane would require a component swizzle but it is not implemented in shader.")
217   Записывает в NewPlaneTexture->CpuBuffer значение NewPlaneBuffer
218   Вызывает NewPlaneTextureResources->PlaneTextures.Add(NewPlaneTexture)
221 Записывает в PlaneTextureResources значение NewPlaneTextureResources
222 Объявляет — TWeakPtr<FPlaneTextureResources> PlaneTextureResourcesWeak = NewPlaneTextureResources;
225 Вызывает ENQUEUE_RENDER_COMMAND(CreateTmvPooledTextureBuffer)([PlaneTextureResourcesWeak](FRHICommandListImmediate& RHICmdList) { TSharedPtr<FPlaneTextureResources> PlaneTextureResources = PlaneTextureResourcesWeak.Pin(); if (!PlaneTextureResources) { return; } const static FLazyName ClassName(TEXT("FPlaneTextureResource")); for (const TSharedPtr<FPlaneTextureResource>& PlaneTexture : PlaneTextureResources->PlaneTextures) { const FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("TmvPlaneTextureResource")) .SetExtent(GetPlaneTextureExtent(PlaneTexture->Info)) .SetFormat(PlaneTexture->PixelFormat) .SetNumMips(1) .SetFlags(TexCreate_None | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding(FLinearColor::Black)) .SetClassName(ClassName); PlaneTexture->Texture = RHICmdList.CreateTexture(TextureDesc); if (PlaneTexture->Texture) { PlaneTexture->Texture->SetName(TEXT("TmvPlaneTextureResource")); const FRHIViewDesc::FTextureSRV::FInitializer SrvDesc = FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(PlaneTexture->Texture) .SetFormat(PlaneTexture->PixelFormat); PlaneTexture->ShaderResourceView = RHICmdList.CreateShaderResourceView(PlaneTexture->Texture, SrvDesc); } else { UE_LOGF(LogTmvMedia, Verbose, "Failed to allocate a texture for plane. The format is probably not supported on the platform."); } } })
265 Возвращает true
```

<a id="sym-471285"></a>

## FTmvMediaFrameMipTextureBuffer::RequestAllocation::__anonc5e199480102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 226 · function

```
FTmvMediaFrameMipTextureBuffer::RequestAllocation::__anonc5e199480102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 226–264

```
225 Захват лямбды — [PlaneTextureResourcesWeak]
227 Объявляет — TSharedPtr<FPlaneTextureResources> PlaneTextureResources = PlaneTextureResourcesWeak.Pin();
228 Если (!PlaneTextureResources)
230   Завершает вызов без значения
233 Объявляет — const static FLazyName ClassName(TEXT("FPlaneTextureResource"));
234 Перебор — for (const TSharedPtr<FPlaneTextureResource>& PlaneTexture : PlaneTextureResources->PlaneTextures)
236   Объявляет — const FRHITextureCreateDesc TextureDesc = FRHITextureCreateDesc::Create2D(TEXT("TmvPlaneTextureResource")) .SetExtent(GetPlaneTextureExtent(PlaneTexture->Info)) .SetFormat(PlaneTexture->PixelFormat) .SetNumMips(1) .SetFlags(TexCreate_None | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding(FLinearColor::Black)) .SetClassName(ClassName);
246   Записывает в PlaneTexture->Texture значение RHICmdList.CreateTexture(TextureDesc)
248   Если (PlaneTexture->Texture)
250     Вызывает PlaneTexture->Texture->SetName(TEXT("TmvPlaneTextureResource"))
252     Объявляет — const FRHIViewDesc::FTextureSRV::FInitializer SrvDesc = FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(PlaneTexture->Texture) .SetFormat(PlaneTexture->PixelFormat);
257     Записывает в PlaneTexture->ShaderResourceView значение RHICmdList.CreateShaderResourceView(PlaneTexture->Texture, SrvDesc)
259   Иначе
261     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Failed to allocate a texture for plane. The format is probably not supported on the platform.")
```

<a id="sym-471286"></a>

## FTmvMediaFrameMipTextureBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 268 · function

```
void FTmvMediaFrameMipTextureBuffer::WaitAllocation()
```

AST · строки 268–271

```
269 Пустое тело функции.
```

<a id="sym-471287"></a>

## FTmvMediaFrameMipTextureBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 273 · function

```
bool FTmvMediaFrameMipTextureBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 273–294

```
275 Объявляет — using namespace UE::TmvMedia;
277 Если (MipInfo.Layout != InMipInfo.Layout || MipInfo.Planes.Num() != InMipInfo.Planes.Num())
279   Возвращает false
283 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < MipInfo.Planes.Num(); PlaneIndex++)
285   Если (!WouldPlaneTexturesBeCompatible(MipInfo.Planes[PlaneIndex], InMipInfo.Planes[PlaneIndex]))
287     Возвращает false
292 Записывает в MipInfo значение InMipInfo
293 Возвращает true
```

<a id="sym-471288"></a>

## FTmvMediaFrameMipTextureBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 296 · function

```
void * FTmvMediaFrameMipTextureBuffer::GetMappedBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 296–300

```
299 Возвращает nullptr
```

<a id="sym-471289"></a>

## FTmvMediaFrameMipTextureBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 302 · function

```
void * FTmvMediaFrameMipTextureBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

AST · строки 302–311

```
305 Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(InComponentIndex);
306 Если (PlaneBuffers.IsValidIndex(PlaneIndex) && PlaneBuffers[PlaneIndex])
308   Возвращает PlaneBuffers[PlaneIndex]->Buffer.GetData()
310 Возвращает nullptr
```

<a id="sym-471290"></a>

## FTmvMediaFrameMipTextureBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 313 · function

```
FShaderResourceViewRHIRef FTmvMediaFrameMipTextureBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

AST · строки 313–325

```
315 Если (PlaneTextureResources)
318   Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(InComponentIndex);
319   Если (PlaneTextureResources->PlaneTextures.IsValidIndex(PlaneIndex) && PlaneTextureResources->PlaneTextures[PlaneIndex])
321     Возвращает PlaneTextureResources->PlaneTextures[PlaneIndex]->ShaderResourceView
324 Возвращает nullptr
```

<a id="sym-471291"></a>

## FTmvMediaFrameMipTextureBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 327 · function

```
void FTmvMediaFrameMipTextureBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

AST · строки 327–416

```
329 Объявляет — using namespace UE::TmvMedia;
331 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvCopyTileRegions.Texture")
333 Объявляет — TArray<FBufferRegion> TmpBufferRegionsToCopy = CalculateBufferRegionsToCopy(InTmvMipInfo, InTileRegions);
335 Объявляет — const int32 NumRegionsIn = InTileRegions.Num();
336 Объявляет — const int32 NumRegionsOut = TmpBufferRegionsToCopy.Num();
337 Объявляет — int64 TotalPixels = 0;
338 Перебор — for (const FBufferRegion& R : TmpBufferRegionsToCopy)
340   Обновляет TotalPixels операцией += с static_cast<int64>(R.Size.X) * static_cast<int64>(R.Size.Y)
342 Объявляет — const uint32 PlayerId = static_cast<uint32>(reinterpret_cast<UPTRINT>(this) >> 4) & 0xFFFFu;
343 Объявляет — const TCHAR* Path = TmpBufferRegionsToCopy.IsEmpty() ? TEXT("WHOLE") : TEXT("PARTIAL");
344 Вызывает UE_LOGF(LogTmvMedia, VeryVerbose, "TmvCopyTileRegions.Texture %ls player=%04x mip=%d frame=%d engFrame=%llu inRegs=%d outRegs=%d pixelsKpx=%lld", Path, PlayerId, InTmvMipInfo.MipLevel, InFrameId, static_cast<unsigned long long>(GFrameCounter), NumRegionsIn, NumRegionsOut, TotalPixels / 1024)
350 Объявляет — TWeakPtr<FPlaneTextureResources> PlaneTextureResourcesWeak = PlaneTextureResources;
351 Объявляет — TWeakPtr<FTmvMediaFrameMipBuffer> WeakSelf = AsWeak();
355 Объявляет — const uint64 UploadSeq = BeginUpload();
357 Вызывает ENQUEUE_RENDER_COMMAND(CopyFromUploadBuffer)([PlaneTextureResourcesWeak, WeakSelf, UploadSeq, BufferRegionsToCopy = MoveTemp(TmpBufferRegionsToCopy), FrameId = InFrameId, MipLevel = InTmvMipInfo.MipLevel, PlayerId](FRHICommandListImmediate& InRHICmdList) { RHI_BREADCRUMB_EVENT_STAT_F(InRHICmdList, TmvConverter_UploadTextureRegions, "TmvMediaConverter.StartCopy", "TmvMediaConverter.StartCopy %d", FrameId); SCOPE_CYCLE_COUNTER(STAT_TmvMedia_UploadTextureRegions); TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.RecordUpdateTexture2D"); const TSharedPtr<FPlaneTextureResources> PlaneTextureResources = PlaneTextureResourcesWeak.Pin(); if (!PlaneTextureResources) { // No update possible - still mark the seq recorded so the gate doesn't
			// pin this mip as permanently pending.
			if (const TSharedPtr<FTmvMediaFrameMipBuffer> Self = WeakSelf.Pin())
			{
				Self->RecordUploadExecuted(UploadSeq);
			}
			return;
		}

		int32 NumUpdates = 0;
		for (const TSharedPtr<FPlaneTextureResource>& PlaneTexture : PlaneTextureResources->PlaneTextures)
		{
			if (PlaneTexture && PlaneTexture->Texture && PlaneTexture->CpuBuffer)
			{
				const uint32 SourcePitch = PlaneTexture->CpuBuffer->Pitch;
				const uint8* Data = PlaneTexture->CpuBuffer->Buffer.GetData();

				if (!BufferRegionsToCopy.IsEmpty())
				{
					TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.UpdateTexture2D.Partial");
					for (const FBufferRegion& Region : BufferRegionsToCopy)
					{
						// @todo: support interleaved layouts. Need a texture update for each interleaved component.
						InRHICmdList.UpdateTexture2D(PlaneTexture->Texture, 0, CalculateTextureRegion(Region.Offset, Region.Size, PlaneTexture->Info), SourcePitch, Data);
						NumUpdates++;
					}
				}
				else
				{
					TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.UpdateTexture2D.Whole");
					const FUpdateTextureRegion2D Region(0, 0, 0, 0, PlaneTexture->Info.Width, PlaneTexture->Info.Height);
					// @todo: support interleaved layouts. Need a texture update for each interleaved component.
					InRHICmdList.UpdateTexture2D(PlaneTexture->Texture, 0, Region, SourcePitch, Data);
					NumUpdates++;
				}
			}
		}

		// Render gate: this upload's GPU work is now recorded on the render thread // (see FTmvMediaFrameMipBuffer::RecordUploadExecuted). if (const TSharedPtr<FTmvMediaFrameMipBuffer> Self = WeakSelf.Pin()) { Self->RecordUploadExecuted(UploadSeq); } UE_LOGF(LogTmvMedia, VeryVerbose, "TmvCopyTileRegions.Texture.Recorded player=%04x mip=%d frame=%d engFrameRT=%llu updates=%d", PlayerId, MipLevel, FrameId, static_cast<unsigned long long>(GFrameCounterRenderThread), NumUpdates); })
```

<a id="sym-471292"></a>

## FTmvMediaFrameMipTextureBuffer::CopyTileRegions::__anonc5e199480202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 358 · function

```
FTmvMediaFrameMipTextureBuffer::CopyTileRegions::__anonc5e199480202(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 358–415

```
357 Захват лямбды — [PlaneTextureResourcesWeak, WeakSelf, UploadSeq, BufferRegionsToCopy = MoveTemp(TmpBufferRegionsToCopy), FrameId = InFrameId, MipLevel = InTmvMipInfo.MipLevel, PlayerId]
359 Вызывает RHI_BREADCRUMB_EVENT_STAT_F(InRHICmdList, TmvConverter_UploadTextureRegions, "TmvMediaConverter.StartCopy", "TmvMediaConverter.StartCopy %d", FrameId)
360 Вызывает SCOPE_CYCLE_COUNTER(STAT_TmvMedia_UploadTextureRegions)
361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.RecordUpdateTexture2D")
363 Объявляет — const TSharedPtr<FPlaneTextureResources> PlaneTextureResources = PlaneTextureResourcesWeak.Pin();
364 Если (!PlaneTextureResources)
368   Если (const TSharedPtr<FTmvMediaFrameMipBuffer> Self = WeakSelf.Pin())
370     Вызывает Self->RecordUploadExecuted(UploadSeq)
372   Завершает вызов без значения
375 Объявляет — int32 NumUpdates = 0;
376 Перебор — for (const TSharedPtr<FPlaneTextureResource>& PlaneTexture : PlaneTextureResources->PlaneTextures)
378   Если (PlaneTexture && PlaneTexture->Texture && PlaneTexture->CpuBuffer)
380     Объявляет — const uint32 SourcePitch = PlaneTexture->CpuBuffer->Pitch;
381     Объявляет — const uint8* Data = PlaneTexture->CpuBuffer->Buffer.GetData();
383     Если (!BufferRegionsToCopy.IsEmpty())
385       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.UpdateTexture2D.Partial")
386       Перебор — for (const FBufferRegion& Region : BufferRegionsToCopy)
389         Вызывает InRHICmdList.UpdateTexture2D(PlaneTexture->Texture, 0, CalculateTextureRegion(Region.Offset, Region.Size, PlaneTexture->Info), SourcePitch, Data)
390         Операция — NumUpdates++
393     Иначе
395       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvConverter.UpdateTexture2D.Whole")
396       Объявляет — const FUpdateTextureRegion2D Region(0, 0, 0, 0, PlaneTexture->Info.Width, PlaneTexture->Info.Height);
398       Вызывает InRHICmdList.UpdateTexture2D(PlaneTexture->Texture, 0, Region, SourcePitch, Data)
399       Операция — NumUpdates++
406 Если (const TSharedPtr<FTmvMediaFrameMipBuffer> Self = WeakSelf.Pin())
408   Вызывает Self->RecordUploadExecuted(UploadSeq)
411 Вызывает UE_LOGF(LogTmvMedia, VeryVerbose, "TmvCopyTileRegions.Texture.Recorded player=%04x mip=%d frame=%d engFrameRT=%llu updates=%d", PlayerId, MipLevel, FrameId, static_cast<unsigned long long>(GFrameCounterRenderThread), NumUpdates)
```

<a id="sym-471293"></a>

## FTmvMediaFrameMipTextureBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.cpp, строка 418 · function

```
bool FTmvMediaFrameMipTextureBuffer::IsValidForRendering() const
```

AST · строки 418–434

```
420 Если (!PlaneTextureResources || PlaneTextureResources->PlaneTextures.IsEmpty())
422   Возвращает false
425 Перебор — for (const TSharedPtr<FPlaneTextureResource>& PlaneTexture : PlaneTextureResources->PlaneTextures)
427   Если (!PlaneTexture.IsValid() || !PlaneTexture->ShaderResourceView)
429     Возвращает false
433 Возвращает true
```

<a id="sym-471294"></a>

## FTmvMediaFrameMipTextureBuffer::FTmvMediaFrameMipTextureBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 17 · prototype

```
FTmvMediaFrameMipTextureBuffer::FTmvMediaFrameMipTextureBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471275)

Комментарий исходника

```
Constructor
```

<a id="sym-471295"></a>

## FTmvMediaFrameMipTextureBuffer::RequestAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 23 · prototype

```
bool FTmvMediaFrameMipTextureBuffer::RequestAllocation(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471284)

Комментарий исходника

```
~ Begin FTmvMediaFrameMipBuffer
```

<a id="sym-471296"></a>

## FTmvMediaFrameMipTextureBuffer::WaitAllocation

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 24 · prototype

```
void FTmvMediaFrameMipTextureBuffer::WaitAllocation()
```

[Разбор связанной реализации](symbols-0472.md#sym-471286)

<a id="sym-471297"></a>

## FTmvMediaFrameMipTextureBuffer::TryUpdateMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 25 · prototype

```
bool FTmvMediaFrameMipTextureBuffer::TryUpdateMipInfo(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471287)

<a id="sym-471298"></a>

## FTmvMediaFrameMipTextureBuffer::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 26 · prototype

```
void * FTmvMediaFrameMipTextureBuffer::GetMappedBuffer()
```

[Разбор связанной реализации](symbols-0472.md#sym-471288)

<a id="sym-471299"></a>

## FTmvMediaFrameMipTextureBuffer::GetPlaneBufferForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 27 · prototype

```
void * FTmvMediaFrameMipTextureBuffer::GetPlaneBufferForComponent(int32 InComponentIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471289)

<a id="sym-471300"></a>

## FTmvMediaFrameMipTextureBuffer::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 28 · prototype

```
FShaderResourceViewRHIRef FTmvMediaFrameMipTextureBuffer::GetShaderResourceView(int32 InComponentIndex) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471290)

<a id="sym-471301"></a>

## FTmvMediaFrameMipTextureBuffer::CopyTileRegions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 29 · prototype

```
void FTmvMediaFrameMipTextureBuffer::CopyTileRegions(int32 InFrameId,const FTmvMediaFrameMipInfo & InTmvMipInfo,TConstArrayView<FIntRect> InTileRegions,TConstArrayView<FTmvMediaShaderTileDesc> InTileInfos)
```

[Разбор связанной реализации](symbols-0472.md#sym-471291)

<a id="sym-471302"></a>

## FTmvMediaFrameMipTextureBuffer::IsValidForRendering

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaFrameMipTextureBuffer.h, строка 30 · prototype

```
bool FTmvMediaFrameMipTextureBuffer::IsValidForRendering() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471293)

<a id="sym-471303"></a>

## UE::TmvMedia::Converter::DrawScreenPass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 132 · function

```
void UE::TmvMedia::Converter::DrawScreenPass(FRHICommandListImmediate & RHICmdList,const FIntPoint & OutputResolution,const FIntRect & Viewport,const FScreenPassPipelineState & PipelineState,TSetupFunction SetupFunction)
```

AST · строки 132–158

```
139 Вызывает RHICmdList.SetViewport(Viewport.Min.X, Viewport.Min.Y, 0.f, Viewport.Max.X, Viewport.Max.Y, 1.0f)
141 Вызывает SetScreenPassPipelineState(RHICmdList, PipelineState)
144 Вызывает SetupFunction(RHICmdList)
146 Объявляет — EDrawRectangleFlags DrawRectangleFlags = EDRF_UseTriangleOptimization;
148 Вызывает UE::Renderer::PostProcess::DrawPostProcessPass( RHICmdList, PipelineState.VertexShader, 0, 0, OutputResolution.X, OutputResolution.Y, Viewport.Min.X, Viewport.Min.Y, Viewport.Width(), Viewport.Height(), OutputResolution, OutputResolution, INDEX_NONE, false, DrawRectangleFlags)
```

<a id="sym-471304"></a>

## UE::TmvMedia::Converter::GetMaxValue

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 160 · function

```
uint32 UE::TmvMedia::Converter::GetMaxValue(uint8 InBitDepth)
```

AST · строки 160–171

```
162 Если (InBitDepth == 0)
164   Возвращает 0
166 Если (InBitDepth >= 32u)
168   Возвращает 0xFFFFFFFFu
170 Возвращает (1u << static_cast<uint32>(InBitDepth)) - 1u
```

<a id="sym-471305"></a>

## UE::TmvMedia::Converter::GetDataNorm

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 174 · function

```
float UE::TmvMedia::Converter::GetDataNorm(ETmvMediaFrameComponentType InType,uint8 InBitDepth)
```

AST · строки 174–181

```
176 Если (InType == ETmvMediaFrameComponentType::Int)
178   Возвращает InBitDepth > 0 ? 1.0f/static_cast<float>(GetMaxValue(InBitDepth)) : 1.0f
180 Возвращает 1.0f
```

<a id="sym-471306"></a>

## UE::TmvMedia::Converter::GetDataScale

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 187 · function

```
float UE::TmvMedia::Converter::GetDataScale(ETmvMediaFrameComponentType InType,uint8 InBitDepth)
```

AST · строки 187–195

```
189 Если (InType == ETmvMediaFrameComponentType::Int && InBitDepth > 0)
192   Возвращает static_cast<float>(GetMaxValue((InBitDepth + 7) & ~7))/static_cast<float>(GetMaxValue(InBitDepth))
194 Возвращает 1.0f
```

<a id="sym-471307"></a>

## UE::TmvMedia::Converter::GetDataFactor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 205 · function

```
float UE::TmvMedia::Converter::GetDataFactor(EDataRangeType InDataRangeType,ETmvMediaFrameComponentType InType,uint8 InBitDepth)
```

AST · строки 205–216

```
207 Выбор ветви — switch (InDataRangeType)
209   Ветка EDataRangeType::UInt
210     Возвращает GetDataNorm(InType, InBitDepth)
212   Ветка EDataRangeType::UNorm
213   Ветка default
214     Возвращает GetDataScale(InType, InBitDepth)
```

<a id="sym-471308"></a>

## UE::TmvMedia::Converter::CombineColorTransformAndOffset

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 218 · function

```
FMatrix UE::TmvMedia::Converter::CombineColorTransformAndOffset(const FMatrix & InMatrix,const FVector & InYUVOffset,float InDataNorm)
```

AST · строки 218–228

```
220 Объявляет — FMatrix Pre = FMatrix::Identity;
221 Записывает в Pre.M[0][0] значение InDataNorm
222 Записывает в Pre.M[1][1] значение InDataNorm
223 Записывает в Pre.M[2][2] значение InDataNorm
224 Записывает в Pre.M[0][3] значение -InYUVOffset.X
225 Записывает в Pre.M[1][3] значение -InYUVOffset.Y
226 Записывает в Pre.M[2][3] значение -InYUVOffset.Z
227 Возвращает InMatrix * Pre
```

<a id="sym-471309"></a>

## UE::TmvMedia::Converter::GetTileBufferFullStride

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 232 · function

```
int32 UE::TmvMedia::Converter::GetTileBufferFullStride(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 232–245

```
239 Объявляет — const SIZE_T AllPlaneStride = InMipInfo.GetAllPlaneMemorySizeInBytes();
240 Если (ensureMsgf(AllPlaneStride <= MAX_int32, TEXT("The tile buffer stride exceed 2 GB. This is not supported by the conversion shader.")))
242   Возвращает static_cast<int32>(AllPlaneStride)
244 Возвращает 0
```

<a id="sym-471310"></a>

## UE::TmvMedia::Converter::SetupTintColor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 257 · function

```
void UE::TmvMedia::Converter::SetupTintColor(int32 InMipLevel,FTmvMediaShaderColorParameters & OutColorParams)
```

AST · строки 257–268

```
259 Если (bTmvConverterTintMipmaps)
261   Объявляет — int TintIdx = FMath::Min(NumMipColors-1, InMipLevel);
262   Записывает в OutColorParams.MipTint значение MipmapColorizing[TintIdx]
264 Иначе
266   Записывает в OutColorParams.MipTint значение FLinearColor(1.0f, 1.0f, 1.0f, 0.0f)
```

<a id="sym-471311"></a>

## UE::TmvMedia::Converter::SetupYuvColorParams

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 271 · function

```
void UE::TmvMedia::Converter::SetupYuvColorParams(const FTmvMediaFrameMipInfo & InMipInfo,EDataRangeType InDataRange,FTmvMediaShaderColorParameters & OutColorParams)
```

AST · строки 271–290

```
276 Записывает в OutColorParams.bConvertYUV значение (InMipInfo.ColorModel == ETmvMediaFrameColorModel::YUV && InMipInfo.Planes.IsValidIndex(0)) ? 1u : 0u
277 Если (OutColorParams.bConvertYUV)
279   Объявляет — const ETmvMediaFrameComponentType ComponentType = InMipInfo.Planes[0].Type;
280   Объявляет — const uint8 BitDepth = InMipInfo.Planes[0].BitDepth;
281   Объявляет — const FVector YUVOffset = FrameUtils::GetYuvOffset(ComponentType, InMipInfo.ColorInfo.YuvMatrixRange, BitDepth);
282   Объявляет — const float DataFactor = GetDataFactor(InDataRange, ComponentType, BitDepth);
283   Объявляет — const FMatrix YuvToRgbMatrix = FrameUtils::GetYuvToRgbMatrix(InMipInfo.ColorInfo.YuvMatrix, InMipInfo.ColorInfo.YuvMatrixRange);
284   Записывает в OutColorParams.YUVMatrix значение static_cast<FMatrix44f>(CombineColorTransformAndOffset(YuvToRgbMatrix, YUVOffset, DataFactor))
286 Иначе
288   Записывает в OutColorParams.YUVMatrix значение FMatrix44f::Identity
```

<a id="sym-471312"></a>

## UE::TmvMedia::Converter::SetupColorParams

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 293 · function

```
void UE::TmvMedia::Converter::SetupColorParams(const FTmvMediaTextureSampleConverterParameters & InConverterParams,const FTmvMediaFrameMipInfo & InMipInfo,FTmvMediaShaderColorParameters & OutColorParams)
```

AST · строки 293–356

```
299 Объявляет — Color::EEncoding SourceEncoding = InMipInfo.ColorInfo.Encoding;
300 Объявляет — Color::EReferenceWhite ReferenceWhite = InMipInfo.ColorInfo.ReferenceWhiteOverride;
301 Объявляет — Color::FColorSpace SourceColorSpace = Color::FColorSpace(InMipInfo.ColorInfo.ColorSpace);
302 Объявляет — Color::EChromaticAdaptationMethod Method = Color::DEFAULT_CHROMATIC_ADAPTATION_METHOD;
305 Если (InConverterParams.SourceColorSettings.IsValid())
307   Если (InConverterParams.SourceColorSettings->HasEncodingOverride())
309     Записывает в SourceEncoding значение InConverterParams.SourceColorSettings->GetEncodingOverride()
311   Объявляет — const Color::EReferenceWhite UserReferenceWhite = InConverterParams.SourceColorSettings->GetReferenceWhiteOverride();
312   Если (UserReferenceWhite != Color::EReferenceWhite::None)
314     Записывает в ReferenceWhite значение UserReferenceWhite
316   Записывает в SourceColorSpace значение InConverterParams.SourceColorSettings->GetColorSpaceOverride(SourceColorSpace)
317   Записывает в Method значение InConverterParams.SourceColorSettings->GetChromaticAdaptationMethod()
320 Записывает в OutColorParams.bApplyColorTransform значение 0u
323 Если (SourceEncoding != Color::EEncoding::Linear && SourceEncoding != Color::EEncoding::None)
325   Записывает в OutColorParams.bApplyColorTransform значение 1u
326   Записывает в OutColorParams.EOTF значение static_cast<uint32>(SourceEncoding)
328 Иначе
330   Записывает в OutColorParams.EOTF значение static_cast<uint32>(Color::EEncoding::None)
334 Объявляет — const UE::Color::FColorSpace& DestinationCS = UE::Color::FColorSpace::GetWorking();
336 Если (SourceColorSpace.Equals(DestinationCS))
338   Записывает в OutColorParams.ColorSpaceMatrix значение FMatrix44f::Identity
340 Иначе
342   Записывает в OutColorParams.bApplyColorTransform значение 1u
343   Записывает в OutColorParams.ColorSpaceMatrix значение UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(SourceColorSpace, DestinationCS, Method))
350 Объявляет — const float NormalizationFactor = Color::GetReferenceWhiteLinearScale(SourceEncoding, ReferenceWhite);
351 Если (!FMath::IsNearlyEqual(NormalizationFactor, 1.0f))
353   Записывает в OutColorParams.bApplyColorTransform значение 1u
354   Записывает в OutColorParams.ColorSpaceMatrix значение OutColorParams.ColorSpaceMatrix.ApplyScale(NormalizationFactor)
```

<a id="sym-471313"></a>

## UE::TmvMedia::Converter::RenderMip_PlaneTextures

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 358 · function

```
void UE::TmvMedia::Converter::RenderMip_PlaneTextures(FRHICommandListImmediate & RHICmdList,const FTextureRHIRef & RenderTargetTextureRHI,const FTmvMediaTextureSampleConverterParameters & ConverterParams,int32 TextureMipLevel,const FTmvMediaFrameMipBufferHandle & BufferData,const FIntPoint & TextureSize,const TArray<FIntRect> & MipViewports)
```

AST · строки 358–409

```
367 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvMediaConverter_MipRender, "TmvMediaConverter.MipRender")
369 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::DontLoad_Store, nullptr, TextureMipLevel);
370 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("TmvTextureSwizzle"))
372 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = BufferData->GetMipInfoRef();
374 Объявляет — FTmvTextureBufferSwizzlePS::FPermutationDomain PermutationVector;
375 Вызывает PermutationVector.Set<FTmvTextureBufferSwizzlePS::FNumComponents>(MipInfo.NumComponents - 1)
377 Объявляет — FTmvTextureBufferSwizzlePS::FParameters Parameters = FTmvTextureBufferSwizzlePS::FParameters();
379 Записывает в Parameters.ColorParams.AlphaScale значение MipInfo.Planes.Num() == 4 ? GetDataScale(MipInfo.Planes[3].Type, MipInfo.Planes[3].BitDepth) : 1.0f
380 Вызывает SetupYuvColorParams(MipInfo, EDataRangeType::UNorm, Parameters.ColorParams)
381 Вызывает SetupColorParams(ConverterParams, MipInfo, Parameters.ColorParams)
382 Вызывает SetupTintColor(TextureMipLevel, Parameters.ColorParams)
384 Записывает в Parameters.InPlaneTexture0 значение BufferData->GetShaderResourceView(0)
385 Записывает в Parameters.InPlaneTexture1 значение BufferData->GetShaderResourceView(1)
386 Записывает в Parameters.InPlaneTexture2 значение BufferData->GetShaderResourceView(2)
387 Записывает в Parameters.InPlaneTexture3 значение BufferData->GetShaderResourceView(3)
389 Записывает в Parameters.InPlaneTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
391 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
393 Объявляет — TShaderMapRef<FTmvSwizzleVS> SwizzleShaderVS(ShaderMap);
394 Объявляет — TShaderMapRef<FTmvTextureBufferSwizzlePS> SwizzleShaderPS(ShaderMap, PermutationVector);
396 Объявляет — FScreenPassPipelineState PipelineState(SwizzleShaderVS, SwizzleShaderPS, TStaticBlendState<>::GetRHI(), TStaticDepthStencilState<false, CF_Always>::GetRHI());
399 Перебор — for (const FIntRect& Viewport : MipViewports)
401   Вызывает DrawScreenPass(RHICmdList, TextureSize, Viewport, PipelineState, [&](FRHICommandListImmediate& InRHICmdList) { SetShaderParameters(InRHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters); })
408 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-471314"></a>

## UE::TmvMedia::Converter::RenderMip_PlaneTextures::__anonde2a64570102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 402 · function

```
UE::TmvMedia::Converter::RenderMip_PlaneTextures::__anonde2a64570102(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [&]
403 Вызывает SetShaderParameters(InRHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters)
```

<a id="sym-471315"></a>

## UE::TmvMedia::Converter::RenderMip_StructuredBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 411 · function

```
void UE::TmvMedia::Converter::RenderMip_StructuredBuffer(FRHICommandListImmediate & RHICmdList,const FTextureRHIRef & RenderTargetTextureRHI,const FTmvMediaTextureSampleConverterParameters & ConverterParams,int32 SampleMipLevel,int32 TextureMipLevel,const FTmvMediaFrameMipBufferHandle & BufferData,const FIntPoint & SampleSize,const FIntPoint & TextureSize,const TArray<FIntRect> & MipViewports,FTmvMediaTextureSampleConverter::FTileDescGpuCache & TileDescGpuCache)
```

AST · строки 411–567

```
423 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvMediaConverter_MipRender, "TmvMediaConverter.MipRender")
425 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::DontLoad_Store, nullptr, TextureMipLevel);
426 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("TmvTextureSwizzle"))
428 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = BufferData->GetMipInfoRef();
429 Объявляет — ETmvMediaFrameComponentType ComponentType = MipInfo.Planes.IsValidIndex(0) ? MipInfo.Planes[0].Type : ETmvMediaFrameComponentType::Int;
431 Объявляет — FTmvStructuredBufferSwizzlePS::FPermutationDomain PermutationVector;
432 Вызывает PermutationVector.Set<FTmvStructuredBufferSwizzlePS::FNumComponents>(MipInfo.NumComponents - 1)
433 Вызывает PermutationVector.Set<FTmvStructuredBufferSwizzlePS::FElementFormat>(ComponentType == ETmvMediaFrameComponentType::Float ? 0 : 1)
436 Объявляет — ETmvSwizzleBufferLayouts BufferLayout = ETmvSwizzleBufferLayouts::PlanarFull;
437 Выбор ветви — switch (MipInfo.Layout)
439   Ветка ETmvMediaFrameBufferLayout::Tiled
441     Если (ConverterParams.TileInfoPerMipLevel.Num() > SampleMipLevel && ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num() > 0)
444       Записывает в BufferLayout значение ETmvSwizzleBufferLayouts::TiledPartial
446     Иначе
449       Записывает в BufferLayout значение ETmvSwizzleBufferLayouts::TiledFull
451     Выходит из ближайшего цикла или switch — break;
452   Ветка ETmvMediaFrameBufferLayout::ScanLine
453     Записывает в BufferLayout значение ETmvSwizzleBufferLayouts::PlanarFull
454     Выходит из ближайшего цикла или switch — break;
456 Вызывает PermutationVector.Set<FTmvStructuredBufferSwizzlePS::FBufferLayout>(static_cast<int32>(BufferLayout))
458 Объявляет — FTmvStructuredBufferSwizzlePS::FParameters Parameters = FTmvStructuredBufferSwizzlePS::FParameters();
459 Записывает в Parameters.DestTextureSize значение SampleSize
460 Записывает в Parameters.TileSize значение ConverterParams.TileDimWithBorders
461 Записывает в Parameters.TileBufferFullStride значение MipInfo.Layout == ETmvMediaFrameBufferLayout::Tiled ? GetTileBufferFullStride(MipInfo) : 0
464 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < MipInfo.NumComponents; ComponentIndex++)
466   Объявляет — int32 ComponentIndexInPlane = 0;
467   Объявляет — int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex, &ComponentIndexInPlane);
468   Если (MipInfo.Planes.IsValidIndex(PlaneIndex))
470     Объявляет — const FTmvMediaFramePlaneInfo& PlaneInfo = MipInfo.Planes[PlaneIndex];
473     Объявляет — SIZE_T ComponentOffsetInBytes = 0;
474     Вызывает MipInfo.GetPlaneBufferOffset(PlaneIndex, ComponentOffsetInBytes)
475     Обновляет ComponentOffsetInBytes операцией += с PlaneInfo.GetStartComponentOffsetInBytes(ComponentIndexInPlane)
478     Записывает в Parameters.TileBufferOffsets[ComponentIndex] значение ComponentOffsetInBytes / 2
479     Записывает в Parameters.TileBufferStrides[ComponentIndex] значение PlaneInfo.Stride / 2
480     Записывает в Parameters.PlaneBufferOffsets[ComponentIndex] значение ComponentOffsetInBytes / 2
481     Записывает в Parameters.PlaneBufferStrides[ComponentIndex] значение PlaneInfo.Stride / 2
482     Записывает в Parameters.PlaneWidthRatios[ComponentIndex] значение PlaneInfo.WidthRatio
483     Записывает в Parameters.PlaneHeightRatios[ComponentIndex] значение PlaneInfo.HeightRatio
487 Записывает в Parameters.ColorParams.AlphaScale значение MipInfo.Planes.Num() == 4 ? GetDataNorm(MipInfo.Planes[3].Type, MipInfo.Planes[3].BitDepth) : 1.0f
489 Вызывает SetupYuvColorParams(MipInfo, EDataRangeType::UInt, Parameters.ColorParams)
490 Вызывает SetupColorParams(ConverterParams, MipInfo, Parameters.ColorParams)
491 Вызывает SetupTintColor(TextureMipLevel, Parameters.ColorParams)
493 Если (ConverterParams.bHasTiles)
495   Записывает в Parameters.NumTiles значение FIntPoint(FMath::CeilToInt(float(SampleSize.X) / ConverterParams.TileDimWithBorders.X), FMath::CeilToInt(float(SampleSize.Y) / ConverterParams.TileDimWithBorders.Y))
498 Если (ConverterParams.bHasTiles && (ConverterParams.TileInfoPerMipLevel.Num() > SampleMipLevel && ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num() > 0))
501   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("TmvMediaConverter.TileDesc")
508   Объявляет — const TArray<FTmvMediaShaderTileDesc>& Descs = ConverterParams.TileInfoPerMipLevel[SampleMipLevel];
509   Объявляет — const int32 DescsNum = Descs.Num();
510   Объявляет — const SIZE_T DescsBytes = static_cast<SIZE_T>(DescsNum) * sizeof(FTmvMediaShaderTileDesc);
511   Объявляет — const uint32 DescsHash = FCrc::MemCrc32(Descs.GetData(), DescsBytes);
513   Объявляет — FTmvMediaTextureSampleConverter::FTileDescGpuCache::FEntry& Cache = TileDescGpuCache.ByMip.FindOrAdd(SampleMipLevel);
515   Если (!Cache.Buffer.IsValid() || Cache.Capacity < DescsNum)
520     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FTmvMediaShaderTileDesc>(TEXT("TmvMediaConverter_TileDesc"), DescsNum) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .SetInitActionInitializer() .DetermineInitialState();
526     Объявляет — TRHIBufferInitializer<FTmvMediaShaderTileDesc> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
527     Вызывает Initializer.WriteArray(MakeConstArrayView(Descs))
529     Записывает в Cache.Buffer значение Initializer.Finalize()
530     Записывает в Cache.SRV значение RHICmdList.CreateShaderResourceView(Cache.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Cache.Buffer))
531     Записывает в Cache.Capacity значение DescsNum
532     Записывает в Cache.DescriptorsHash значение DescsHash
534   Иначе
534     Если (Cache.DescriptorsHash != DescsHash)
538       Объявляет — void* Mapped = RHICmdList.LockBuffer(Cache.Buffer, 0, DescsBytes, RLM_WriteOnly);
539       Вызывает FMemory::Memcpy(Mapped, Descs.GetData(), DescsBytes)
540       Вызывает RHICmdList.UnlockBuffer(Cache.Buffer)
541       Записывает в Cache.DescriptorsHash значение DescsHash
544   Записывает в Parameters.TileMappingBuffer значение Cache.SRV
547 Записывает в Parameters.UnswizzledBuffer значение BufferData->GetShaderResourceView(0)
549 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
551 Объявляет — TShaderMapRef<FTmvSwizzleVS> SwizzleShaderVS(ShaderMap);
552 Объявляет — TShaderMapRef<FTmvStructuredBufferSwizzlePS> SwizzleShaderPS(ShaderMap, PermutationVector);
554 Объявляет — FScreenPassPipelineState PipelineState(SwizzleShaderVS, SwizzleShaderPS, TStaticBlendState<>::GetRHI(), TStaticDepthStencilState<false, CF_Always>::GetRHI());
557 Перебор — for (const FIntRect& Viewport : MipViewports)
559   Вызывает DrawScreenPass(RHICmdList, TextureSize, Viewport, PipelineState, [&](FRHICommandListImmediate& InRHICmdList) { SetShaderParameters(InRHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters); })
566 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-471316"></a>

## UE::TmvMedia::Converter::RenderMip_StructuredBuffer::__anonde2a64570202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 560 · function

```
UE::TmvMedia::Converter::RenderMip_StructuredBuffer::__anonde2a64570202(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [&]
561 Вызывает SetShaderParameters(InRHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters)
```

<a id="sym-471317"></a>

## UE::TmvMedia::Converter::RenderMip

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 569 · function

```
void UE::TmvMedia::Converter::RenderMip(FRHICommandListImmediate & RHICmdList,const FTextureRHIRef & RenderTargetTextureRHI,const FTmvMediaTextureSampleConverterParameters & ConverterParams,int32 SampleMipLevel,int32 TextureMipLevel,const FTmvMediaFrameMipBufferHandle & BufferData,const FIntPoint & SampleSize,const FIntPoint & TextureSize,const TArray<FIntRect> & MipViewports,FTmvMediaTextureSampleConverter::FTileDescGpuCache & TileDescGpuCache)
```

AST · строки 569–599

```
581 Если (!RenderTargetTextureRHI.IsValid() || !BufferData.IsValid())
583   Завершает вызов без значения
587 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
589 Если (BufferData->IsStructuredBuffer())
591   Вызывает RenderMip_StructuredBuffer(RHICmdList, RenderTargetTextureRHI, ConverterParams, SampleMipLevel, TextureMipLevel, BufferData, SampleSize, TextureSize, MipViewports, TileDescGpuCache)
593 Иначе
595   Вызывает RenderMip_PlaneTextures(RHICmdList, RenderTargetTextureRHI, ConverterParams, TextureMipLevel, BufferData, TextureSize, MipViewports)
598 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
```

<a id="sym-471318"></a>

## UE::TmvMedia::Converter::RenderThreadSwizzler

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 602 · function

```
bool UE::TmvMedia::Converter::RenderThreadSwizzler(FRHICommandListImmediate & RHICmdList,FTextureRHIRef RenderTargetTextureRHI,TMap<int32,FTmvMediaFrameMipBufferHandle> & MipBuffers,const FTmvMediaTextureSampleConverterParameters & ConverterParams,FTmvMediaTextureSampleConverter::FTileDescGpuCache & TileDescGpuCache,int32 ResidentFloor)
```

AST · строки 602–864

```
604 Вызывает RHI_BREADCRUMB_EVENT_STAT_F(RHICmdList, TmvMediaConverter, "TmvMediaConverter.Convert", "TmvMediaConverter.Convert %d", ConverterParams.FrameId)
605 Объявляет — int32 MipToUpscale = ConverterParams.UpscaleMip;
608 Если (MipBuffers.Contains(MipToUpscale))
610   Цикл — for (int32 MipLevel = 0; MipLevel <= MipToUpscale; MipLevel++)
620     Если (MipLevel < ResidentFloor)
622       Переходит к следующей итерации — continue;
625     Объявляет — FTmvMediaFrameMipBufferHandle BufferDataToUpscale = MipBuffers[MipToUpscale];
629     Если (GTmvConverterSkipMipUntilUploaded != 0 && BufferDataToUpscale.IsValid() && BufferDataToUpscale->IsUploadPending())
633       Переходит к следующей итерации — continue;
636     Если (BufferDataToUpscale.IsValid())
638       Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvMediaConverter_MipUpscale, "TmvMediaConverter.MipRender.MipUpscale")
640       Объявляет — TArray<FIntRect> FakeViewport;
641       Объявляет — const int MipLevelDiv = 1 << MipLevel;
642       Объявляет — const FIntPoint Dim = ConverterParams.FullResolution / MipLevelDiv;
643       Вызывает FakeViewport.Add(FIntRect(FIntPoint(0, 0), Dim))
644       Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MipToUpscale, MipLevel, BufferDataToUpscale, (ConverterParams.FullResolution / (1 << MipToUpscale)), Dim, FakeViewport, TileDescGpuCache)
648 Иначе
648   Если (MipToUpscale != INDEX_NONE)
650     Вызывает UE_LOGF(LogTmvMedia, Warning, "Requested mip could not be found %d", MipToUpscale)
653 Перебор — for (const TPair<int32, TArray<FIntRect>>& MipLevelViewports : ConverterParams.Viewports)
655   Объявляет — int32 MipLevel = MipLevelViewports.Key;
658   Если (!MipBuffers.Contains(MipLevel))
660     Переходит к следующей итерации — continue;
664   Если (MipLevel < ResidentFloor)
666     Переходит к следующей итерации — continue;
669   Объявляет — FTmvMediaFrameMipBufferHandle BufferData = MipBuffers[MipLevel];
670   Объявляет — int MipLevelDiv = 1 << MipLevel;
671   Объявляет — FIntPoint Dim = ConverterParams.FullResolution / MipLevelDiv;
673   Если (BufferData.IsValid() && BufferData->IsValidForRendering())
676     Если (MipLevelViewports.Key == MipToUpscale)
678       Переходит к следующей итерации — continue;
681     Объявляет — const bool bMipPending = GTmvConverterSkipMipUntilUploaded != 0 && BufferData->IsUploadPending();
690     Объявляет — bool bUnderDecoded = false;
691     Если (GTmvConverterCoarseCurrentFallback >= 2 && !bMipPending)
693       Объявляет — const TArray<FIntRect>* IntendedVp = ConverterParams.FullVisibleViewports.Find(MipLevel);
694       Если (IntendedVp)
696         Объявляет — int64 IntendedArea = 0;
697         Перебор — for (const FIntRect& R : *IntendedVp)
699           Обновляет IntendedArea операцией += с static_cast<int64>(FMath::Max(0, R.Width())) * FMath::Max(0, R.Height())
701         Объявляет — int64 DecodedArea = 0;
702         Перебор — for (const FIntRect& R : MipLevelViewports.Value)
704           Обновляет DecodedArea операцией += с static_cast<int64>(FMath::Max(0, R.Width())) * FMath::Max(0, R.Height())
706         Записывает в bUnderDecoded значение IntendedArea > 0 && DecodedArea * 100 < IntendedArea * static_cast<int64>(GTmvConverterCoarseFallbackCoverageThreshold)
711     Объявляет — const bool bWantCoarseBase = (GTmvConverterCoarseCurrentFallback == 1 && bMipPending) || (GTmvConverterCoarseCurrentFallback >= 2 && (bMipPending || bUnderDecoded));
715     Объявляет — int32 NearestReadyCoarser = INDEX_NONE;
716     Если (bWantCoarseBase || bMipPending)
718       Перебор — for (const TPair<int32, FTmvMediaFrameMipBufferHandle>& Pair : MipBuffers)
720         Если (Pair.Key > MipLevel && Pair.Value.IsValid() && Pair.Value->IsValidForRendering() && !(GTmvConverterSkipMipUntilUploaded != 0 && Pair.Value->IsUploadPending()) && (NearestReadyCoarser == INDEX_NONE || Pair.Key < NearestReadyCoarser))
725           Записывает в NearestReadyCoarser значение Pair.Key
735     Если (bWantCoarseBase && NearestReadyCoarser != INDEX_NONE)
737       Объявляет — const TArray<FIntRect>* IntendedVp = ConverterParams.FullVisibleViewports.Find(MipLevel);
738       Объявляет — TArray<FIntRect> FallbackViewport;
739       Если (IntendedVp && IntendedVp->Num() > 0)
741         Записывает в FallbackViewport значение *IntendedVp
743       Иначе
745         Вызывает FallbackViewport.Add(FIntRect(FIntPoint(0, 0), Dim))
747       Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, NearestReadyCoarser, MipLevel, MipBuffers[NearestReadyCoarser], (ConverterParams.FullResolution / (1 << NearestReadyCoarser)).ComponentMax(FIntPoint(1, 1)), Dim, FallbackViewport, TileDescGpuCache)
758     Если (bMipPending)
760       Переходит к следующей итерации — continue;
763     Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MipLevel, MipLevel, BufferData, Dim, Dim, MipLevelViewports.Value, TileDescGpuCache)
773 Если (GTmvConverterPrefillAdjacentMips != 0 && ConverterParams.Viewports.Num() > 0)
777   Объявляет — auto IsReadySource = [&MipBuffers](int32 InMipLevel) -> bool { const FTmvMediaFrameMipBufferHandle* Buf = MipBuffers.Find(InMipLevel); return Buf && Buf->IsValid() && (*Buf)->IsValidForRendering() && !(GTmvConverterSkipMipUntilUploaded != 0 && (*Buf)->IsUploadPending()); };
787   Объявляет — auto BuildFootprint = [&ConverterParams](int32 InSourceMip, int32 InTargetMip, const FIntPoint& InTargetDim) -> TArray<FIntRect> { TArray<FIntRect> Out; if (const TArray<FIntRect>* SrcVp = ConverterParams.FullVisibleViewports.Find(InSourceMip)) { const int32 Shift = InSourceMip - InTargetMip; // >0 finer target (upscale), <0 coarser (downscale) Out.Reserve(SrcVp->Num()); for (const FIntRect& R : *SrcVp) { FIntRect S = R; if (Shift > 0) { S.Min.X <<= Shift; S.Min.Y <<= Shift; S.Max.X <<= Shift; S.Max.Y <<= Shift; } else if (Shift < 0) { const int32 Down = -Shift; S.Min.X >>= Down; S.Min.Y >>= Down; S.Max.X >>= Down; S.Max.Y >>= Down; } S.Min = S.Min.ComponentMax(FIntPoint(0, 0)); S.Max = S.Max.ComponentMin(InTargetDim); if (S.Max.X > S.Min.X && S.Max.Y > S.Min.Y) { Out.Add(S); } } } if (Out.Num() == 0) { Out.Add(FIntRect(FIntPoint(0, 0), InTargetDim)); } return Out; };
825   Объявляет — const int32 MinVisible = ConverterParams.Viewports.CreateConstIterator().Key();
826   Объявляет — int32 MaxVisible = MinVisible;
827   Перебор — for (const TPair<int32, TArray<FIntRect>>& Vp : ConverterParams.Viewports)
829     Записывает в MaxVisible значение Vp.Key
836   Объявляет — const int32 OutputNumMips = RenderTargetTextureRHI.IsValid() ? RenderTargetTextureRHI->GetDesc().NumMips : 0;
841   Объявляет — const int32 FinerTarget = MinVisible - 1;
842   Если (FinerTarget >= 0 && FinerTarget >= ResidentFloor && FinerTarget > MipToUpscale && IsReadySource(MinVisible))
844     Объявляет — const FIntPoint SourceDim = (ConverterParams.FullResolution / (1 << MinVisible)).ComponentMax(FIntPoint(1, 1));
845     Объявляет — const FIntPoint TargetDim = (ConverterParams.FullResolution / (1 << FinerTarget)).ComponentMax(FIntPoint(1, 1));
846     Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MinVisible, FinerTarget, MipBuffers[MinVisible], SourceDim, TargetDim, BuildFootprint(MinVisible, FinerTarget, TargetDim), TileDescGpuCache)
852   Объявляет — const int32 CoarserTarget = MaxVisible + 1;
853   Объявляет — const FIntPoint CoarserTargetDim = ConverterParams.FullResolution / (1 << CoarserTarget);
854   Если (CoarserTarget < OutputNumMips && CoarserTargetDim.X >= 1 && CoarserTargetDim.Y >= 1 && IsReadySource(MaxVisible))
856     Объявляет — const FIntPoint SourceDim = (ConverterParams.FullResolution / (1 << MaxVisible)).ComponentMax(FIntPoint(1, 1));
857     Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MaxVisible, CoarserTarget, MipBuffers[MaxVisible], SourceDim, CoarserTargetDim, BuildFootprint(MaxVisible, CoarserTarget, CoarserTargetDim), TileDescGpuCache)
863 Возвращает false
```

<a id="sym-471319"></a>

## UE::TmvMedia::Converter::RenderThreadSwizzler::__anonde2a64570302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 778 · function

```
bool UE::TmvMedia::Converter::RenderThreadSwizzler::__anonde2a64570302(int32 InMipLevel)
```

Лямбда AST · строки 778–782

```
777 Захват лямбды — [&MipBuffers]
779 Объявляет — const FTmvMediaFrameMipBufferHandle* Buf = MipBuffers.Find(InMipLevel);
780 Возвращает Buf && Buf->IsValid() && (*Buf)->IsValidForRendering() && !(GTmvConverterSkipMipUntilUploaded != 0 && (*Buf)->IsUploadPending())
```

<a id="sym-471320"></a>

## UE::TmvMedia::Converter::RenderThreadSwizzler::__anonde2a64570402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 788 · function

```
TArray<FIntRect> UE::TmvMedia::Converter::RenderThreadSwizzler::__anonde2a64570402(int32 InSourceMip, int32 InTargetMip, const FIntPoint& InTargetDim)
```

Лямбда AST · строки 788–821

```
787 Захват лямбды — [&ConverterParams]
789 Объявляет — TArray<FIntRect> Out;
790 Если (const TArray<FIntRect>* SrcVp = ConverterParams.FullVisibleViewports.Find(InSourceMip))
792   Объявляет — const int32 Shift = InSourceMip - InTargetMip;
793   Вызывает Out.Reserve(SrcVp->Num())
794   Перебор — for (const FIntRect& R : *SrcVp)
796     Объявляет — FIntRect S = R;
797     Если (Shift > 0)
799       Обновляет S.Min.X операцией <<= с Shift
799       Обновляет S.Min.Y операцией <<= с Shift
800       Обновляет S.Max.X операцией <<= с Shift
800       Обновляет S.Max.Y операцией <<= с Shift
802     Иначе
802       Если (Shift < 0)
804         Объявляет — const int32 Down = -Shift;
805         Обновляет S.Min.X операцией >>= с Down
805         Обновляет S.Min.Y операцией >>= с Down
806         Обновляет S.Max.X операцией >>= с Down
806         Обновляет S.Max.Y операцией >>= с Down
808     Записывает в S.Min значение S.Min.ComponentMax(FIntPoint(0, 0))
809     Записывает в S.Max значение S.Max.ComponentMin(InTargetDim)
810     Если (S.Max.X > S.Min.X && S.Max.Y > S.Min.Y)
812       Вызывает Out.Add(S)
816 Если (Out.Num() == 0)
818   Вызывает Out.Add(FIntRect(FIntPoint(0, 0), InTargetDim))
820 Возвращает Out
```

<a id="sym-471321"></a>

## FTmvMediaTextureSampleConverter::FTmvMediaTextureSampleConverter

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 867 · function

```
FTmvMediaTextureSampleConverter::FTmvMediaTextureSampleConverter()
```

AST · строки 867–870

```
868 Инициализирует — : TileDescGpuCache(MakeUnique<FTileDescGpuCache>())
869 Пустое тело функции.
```

<a id="sym-471322"></a>

## FTmvMediaTextureSampleConverter::~FTmvMediaTextureSampleConverter

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 872 · prototype

```
FTmvMediaTextureSampleConverter::~FTmvMediaTextureSampleConverter()
```

Явное объявление · строки 872–872

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471323"></a>

## FTmvMediaTextureSampleConverter::Convert

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 874 · function

```
bool FTmvMediaTextureSampleConverter::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 874–929

```
876 Объявляет — const FTmvMediaTextureSampleConverterParameters ConverterParamsCopy = GetParams_ThreadSafe();
892 Объявляет — int32 ResidentFloor = 0;
893 Если (InDstTexture.IsValid() && UE::TmvMedia::IsSparseOutputMipEnabled() && EnumHasAnyFlags(InDstTexture->GetDesc().Flags, ETextureCreateFlags::ReservedResource))
897   Объявляет — FTmvSparseOutputManager& Manager = FTmvSparseOutputManager::Get();
898   Если (Manager.IsEnabled())
900     Объявляет — const FRHITextureDesc& Desc = InDstTexture->GetDesc();
901     Объявляет — FTmvSparseOutputLayout Layout;
902     Записывает в Layout.Dim значение Desc.Extent
903     Записывает в Layout.Format значение Desc.Format
904     Записывает в Layout.NumMips значение Desc.NumMips
905     Записывает в Layout.BytesPerPixel значение static_cast<int32>(GPixelFormats[Desc.Format].BlockBytes)
906     Записывает в Layout.MinSparseBytes значение static_cast<int64>(UE::TmvMedia::GetSparseOutputMipMinBytesMB()) * 1024ll * 1024ll
908     Если (Manager.RegisterOutput(InDstTexture.GetReference(), Layout))
910       Объявляет — int32 TargetFloor = Layout.NumMips - 1;
911       Если (ConverterParamsCopy.Viewports.Num() > 0)
914         Записывает в TargetFloor значение ConverterParamsCopy.Viewports.CreateConstIterator().Key()
917       Объявляет — FTmvSparseOutputFrameRequest Request;
918       Записывает в Request.Texture значение InDstTexture.GetReference()
919       Записывает в Request.TargetFloor значение TargetFloor
920       Вызывает Manager.RequestFloor(Request)
922       Записывает в ResidentFloor значение Manager.GetResidentFloor(InDstTexture.GetReference())
928 Возвращает UE::TmvMedia::Converter::RenderThreadSwizzler(RHICmdList, InDstTexture, MipBuffers, ConverterParamsCopy, *TileDescGpuCache, ResidentFloor)
```

<a id="sym-471324"></a>

## FTmvMediaTextureSampleConverter::HasMipLevelBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 931 · function

```
bool FTmvMediaTextureSampleConverter::HasMipLevelBuffer(int32 RequestedMipLevel) const
```

AST · строки 931–935

```
933 Объявляет — FScopeLock Lock(&MipBufferCriticalSection);
934 Возвращает MipBuffers.Contains(RequestedMipLevel)
```

<a id="sym-471325"></a>

## FTmvMediaTextureSampleConverter::ClearInactiveOwnerVisibility

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 937 · function

```
void FTmvMediaTextureSampleConverter::ClearInactiveOwnerVisibility(const TSet<int32> & InActiveMipLevels)
```

AST · строки 937–965

```
943 Объявляет — TArray<TPair<int32, FTmvMediaFrameMipBufferHandle>, TInlineAllocator<8>> Snapshot;
945 Объявляет — FScopeLock Lock(&MipBufferCriticalSection);
946 Вызывает Snapshot.Reserve(MipBuffers.Num())
947 Перебор — for (const TPair<int32, FTmvMediaFrameMipBufferHandle>& Pair : MipBuffers)
949   Если (!InActiveMipLevels.Contains(Pair.Key))
951     Вызывает Snapshot.Emplace(Pair.Key, Pair.Value)
955 Объявляет — const TSet<FIntPoint> EmptyVisible;
956 Перебор — for (const TPair<int32, FTmvMediaFrameMipBufferHandle>& Pair : Snapshot)
958   Объявляет — const FTmvMediaFrameMipBufferHandle& Buffer = Pair.Value;
959   Объявляет — FTmvMediaTileResidency* Residency = Buffer.IsValid() ? Buffer->GetResidency() : nullptr;
960   Если (Residency && Residency->IsShared() && Residency->SharedPool.IsValid())
962     Вызывает Residency->SharedPool->SetOwnerVisibility(Residency->SharedOwner, EmptyVisible)
```

<a id="sym-471326"></a>

## FTmvMediaTextureSampleConverter::GetOrCreateMipLevelBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvMediaTextureSampleConverter.cpp, строка 967 · function

```
FTmvMediaFrameMipBufferHandle FTmvMediaTextureSampleConverter::GetOrCreateMipLevelBuffer(int32 RequestedMipLevel,TFunction<FTmvMediaFrameMipBufferHandle ()> AllocatorFunc)
```

AST · строки 967–988

```
969 Объявляет — FTmvMediaFrameMipBufferHandle Result;
972 Объявляет — FScopeLock Lock(&MipBufferCriticalSection);
974 Если (FTmvMediaFrameMipBufferHandle* BufferDataPtr = MipBuffers.Find(RequestedMipLevel))
976   Записывает в Result значение *BufferDataPtr
978 Иначе
980   Записывает в Result значение MipBuffers.Add(RequestedMipLevel, AllocatorFunc())
985 Вызывает Result->WaitAllocation()
987 Возвращает Result
```

<a id="sym-471327"></a>

## FTmvSharedTilePool::MakeKey

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 16 · function

```
FTmvSharedTilePool::FKey FTmvSharedTilePool::MakeKey(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 16–25

```
21 Объявляет — FKey K;
22 Записывает в K.PerTileBytes значение static_cast<int32>(InMipInfo.GetAllPlaneMemorySizeInBytes())
23 Записывает в K.NumPlanes значение InMipInfo.Planes.Num()
24 Возвращает K
```

<a id="sym-471328"></a>

## FTmvSharedTilePool::MatchesMipInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 27 · function

```
bool FTmvSharedTilePool::MatchesMipInfo(const FTmvMediaFrameMipInfo & InMipInfo) const
```

AST · строки 27–30

```
29 Возвращает MakeKey(InMipInfo) == Key
```

<a id="sym-471329"></a>

## FTmvSharedTilePool::FTmvSharedTilePool

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 32 · function

```
FTmvSharedTilePool::FTmvSharedTilePool(const FKey & InKey,int32 InInitialCapacity)
```

AST · строки 32–65

```
33 Инициализирует — : Key(InKey)
35 Записывает в Capacity значение FMath::Max(0, InInitialCapacity)
36 Вызывает Slots.SetNum(Capacity)
37 Записывает в AllocatedBufferSize значение static_cast<SIZE_T>(Capacity) * static_cast<SIZE_T>(Key.PerTileBytes)
41 Цикл — for (int32 i = 0; i < Capacity; ++i)
43   Вызывает ListInsertAtHead_Free(i)
49 Записывает в GpuReadyEvent значение FPlatformProcess::GetSynchEventFromPool(/*bIsManualReset=*/true)
53 Записывает в GrowDoneEvent значение FPlatformProcess::GetSynchEventFromPool(/*bIsManualReset=*/false)
55 Вызывает UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool: created key{bytes=%d planes=%d} capacity=%d (%.2f MB) [async alloc pending]", Key.PerTileBytes, Key.NumPlanes, Capacity, double(AllocatedBufferSize) / (1024.0 * 1024.0))
```

<a id="sym-471330"></a>

## FTmvSharedTilePool::~FTmvSharedTilePool

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 67 · function

```
FTmvSharedTilePool::~FTmvSharedTilePool()
```

AST · строки 67–110

```
69 Если (UploadBufferRef && UploadBufferMapped)
76   Если (GIsRHIInitialized)
78     Объявляет — FBufferRHIRef ToUnlock = UploadBufferRef;
79     Вызывает ENQUEUE_RENDER_COMMAND(UnlockOnDestroy)([ToUnlock](FRHICommandListImmediate& RHICmdList) { RHICmdList.UnlockBuffer(ToUnlock); })
84   Записывает в UploadBufferMapped значение nullptr
87 Если (GpuReadyEvent)
91   Вызывает GpuReadyEvent->Trigger()
92   Вызывает FPlatformProcess::ReturnSynchEventToPool(GpuReadyEvent)
93   Записывает в GpuReadyEvent значение nullptr
96 Если (GrowDoneEvent)
102   Объявляет — const int32 WaiterCount = GrowWaiters.load(std::memory_order_relaxed);
103   Цикл — for (int32 i = 0; i < WaiterCount + 1; ++i)
105     Вызывает GrowDoneEvent->Trigger()
107   Вызывает FPlatformProcess::ReturnSynchEventToPool(GrowDoneEvent)
108   Записывает в GrowDoneEvent значение nullptr
```

<a id="sym-471331"></a>

## FTmvSharedTilePool::~FTmvSharedTilePool::__anon8d81a78b0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 80 · function

```
FTmvSharedTilePool::~FTmvSharedTilePool::__anon8d81a78b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [ToUnlock]
81 Вызывает RHICmdList.UnlockBuffer(ToUnlock)
```

<a id="sym-471332"></a>

## FTmvSharedTilePool::ListRemove

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 119 · function

```
void FTmvSharedTilePool::ListRemove(int32 SlotIdx)
```

AST · строки 119–145

```
121 Объявляет — FSlot& S = Slots[SlotIdx];
122 Объявляет — const int32 Prev = S.PrevInList;
123 Объявляет — const int32 Next = S.NextInList;
124 Если (Prev != INDEX_NONE)
124   Записывает в Slots[Prev].NextInList значение Next
125 Если (Next != INDEX_NONE)
125   Записывает в Slots[Next].PrevInList значение Prev
128 Выбор ветви — switch (S.List)
130   Ветка ESlotList::Free
131     Если (FreeHead == SlotIdx)
131       Записывает в FreeHead значение Next
132     Выходит из ближайшего цикла или switch — break;
133   Ветка ESlotList::VisibleLRU
134     Если (VisibleLruHead == SlotIdx)
134       Записывает в VisibleLruHead значение Next
135     Если (VisibleLruTail == SlotIdx)
135       Записывает в VisibleLruTail значение Prev
136     Выходит из ближайшего цикла или switch — break;
137   Ветка ESlotList::NonVisibleLRU
138     Если (NonVisibleLruHead == SlotIdx)
138       Записывает в NonVisibleLruHead значение Next
139     Если (NonVisibleLruTail == SlotIdx)
139       Записывает в NonVisibleLruTail значение Prev
140     Выходит из ближайшего цикла или switch — break;
143 Записывает в S.PrevInList значение INDEX_NONE
144 Записывает в S.NextInList значение INDEX_NONE
```

<a id="sym-471333"></a>

## FTmvSharedTilePool::ListInsertAtHead_Free

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 147 · function

```
void FTmvSharedTilePool::ListInsertAtHead_Free(int32 SlotIdx)
```

AST · строки 147–155

```
149 Объявляет — FSlot& S = Slots[SlotIdx];
150 Записывает в S.PrevInList значение INDEX_NONE
151 Записывает в S.NextInList значение FreeHead
152 Если (FreeHead != INDEX_NONE)
152   Записывает в Slots[FreeHead].PrevInList значение SlotIdx
153 Записывает в FreeHead значение SlotIdx
154 Записывает в S.List значение ESlotList::Free
```

<a id="sym-471334"></a>

## FTmvSharedTilePool::ListInsertAtHead_VisibleLRU

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 157 · function

```
void FTmvSharedTilePool::ListInsertAtHead_VisibleLRU(int32 SlotIdx)
```

AST · строки 157–166

```
159 Объявляет — FSlot& S = Slots[SlotIdx];
160 Записывает в S.PrevInList значение INDEX_NONE
161 Записывает в S.NextInList значение VisibleLruHead
162 Если (VisibleLruHead != INDEX_NONE)
162   Записывает в Slots[VisibleLruHead].PrevInList значение SlotIdx
163 Записывает в VisibleLruHead значение SlotIdx
164 Если (VisibleLruTail == INDEX_NONE)
164   Записывает в VisibleLruTail значение SlotIdx
165 Записывает в S.List значение ESlotList::VisibleLRU
```

<a id="sym-471335"></a>

## FTmvSharedTilePool::ListInsertAtHead_NonVisibleLRU

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 168 · function

```
void FTmvSharedTilePool::ListInsertAtHead_NonVisibleLRU(int32 SlotIdx)
```

AST · строки 168–177

```
170 Объявляет — FSlot& S = Slots[SlotIdx];
171 Записывает в S.PrevInList значение INDEX_NONE
172 Записывает в S.NextInList значение NonVisibleLruHead
173 Если (NonVisibleLruHead != INDEX_NONE)
173   Записывает в Slots[NonVisibleLruHead].PrevInList значение SlotIdx
174 Записывает в NonVisibleLruHead значение SlotIdx
175 Если (NonVisibleLruTail == INDEX_NONE)
175   Записывает в NonVisibleLruTail значение SlotIdx
176 Записывает в S.List значение ESlotList::NonVisibleLRU
```

<a id="sym-471336"></a>

## FTmvSharedTilePool::MoveToList

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 179 · function

```
void FTmvSharedTilePool::MoveToList(int32 SlotIdx,ESlotList NewList)
```

AST · строки 179–192

```
181 Если (Slots[SlotIdx].List == NewList)
183   Завершает вызов без значения
185 Вызывает ListRemove(SlotIdx)
186 Выбор ветви — switch (NewList)
188   Ветка ESlotList::Free
188     Вызывает ListInsertAtHead_Free(SlotIdx)
188     Выходит из ближайшего цикла или switch — break;
189   Ветка ESlotList::VisibleLRU
189     Вызывает ListInsertAtHead_VisibleLRU(SlotIdx)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка ESlotList::NonVisibleLRU
190     Вызывает ListInsertAtHead_NonVisibleLRU(SlotIdx)
190     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-471337"></a>

## FTmvSharedTilePool::PickFreeOrEvictableSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 194 · function

```
int32 FTmvSharedTilePool::PickFreeOrEvictableSlot()
```

AST · строки 194–204

```
197 Если (FreeHead != INDEX_NONE)
199   Возвращает FreeHead
203 Возвращает NonVisibleLruTail
```

<a id="sym-471338"></a>

## FTmvSharedTilePool::WaitForGrowComplete

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 206 · function

```
void FTmvSharedTilePool::WaitForGrowComplete()
```

AST · строки 206–244

```
209 Если (!bGrowing.load(std::memory_order_acquire))
211   Завершает вызов без значения
213 Если (!GrowDoneEvent)
215   Завершает вызов без значения
227 Вызывает GrowWaiters.fetch_add(1, std::memory_order_seq_cst)
228 Объявляет — const double WaitStartT = FPlatformTime::Seconds();
232 Цикл с условием — while (bGrowing.load(std::memory_order_seq_cst))
234   Вызывает GrowDoneEvent->Wait()
237 Вызывает GrowWaiters.fetch_sub(1, std::memory_order_acq_rel)
238 Объявляет — const double WaitMs = (FPlatformTime::Seconds() - WaitStartT) * 1000.0;
239 Если (WaitMs > 50.0)
241   Вызывает UE_LOGF(LogTmvMedia, Display, "FTmvSharedTilePool.WaitForGrowComplete: %.0f ms", WaitMs)
```

<a id="sym-471339"></a>

## FTmvSharedTilePool::WaitForReady

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 246 · function

```
void FTmvSharedTilePool::WaitForReady()
```

AST · строки 246–263

```
248 Если (bGpuReady.load(std::memory_order_relaxed))
250   Завершает вызов без значения
252 Если (GpuReadyEvent)
254   Объявляет — const double WaitStartT = FPlatformTime::Seconds();
255   Вызывает UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.WaitForReady: blocking (key{bytes=%d planes=%d} cap=%d)", Key.PerTileBytes, Key.NumPlanes, Capacity)
258   Вызывает GpuReadyEvent->Wait()
259   Объявляет — const double WaitMs = (FPlatformTime::Seconds() - WaitStartT) * 1000.0;
260   Вызывает UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.WaitForReady: unblocked after %.0f ms", WaitMs)
```

<a id="sym-471340"></a>

## FTmvSharedTilePool::EnqueueInitialAllocation_GameOrDecodeThread

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 265 · function

```
void FTmvSharedTilePool::EnqueueInitialAllocation_GameOrDecodeThread(int32 InCapacity,SIZE_T InAllocSize)
```

AST · строки 265–343

```
267 Если (InAllocSize == 0)
269   Вызывает bGpuReady.store(false, std::memory_order_relaxed)
270   Завершает вызов без значения
272 Если (InAllocSize > MAX_uint32)
274   Вызывает UE_LOGF(LogTmvMedia, Error, "FTmvSharedTilePool: requested buffer size %llu exceeds 4 GB RHI limit; pool will stay unready.", static_cast<uint64>(InAllocSize))
277   Вызывает bGpuReady.store(false, std::memory_order_relaxed)
278   Завершает вызов без значения
281 Объявляет — const double EnqueueT = FPlatformTime::Seconds();
282 Объявляет — TWeakPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> WeakSelf = AsWeak();
283 Вызывает ENQUEUE_RENDER_COMMAND(AllocSharedPoolAsync)( [WeakSelf, InAllocSize, EnqueueT](FRHICommandListImmediate& RHICmdList) { TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> Self = WeakSelf.Pin(); if (!Self.IsValid()) { return; // Pool destructed before allocation ran. } const double RtStartT = FPlatformTime::Seconds(); RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvSharedTilePool_AllocateBuffer, "TmvSharedTilePool.AllocateAsync"); constexpr uint32 Stride = sizeof(uint16) * 2; const double CreateUploadT = FPlatformTime::Seconds(); const FRHIBufferCreateDesc UploadDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.UploadBuffer"), InAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); FBufferRHIRef LocalUpload = RHICmdList.CreateBuffer(UploadDesc); void* LocalMapped = RHICmdList.LockBuffer(LocalUpload, 0, InAllocSize, RLM_WriteOnly); RHICmdList.Transition(FRHITransitionInfo(LocalUpload, UploadDesc.InitialState, ERHIAccess::CopySrc)); const double CreateDestT = FPlatformTime::Seconds(); const FRHIBufferCreateDesc DestDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.DestBuffer"), InAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); FBufferRHIRef LocalShaderAccess = RHICmdList.CreateBuffer(DestDesc); FShaderResourceViewRHIRef LocalSRV = RHICmdList.CreateShaderResourceView(LocalShaderAccess, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(LocalShaderAccess)); const double PublishT = FPlatformTime::Seconds(); // Publish RHI refs under the write lock so any decoder that races // in with a read lock either sees null (pre-publish) or a fully // consistent set (post-publish). { FRWScopeLock Scope(Self->GrowLock, SLT_Write); Self->UploadBufferRef = LocalUpload; Self->UploadBufferMapped = LocalMapped; Self->ShaderAccessBufferRef = LocalShaderAccess; Self->ShaderResourceView = LocalSRV; } Self->bGpuReady.store(true, std::memory_order_seq_cst); // Wake every thread blocked in WaitForReady. Must come AFTER the // atomic flip so a waker that loses the race to check IsReady() // and falls through to Wait() still sees the trigger. if (Self->GpuReadyEvent) { Self->GpuReadyEvent->Trigger(); } const double DoneT = FPlatformTime::Seconds(); UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.AllocAsync: complete (%.2f MB). breakdown ms: enq->rt=%.0f, createUpload+lock=%.0f, createDest+SRV=%.0f, publish=%.0f, TOTAL=%.0f", double(InAllocSize) / (1024.0 * 1024.0), (RtStartT - EnqueueT) * 1000.0, (CreateDestT - CreateUploadT) * 1000.0, (PublishT - CreateDestT) * 1000.0, (DoneT - PublishT) * 1000.0, (DoneT - EnqueueT) * 1000.0); })
```

<a id="sym-471341"></a>

## FTmvSharedTilePool::EnqueueInitialAllocation_GameOrDecodeThread::__anon8d81a78b0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 285 · function

```
FTmvSharedTilePool::EnqueueInitialAllocation_GameOrDecodeThread::__anon8d81a78b0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 285–342

```
284 Захват лямбды — [WeakSelf, InAllocSize, EnqueueT]
286 Объявляет — TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> Self = WeakSelf.Pin();
287 Если (!Self.IsValid())
289   Завершает вызов без значения
292 Объявляет — const double RtStartT = FPlatformTime::Seconds();
293 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvSharedTilePool_AllocateBuffer, "TmvSharedTilePool.AllocateAsync")
294 Объявляет — constexpr uint32 Stride = sizeof(uint16) * 2;
296 Объявляет — const double CreateUploadT = FPlatformTime::Seconds();
297 Объявляет — const FRHIBufferCreateDesc UploadDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.UploadBuffer"), InAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
301 Объявляет — FBufferRHIRef LocalUpload = RHICmdList.CreateBuffer(UploadDesc);
302 Объявляет — void* LocalMapped = RHICmdList.LockBuffer(LocalUpload, 0, InAllocSize, RLM_WriteOnly);
303 Вызывает RHICmdList.Transition(FRHITransitionInfo(LocalUpload, UploadDesc.InitialState, ERHIAccess::CopySrc))
305 Объявляет — const double CreateDestT = FPlatformTime::Seconds();
306 Объявляет — const FRHIBufferCreateDesc DestDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.DestBuffer"), InAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
310 Объявляет — FBufferRHIRef LocalShaderAccess = RHICmdList.CreateBuffer(DestDesc);
311 Объявляет — FShaderResourceViewRHIRef LocalSRV = RHICmdList.CreateShaderResourceView(LocalShaderAccess, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(LocalShaderAccess));
312 Объявляет — const double PublishT = FPlatformTime::Seconds();
318 Объявляет — FRWScopeLock Scope(Self->GrowLock, SLT_Write);
319 Записывает в Self->UploadBufferRef значение LocalUpload
320 Записывает в Self->UploadBufferMapped значение LocalMapped
321 Записывает в Self->ShaderAccessBufferRef значение LocalShaderAccess
322 Записывает в Self->ShaderResourceView значение LocalSRV
324 Вызывает Self->bGpuReady.store(true, std::memory_order_seq_cst)
328 Если (Self->GpuReadyEvent)
330   Вызывает Self->GpuReadyEvent->Trigger()
333 Объявляет — const double DoneT = FPlatformTime::Seconds();
334 Вызывает UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.AllocAsync: complete (%.2f MB). breakdown ms: enq->rt=%.0f, createUpload+lock=%.0f, createDest+SRV=%.0f, publish=%.0f, TOTAL=%.0f", double(InAllocSize) / (1024.0 * 1024.0), (RtStartT - EnqueueT) * 1000.0, (CreateDestT - CreateUploadT) * 1000.0, (PublishT - CreateDestT) * 1000.0, (DoneT - PublishT) * 1000.0, (DoneT - EnqueueT) * 1000.0)
```

<a id="sym-471342"></a>

## FTmvSharedTilePool::RegisterOwner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 345 · function

```
FTmvSharedTilePool::FOwnerHandle FTmvSharedTilePool::RegisterOwner()
```

AST · строки 345–351

```
347 Объявляет — FScopeLock Lock(&Cs);
348 Объявляет — const int32 Id = NextOwnerId++;
349 Вызывает Owners.Add(Id, FOwnerInfo{})
350 Возвращает FOwnerHandle{ Id }
```

<a id="sym-471343"></a>

## FTmvSharedTilePool::UnregisterOwner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 353 · function

```
void FTmvSharedTilePool::UnregisterOwner(FOwnerHandle InHandle)
```

AST · строки 353–377

```
355 Если (!InHandle.IsValid())
357   Завершает вызов без значения
359 Объявляет — FScopeLock Lock(&Cs);
360 Объявляет — const int32 OwnerId = InHandle.OwnerId;
364 Если (FOwnerInfo* OI = Owners.Find(OwnerId))
366   Перебор — for (int32 SlotIdx : OI->SlotIndices)
368     Объявляет — FSlot& S = Slots[SlotIdx];
369     Вызывает OwnerKeyToSlot.Remove(TPair<int32, FIntPoint>(OwnerId, S.Tile))
370     Записывает в S.OwnerId значение INDEX_NONE
371     Записывает в S.Tile значение FIntPoint(INT32_MIN, INT32_MIN)
372     Вызывает MoveToList(SlotIdx, ESlotList::Free)
374   Вызывает OI->SlotIndices.Reset()
376 Вызывает Owners.Remove(OwnerId)
```

<a id="sym-471344"></a>

## FTmvSharedTilePool::GetOwnerCount

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 379 · function

```
int32 FTmvSharedTilePool::GetOwnerCount() const
```

AST · строки 379–383

```
381 Объявляет — FScopeLock Lock(&Cs);
382 Возвращает Owners.Num()
```

<a id="sym-471345"></a>

## FTmvSharedTilePool::GetSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 385 · function

```
int32 FTmvSharedTilePool::GetSlot(FOwnerHandle InOwner,FIntPoint InTile) const
```

AST · строки 385–397

```
387 Если (!InOwner.IsValid())
389   Возвращает INDEX_NONE
391 Объявляет — FScopeLock Lock(&Cs);
392 Если (const int32* Found = OwnerKeyToSlot.Find(TPair<int32, FIntPoint>(InOwner.OwnerId, InTile)))
394   Возвращает *Found
396 Возвращает INDEX_NONE
```

<a id="sym-471346"></a>

## FTmvSharedTilePool::AllocateSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 399 · function

```
int32 FTmvSharedTilePool::AllocateSlot(FOwnerHandle InOwner,FIntPoint InTile)
```

AST · строки 399–451

```
401 Если (!InOwner.IsValid())
403   Возвращает INDEX_NONE
406 Если (!bGpuReady.load(std::memory_order_relaxed))
408   Возвращает INDEX_NONE
410 Объявляет — FScopeLock Lock(&Cs);
415 Если (int32* Existing = OwnerKeyToSlot.Find(TPair<int32, FIntPoint>(InOwner.OwnerId, InTile)))
417   Вызывает MoveToList(*Existing, ESlotList::VisibleLRU)
418   Возвращает *Existing
424 Объявляет — const int32 PickedSlot = PickFreeOrEvictableSlot();
425 Если (PickedSlot == INDEX_NONE)
427   Возвращает INDEX_NONE
431 Объявляет — FSlot& Picked = Slots[PickedSlot];
432 Если (Picked.OwnerId != INDEX_NONE)
434   Вызывает OwnerKeyToSlot.Remove(TPair<int32, FIntPoint>(Picked.OwnerId, Picked.Tile))
435   Если (FOwnerInfo* PrevOwner = Owners.Find(Picked.OwnerId))
437     Вызывает PrevOwner->SlotIndices.RemoveSingleSwap(PickedSlot)
442 Записывает в Picked.OwnerId значение InOwner.OwnerId
443 Записывает в Picked.Tile значение InTile
444 Вызывает MoveToList(PickedSlot, ESlotList::VisibleLRU)
445 Вызывает OwnerKeyToSlot.Add(TPair<int32, FIntPoint>(InOwner.OwnerId, InTile), PickedSlot)
446 Если (FOwnerInfo* NewOwner = Owners.Find(InOwner.OwnerId))
448   Вызывает NewOwner->SlotIndices.Add(PickedSlot)
450 Возвращает PickedSlot
```

<a id="sym-471347"></a>

## FTmvSharedTilePool::SetOwnerVisibility

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 453 · function

```
void FTmvSharedTilePool::SetOwnerVisibility(FOwnerHandle InOwner,const TSet<FIntPoint> & InVisible)
```

AST · строки 453–478

```
455 Если (!InOwner.IsValid())
457   Завершает вызов без значения
459 Объявляет — FScopeLock Lock(&Cs);
460 Объявляет — FOwnerInfo* OI = Owners.Find(InOwner.OwnerId);
461 Если (!OI)
463   Завершает вызов без значения
465 Записывает в OI->VisibleTiles значение InVisible
472 Перебор — for (const int32 SlotIdx : OI->SlotIndices)
474   Объявляет — const FSlot& S = Slots[SlotIdx];
475   Объявляет — const bool bShouldBeVisible = InVisible.Contains(S.Tile);
476   Вызывает MoveToList(SlotIdx, bShouldBeVisible ? ESlotList::VisibleLRU : ESlotList::NonVisibleLRU)
```

<a id="sym-471348"></a>

## FTmvSharedTilePool::GetTotalVisibleTileCount

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 480 · function

```
int32 FTmvSharedTilePool::GetTotalVisibleTileCount() const
```

AST · строки 480–489

```
482 Объявляет — FScopeLock Lock(&Cs);
483 Объявляет — int32 Total = 0;
484 Перебор — for (const TPair<int32, FOwnerInfo>& Pair : Owners)
486   Обновляет Total операцией += с Pair.Value.VisibleTiles.Num()
488 Возвращает Total
```

<a id="sym-471349"></a>

## FTmvSharedTilePool::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 491 · function

```
bool FTmvSharedTilePool::EnsureCapacityFor(int32 InMinCapacity)
```

AST · строки 491–724

```
497 Если (Capacity >= InMinCapacity)
499   Возвращает true
505 Объявляет — bool bExpected = false;
506 Если (!bGrowing.compare_exchange_strong(bExpected, true, std::memory_order_acq_rel))
508   Возвращает true
528 Объявляет — const int32 OldCapacity = Capacity;
529 Объявляет — const int32 NewCapacity = FMath::Max(InMinCapacity, FMath::Max(1, OldCapacity) * 2);
530 Объявляет — const SIZE_T NewAllocSize = static_cast<SIZE_T>(NewCapacity) * static_cast<SIZE_T>(Key.PerTileBytes);
532 Если (NewAllocSize > MAX_uint32)
534   Вызывает UE_LOGF(LogTmvMedia, Error, "FTmvSharedTilePool.Grow: target size %llu exceeds 4 GB RHI limit; staying at capacity %d.", static_cast<uint64>(NewAllocSize), OldCapacity)
540   Вызывает bGrowing.store(false, std::memory_order_seq_cst)
543   Если (GrowDoneEvent)
545     Объявляет — const int32 N = GrowWaiters.load(std::memory_order_seq_cst);
546     Цикл — for (int32 i = 0; i < N; ++i)
548       Вызывает GrowDoneEvent->Trigger()
551   Возвращает false
554 Вызывает UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.Grow scheduled %d -> %d (%.2f MB -> %.2f MB)", OldCapacity, NewCapacity, double(AllocatedBufferSize) / (1024.0 * 1024.0), double(NewAllocSize) / (1024.0 * 1024.0))
565 Объявляет — const double GrowEnqueueT = FPlatformTime::Seconds();
566 Объявляет — TWeakPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> WeakSelf = AsWeak();
567 Вызывает ENQUEUE_RENDER_COMMAND(GrowSharedPoolAsync)( [WeakSelf, NewCapacity, NewAllocSize, GrowEnqueueT](FRHICommandListImmediate& RHICmdList) { TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> Self = WeakSelf.Pin(); if (!Self.IsValid()) { return; } const double GrowRtStartT = FPlatformTime::Seconds(); RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvSharedTilePool_AllocateBuffer, "TmvSharedTilePool.GrowAsync"); constexpr uint32 Stride = sizeof(uint16) * 2; // 1) Allocate new buffers (no lock held; not yet observable). const FRHIBufferCreateDesc UploadDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.UploadBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); FBufferRHIRef NewUpload = RHICmdList.CreateBuffer(UploadDesc); void* NewMapped = RHICmdList.LockBuffer(NewUpload, 0, NewAllocSize, RLM_WriteOnly); RHICmdList.Transition(FRHITransitionInfo(NewUpload, UploadDesc.InitialState, ERHIAccess::CopySrc)); const FRHIBufferCreateDesc DestDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.DestBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); FBufferRHIRef NewShaderAccess = RHICmdList.CreateBuffer(DestDesc); FShaderResourceViewRHIRef NewSRV = RHICmdList.CreateShaderResourceView(NewShaderAccess, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(NewShaderAccess)); const double PostAllocT = FPlatformTime::Seconds(); // 2) Take the write lock for the swap. This waits until every // active decoder releases its read lock, so the old upload // buffer is no longer being written to. // // All buffer-content preservation (GPU SA copy + CPU upload // memcpy) happens INSIDE the write lock so the swap is atomic // w.r.t. decoders. Decoders briefly block during the memcpy; // this is acceptable as a one-time hitch because pre-sizing via // SharedPoolExpectedOwners makes grows rare in steady state. // // Mirrors the per-clip grow in FTmvMediaFrameMipStructuredBuffer // (line ~712) - same correctness contract: NewSA holds OldSA's
			// decoded bytes, NewUpload holds OldUpload's staged bytes, and // the residency map is preserved so existing (owner,tile) -> slot // mappings continue to be valid. FBufferRHIRef OldUploadToUnlock; { FRWScopeLock Scope(Self->GrowLock, SLT_Write); const FBufferRHIRef OldUpload = Self->UploadBufferRef; void* const OldMapped = Self->UploadBufferMapped; const SIZE_T OldSize = Self->AllocatedBufferSize; // 3) GPU-side: copy OldUpload -> NewSA. This single async copy // preserves all shader-visible state in one pass: // // - The shader binds NewSA's SRV. As long as NewSA has the
				//    correct bytes per slot, the shader is satisfied.
				//  - OldUpload and OldSA are byte-equivalent for every resident
				//    slot: every decode writes to upload, then CopyTileRegions
				//    immediately copies upload->SA. So reading OldUpload gives
				//    us the same content OldSA holds, without an OldSA->NewSA
				//    copy (which collides in the D3D12 sub-allocator because
				//    same-flag buffers can share an ID3D12Resource).
				//  - OldUpload lives in the upload heap (Dynamic, write-
				//    combined). NewSA lives in the default heap (SR|FastVRAM).
				//    Different heap categories -> guaranteed different
				//    ID3D12Resource -> no sub-allocator collision.
				//  - NewUpload starts empty. That's fine: future decodes write // to NewUpload then CopyTileRegions onto the SLOT in NewSA, // overwriting whatever the grow copy put there. Slots that // were already resident but receive no further decode keep // their preserved bytes in NewSA, which is what the shader // reads. // // The CPU work here is just an RHI command enqueue (~us). The // GPU does the actual byte-pumping asynchronously, in parallel // with subsequent rendering and decode work. Decoders that // were waiting on the write lock can proceed immediately after // step 4's swap.
				if (OldUpload.IsValid() && OldSize > 0)
				{
					RHICmdList.Transition(FRHITransitionInfo(NewShaderAccess, ERHIAccess::SRVMask, ERHIAccess::CopyDest));
					RHICmdList.CopyBufferRegion(NewShaderAccess, 0, OldUpload, 0, OldSize);
					RHICmdList.Transition(FRHITransitionInfo(NewShaderAccess, ERHIAccess::CopyDest, ERHIAccess::SRVMask));
				}

				// 4) Swap GPU resource pointers.
				if (OldUpload && OldMapped)
				{
					OldUploadToUnlock = OldUpload;
				}
				Self->UploadBufferRef       = NewUpload;
				Self->UploadBufferMapped    = NewMapped;
				Self->ShaderAccessBufferRef = NewShaderAccess;
				Self->ShaderResourceView    = NewSRV;
				Self->AllocatedBufferSize   = NewAllocSize;

				// 5) Grow the slot table. Existing entries (0..OldCapacity)
				// keep their OwnerId/Tile/list-membership so already-resident
				// tiles remain valid - they map to the same slot index in
				// NewSA which now holds their preserved bytes (step 3a).
				// New slots default-construct to (INDEX_NONE, ESlotList::Free,
				// no prev/next) per FSlot's defaults - they need to be // linked into the Free list so AllocateSlot can pick them. { FScopeLock SlotLock(&Self->Cs); const int32 OldNumSlots = Self->Slots.Num(); Self->Slots.SetNum(NewCapacity); Self->Capacity = NewCapacity; // Insert all newly-added slots at head of Free list. for (int32 i = OldNumSlots; i < NewCapacity; ++i) { Self->ListInsertAtHead_Free(i); } } } // Out-of-critical-section unlock. The driver flush for a Dynamic // upload buffer's unlock can be slow; decoders are now free to
			// proceed against the new buffer while this completes.
			if (OldUploadToUnlock.IsValid())
			{
				RHICmdList.UnlockBuffer(OldUploadToUnlock);
			}

			// 5) Release in-flight flag; decoders are free to re-trigger
			// future grows now. seq_cst (>= release) so any worker that
			// observes bGrowing==false also sees the swapped pool pointers
			// (UploadBufferRef / etc.) written above, AND so the matching
			// seq_cst GrowWaiters.load below can't miss a concurrent waiter to // a StoreLoad reorder (see WaitForGrowComplete's comment). Self->bGrowing.store(false, std::memory_order_seq_cst); // Wake threads parked in WaitForGrowComplete. Auto-reset event: // fire one Trigger() per known waiter so each gets unblocked. if (Self->GrowDoneEvent) { const int32 N = Self->GrowWaiters.load(std::memory_order_seq_cst); for (int32 i = 0; i < N; ++i) { Self->GrowDoneEvent->Trigger(); } } const double GrowDoneT = FPlatformTime::Seconds(); UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.Grow complete: capacity now %d (%.2f MB) [total %.0f ms: enq->rt=%.0f, alloc=%.0f, swap=%.0f]", NewCapacity, double(NewAllocSize) / (1024.0 * 1024.0), (GrowDoneT - GrowEnqueueT) * 1000.0, (GrowRtStartT - GrowEnqueueT) * 1000.0, (PostAllocT - GrowRtStartT) * 1000.0, (GrowDoneT - PostAllocT) * 1000.0); })
723 Возвращает true
```

<a id="sym-471350"></a>

## FTmvSharedTilePool::EnsureCapacityFor::__anon8d81a78b0302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 569 · function

```
FTmvSharedTilePool::EnsureCapacityFor::__anon8d81a78b0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 569–721

```
568 Захват лямбды — [WeakSelf, NewCapacity, NewAllocSize, GrowEnqueueT]
570 Объявляет — TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> Self = WeakSelf.Pin();
571 Если (!Self.IsValid())
573   Завершает вызов без значения
576 Объявляет — const double GrowRtStartT = FPlatformTime::Seconds();
577 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, TmvSharedTilePool_AllocateBuffer, "TmvSharedTilePool.GrowAsync")
578 Объявляет — constexpr uint32 Stride = sizeof(uint16) * 2;
581 Объявляет — const FRHIBufferCreateDesc UploadDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.UploadBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
585 Объявляет — FBufferRHIRef NewUpload = RHICmdList.CreateBuffer(UploadDesc);
586 Объявляет — void* NewMapped = RHICmdList.LockBuffer(NewUpload, 0, NewAllocSize, RLM_WriteOnly);
587 Вызывает RHICmdList.Transition(FRHITransitionInfo(NewUpload, UploadDesc.InitialState, ERHIAccess::CopySrc))
589 Объявляет — const FRHIBufferCreateDesc DestDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("TmvSharedTilePool.DestBuffer"), NewAllocSize, Stride) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
593 Объявляет — FBufferRHIRef NewShaderAccess = RHICmdList.CreateBuffer(DestDesc);
594 Объявляет — FShaderResourceViewRHIRef NewSRV = RHICmdList.CreateShaderResourceView(NewShaderAccess, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(NewShaderAccess));
596 Объявляет — const double PostAllocT = FPlatformTime::Seconds();
613 Объявляет — FBufferRHIRef OldUploadToUnlock;
615 Объявляет — FRWScopeLock Scope(Self->GrowLock, SLT_Write);
617 Объявляет — const FBufferRHIRef OldUpload = Self->UploadBufferRef;
618 Объявляет — void* const OldMapped = Self->UploadBufferMapped;
619 Объявляет — const SIZE_T OldSize = Self->AllocatedBufferSize;
648 Если (OldUpload.IsValid() && OldSize > 0)
650   Вызывает RHICmdList.Transition(FRHITransitionInfo(NewShaderAccess, ERHIAccess::SRVMask, ERHIAccess::CopyDest))
651   Вызывает RHICmdList.CopyBufferRegion(NewShaderAccess, 0, OldUpload, 0, OldSize)
652   Вызывает RHICmdList.Transition(FRHITransitionInfo(NewShaderAccess, ERHIAccess::CopyDest, ERHIAccess::SRVMask))
656 Если (OldUpload && OldMapped)
658   Записывает в OldUploadToUnlock значение OldUpload
660 Записывает в Self->UploadBufferRef значение NewUpload
661 Записывает в Self->UploadBufferMapped значение NewMapped
662 Записывает в Self->ShaderAccessBufferRef значение NewShaderAccess
663 Записывает в Self->ShaderResourceView значение NewSRV
664 Записывает в Self->AllocatedBufferSize значение NewAllocSize
674 Объявляет — FScopeLock SlotLock(&Self->Cs);
675 Объявляет — const int32 OldNumSlots = Self->Slots.Num();
676 Вызывает Self->Slots.SetNum(NewCapacity)
677 Записывает в Self->Capacity значение NewCapacity
679 Цикл — for (int32 i = OldNumSlots; i < NewCapacity; ++i)
681   Вызывает Self->ListInsertAtHead_Free(i)
689 Если (OldUploadToUnlock.IsValid())
691   Вызывает RHICmdList.UnlockBuffer(OldUploadToUnlock)
700 Вызывает Self->bGrowing.store(false, std::memory_order_seq_cst)
704 Если (Self->GrowDoneEvent)
706   Объявляет — const int32 N = Self->GrowWaiters.load(std::memory_order_seq_cst);
707   Цикл — for (int32 i = 0; i < N; ++i)
709     Вызывает Self->GrowDoneEvent->Trigger()
713 Объявляет — const double GrowDoneT = FPlatformTime::Seconds();
714 Вызывает UE_LOGF(LogTmvMedia, Verbose, "FTmvSharedTilePool.Grow complete: capacity now %d (%.2f MB) [total %.0f ms: enq->rt=%.0f, alloc=%.0f, swap=%.0f]", NewCapacity, double(NewAllocSize) / (1024.0 * 1024.0), (GrowDoneT - GrowEnqueueT) * 1000.0, (GrowRtStartT - GrowEnqueueT) * 1000.0, (PostAllocT - GrowRtStartT) * 1000.0, (GrowDoneT - PostAllocT) * 1000.0)
```

<a id="sym-471351"></a>

## FTmvSharedTilePool::GetMappedBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 726 · function

```
void * FTmvSharedTilePool::GetMappedBuffer() const
```

AST · строки 726–736

```
731 Если (!bGpuReady.load(std::memory_order_seq_cst))
733   Возвращает nullptr
735 Возвращает UploadBufferMapped
```

<a id="sym-471352"></a>

## FTmvSharedTilePool::GetShaderResourceView

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 738 · function

```
FShaderResourceViewRHIRef FTmvSharedTilePool::GetShaderResourceView() const
```

AST · строки 738–746

```
740 Если (!bGpuReady.load(std::memory_order_seq_cst))
742   Возвращает FShaderResourceViewRHIRef()
744 Объявляет — FScopeLock Lock(&Cs);
745 Возвращает ShaderResourceView
```

<a id="sym-471353"></a>

## FTmvSharedTilePool::GetUploadBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 748 · function

```
FBufferRHIRef FTmvSharedTilePool::GetUploadBuffer() const
```

AST · строки 748–756

```
750 Если (!bGpuReady.load(std::memory_order_seq_cst))
752   Возвращает FBufferRHIRef()
754 Объявляет — FScopeLock Lock(&Cs);
755 Возвращает UploadBufferRef
```

<a id="sym-471354"></a>

## FTmvSharedTilePool::GetShaderAccessBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 758 · function

```
FBufferRHIRef FTmvSharedTilePool::GetShaderAccessBuffer() const
```

AST · строки 758–766

```
760 Если (!bGpuReady.load(std::memory_order_seq_cst))
762   Возвращает FBufferRHIRef()
764 Объявляет — FScopeLock Lock(&Cs);
765 Возвращает ShaderAccessBufferRef
```

<a id="sym-471355"></a>

## FTmvSharedTilePoolManager::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 772 · function

```
FTmvSharedTilePoolManager & FTmvSharedTilePoolManager::Get()
```

Границы Ctags · строки 772–776

```
774 Объявляет — static FTmvSharedTilePoolManager Singleton;
775 Возвращает Singleton
```

<a id="sym-471356"></a>

## FTmvSharedTilePoolManager::GetOrCreatePool

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 778 · function

```
TSharedPtr<FTmvSharedTilePool,ESPMode::ThreadSafe> FTmvSharedTilePoolManager::GetOrCreatePool(const FTmvMediaFrameMipInfo & InMipInfo,int32 InitialCapacity)
```

AST · строки 778–792

```
780 Объявляет — const FTmvSharedTilePool::FKey Key = FTmvSharedTilePool::MakeKey(InMipInfo);
781 Объявляет — FScopeLock Lock(&PoolsLock);
782 Если (TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe>* Found = Pools.Find(Key))
784   Возвращает *Found
786 Объявляет — TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe> NewPool = MakeShared<FTmvSharedTilePool, ESPMode::ThreadSafe>(Key, InitialCapacity);
789 Вызывает NewPool->BeginInitialAllocation()
790 Вызывает Pools.Add(Key, NewPool)
791 Возвращает NewPool
```

<a id="sym-471357"></a>

## FTmvSharedTilePoolManager::ReleaseOwner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 794 · function

```
void FTmvSharedTilePoolManager::ReleaseOwner(const TSharedPtr<FTmvSharedTilePool,ESPMode::ThreadSafe> & InPool,FTmvSharedTilePool::FOwnerHandle InOwner)
```

AST · строки 794–819

```
796 Если (!InPool.IsValid())
798   Завершает вызов без значения
805 Объявляет — FScopeLock Lock(&PoolsLock);
806 Вызывает InPool->UnregisterOwner(InOwner)
807 Если (InPool->GetOwnerCount() == 0)
813   Если (const TSharedPtr<FTmvSharedTilePool, ESPMode::ThreadSafe>* Found = Pools.Find(InPool->GetKey()); Found && *Found == InPool)
816     Вызывает Pools.Remove(InPool->GetKey())
```

<a id="sym-471358"></a>

## FTmvSharedTilePoolManager::ReleaseAll

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTilePool.cpp, строка 821 · function

```
void FTmvSharedTilePoolManager::ReleaseAll()
```

AST · строки 821–825

```
823 Объявляет — FScopeLock Lock(&PoolsLock);
824 Вызывает Pools.Empty()
```

<a id="sym-471359"></a>

## __anon0e8ec4550111::GetResidencyChecked

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTileSession.cpp, строка 15 · function

```
FTmvMediaTileResidency & __anon0e8ec4550111::GetResidencyChecked(FTmvMediaFrameMipBuffer & InBuffer)
```

Границы Ctags · строки 15–20

```
17 Объявляет — FTmvMediaTileResidency* const Residency = InBuffer.GetResidency();
18 Вызывает check(Residency != nullptr)
19 Возвращает *Residency
```

<a id="sym-471360"></a>

## FTmvSharedTileSession::FTmvSharedTileSession

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTileSession.cpp, строка 23 · function

```
FTmvSharedTileSession::FTmvSharedTileSession(FTmvMediaFrameMipBuffer & InBuffer)
```

AST · строки 23–27

```
24 Инициализирует — : Buffer(InBuffer) , Residency(GetResidencyChecked(InBuffer))
26 Пустое тело функции.
```

<a id="sym-471361"></a>

## FTmvSharedTileSession::EnsureCapacityFor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTileSession.cpp, строка 29 · function

```
void FTmvSharedTileSession::EnsureCapacityFor(int32 InVisibleCount)
```

AST · строки 29–35

```
31 Если (InVisibleCount > Residency.Capacity)
33   Вызывает Buffer.EnsureCapacityFor(InVisibleCount)
```

<a id="sym-471362"></a>

## FTmvSharedTileSession::PublishVisibility

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTileSession.cpp, строка 37 · function

```
void FTmvSharedTileSession::PublishVisibility(const TSet<FIntPoint> & InVisibleSet)
```

AST · строки 37–44

```
39 Если (Residency.IsShared())
41   Вызывает Residency.SharedPool->SetOwnerVisibility(Residency.SharedOwner, InVisibleSet)
42   Вызывает Residency.TileToSlot.Reset()
```

<a id="sym-471363"></a>

## FTmvSharedTileSession::ResolveSlot

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvSharedTileSession.cpp, строка 46 · function

```
FTmvSharedTileSession::FSlotResolution FTmvSharedTileSession::ResolveSlot(FIntPoint InTile,const TSet<FIntPoint> & InVisibleSet)
```

AST · строки 46–108

```
51 Объявляет — const int32 ExistingSlot = Residency.GetSlot(InTile);
52 Если (ExistingSlot != INDEX_NONE)
54   Если (Residency.IsShared())
56     Вызывает Residency.TileToSlot.Add(InTile, ExistingSlot)
58   Возвращает { ESlotResult::AlreadyResident, ExistingSlot }
61 Объявляет — int32 NewSlot = Residency.AllocateSlot(InTile, InVisibleSet);
62 Если (NewSlot == INDEX_NONE)
75   Цикл — for (int32 Attempt = 0; Attempt < MaxGrowRetries && NewSlot == INDEX_NONE; ++Attempt)
77     Объявляет — int32 GrowTarget = Residency.Capacity > 0 ? Residency.Capacity : 64;
78     Если (Residency.IsShared() && Residency.SharedPool.IsValid())
80       Объявляет — const int32 SumVisible = Residency.SharedPool->GetTotalVisibleTileCount();
85       Объявляет — const int32 PoolCap = Residency.SharedPool->GetCapacity();
86       Записывает в GrowTarget значение FMath::Max3(GrowTarget, SumVisible, PoolCap + 1)
88     Вызывает Buffer.EnsureCapacityFor(GrowTarget)
89     Если (Residency.IsShared() && Residency.SharedPool.IsValid())
91       Вызывает Residency.SharedPool->WaitForGrowComplete()
92       Записывает в Residency.Capacity значение Residency.SharedPool->GetCapacity()
93       Записывает в NewSlot значение Residency.AllocateSlot(InTile, InVisibleSet)
95     Иначе
98       Выходит из ближайшего цикла или switch — break;
101   Если (NewSlot == INDEX_NONE)
103     Возвращает { ESlotResult::Overflowed, INDEX_NONE }
107 Возвращает { ESlotResult::Allocated, NewSlot }
```

<a id="sym-471364"></a>

## UE::TmvMedia::TileDescriptorBuilderPrivate::ComputeIntraTileLayout

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvTileDescriptorBuilder.cpp, строка 26 · function

```
FIntraTileLayout UE::TmvMedia::TileDescriptorBuilderPrivate::ComputeIntraTileLayout(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 26–38

```
28 Объявляет — FIntraTileLayout Out;
29 Записывает в Out.NumPlanes значение FMath::Min(InMipInfo.Planes.Num(), FIntraTileLayout::MaxPlanes)
30 Объявляет — int64 Cursor = 0;
31 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < Out.NumPlanes; ++PlaneIndex)
33   Записывает в Out.IntraTileOffset[PlaneIndex] значение Cursor
34   Записывает в Out.Stride[PlaneIndex] значение static_cast<int64>(InMipInfo.Planes[PlaneIndex].Stride)
35   Обновляет Cursor операцией += с static_cast<int64>(InMipInfo.Planes[PlaneIndex].GetMemorySizeInBytes())
37 Возвращает Out
```

<a id="sym-471365"></a>

## UE::TmvMedia::TileDescriptorBuilderPrivate::FillTileDesc

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvTileDescriptorBuilder.cpp, строка 45 · function

```
void UE::TmvMedia::TileDescriptorBuilderPrivate::FillTileDesc(FTmvMediaShaderTileDesc & OutDesc,int64 InTileByteBase,const FIntraTileLayout & InLayout)
```

AST · строки 45–52

```
47 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InLayout.NumPlanes; ++PlaneIndex)
49   Записывает в OutDesc.Offsets[PlaneIndex] значение static_cast<int32>((InTileByteBase + InLayout.IntraTileOffset[PlaneIndex]) / 2)
50   Записывает в OutDesc.Strides[PlaneIndex] значение static_cast<int32>(InLayout.Stride[PlaneIndex] / 2)
```

<a id="sym-471366"></a>

## FTmvTileDescriptorBuilder::BuildNaturalIndex

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvTileDescriptorBuilder.cpp, строка 55 · function

```
void FTmvTileDescriptorBuilder::BuildNaturalIndex(const FTmvMediaFrameMipInfo & InMipInfo,TArray<FTmvMediaShaderTileDesc> & OutDescs)
```

AST · строки 55–85

```
57 Объявляет — using namespace UE::TmvMedia::TileDescriptorBuilderPrivate;
59 Объявляет — const int32 NumTilesX = InMipInfo.NumTiles.X;
60 Объявляет — const int32 NumTilesY = InMipInfo.NumTiles.Y;
61 Объявляет — const int64 TileBytes = static_cast<int64>(InMipInfo.GetAllPlaneMemorySizeInBytes());
62 Если (NumTilesX <= 0 || NumTilesY <= 0 || TileBytes <= 0)
64   Завершает вызов без значения
67 Вызывает OutDescs.SetNumZeroed(NumTilesX * NumTilesY)
71 Если (InMipInfo.IsVirtualized())
73   Завершает вызов без значения
76 Объявляет — const FIntraTileLayout Layout = ComputeIntraTileLayout(InMipInfo);
77 Цикл — for (int32 TileY = 0; TileY < NumTilesY; ++TileY)
79   Цикл — for (int32 TileX = 0; TileX < NumTilesX; ++TileX)
81     Объявляет — const int32 Idx = TileY * NumTilesX + TileX;
82     Вызывает FillTileDesc(OutDescs[Idx], TileBytes * Idx, Layout)
```

<a id="sym-471367"></a>

## FTmvTileDescriptorBuilder::BuildFromResidency

Plugins/Media/TmvMedia/Source/TmvMedia/Private/SampleConverter/TmvTileDescriptorBuilder.cpp, строка 87 · function

```
void FTmvTileDescriptorBuilder::BuildFromResidency(const FTmvMediaFrameMipInfo & InMipInfo,const FTmvMediaTileResidency & InResidency,TArray<FTmvMediaShaderTileDesc> & OutDescs)
```

AST · строки 87–123

```
89 Объявляет — using namespace UE::TmvMedia::TileDescriptorBuilderPrivate;
91 Объявляет — const int32 NumTilesX = InMipInfo.NumTiles.X;
92 Объявляет — const int32 NumTilesY = InMipInfo.NumTiles.Y;
93 Объявляет — const int64 TileBytes = static_cast<int64>(InMipInfo.GetAllPlaneMemorySizeInBytes());
94 Если (NumTilesX <= 0 || NumTilesY <= 0 || TileBytes <= 0)
96   Завершает вызов без значения
99 Если (OutDescs.Num() != NumTilesX * NumTilesY)
101   Вызывает OutDescs.SetNumZeroed(NumTilesX * NumTilesY)
103 Иначе
108   Вызывает FMemory::Memzero(OutDescs.GetData(), static_cast<SIZE_T>(OutDescs.Num()) * sizeof(FTmvMediaShaderTileDesc))
111 Объявляет — const FIntraTileLayout Layout = ComputeIntraTileLayout(InMipInfo);
112 Перебор — for (const TPair<FIntPoint, int32>& TileSlotPair : InResidency.TileToSlot)
114   Объявляет — const FIntPoint Tile = TileSlotPair.Key;
115   Объявляет — const int32 Slot = TileSlotPair.Value;
116   Если (Tile.X < 0 || Tile.X >= NumTilesX || Tile.Y < 0 || Tile.Y >= NumTilesY)
118     Переходит к следующей итерации — continue;
120   Объявляет — const int32 TileIdx = Tile.Y * NumTilesX + Tile.X;
121   Вызывает FillTileDesc(OutDescs[TileIdx], TileBytes * static_cast<int64>(Slot), Layout)
```

<a id="sym-471368"></a>

## UE::TmvMedia::Tests::FTestFilesAndDirectories::~FTestFilesAndDirectories

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 18 · function

```
UE::TmvMedia::Tests::FTestFilesAndDirectories::~FTestFilesAndDirectories()
```

AST · строки 18–29

```
20 Перебор — for (const FString& File : CreatedFiles)
22   Вызывает IFileManager::Get().Delete(*File)
25 Перебор — for(const FString& Directory : ReverseIterate(CreatedDirectories))
27   Вызывает IFileManager::Get().DeleteDirectory(*Directory)
```

<a id="sym-471369"></a>

## UE::TmvMedia::Tests::FTestFilesAndDirectories::MakeDirectory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 31 · function

```
bool UE::TmvMedia::Tests::FTestFilesAndDirectories::MakeDirectory(const FString & InPath)
```

AST · строки 31–43

```
33 Если (FPaths::DirectoryExists(InPath))
35   Возвращает true
37 Если (IFileManager::Get().MakeDirectory(*InPath))
39   Вызывает CreatedDirectories.Add(InPath)
40   Возвращает true
42 Возвращает false
```

<a id="sym-471370"></a>

## UE::TmvMedia::Tests::FTestFilesAndDirectories::MakeFile

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 45 · function

```
bool UE::TmvMedia::Tests::FTestFilesAndDirectories::MakeFile(const FString & InFilepath)
```

AST · строки 45–60

```
47 Если (FPaths::FileExists(InFilepath))
49   Возвращает true
51 Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*InFilepath));
52 Если (FileWriter)
54   Объявляет — int32 value = 1234;
55   Операция — (*FileWriter) << value
56   Вызывает CreatedFiles.Add(InFilepath)
57   Возвращает true
59 Возвращает false
```

<a id="sym-471371"></a>

## FTmvMediaSanitizePathTests::RunTest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTmvMediaSanitizePathTests,"System.Plugins.TmvMedia.SanitizePath",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FTmvMediaSanitizePathTests::RunTest(const FString & Parameters)
```

AST · строки 70–396

```
72 Объявляет — using namespace UE::TmvMedia::Tests;
75 Объявляет — FTestFilesAndDirectories TestFilesAndDirectories;
77 Объявляет — auto MakeTempTestFileAndPath = [&TestFilesAndDirectories](const FString& InBasePath) { const FString MoviesDirectory = FPaths::ConvertRelativePathToFull(FPaths::Combine(InBasePath, TEXT("Movies"))); const FString SequenceDirectory = FPaths::Combine(MoviesDirectory, TEXT("TmvMediaTestSequence")); const FString SequenceImgPath = FPaths::Combine(SequenceDirectory, TEXT("Image0000.exr")); if (TestFilesAndDirectories.MakeDirectory(MoviesDirectory)) { if (TestFilesAndDirectories.MakeDirectory(SequenceDirectory)) { return TestFilesAndDirectories.MakeFile(SequenceImgPath); } } return false; };
93 Объявляет — bool bSetupSuccess = true;
94 Обновляет bSetupSuccess операцией &= с MakeTempTestFileAndPath(FPaths::ProjectContentDir())
95 Обновляет bSetupSuccess операцией &= с MakeTempTestFileAndPath(FPaths::ProjectDir())
96 Обновляет bSetupSuccess операцией &= с MakeTempTestFileAndPath(FPaths::EngineDir())
99 Если (!bSetupSuccess)
101   Вызывает AddWarning(TEXT("Failed to create the test media files and folders."))
107 Объявляет — auto TestSanitizePath = [this](const FString& InPath, const FString& InExpectedResult, FString& OutError) { const FString SanitizedPath = UE::TmvMedia::PathUtils::GetSanitizedPath(InPath); if (SanitizedPath != InExpectedResult) { OutError = FString::Printf(TEXT("GetSanitizedPath failed: Input: \"%s\" Result: \"%s\" Expected \"%s\""), *InPath, *SanitizedPath, *InExpectedResult); return false; } return true; };
119 Объявляет — auto TestConvertPathToFull = [this](const FString& InSanitizedPath, const FString& InExpectedResult, FString& OutError) { const FString FullPath = UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(InSanitizedPath); if (FullPath != InExpectedResult) { OutError = FString::Printf(TEXT("ConvertPathToFull failed: Input: \"%s\" Result: \"%s\" Expected: \"%s\""), *InSanitizedPath, *FullPath, *InExpectedResult); return false; } return true; };
130 Объявляет — FString Error;
133 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(""), TEXT(""), Error), Error)
139 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequence");
140 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("./Movies/TmvMediaTestSequence"), ExpectedSanitized, Error), Error)
141 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("./Movies/TmvMediaTestSequence/"), ExpectedSanitized, Error), Error)
142 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(".\\Movies\\TmvMediaTestSequence"), ExpectedSanitized, Error), Error)
143 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(".\\Movies\\TmvMediaTestSequence\\"), ExpectedSanitized, Error), Error)
144 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\".\\Movies\\TmvMediaTestSequence\""), ExpectedSanitized, Error), Error)
146 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequence"));
147 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
151 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequenceNotExisting");
152 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("./Movies/TmvMediaTestSequenceNotExisting"), ExpectedSanitized, Error), Error)
153 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("./Movies/TmvMediaTestSequenceNotExisting/"), ExpectedSanitized, Error), Error)
154 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(".\\Movies\\TmvMediaTestSequenceNotExisting"), ExpectedSanitized, Error), Error)
155 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(".\\Movies\\TmvMediaTestSequenceNotExisting\\"), ExpectedSanitized, Error), Error)
156 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\".\\Movies\\TmvMediaTestSequenceNotExisting\""), ExpectedSanitized, Error), Error)
158 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequenceNotExisting"));
159 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
163 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequence/Image0000.exr");
164 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("./Movies/TmvMediaTestSequence/Image0000.exr"), ExpectedSanitized, Error), Error)
165 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(".\\Movies\\TmvMediaTestSequence\\Image0000.exr"), ExpectedSanitized, Error), Error)
166 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\".\\Movies\\TmvMediaTestSequence\\Image0000.exr\""), ExpectedSanitized, Error), Error)
168 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequence/Image0000.exr"));
169 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
173 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequenceNotExisting/Image0000.exr");
174 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("./Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"), ExpectedSanitized, Error), Error)
175 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT(".\\Movies\\TmvMediaTestSequenceNotExisting\\Image0000.exr"), ExpectedSanitized, Error), Error)
176 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\".\\Movies\\TmvMediaTestSequenceNotExisting\\Image0000.exr\""), ExpectedSanitized, Error), Error)
178 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"));
179 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
187 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequence");
188 Объявляет — const FString ProjectRelative = FPaths::Combine(FPaths::ProjectDir(), TEXT("Movies/TmvMediaTestSequence"));
189 Вызывает AddErrorIfFalse(TestSanitizePath(ProjectRelative, ExpectedSanitized, Error), Error)
190 Вызывает AddErrorIfFalse(TestSanitizePath(FPaths::ConvertRelativePathToFull(ProjectRelative), ExpectedSanitized, Error), Error)
192 Объявляет — const FString ExpectedFull = FPaths::ConvertRelativePathToFull(ProjectRelative);
193 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
197 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequenceNotExisting");
198 Объявляет — const FString ProjectRelative = FPaths::Combine(FPaths::ProjectDir(), TEXT("Movies/TmvMediaTestSequenceNotExisting"));
199 Вызывает AddErrorIfFalse(TestSanitizePath(ProjectRelative, ExpectedSanitized, Error), Error)
200 Вызывает AddErrorIfFalse(TestSanitizePath(FPaths::ConvertRelativePathToFull(ProjectRelative), ExpectedSanitized, Error), Error)
202 Объявляет — const FString ExpectedFull = FPaths::ConvertRelativePathToFull(ProjectRelative);
203 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
207 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequence/Image0000.exr");
208 Объявляет — const FString ProjectRelative = FPaths::Combine(FPaths::ProjectDir(), TEXT("Movies/TmvMediaTestSequence/Image0000.exr"));
209 Вызывает AddErrorIfFalse(TestSanitizePath(ProjectRelative, ExpectedSanitized, Error), Error)
210 Вызывает AddErrorIfFalse(TestSanitizePath(FPaths::ConvertRelativePathToFull(ProjectRelative), ExpectedSanitized, Error), Error)
212 Объявляет — const FString ExpectedFull = FPaths::ConvertRelativePathToFull(ProjectRelative);
213 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
217 Объявляет — const FString ExpectedSanitized = TEXT("./Movies/TmvMediaTestSequenceNotExisting/Image0000.exr");
218 Объявляет — const FString ProjectRelative = FPaths::Combine(FPaths::ProjectDir(), TEXT("Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"));
219 Вызывает AddErrorIfFalse(TestSanitizePath(ProjectRelative, ExpectedSanitized, Error), Error)
220 Вызывает AddErrorIfFalse(TestSanitizePath(FPaths::ConvertRelativePathToFull(ProjectRelative), ExpectedSanitized, Error), Error)
222 Объявляет — const FString ExpectedFull = FPaths::ConvertRelativePathToFull(ProjectRelative);
223 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
232 Объявляет — const FString ExpectedSanitized = TEXT("./Content/Movies/TmvMediaTestSequence");
233 Объявляет — const FString ContentRelative = FPaths::Combine(FPaths::ProjectContentDir(), TEXT("Movies/TmvMediaTestSequence"));
234 Вызывает AddErrorIfFalse(TestSanitizePath(ContentRelative, ExpectedSanitized, Error), Error)
235 Вызывает AddErrorIfFalse(TestSanitizePath(FPaths::ConvertRelativePathToFull(ContentRelative), ExpectedSanitized, Error), Error)
237 Объявляет — const FString ExpectedFull = FPaths::ConvertRelativePathToFull(ContentRelative);
238 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
242 Объявляет — const FString ExpectedSanitized = TEXT("./Content/Movies/TmvMediaTestSequence/Image0000.exr");
243 Объявляет — const FString ContentRelative = FPaths::Combine(FPaths::ProjectContentDir(), TEXT("Movies/TmvMediaTestSequence/Image0000.exr"));
244 Вызывает AddErrorIfFalse(TestSanitizePath(ContentRelative, ExpectedSanitized, Error), Error)
245 Вызывает AddErrorIfFalse(TestSanitizePath(FPaths::ConvertRelativePathToFull(ContentRelative), ExpectedSanitized, Error), Error)
247 Объявляет — const FString ExpectedFull = FPaths::ConvertRelativePathToFull(ContentRelative);
248 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, ExpectedFull, Error), Error)
257 Объявляет — const FString EngineRelative = FPaths::Combine(FPaths::EngineDir(), TEXT("Movies/TmvMediaTestSequence"));
258 Объявляет — const FString EngineAbsolute = FPaths::ConvertRelativePathToFull(EngineRelative);
259 Объявляет — const FString ExpectedSanitized = EngineAbsolute;
261 Вызывает AddErrorIfFalse(TestSanitizePath(EngineRelative, ExpectedSanitized, Error), Error)
262 Вызывает AddErrorIfFalse(TestSanitizePath(EngineAbsolute, ExpectedSanitized, Error), Error)
264 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, EngineAbsolute, Error), Error)
269 Объявляет — const FString EngineRelative = FPaths::Combine(FPaths::EngineDir(), TEXT("Movies/TmvMediaTestSequenceNotExisting"));
270 Объявляет — const FString EngineAbsolute = FPaths::ConvertRelativePathToFull(EngineRelative);
271 Объявляет — const FString ExpectedSanitized = EngineAbsolute;
273 Вызывает AddErrorIfFalse(TestSanitizePath(EngineRelative, ExpectedSanitized, Error), Error)
274 Вызывает AddErrorIfFalse(TestSanitizePath(EngineAbsolute, ExpectedSanitized, Error), Error)
276 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, EngineAbsolute, Error), Error)
281 Объявляет — const FString EngineRelative = FPaths::Combine(FPaths::EngineDir(), TEXT("Movies/TmvMediaTestSequence/Image0000.exr"));
282 Объявляет — const FString EngineAbsolute = FPaths::ConvertRelativePathToFull(EngineRelative);
283 Объявляет — const FString ExpectedSanitized = EngineAbsolute;
285 Вызывает AddErrorIfFalse(TestSanitizePath(EngineRelative, ExpectedSanitized, Error), Error)
286 Вызывает AddErrorIfFalse(TestSanitizePath(EngineAbsolute, ExpectedSanitized, Error), Error)
288 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, EngineAbsolute, Error), Error)
293 Объявляет — const FString EngineRelative = FPaths::Combine(FPaths::EngineDir(), TEXT("Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"));
294 Объявляет — const FString EngineAbsolute = FPaths::ConvertRelativePathToFull(EngineRelative);
295 Объявляет — const FString ExpectedSanitized = EngineAbsolute;
297 Вызывает AddErrorIfFalse(TestSanitizePath(EngineRelative, ExpectedSanitized, Error), Error)
298 Вызывает AddErrorIfFalse(TestSanitizePath(EngineAbsolute, ExpectedSanitized, Error), Error)
300 Вызывает AddErrorIfFalse(TestConvertPathToFull(ExpectedSanitized, EngineAbsolute, Error), Error)
309 Объявляет — FString Expected = TEXT("{project_dir}/Movies/TmvMediaTestSequence");
311 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}/Movies/TmvMediaTestSequence"), Expected, Error), Error)
312 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}/Movies/TmvMediaTestSequence/"), Expected, Error), Error)
313 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}\\Movies\\TmvMediaTestSequence"), Expected, Error), Error)
314 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}\\Movies\\TmvMediaTestSequence\\"), Expected, Error), Error)
315 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\"{project_dir}\\Movies\\TmvMediaTestSequence\""), Expected, Error), Error)
317 Вызывает AddErrorIfFalse(TestSanitizePath(Expected, Expected, Error), Error)
319 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequence"));
320 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
324 Объявляет — FString Expected = TEXT("{project_dir}/Movies/TmvMediaTestSequenceNotExisting");
326 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}/Movies/TmvMediaTestSequenceNotExisting"), Expected, Error), Error)
327 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}/Movies/TmvMediaTestSequenceNotExisting/"), Expected, Error), Error)
328 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}\\Movies\\TmvMediaTestSequenceNotExisting"), Expected, Error), Error)
329 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}\\Movies\\TmvMediaTestSequenceNotExisting\\"), Expected, Error), Error)
330 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\"{project_dir}\\Movies\\TmvMediaTestSequenceNotExisting\""), Expected, Error), Error)
332 Вызывает AddErrorIfFalse(TestSanitizePath(Expected, Expected, Error), Error)
334 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequenceNotExisting"));
335 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
339 Объявляет — FString Expected = TEXT("{project_dir}/Movies/TmvMediaTestSequence/Image0000.exr");
340 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}/Movies/TmvMediaTestSequence/Image0000.exr"), Expected, Error), Error)
341 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}\\Movies\\TmvMediaTestSequence\\Image0000.exr"), Expected, Error), Error)
342 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\"{project_dir}\\Movies\\TmvMediaTestSequence\\Image0000.exr\""), Expected, Error), Error)
344 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequence/Image0000.exr"));
345 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
349 Объявляет — FString Expected = TEXT("{project_dir}/Movies/TmvMediaTestSequenceNotExisting/Image0000.exr");
350 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}/Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"), Expected, Error), Error)
351 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("{project_dir}\\Movies\\TmvMediaTestSequenceNotExisting\\Image0000.exr"), Expected, Error), Error)
352 Вызывает AddErrorIfFalse(TestSanitizePath(TEXT("\"{project_dir}\\Movies\\TmvMediaTestSequenceNotExisting\\Image0000.exr\""), Expected, Error), Error)
354 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), TEXT("Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"));
355 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
363 Объявляет — FString Expected = TEXT("{engine_dir}/Movies/TmvMediaTestSequence");
364 Вызывает AddErrorIfFalse(TestSanitizePath(Expected, Expected, Error), Error)
366 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), TEXT("Movies/TmvMediaTestSequence"));
367 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
371 Объявляет — FString Expected = TEXT("{engine_dir}/Movies/TmvMediaTestSequenceNotExisting");
372 Вызывает AddErrorIfFalse(TestSanitizePath(Expected, Expected, Error), Error)
374 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), TEXT("Movies/TmvMediaTestSequenceNotExisting"));
375 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
379 Объявляет — FString Expected = TEXT("{engine_dir}/Movies/TmvMediaTestSequence/Image0000.exr");
380 Вызывает AddErrorIfFalse(TestSanitizePath(Expected, Expected, Error), Error)
382 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), TEXT("Movies/TmvMediaTestSequence/Image0000.exr"));
383 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
387 Объявляет — FString Expected = TEXT("{engine_dir}/Movies/TmvMediaTestSequenceNotExisting/Image0000.exr");
388 Вызывает AddErrorIfFalse(TestSanitizePath(Expected, Expected, Error), Error)
390 Объявляет — const FString ExpectedFull = FPaths::Combine(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), TEXT("Movies/TmvMediaTestSequenceNotExisting/Image0000.exr"));
391 Вызывает AddErrorIfFalse(TestConvertPathToFull(Expected, ExpectedFull, Error), Error)
395 Возвращает !HasAnyErrors()
```

<a id="sym-471372"></a>

## FTmvMediaSanitizePathTests::RunTest::__anonb69a05b60102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 78 · function

```
FTmvMediaSanitizePathTests::RunTest::__anonb69a05b60102(const FString& InBasePath)
```

Лямбда AST · строки 78–90

```
77 Захват лямбды — [&TestFilesAndDirectories]
79 Объявляет — const FString MoviesDirectory = FPaths::ConvertRelativePathToFull(FPaths::Combine(InBasePath, TEXT("Movies")));
80 Объявляет — const FString SequenceDirectory = FPaths::Combine(MoviesDirectory, TEXT("TmvMediaTestSequence"));
81 Объявляет — const FString SequenceImgPath = FPaths::Combine(SequenceDirectory, TEXT("Image0000.exr"));
82 Если (TestFilesAndDirectories.MakeDirectory(MoviesDirectory))
84   Если (TestFilesAndDirectories.MakeDirectory(SequenceDirectory))
86     Возвращает TestFilesAndDirectories.MakeFile(SequenceImgPath)
89 Возвращает false
```

<a id="sym-471373"></a>

## FTmvMediaSanitizePathTests::RunTest::__anonb69a05b60202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 108 · function

```
FTmvMediaSanitizePathTests::RunTest::__anonb69a05b60202(const FString& InPath, const FString& InExpectedResult, FString& OutError)
```

Лямбда AST · строки 108–116

```
107 Захват лямбды — [this]
109 Объявляет — const FString SanitizedPath = UE::TmvMedia::PathUtils::GetSanitizedPath(InPath);
110 Если (SanitizedPath != InExpectedResult)
112   Записывает в OutError значение FString::Printf(TEXT("GetSanitizedPath failed: Input: \"%s\" Result: \"%s\" Expected \"%s\""), *InPath, *SanitizedPath, *InExpectedResult)
113   Возвращает false
115 Возвращает true
```

<a id="sym-471374"></a>

## FTmvMediaSanitizePathTests::RunTest::__anonb69a05b60302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 120 · function

```
FTmvMediaSanitizePathTests::RunTest::__anonb69a05b60302(const FString& InSanitizedPath, const FString& InExpectedResult, FString& OutError)
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [this]
121 Объявляет — const FString FullPath = UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(InSanitizedPath);
122 Если (FullPath != InExpectedResult)
124   Записывает в OutError значение FString::Printf(TEXT("ConvertPathToFull failed: Input: \"%s\" Result: \"%s\" Expected: \"%s\""), *InSanitizedPath, *FullPath, *InExpectedResult)
125   Возвращает false
127 Возвращает true
```

<a id="sym-471375"></a>

## FTmvMediaMakeFrameFilenameTests::RunTest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 399 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTmvMediaMakeFrameFilenameTests,"System.Plugins.TmvMedia.MakeFrameFilename",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FTmvMediaMakeFrameFilenameTests::RunTest(const FString & Parameters)
```

AST · строки 399–451

```
402 Объявляет — auto TestMakeFrameFilename = [this](const FString& InBaseName, int32 InFrameNumber, int32 InZeroPad, const FString& InExtension, const FString& InExpectedResult, FString& OutError) { const FString FrameFilename = UE::TmvMedia::PathUtils::MakeFrameFilename(InBaseName, InFrameNumber, InZeroPad, InExtension); if (FrameFilename != InExpectedResult) { OutError = FString::Printf(TEXT("MakeFrameFilename Test Failed: BaseName: \"%s\" FrameNumber: %d  ZeroPad: %d Ext: \"%s\" Result: \"%s\" Expected \"%s\""), *InBaseName, InFrameNumber, InZeroPad, *InExtension, *FrameFilename, *InExpectedResult); return false; } return true; };
414 Объявляет — FString Error;
417 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, 1, TEXT(".exr"), TEXT("Frame_0.exr"), Error), Error)
418 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, 2, TEXT(".exr"), TEXT("Frame_00.exr"), Error), Error)
419 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, 3, TEXT(".exr"), TEXT("Frame_000.exr"), Error), Error)
420 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, 4, TEXT(".exr"), TEXT("Frame_0000.exr"), Error), Error)
421 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, 5, TEXT(".exr"), TEXT("Frame_00000.exr"), Error), Error)
424 Объявляет — constexpr int32 ZeroPad = 5;
425 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, ZeroPad, TEXT(".exr"), TEXT("Frame_00000.exr"), Error), Error)
426 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 0, ZeroPad, TEXT("exr"), TEXT("Frame_00000.exr"), Error), Error)
427 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 123, ZeroPad, TEXT(".exr"), TEXT("Frame_00123.exr"), Error), Error)
428 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 123, ZeroPad, TEXT(".tmv.exr"), TEXT("Frame_00123.tmv.exr"), Error), Error)
429 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame."), 123, ZeroPad, TEXT(".exr"), TEXT("Frame.00123.exr"), Error), Error)
430 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame."), 123, ZeroPad, TEXT(".tmv.exr"), TEXT("Frame.00123.tmv.exr"), Error), Error)
431 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_"), 123456, ZeroPad, TEXT(".exr"), TEXT("Frame_123456.exr"), Error), Error)
434 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}"), 123, ZeroPad, TEXT(".exr"), TEXT("Frame_00123.exr"), Error), Error)
435 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}"), 123, ZeroPad, TEXT("exr"), TEXT("Frame_00123.exr"), Error), Error)
436 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}"), 123, ZeroPad, TEXT("apv1"), TEXT("Frame_00123.apv1"), Error), Error)
437 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}"), 123, ZeroPad, TEXT(".apv1"), TEXT("Frame_00123.apv1"), Error), Error)
438 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}"), 123, ZeroPad, TEXT(".apv1.exr"), TEXT("Frame_00123.apv1.exr"), Error), Error)
439 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame.{frame_number}"), 123, ZeroPad, TEXT("exr"), TEXT("Frame.00123.exr"), Error), Error)
440 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}."), 123, ZeroPad, TEXT(".exr"), TEXT("Frame_00123.exr"), Error), Error)
441 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}."), 123, ZeroPad, TEXT("exr"), TEXT("Frame_00123.exr"), Error), Error)
442 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame_{frame_number}_PostFix"), 123, ZeroPad, TEXT(".exr"), TEXT("Frame_00123_PostFix.exr"), Error), Error)
443 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("Frame.{frame_number}.PostFix"), 123, ZeroPad, TEXT(".exr"), TEXT("Frame.00123.PostFix.exr"), Error), Error)
446 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("?Fra?me_?"), 123, ZeroPad, TEXT(".exr"), TEXT("Frame_00123.exr"), Error), Error)
447 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("&Fra*me_>"), 123, ZeroPad, TEXT(".exr"), TEXT("Frame_00123.exr"), Error), Error)
448 Вызывает AddErrorIfFalse(TestMakeFrameFilename(TEXT("\\Fra/me_\""), 123, ZeroPad, TEXT(".&ex*r"), TEXT("Frame_00123.exr"), Error), Error)
450 Возвращает !HasAnyErrors()
```

<a id="sym-471376"></a>

## FTmvMediaMakeFrameFilenameTests::RunTest::__anonb69a05b60402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaPathUtilsTests.cpp, строка 403 · function

```
FTmvMediaMakeFrameFilenameTests::RunTest::__anonb69a05b60402(const FString& InBaseName, int32 InFrameNumber, int32 InZeroPad, const FString& InExtension, const FString& InExpectedResult, FString& OutError)
```

Лямбда AST · строки 403–412

```
402 Захват лямбды — [this]
404 Объявляет — const FString FrameFilename = UE::TmvMedia::PathUtils::MakeFrameFilename(InBaseName, InFrameNumber, InZeroPad, InExtension);
405 Если (FrameFilename != InExpectedResult)
407   Записывает в OutError значение FString::Printf(TEXT("MakeFrameFilename Test Failed: BaseName: \"%s\" FrameNumber: %d  ZeroPad: %d Ext: \"%s\" Result: \"%s\" Expected \"%s\""), *InBaseName, InFrameNumber, InZeroPad, *InExtension, *FrameFilename, *InExpectedResult)
409   Возвращает false
411 Возвращает true
```

<a id="sym-471377"></a>

## UTmvMediaTestTranscodeMuxer::OpenStream

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTestTranscodeMuxer.h, строка 24 · function

```
int32 UTmvMediaTestTranscodeMuxer::OpenStream(UTmvMediaTranscodeJob *,const FString &,const FString &)
```

AST · строки 24–27

```
26 Возвращает INDEX_NONE
```

<a id="sym-471378"></a>

## UTmvMediaTestTranscodeMuxer::ReceiveAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTestTranscodeMuxer.h, строка 29 · function

```
void UTmvMediaTestTranscodeMuxer::ReceiveAccessUnit(UTmvMediaTranscodeJob *,int32,const FTmvMediaFrameTimeInfo &,TSharedPtr<TArray64<uint8>> &&)
```

AST · строки 29–35

```
34 Пустое тело функции.
```

<a id="sym-471379"></a>

## UE::TmvMedia::Tests::MakeMinimalJobItem

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 32 · function

```
FTmvMediaTranscodeListItem UE::TmvMedia::Tests::MakeMinimalJobItem()
```

AST · строки 32–40

```
34 Объявляет — FTmvMediaTranscodeListItem Item;
35 Записывает в Item.Name значение TEXT("TestJob")
36 Записывает в Item.Settings.InputPath.FilePath значение TEXT("/TestInput/sequence.exr")
37 Записывает в Item.Settings.OutputPath.Path значение TEXT("/TestOutput/")
39 Возвращает Item
```

<a id="sym-471380"></a>

## UE::TmvMedia::Tests::DetachJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 47 · function

```
UTmvMediaTranscodeJob * UE::TmvMedia::Tests::DetachJob(UTmvMediaTranscodeJob * InJob)
```

AST · строки 47–54

```
49 Если (InJob)
51   Вызывает ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob(InJob)
53 Возвращает InJob
```

<a id="sym-471381"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 67 · function

```
TEST_METHOD(DefaultProducerIsMediaPlayerWhenSettingbUseMediaPlayerTrue)
```

AST · строки 67–79

```
69 Объявляет — using namespace UE::TmvMedia::Tests;
70 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
71 Записывает в Item.Settings.bUseMediaPlayer значение true
73 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item).Build());
75 Вызывает ASSERT_THAT(IsNotNull(Job))
76 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaPlayerFrameProducer>()))
78 Вызывает ASSERT_THAT(IsNull(Job->GetStage<UTmvMediaFileSequenceFrameProducer>()))
```

<a id="sym-471382"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 81 · function

```
TEST_METHOD(DefaultProducerIsFileSequenceWhenSettingbUseMediaPlayerFalse)
```

AST · строки 81–92

```
83 Объявляет — using namespace UE::TmvMedia::Tests;
84 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
85 Записывает в Item.Settings.bUseMediaPlayer значение false
87 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item).Build());
89 Вызывает ASSERT_THAT(IsNotNull(Job))
90 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaFileSequenceFrameProducer>()))
91 Вызывает ASSERT_THAT(IsNull(Job->GetStage<UTmvMediaPlayerFrameProducer>()))
```

<a id="sym-471383"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 98 · function

```
TEST_METHOD(DefaultMuxerIsContainerWhenOutputFormatIsContainer)
```

AST · строки 98–109

```
100 Объявляет — using namespace UE::TmvMedia::Tests;
101 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
102 Записывает в Item.Settings.OutputFormat значение ETmvMediaTranscodeOutputFormat::Container
104 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item).Build());
106 Вызывает ASSERT_THAT(IsNotNull(Job))
107 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaContainerTranscodeMuxer>()))
108 Вызывает ASSERT_THAT(IsNull(Job->GetStage<UTmvMediaFileSequenceTranscodeMuxer>()))
```

<a id="sym-471384"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 111 · function

```
TEST_METHOD(DefaultMuxerIsFileSequenceWhenOutputFormatIsNotContainer)
```

AST · строки 111–122

```
113 Объявляет — using namespace UE::TmvMedia::Tests;
114 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
115 Записывает в Item.Settings.OutputFormat значение ETmvMediaTranscodeOutputFormat::FileSequence
117 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item).Build());
119 Вызывает ASSERT_THAT(IsNotNull(Job))
120 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaFileSequenceTranscodeMuxer>()))
121 Вызывает ASSERT_THAT(IsNull(Job->GetStage<UTmvMediaContainerTranscodeMuxer>()))
```

<a id="sym-471385"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 129 · function

```
TEST_METHOD(BuildAddsAllFourStageTypes)
```

AST · строки 129–144

```
131 Объявляет — using namespace UE::TmvMedia::Tests;
132 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
134 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item).Build());
136 Вызывает ASSERT_THAT(IsNotNull(Job))
137 Вызывает ASSERT_THAT(AreEqual(4, Job->Stages.Num()))
140 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaFrameProducer>()))
141 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaFrameConverter>()))
142 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaFrameEncoder>()))
143 Вызывает ASSERT_THAT(IsNotNull(Job->GetStage<UTmvMediaTranscodeMuxer>()))
```

<a id="sym-471386"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 150 · function

```
TEST_METHOD(OverrideProducerClassTakesPrecedence)
```

AST · строки 150–170

```
152 Объявляет — using namespace UE::TmvMedia::Tests;
155 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
156 Записывает в Item.Settings.bUseMediaPlayer значение true
158 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item) .WithFrameProducerClass(UTmvMediaFrameProducer::StaticClass()) .Build());
162 Вызывает ASSERT_THAT(IsNotNull(Job))
166 Объявляет — UTmvMediaFrameProducer* ProducerStage = Job->GetStage<UTmvMediaFrameProducer>();
167 Вызывает ASSERT_THAT(IsNotNull(ProducerStage))
168 Вызывает ASSERT_THAT(IsTrue(ProducerStage->GetClass() == UTmvMediaFrameProducer::StaticClass()))
169 Вызывает ASSERT_THAT(IsFalse(ProducerStage->GetClass()->IsChildOf(UTmvMediaPlayerFrameProducer::StaticClass())))
```

<a id="sym-471387"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 172 · function

```
TEST_METHOD(OverrideMuxerClassTakesPrecedence)
```

AST · строки 172–194

```
174 Объявляет — using namespace UE::TmvMedia::Tests;
179 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
180 Записывает в Item.Settings.OutputFormat значение ETmvMediaTranscodeOutputFormat::FileSequence
182 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item) .WithMuxerClass(UTmvMediaTestTranscodeMuxer::StaticClass()) .Build());
186 Вызывает ASSERT_THAT(IsNotNull(Job))
188 Объявляет — UTmvMediaTranscodeMuxer* MuxerStage = Job->GetStage<UTmvMediaTranscodeMuxer>();
189 Вызывает ASSERT_THAT(IsNotNull(MuxerStage))
190 Вызывает ASSERT_THAT(IsTrue(MuxerStage->GetClass() == UTmvMediaTestTranscodeMuxer::StaticClass()))
192 Вызывает ASSERT_THAT(IsFalse(MuxerStage->GetClass()->IsChildOf(UTmvMediaFileSequenceTranscodeMuxer::StaticClass())))
193 Вызывает ASSERT_THAT(IsFalse(MuxerStage->GetClass()->IsChildOf(UTmvMediaContainerTranscodeMuxer::StaticClass())))
```

<a id="sym-471388"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 203 · function

```
TEST_METHOD(BuildRefusesContainerWhenEncoderHasNoFourCCAndPopulatesOutErrors)
```

AST · строки 203–225

```
205 Объявляет — using namespace UE::TmvMedia::Tests;
206 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
207 Записывает в Item.Settings.OutputFormat значение ETmvMediaTranscodeOutputFormat::Container
212 Вызывает Item.EncoderOptions.InitializeAsScriptStruct(FTmvMediaEncoderOptions::StaticStruct())
216 Вызывает TestRunner->AddExpectedError(TEXT("cannot be muxed into a container"), EAutomationExpectedErrorFlags::Contains, 1)
218 Объявляет — FTmvMediaMessageContext BuildErrors;
219 Объявляет — UTmvMediaTranscodeJob* Job = DetachJob(FTmvMediaTranscodeJobBuilder(Item).Build(&BuildErrors));
221 Вызывает ASSERT_THAT(IsNull(Job))
222 Вызывает ASSERT_THAT(AreEqual(1, BuildErrors.Messages.Num()))
224 Вызывает ASSERT_THAT(IsTrue(BuildErrors.Messages[0].ToString().Contains(Item.Name)))
```

<a id="sym-471389"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 231 · function

```
TEST_METHOD(PostBuildDelegateIsInvokedWithBuiltJob)
```

AST · строки 231–262

```
233 Объявляет — using namespace UE::TmvMedia::Tests;
234 Объявляет — FTmvMediaTranscodeListItem Item = MakeMinimalJobItem();
236 Объявляет — bool bDelegateWasCalled = false;
237 Объявляет — int32 StageCountAtCallTime = 0;
238 Объявляет — UTmvMediaTranscodeJob* DelegateJobPtr = nullptr;
240 Объявляет — FOnTranscodeJobBuilt PostBuildDelegate = FOnTranscodeJobBuilt::CreateLambda( [&bDelegateWasCalled, &StageCountAtCallTime, &DelegateJobPtr](UTmvMediaTranscodeJob* InJob) { bDelegateWasCalled = true; DelegateJobPtr = InJob; StageCountAtCallTime = IsValid(InJob) ? InJob->Stages.Num() : 0; });
248 Объявляет — UTmvMediaTranscodeJob* ReturnedJob = DetachJob(FTmvMediaTranscodeJobBuilder(Item) .OnPostBuild(MoveTemp(PostBuildDelegate)) .Build());
253 Вызывает ASSERT_THAT(IsTrue(bDelegateWasCalled))
256 Вызывает ASSERT_THAT(IsNotNull(ReturnedJob))
257 Вызывает ASSERT_THAT(IsTrue(DelegateJobPtr == ReturnedJob))
261 Вызывает ASSERT_THAT(AreEqual(4, StageCountAtCallTime))
```

<a id="sym-471390"></a>

## TEST_METHOD::__anon88d9a8fd0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobBuilderTests.cpp, строка 242 · function

```
TEST_METHOD::__anon88d9a8fd0102(UTmvMediaTranscodeJob* InJob)
```

Лямбда AST · строки 242–246

```
241 Захват лямбды — [&bDelegateWasCalled, &StageCountAtCallTime, &DelegateJobPtr]
243 Записывает в bDelegateWasCalled значение true
244 Записывает в DelegateJobPtr значение InJob
245 Записывает в StageCountAtCallTime значение IsValid(InJob) ? InJob->Stages.Num() : 0
```

<a id="sym-471391"></a>

## UE::TmvMedia::Tests::DetachJobFromGlobalManager

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 23 · function

```
void UE::TmvMedia::Tests::DetachJobFromGlobalManager(UTmvMediaTranscodeJob * InJob)
```

Передаёт управление ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob с аргументами InJob. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob(InJob)
```

<a id="sym-471392"></a>

## UE::TmvMedia::Tests::MakeRunnableJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 34 · function

```
UTmvMediaTranscodeJob * UE::TmvMedia::Tests::MakeRunnableJob(const TCHAR * InName=TEXT ("Runner.Test.Job"))
```

AST · строки 34–43

```
36 Объявляет — UTmvMediaTranscodeJob* Job = NewObject<UTmvMediaTranscodeJob>();
37 Записывает в Job->JobName значение InName
38 Вызывает Job->SetId(FGuid::NewGuid())
39 Вызывает DetachJobFromGlobalManager(Job)
40 Объявляет — UTmvMediaFrameProducer* Producer = NewObject<UTmvMediaFrameProducer>(Job);
41 Вызывает Job->AddStage(Producer)
42 Возвращает Job
```

<a id="sym-471393"></a>

## UE::TmvMedia::Tests::MakeUnstartableJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 49 · function

```
UTmvMediaTranscodeJob * UE::TmvMedia::Tests::MakeUnstartableJob(const TCHAR * InName=TEXT ("Runner.Test.UnstartableJob"))
```

AST · строки 49–56

```
51 Объявляет — UTmvMediaTranscodeJob* Job = NewObject<UTmvMediaTranscodeJob>();
52 Записывает в Job->JobName значение InName
53 Вызывает Job->SetId(FGuid::NewGuid())
54 Вызывает DetachJobFromGlobalManager(Job)
55 Возвращает Job
```

<a id="sym-471394"></a>

## BEFORE_EACH

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 75 · function

```
BEFORE_EACH()
```

AST · строки 75–81

```
77 Записывает в Runner значение MakeUnique<FTmvMediaTranscodeJobRunner>()
78 Вызывает Runner->GetOnJobStarted().AddLambda([this](UTmvMediaTranscodeJob*) { ++OnJobStartedCount; })
79 Вызывает Runner->GetOnJobFinished().AddLambda([this](UTmvMediaTranscodeJob*) { ++OnJobFinishedCount; })
80 Вызывает Runner->GetOnAllJobsFinished().AddLambda([this]() { ++OnAllJobsFinishedCount; })
```

<a id="sym-471395"></a>

## BEFORE_EACH::__anoncd8679b00102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 78 · function

```
BEFORE_EACH::__anoncd8679b00102(UTmvMediaTranscodeJob*)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Операция — ++OnJobStartedCount
```

<a id="sym-471396"></a>

## BEFORE_EACH::__anoncd8679b00202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 79 · function

```
BEFORE_EACH::__anoncd8679b00202(UTmvMediaTranscodeJob*)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Операция — ++OnJobFinishedCount
```

<a id="sym-471397"></a>

## BEFORE_EACH::__anoncd8679b00302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 80 · function

```
BEFORE_EACH::__anoncd8679b00302()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Операция — ++OnAllJobsFinishedCount
```

<a id="sym-471398"></a>

## AFTER_EACH

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 83 · function

```
AFTER_EACH()
```

Передаёт управление Runner.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–87

```
86 Вызывает Runner.Reset()
```

<a id="sym-471399"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 93 · function

```
TEST_METHOD(EnqueueJob_AutoStartsWhenIdle)
```

AST · строки 93–105

```
95 Объявляет — using namespace UE::TmvMedia::Tests;
96 Объявляет — UTmvMediaTranscodeJob* Job = MakeRunnableJob();
98 Вызывает Runner->EnqueueJob(Job)
100 Вызывает ASSERT_THAT(IsTrue(Runner->HasActiveOrPendingJobs()))
101 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(Job->GetId())))
102 Вызывает ASSERT_THAT(AreEqual(1, OnJobStartedCount))
103 Вызывает ASSERT_THAT(AreEqual(0, OnJobFinishedCount))
104 Вызывает ASSERT_THAT(AreEqual(0, OnAllJobsFinishedCount))
```

<a id="sym-471400"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 107 · function

```
TEST_METHOD(EnqueueMultipleJobs_StartsFirstAndQueuesRest)
```

AST · строки 107–123

```
109 Объявляет — using namespace UE::TmvMedia::Tests;
110 Объявляет — UTmvMediaTranscodeJob* JobA = MakeRunnableJob(TEXT("A"));
111 Объявляет — UTmvMediaTranscodeJob* JobB = MakeRunnableJob(TEXT("B"));
112 Объявляет — UTmvMediaTranscodeJob* JobC = MakeRunnableJob(TEXT("C"));
114 Вызывает Runner->EnqueueJob(JobA)
115 Вызывает Runner->EnqueueJob(JobB)
116 Вызывает Runner->EnqueueJob(JobC)
119 Вызывает ASSERT_THAT(AreEqual(1, OnJobStartedCount))
120 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(JobA->GetId())))
121 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(JobB->GetId())))
122 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(JobC->GetId())))
```

<a id="sym-471401"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 125 · function

```
TEST_METHOD(EnqueueJob_NullIsNoOp)
```

AST · строки 125–132

```
127 Вызывает Runner->EnqueueJob(nullptr)
129 Вызывает ASSERT_THAT(IsFalse(Runner->HasActiveOrPendingJobs()))
130 Вызывает ASSERT_THAT(AreEqual(0, OnJobStartedCount))
131 Вызывает ASSERT_THAT(AreEqual(0, OnJobFinishedCount))
```

<a id="sym-471402"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 138 · function

```
TEST_METHOD(CancelAll_DrainsActiveAndPendingJobs)
```

AST · строки 138–153

```
140 Объявляет — using namespace UE::TmvMedia::Tests;
141 Вызывает Runner->EnqueueJob(MakeRunnableJob(TEXT("Active")))
142 Вызывает Runner->EnqueueJob(MakeRunnableJob(TEXT("PendingA")))
143 Вызывает Runner->EnqueueJob(MakeRunnableJob(TEXT("PendingB")))
144 Вызывает ASSERT_THAT(IsTrue(Runner->HasActiveOrPendingJobs()))
146 Вызывает Runner->CancelAll()
148 Вызывает ASSERT_THAT(IsFalse(Runner->HasActiveOrPendingJobs()))
150 Вызывает ASSERT_THAT(AreEqual(3, OnJobFinishedCount))
152 Вызывает ASSERT_THAT(AreEqual(0, OnAllJobsFinishedCount))
```

<a id="sym-471403"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 159 · function

```
TEST_METHOD(CancelJob_RemovesPendingJobByIdAndLeavesActiveRunning)
```

AST · строки 159–175

```
161 Объявляет — using namespace UE::TmvMedia::Tests;
162 Объявляет — UTmvMediaTranscodeJob* Active = MakeRunnableJob(TEXT("Active"));
163 Объявляет — UTmvMediaTranscodeJob* Pending = MakeRunnableJob(TEXT("Pending"));
164 Вызывает Runner->EnqueueJob(Active)
165 Вызывает Runner->EnqueueJob(Pending)
166 Объявляет — const FGuid PendingId = Pending->GetId();
167 Объявляет — const FGuid ActiveId = Active->GetId();
169 Вызывает Runner->CancelJob(PendingId)
171 Вызывает ASSERT_THAT(IsFalse(Runner->IsJobActiveOrPending(PendingId)))
172 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(ActiveId)))
173 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
174 Вызывает ASSERT_THAT(AreEqual(0, OnAllJobsFinishedCount))
```

<a id="sym-471404"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 177 · function

```
TEST_METHOD(CancelJob_StopsActiveJobByIdAndDiscardsSynchronously)
```

AST · строки 177–191

```
179 Объявляет — using namespace UE::TmvMedia::Tests;
180 Объявляет — UTmvMediaTranscodeJob* Job = MakeRunnableJob();
181 Вызывает Runner->EnqueueJob(Job)
183 Вызывает Runner->CancelJob(Job->GetId())
188 Вызывает ASSERT_THAT(IsFalse(Runner->HasActiveOrPendingJobs()))
189 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
190 Вызывает ASSERT_THAT(AreEqual(1, OnAllJobsFinishedCount))
```

<a id="sym-471405"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 193 · function

```
TEST_METHOD(CancelJob_ActiveJobAdvancesToNextPending)
```

AST · строки 193–211

```
195 Объявляет — using namespace UE::TmvMedia::Tests;
196 Объявляет — UTmvMediaTranscodeJob* Active = MakeRunnableJob(TEXT("Active"));
197 Объявляет — UTmvMediaTranscodeJob* Pending = MakeRunnableJob(TEXT("Pending"));
198 Вызывает Runner->EnqueueJob(Active)
199 Вызывает Runner->EnqueueJob(Pending)
200 Вызывает ASSERT_THAT(AreEqual(1, OnJobStartedCount))
202 Вызывает Runner->CancelJob(Active->GetId())
206 Вызывает ASSERT_THAT(IsFalse(Runner->IsJobActiveOrPending(Active->GetId())))
207 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(Pending->GetId())))
208 Вызывает ASSERT_THAT(AreEqual(2, OnJobStartedCount))
209 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
210 Вызывает ASSERT_THAT(AreEqual(0, OnAllJobsFinishedCount))
```

<a id="sym-471406"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 213 · function

```
TEST_METHOD(CancelJob_UnknownIdIsNoOp)
```

AST · строки 213–222

```
215 Объявляет — using namespace UE::TmvMedia::Tests;
216 Вызывает Runner->EnqueueJob(MakeRunnableJob())
218 Вызывает Runner->CancelJob(FGuid::NewGuid())
220 Вызывает ASSERT_THAT(IsTrue(Runner->HasActiveOrPendingJobs()))
221 Вызывает ASSERT_THAT(AreEqual(0, OnJobFinishedCount))
```

<a id="sym-471407"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 228 · function

```
TEST_METHOD(Tick_CompletesJobAndBroadcastsOnAllJobsFinished)
```

AST · строки 228–245

```
230 Объявляет — using namespace UE::TmvMedia::Tests;
231 Объявляет — UTmvMediaTranscodeJob* Job = MakeRunnableJob();
232 Вызывает Runner->EnqueueJob(Job)
235 Объявляет — UTmvMediaFrameProducer* Producer = Job->GetStage<UTmvMediaFrameProducer>();
236 Вызывает ASSERT_THAT(IsNotNull(Producer))
237 Вызывает Producer->SetStageStatus(ETmvMediaTranscodeStageStatus::Stopped, Job)
239 Вызывает Runner->Tick(0.0f)
241 Вызывает ASSERT_THAT(IsFalse(Runner->HasActiveOrPendingJobs()))
242 Вызывает ASSERT_THAT(AreEqual(1, OnJobStartedCount))
243 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
244 Вызывает ASSERT_THAT(AreEqual(1, OnAllJobsFinishedCount))
```

<a id="sym-471408"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 247 · function

```
TEST_METHOD(Tick_StartsNextPendingJobAfterCurrentCompletes)
```

AST · строки 247–266

```
249 Объявляет — using namespace UE::TmvMedia::Tests;
250 Объявляет — UTmvMediaTranscodeJob* JobA = MakeRunnableJob(TEXT("A"));
251 Объявляет — UTmvMediaTranscodeJob* JobB = MakeRunnableJob(TEXT("B"));
252 Вызывает Runner->EnqueueJob(JobA)
253 Вызывает Runner->EnqueueJob(JobB)
254 Вызывает ASSERT_THAT(AreEqual(1, OnJobStartedCount))
257 Вызывает JobA->GetStage<UTmvMediaFrameProducer>()->SetStageStatus(ETmvMediaTranscodeStageStatus::Stopped, JobA)
258 Вызывает Runner->Tick(0.0f)
261 Вызывает ASSERT_THAT(IsTrue(Runner->IsJobActiveOrPending(JobB->GetId())))
262 Вызывает ASSERT_THAT(IsFalse(Runner->IsJobActiveOrPending(JobA->GetId())))
263 Вызывает ASSERT_THAT(AreEqual(2, OnJobStartedCount))
264 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
265 Вызывает ASSERT_THAT(AreEqual(0, OnAllJobsFinishedCount))
```

<a id="sym-471409"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 272 · function

```
TEST_METHOD(SyncStartFailure_BroadcastsOnJobFinishedButNotOnAllJobsFinished)
```

AST · строки 272–289

```
274 Объявляет — using namespace UE::TmvMedia::Tests;
277 Вызывает this->Assert.ExpectError(TEXT("missing the Frame Producer stage"))
278 Вызывает this->Assert.ExpectError(TEXT("Skipping"))
280 Вызывает Runner->EnqueueJob(MakeUnstartableJob())
285 Вызывает ASSERT_THAT(IsFalse(Runner->HasActiveOrPendingJobs()))
286 Вызывает ASSERT_THAT(AreEqual(0, OnJobStartedCount))
287 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
288 Вызывает ASSERT_THAT(AreEqual(0, OnAllJobsFinishedCount))
```

<a id="sym-471410"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 295 · function

```
TEST_METHOD(Tick_EnforcesTimeoutByRequestingStopOnLongRunningJob)
```

AST · строки 295–326

```
297 Объявляет — using namespace UE::TmvMedia::Tests;
300 Вызывает this->Assert.ExpectError(TEXT("exceeded timeout"))
301 Вызывает this->Assert.ExpectError(TEXT("aborted after timeout"))
303 Объявляет — UTmvMediaTranscodeJob* Job = MakeRunnableJob();
304 Объявляет — FTmvMediaTranscodeJobRunOptions Options;
305 Записывает в Options.TimeoutSeconds значение 0.05
307 Вызывает Runner->EnqueueJob(Job, Options)
308 Объявляет — const FGuid JobId = Job->GetId();
309 Вызывает ASSERT_THAT(IsTrue(Runner->HasActiveOrPendingJobs()))
314 Вызывает TestCommandBuilder .Until([this, JobId]() { Runner->Tick(0.0f); return !Runner->IsJobActiveOrPending(JobId); }, FTimespan::FromSeconds(2.0)) .Then([this]() { ASSERT_THAT(AreEqual(1, OnJobFinishedCount)); ASSERT_THAT(AreEqual(1, OnAllJobsFinishedCount)); })
```

<a id="sym-471411"></a>

## TEST_METHOD::__anoncd8679b00402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 316 · function

```
TEST_METHOD::__anoncd8679b00402()
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — [this, JobId]
317 Вызывает Runner->Tick(0.0f)
318 Возвращает !Runner->IsJobActiveOrPending(JobId)
```

<a id="sym-471412"></a>

## TEST_METHOD::__anoncd8679b00502

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeJobRunnerTests.cpp, строка 322 · function

```
TEST_METHOD::__anoncd8679b00502()
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — [this]
323 Вызывает ASSERT_THAT(AreEqual(1, OnJobFinishedCount))
324 Вызывает ASSERT_THAT(AreEqual(1, OnAllJobsFinishedCount))
```

<a id="sym-471413"></a>

## UE::TmvMedia::Tests::MakeValidJobItem

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 17 · function

```
FTmvMediaTranscodeListItem UE::TmvMedia::Tests::MakeValidJobItem()
```

AST · строки 17–25

```
19 Объявляет — FTmvMediaTranscodeListItem Item;
20 Записывает в Item.Name значение TEXT("ValidTestJob")
21 Записывает в Item.Settings.InputPath.FilePath значение TEXT("/TestInput/source.exr")
22 Записывает в Item.Settings.OutputPath.Path значение TEXT("/TestOutput/")
23 Записывает в Item.Settings.bMakeOutputAsset значение false
24 Возвращает Item
```

<a id="sym-471414"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 38 · function

```
TEST_METHOD(FullyValidItemPasses)
```

AST · строки 38–48

```
40 Объявляет — using namespace UE::TmvMedia::Tests;
41 Объявляет — FTmvMediaTranscodeListItem Item = MakeValidJobItem();
43 Объявляет — FString OutError;
44 Объявляет — const bool bResult = UTmvMediaTranscodeList::ValidateJobItem(Item, &OutError);
46 Вызывает ASSERT_THAT(IsTrue(bResult))
47 Вызывает ASSERT_THAT(IsTrue(OutError.IsEmpty()))
```

<a id="sym-471415"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 54 · function

```
TEST_METHOD(MissingInputPathFailsWithInputReason)
```

AST · строки 54–68

```
56 Объявляет — using namespace UE::TmvMedia::Tests;
57 Объявляет — FTmvMediaTranscodeListItem Item = MakeValidJobItem();
59 Записывает в Item.Settings.InputPath.FilePath значение TEXT("")
61 Объявляет — FString OutError;
62 Объявляет — const bool bResult = UTmvMediaTranscodeList::ValidateJobItem(Item, &OutError);
64 Вызывает ASSERT_THAT(IsFalse(bResult))
65 Вызывает ASSERT_THAT(IsTrue(OutError.Contains(TEXT("Input path is not set."))))
67 Вызывает ASSERT_THAT(IsFalse(OutError.Contains(TEXT("Output path is not set."))))
```

<a id="sym-471416"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 70 · function

```
TEST_METHOD(MissingOutputPathFailsWithOutputReason)
```

AST · строки 70–83

```
72 Объявляет — using namespace UE::TmvMedia::Tests;
73 Объявляет — FTmvMediaTranscodeListItem Item = MakeValidJobItem();
75 Записывает в Item.Settings.OutputPath.Path значение TEXT("")
77 Объявляет — FString OutError;
78 Объявляет — const bool bResult = UTmvMediaTranscodeList::ValidateJobItem(Item, &OutError);
80 Вызывает ASSERT_THAT(IsFalse(bResult))
81 Вызывает ASSERT_THAT(IsTrue(OutError.Contains(TEXT("Output path is not set."))))
82 Вызывает ASSERT_THAT(IsFalse(OutError.Contains(TEXT("Input path is not set."))))
```

<a id="sym-471417"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 85 · function

```
TEST_METHOD(MakeOutputAssetWithoutDirectoryFailsWithAssetReason)
```

AST · строки 85–101

```
87 Объявляет — using namespace UE::TmvMedia::Tests;
88 Объявляет — FTmvMediaTranscodeListItem Item = MakeValidJobItem();
91 Записывает в Item.Settings.bMakeOutputAsset значение true
92 Записывает в Item.Settings.OutputAssetDirectory.Path значение TEXT("")
94 Объявляет — FString OutError;
95 Объявляет — const bool bResult = UTmvMediaTranscodeList::ValidateJobItem(Item, &OutError);
97 Вызывает ASSERT_THAT(IsFalse(bResult))
98 Вызывает ASSERT_THAT(IsTrue(OutError.Contains(TEXT("bMakeOutputAsset is set but OutputAssetDirectory is empty."))))
99 Вызывает ASSERT_THAT(IsFalse(OutError.Contains(TEXT("Input path is not set."))))
100 Вызывает ASSERT_THAT(IsFalse(OutError.Contains(TEXT("Output path is not set."))))
```

<a id="sym-471418"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 107 · function

```
TEST_METHOD(EmptySettingsFailsWithAllThreeReasons)
```

AST · строки 107–122

```
111 Объявляет — FTmvMediaTranscodeListItem Item;
112 Записывает в Item.Settings.bMakeOutputAsset значение true
113 Записывает в Item.Settings.OutputAssetDirectory.Path значение TEXT("")
115 Объявляет — FString OutError;
116 Объявляет — const bool bResult = UTmvMediaTranscodeList::ValidateJobItem(Item, &OutError);
118 Вызывает ASSERT_THAT(IsFalse(bResult))
119 Вызывает ASSERT_THAT(IsTrue(OutError.Contains(TEXT("Input path is not set."))))
120 Вызывает ASSERT_THAT(IsTrue(OutError.Contains(TEXT("Output path is not set."))))
121 Вызывает ASSERT_THAT(IsTrue(OutError.Contains(TEXT("bMakeOutputAsset is set but OutputAssetDirectory is empty."))))
```

<a id="sym-471419"></a>

## TEST_METHOD

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Tests/TmvMediaTranscodeListTests.cpp, строка 128 · function

```
TEST_METHOD(NullOutErrorIsHandled)
```

AST · строки 128–138

```
132 Объявляет — FTmvMediaTranscodeListItem Item;
135 Объявляет — const bool bResult = UTmvMediaTranscodeList::ValidateJobItem(Item, nullptr);
137 Вызывает ASSERT_THAT(IsFalse(bResult))
```

<a id="sym-471420"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTmvMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-471421"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogTmvMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-471422"></a>

## FTmvMediaModule::StartupModule

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 21 · function

```
void FTmvMediaModule::StartupModule()
```

AST · строки 21–34

```
23 Записывает в TranscodeJobManager значение MakeShared<FTmvMediaTranscodeJobManager>()
24 Записывает в TranscodeJobRunner значение MakeShared<FTmvMediaTranscodeJobRunner>()
30 Записывает в EnginePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddLambda([]() { FTmvSharedTilePoolManager::Get().ReleaseAll(); })
```

<a id="sym-471423"></a>

## FTmvMediaModule::StartupModule::__anon65f96fc90102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 31 · function

```
FTmvMediaModule::StartupModule::__anon65f96fc90102()
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Вызывает FTmvSharedTilePoolManager::Get().ReleaseAll()
```

<a id="sym-471424"></a>

## FTmvMediaModule::ShutdownModule

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 36 · function

```
void FTmvMediaModule::ShutdownModule()
```

AST · строки 36–47

```
38 Если (EnginePreExitHandle.IsValid())
40   Вызывает FCoreDelegates::OnEnginePreExit.Remove(EnginePreExitHandle)
41   Вызывает EnginePreExitHandle.Reset()
43 Вызывает FTmvSharedTilePoolManager::Get().ReleaseAll()
45 Вызывает TranscodeJobRunner.Reset()
46 Вызывает TranscodeJobManager.Reset()
```

<a id="sym-471425"></a>

## FTmvMediaModule::RegisterDecoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 51 · function

```
void FTmvMediaModule::RegisterDecoderFactory(TSharedPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe> InDecoderFactory)
```

AST · строки 51–65

```
53 Если (InDecoderFactory.IsValid())
55   Объявляет — FScopeLock Lock(&FactoriesCS);
56   Если (DecoderFactoryNames.Contains(InDecoderFactory->GetName()))
58     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to add decoder factory \"%ls\", it is already registered.", *InDecoderFactory->GetName())
59     Завершает вызов без значения
62   Вызывает DecoderFactoryNames.Add(InDecoderFactory->GetName())
63   Вызывает DecoderFactories.Emplace(MoveTemp(InDecoderFactory))
```

<a id="sym-471426"></a>

## FTmvMediaModule::UnregisterDecoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 67 · function

```
void FTmvMediaModule::UnregisterDecoderFactory(TSharedPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe> InDecoderFactory)
```

AST · строки 67–75

```
69 Если (InDecoderFactory.IsValid())
71   Объявляет — FScopeLock Lock(&FactoriesCS);
72   Вызывает DecoderFactoryNames.Remove(InDecoderFactory->GetName())
73   Вызывает DecoderFactories.RemoveSingleSwap(InDecoderFactory)
```

<a id="sym-471427"></a>

## FTmvMediaModule::GetDecoderFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 77 · function

```
void FTmvMediaModule::GetDecoderFactories(TArray<TWeakPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe>> & OutDecoderFactories) const
```

AST · строки 77–81

```
79 Объявляет — FScopeLock Lock(&FactoriesCS);
80 Вызывает OutDecoderFactories.Append(DecoderFactories)
```

<a id="sym-471428"></a>

## FTmvMediaModule::GetBestDecoderFactoryForFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 83 · function

```
TSharedPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe> FTmvMediaModule::GetBestDecoderFactoryForFormat(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions) const
```

AST · строки 83–102

```
85 Объявляет — TArray<TWeakPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe>> Factories;
86 Вызывает GetDecoderFactories(Factories)
89 Объявляет — TSharedPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe> BestFactory;
90 Объявляет — int32 BestPriority = 0;
91 Перебор — for(const TWeakPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe>& FactoryWeak : Factories)
93   Объявляет — TSharedPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe> Factory = FactoryWeak.Pin();
94   Объявляет — int32 SupportedPriority = Factory.IsValid() ? Factory->SupportsFormat(InCodecFormat, InOptions) : 0;
95   Если (SupportedPriority > BestPriority)
97     Записывает в BestPriority значение SupportedPriority
98     Записывает в BestFactory значение Factory
101 Возвращает BestFactory
```

<a id="sym-471429"></a>

## FTmvMediaModule::RegisterEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 104 · function

```
void FTmvMediaModule::RegisterEncoderFactory(TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> InEncoderFactory)
```

AST · строки 104–117

```
106 Если (InEncoderFactory.IsValid())
108   Объявляет — FScopeLock Lock(&FactoriesCS);
109   Если (EncoderFactoryNames.Contains(InEncoderFactory->GetName()))
111     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to add encoder factory \"%ls\", it is already registered.", *InEncoderFactory->GetName().ToString())
112     Завершает вызов без значения
114   Вызывает EncoderFactoryNames.Add(InEncoderFactory->GetName())
115   Вызывает EncoderFactories.Emplace(MoveTemp(InEncoderFactory))
```

<a id="sym-471430"></a>

## FTmvMediaModule::UnregisterEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 119 · function

```
void FTmvMediaModule::UnregisterEncoderFactory(TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> InEncoderFactory)
```

AST · строки 119–127

```
121 Если (InEncoderFactory.IsValid())
123   Объявляет — FScopeLock Lock(&FactoriesCS);
124   Вызывает EncoderFactoryNames.Remove(InEncoderFactory->GetName())
125   Вызывает EncoderFactories.RemoveSingleSwap(InEncoderFactory)
```

<a id="sym-471431"></a>

## FTmvMediaModule::GetEncoderFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 129 · function

```
void FTmvMediaModule::GetEncoderFactories(TArray<TWeakPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe>> & OutEncoderFactories) const
```

AST · строки 129–133

```
131 Объявляет — FScopeLock Lock(&FactoriesCS);
132 Вызывает OutEncoderFactories.Append(EncoderFactories)
```

<a id="sym-471432"></a>

## FTmvMediaModule::FindEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 135 · function

```
TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> FTmvMediaModule::FindEncoderFactory(FName InEncoderFactoryName) const
```

AST · строки 135–149

```
137 Объявляет — FScopeLock Lock(&FactoriesCS);
138 Перебор — for (TWeakPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe> EncoderFactoryWeak : EncoderFactories)
140   Если (TSharedPtr<ITmvMediaEncoderFactory, ESPMode::ThreadSafe> EncoderFactory = EncoderFactoryWeak.Pin())
142     Если (EncoderFactory->GetName() == InEncoderFactoryName)
144       Возвращает EncoderFactory
148 Возвращает nullptr
```

<a id="sym-471433"></a>

## FTmvMediaModule::RegisterMuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 151 · function

```
void FTmvMediaModule::RegisterMuxerFactory(TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> InMuxerFactory)
```

AST · строки 151–164

```
153 Если (InMuxerFactory.IsValid())
155   Объявляет — FScopeLock Lock(&FactoriesCS);
156   Если (MuxerFactoryNames.Contains(InMuxerFactory->GetName()))
158     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to add muxer factory \"%ls\", it is already registered.", *InMuxerFactory->GetName().ToString())
159     Завершает вызов без значения
161   Вызывает MuxerFactoryNames.Add(InMuxerFactory->GetName())
162   Вызывает MuxerFactories.Emplace(MoveTemp(InMuxerFactory))
```

<a id="sym-471434"></a>

## FTmvMediaModule::UnregisterMuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 166 · function

```
void FTmvMediaModule::UnregisterMuxerFactory(TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> InMuxerFactory)
```

AST · строки 166–174

```
168 Если (InMuxerFactory.IsValid())
170   Объявляет — FScopeLock Lock(&FactoriesCS);
171   Вызывает MuxerFactoryNames.Remove(InMuxerFactory->GetName())
172   Вызывает MuxerFactories.RemoveSingleSwap(InMuxerFactory)
```

<a id="sym-471435"></a>

## FTmvMediaModule::GetMuxerFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 176 · function

```
void FTmvMediaModule::GetMuxerFactories(TArray<TWeakPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe>> & OutMuxerFactories) const
```

AST · строки 176–180

```
178 Объявляет — FScopeLock Lock(&FactoriesCS);
179 Вызывает OutMuxerFactories.Append(MuxerFactories)
```

<a id="sym-471436"></a>

## FTmvMediaModule::RegisterDemuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 182 · function

```
void FTmvMediaModule::RegisterDemuxerFactory(TSharedPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe> InDemuxerFactory)
```

AST · строки 182–195

```
184 Если (InDemuxerFactory.IsValid())
186   Объявляет — FScopeLock Lock(&FactoriesCS);
187   Если (DemuxerFactoryNames.Contains(InDemuxerFactory->GetName()))
189     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to add demuxer factory \"%ls\", it is already registered.", *InDemuxerFactory->GetName().ToString())
190     Завершает вызов без значения
192   Вызывает DemuxerFactoryNames.Add(InDemuxerFactory->GetName())
193   Вызывает DemuxerFactories.Emplace(MoveTemp(InDemuxerFactory))
```

<a id="sym-471437"></a>

## FTmvMediaModule::UnregisterDemuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 197 · function

```
void FTmvMediaModule::UnregisterDemuxerFactory(TSharedPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe> InDemuxerFactory)
```

AST · строки 197–205

```
199 Если (InDemuxerFactory.IsValid())
201   Объявляет — FScopeLock Lock(&FactoriesCS);
202   Вызывает DemuxerFactoryNames.Remove(InDemuxerFactory->GetName())
203   Вызывает DemuxerFactories.RemoveSingleSwap(InDemuxerFactory)
```

<a id="sym-471438"></a>

## FTmvMediaModule::GetDemuxerFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 207 · function

```
void FTmvMediaModule::GetDemuxerFactories(TArray<TWeakPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe>> & OutDemuxerFactories) const
```

AST · строки 207–211

```
209 Объявляет — FScopeLock Lock(&FactoriesCS);
210 Вызывает OutDemuxerFactories.Append(DemuxerFactories)
```

<a id="sym-471439"></a>

## FTmvMediaModule::FindDemuxerFactoryForExtension

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 213 · function

```
TSharedPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe> FTmvMediaModule::FindDemuxerFactoryForExtension(const FString & InFileExtension) const
```

AST · строки 213–227

```
215 Объявляет — FScopeLock Lock(&FactoriesCS);
216 Перебор — for (const TWeakPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe>& FactoryWeak : DemuxerFactories)
218   Если (TSharedPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe> Factory = FactoryWeak.Pin())
220     Если (Factory->GetSupportedContainerFormats().Contains(InFileExtension))
222       Возвращает Factory
226 Возвращает nullptr
```

<a id="sym-471440"></a>

## FTmvMediaModule::GetTranscodeJobManager

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 229 · function

```
ITmvMediaTranscodeJobManager * FTmvMediaModule::GetTranscodeJobManager() const
```

Возвращает результат TranscodeJobManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает TranscodeJobManager.Get()
```

<a id="sym-471441"></a>

## FTmvMediaModule::GetTranscodeJobRunner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 234 · function

```
ITmvMediaTranscodeJobRunner * FTmvMediaModule::GetTranscodeJobRunner() const
```

Возвращает результат TranscodeJobRunner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает TranscodeJobRunner.Get()
```

<a id="sym-471442"></a>

## ITmvMediaModule::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 257 · function

```
ITmvMediaModule * ITmvMediaModule::Get()
```

AST · строки 257–260

```
259 Возвращает FModuleManager::GetModulePtr<FTmvMediaModule>("TmvMedia")
```

<a id="sym-471443"></a>

## ITmvMediaModule::GetOrLoad

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 262 · function

```
ITmvMediaModule & ITmvMediaModule::GetOrLoad()
```

Границы Ctags · строки 262–265

```
264 Возвращает FModuleManager::LoadModuleChecked<FTmvMediaModule>("TmvMedia")
```

<a id="sym-471444"></a>

## IMPLEMENT_MODULE

Plugins/Media/TmvMedia/Source/TmvMedia/Private/TmvMediaModule.cpp, строка 267 · prototype

```
IMPLEMENT_MODULE(FTmvMediaModule,TmvMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-471445"></a>

## UTmvMediaContainerTranscodeMuxer::UTmvMediaContainerTranscodeMuxer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 28 · function

```
UTmvMediaContainerTranscodeMuxer::UTmvMediaContainerTranscodeMuxer()
```

AST · строки 28–31

```
29 Инициализирует — : MuxerFinishedEvent(EEventMode::ManualReset)
30 Пустое тело функции.
```

<a id="sym-471446"></a>

## UTmvMediaContainerTranscodeMuxer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 33 · function

```
bool UTmvMediaContainerTranscodeMuxer::Start(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 33–106

```
35 Если (!InParentJob)
37   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::Start: Invalid parent job.")
38   Возвращает false
41 Записывает в bStopRequested значение false
42 Вызывает MuxerFinishedEvent->Reset()
45 Объявляет — const FName MuxerName(InParentJob->Settings.Muxer.Name);
46 Объявляет — const TSharedPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe> MuxerFactory = FindMuxerFactoryByName(MuxerName);
47 Если (!MuxerFactory.IsValid())
49   Объявляет — const FText Message = FText::Format(LOCTEXT("NoMuxerFactory", "No container muxer factory registered for \"{0}\"."), FText::FromName(MuxerName));
50   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::Start: %ls", *Message.ToString())
51   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
52   Возвращает false
55 Записывает в Muxer значение MuxerFactory->CreateMuxer()
56 Если (!Muxer.IsValid())
58   Объявляет — const FText Message = LOCTEXT("CreateMuxerFailed", "Failed to create container muxer.");
59   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::Start: %ls", *Message.ToString())
60   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
61   Возвращает false
65 Объявляет — const FString OutputFilename = GetContainerOutputFilePath(InParentJob, MuxerFactory);
66 Объявляет — const FString OutPath = FPaths::GetPath(OutputFilename);
69 Если (!FPaths::DirectoryExists(OutPath))
71   Если (!FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*OutPath))
73     Объявляет — const FText Message = FText::Format(LOCTEXT("FailedCreateOutputDir", "Failed to create output directory \"{0}\""), FText::FromString(OutPath));
74     Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::Start: %ls", *Message.ToString())
75     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
76     Возвращает false
80 Объявляет — FTmvMediaMuxerConfig Config;
81 Записывает в Config.OutputFilename значение OutputFilename
82 Выбор ветви — switch (CVarTmvTranscoderMuxerOutputMode.GetValueOnAnyThread())
84   Ветка 1
85     Записывает в Config.OutputMode значение FTmvMediaMuxerConfig::EOutputMode::WebOptimized
86     Записывает в Config.TemporaryFilename значение OutputFilename + TEXT(".tmp")
87     Выходит из ближайшего цикла или switch — break;
88   Ветка 2
89     Записывает в Config.OutputMode значение FTmvMediaMuxerConfig::EOutputMode::Fragmented
90     Выходит из ближайшего цикла или switch — break;
91   Ветка 0
92   Ветка default
93     Записывает в Config.OutputMode значение FTmvMediaMuxerConfig::EOutputMode::Standard
94     Выходит из ближайшего цикла или switch — break;
97 Если (Muxer->Configure(Config) != ETmvMediaContainerResult::Success)
99   Объявляет — const FText Message = FText::Format(LOCTEXT("ConfigureFailed", "Failed to configure container muxer: {0}"), FText::FromString(Muxer->GetLastError()));
100   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::Start: %ls", *Message.ToString())
101   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
102   Возвращает false
105 Возвращает Super::Start(InParentJob)
```

<a id="sym-471447"></a>

## UTmvMediaContainerTranscodeMuxer::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 108 · function

```
void UTmvMediaContainerTranscodeMuxer::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 108–174

```
110 Записывает в bStopRequested значение true
112 Если (Muxer.IsValid() && bMuxerStarted)
120   Объявляет — FScopeLock Lock(&SampleBufferCS);
121   Вызывает FlushPendingRequests()
123   Перебор — for (const ITmvMediaMuxer::FSampleRequest& Request : PendingRequests)
125     Объявляет — FTmvMediaMuxerSample FinalSample;
126     Записывает в FinalSample.SampleNumber значение Request.SampleNumber
127     Записывает в FinalSample.bIsFinalSample значение true
128     Если (Muxer->AddSample(Request.TrackIndex, FinalSample) != ETmvMediaContainerResult::Success)
130       Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::RequestStop: Failed to add final sample for track %d: %ls", Request.TrackIndex, *Muxer->GetLastError())
133   Вызывает PendingRequests.Empty()
137 Если (Muxer.IsValid() && bMuxerStarted)
141   Объявляет — constexpr uint32 TimeoutMs = 30000;
142   Объявляет — bool bTimedOut = false;
143   Если (!MuxerFinishedEvent->Wait(TimeoutMs))
145     Вызывает UE_LOGF(LogTmvMedia, Warning, "ContainerTranscodeMuxer::RequestStop: Timed out waiting for muxer to finish. Aborting.")
146     Записывает в bTimedOut значение true
149   Если (Muxer->Finalize() != ETmvMediaContainerResult::Success)
151     Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::RequestStop: Finalize failed: %ls", *Muxer->GetLastError())
152     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, FText::FromString(Muxer->GetLastError()))
154   Иначе
154     Если (bTimedOut)
156       Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, LOCTEXT("ErrorMuxerTimeout", "Timed out waiting for muxer to finish. Aborting."))
159   Записывает в bMuxerStarted значение false
160   Записывает в bMuxerFailed значение false
163 Если (Muxer.IsValid())
165   Вызывает Muxer.Reset()
168 Вызывает ContainerStreams.Empty()
169 Вызывает StreamBuffers.Empty()
170 Вызывает MuxerTrackToStreamIndex.Empty()
171 Вызывает PendingRequests.Empty()
173 Вызывает Super::RequestStop(InParentJob)
```

<a id="sym-471448"></a>

## UTmvMediaContainerTranscodeMuxer::OpenStream

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 176 · function

```
int32 UTmvMediaContainerTranscodeMuxer::OpenStream(UTmvMediaTranscodeJob * InParentJob,const FString & InStreamName,const FString & InExtension)
```

AST · строки 176–190

```
178 Если (!InParentJob)
180   Возвращает INDEX_NONE
183 Объявляет — FScopeLock Lock(&StreamsCS);
185 Вызывает Streams.Add({InStreamName, InExtension})
186 Вызывает ContainerStreams.AddDefaulted()
187 Вызывает StreamBuffers.Add(MakeUnique<FStreamBufferState>())
189 Возвращает Streams.Num() - 1
```

<a id="sym-471449"></a>

## UTmvMediaContainerTranscodeMuxer::SetStreamTrackConfig

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 192 · function

```
void UTmvMediaContainerTranscodeMuxer::SetStreamTrackConfig(int32 InStreamId,const FTmvMediaMuxerTrackConfig & InTrackConfig)
```

AST · строки 192–230

```
194 Объявляет — int32 MuxerTrackIndex = INDEX_NONE;
197 Объявляет — FScopeLock Lock(&StreamsCS);
199 Если (!ContainerStreams.IsValidIndex(InStreamId))
201   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::SetStreamTrackConfig: Invalid stream id %d.", InStreamId)
202   Завершает вызов без значения
205 Если (!Muxer.IsValid())
207   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::SetStreamTrackConfig: Muxer not initialized.")
208   Завершает вызов без значения
211 Объявляет — FContainerStreamInfo& Info = ContainerStreams[InStreamId];
212 Записывает в Info.TrackConfig значение InTrackConfig
213 Записывает в Info.bHasTrackConfig значение true
216 Записывает в MuxerTrackIndex значение Info.MuxerTrackIndex = Muxer->AddTrack(InTrackConfig)
217 Если (MuxerTrackIndex < 0)
219   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::SetStreamTrackConfig: Failed to add track: %ls", *Muxer->GetLastError())
223 Если (MuxerTrackIndex >= 0)
227   Объявляет — FScopeLock Lock(&SampleBufferCS);
228   Вызывает MuxerTrackToStreamIndex.Add(MuxerTrackIndex, InStreamId)
```

<a id="sym-471450"></a>

## UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 232 · function

```
void UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit(UTmvMediaTranscodeJob * InParentJob,int32 InStreamId,const FTmvMediaFrameTimeInfo & InTimeInfo,TSharedPtr<TArray64<uint8>> && InAccessUnit)
```

AST · строки 232–351

```
238 Если (!InAccessUnit.IsValid() || InAccessUnit->Num() == 0)
240   Завершает вызов без значения
243 Если (!Muxer.IsValid())
245   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::ReceiveAccessUnit: Muxer not initialized.")
246   Завершает вызов без значения
250 Объявляет — FScopeLock Lock(&StreamsCS);
251 Если (!ContainerStreams.IsValidIndex(InStreamId))
253   Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidStreamId", "Invalid stream id ({0})"), FText::AsNumber(InStreamId));
254   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
255   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
256   Завершает вызов без значения
259 Объявляет — const FContainerStreamInfo& Info = ContainerStreams[InStreamId];
260 Если (!Info.bHasTrackConfig || Info.MuxerTrackIndex < 0)
262   Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidTrackConfig", "Track config not set for stream {0}"), FText::AsNumber(InStreamId));
263   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
264   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
265   Завершает вызов без значения
271 Объявляет — FScopeLock Lock(&SampleBufferCS);
275 Если (!bMuxerStarted && !bMuxerFailed)
277   Объявляет — ITmvMediaMuxer::FSampleRequestDelegate SampleRequestDelegate;
278   Вызывает SampleRequestDelegate.BindWeakLambda(this, [this](const TArray<ITmvMediaMuxer::FSampleRequest>& InRequests) { // Called from the muxer's worker thread when it needs samples. FScopeLock InnerLock(&SampleBufferCS); PendingRequests.Append(InRequests); // Try to fulfill from already-buffered data. FlushPendingRequests(); })
287   Объявляет — ITmvMediaMuxer::FStatusDelegate StatusDelegate;
288   Объявляет — TWeakObjectPtr<UTmvMediaTranscodeJob> ParentJobWeak = InParentJob;
289   Вызывает StatusDelegate.BindWeakLambda(this, [this, ParentJobWeak](ITmvMediaMuxer::EStatus InStatus) { if (InStatus == ITmvMediaMuxer::EStatus::Failed && Muxer.IsValid()) { const FText Message = FText::Format(LOCTEXT("MuxerFailure", "Muxer reported failure: {0}"), FText::FromString(Muxer->GetLastError())); UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer: %ls.", *Message.ToString()); UTmvMediaTranscodeJob::SafeReportError(ParentJobWeak.Get(), Message); } // Signal that the muxer worker has finished (success or failure). // RequestStop() waits on this before calling Finalize(). MuxerFinishedEvent->Trigger(); })
303   Если (Muxer->SupportsStartTimecode())
305     Если (UTmvMediaFrameProducer* Producer = InParentJob->GetStage<UTmvMediaFrameProducer>())
307       Объявляет — const TOptional<FTimecode> Timecode = InParentJob->Settings.bEnableStartTimecodeOverride ? InParentJob->Settings.StartTimecodeOverride : Producer->GetStartTimecode();
309       Если (Timecode.IsSet())
312         Объявляет — const FFrameRate TimecodeRate = Producer->GetStartTimecodeRate().IsSet() ? Producer->GetStartTimecodeRate().GetValue() : Producer->GetVideoTrackInfo().FrameRate;
314         Вызывает Muxer->SetStartTimecode(Timecode.GetValue(), TimecodeRate)
319   Если (Muxer->Start(SampleRequestDelegate, StatusDelegate) != ETmvMediaContainerResult::Success)
321     Объявляет — const FText Message = FText::Format(LOCTEXT("MuxerStartFailure", "Failed to start muxer: {0}"), FText::FromString(Muxer->GetLastError()));
322     Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
323     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
324     Записывает в bMuxerFailed значение true
325     Завершает вызов без значения
327   Записывает в bMuxerStarted значение true
330 Если (StreamBuffers.IsValidIndex(InStreamId) && StreamBuffers[InStreamId].IsValid())
333   Объявляет — const uint32 SampleNumber = static_cast<uint32>(InTimeInfo.FrameIndexNoOffset);
335   Объявляет — FStreamBufferState& State = *StreamBuffers[InStreamId];
337   Объявляет — FBufferedSample Buffered;
338   Записывает в Buffered.Data значение MoveTemp(InAccessUnit)
339   Записывает в Buffered.SampleNumber значение SampleNumber
340   Вызывает State.Samples.Add(SampleNumber, MoveTemp(Buffered))
342   Если (SampleNumber >= State.HighestReceivedSampleNumber)
344     Записывает в State.HighestReceivedSampleNumber значение SampleNumber + 1
349 Вызывает FlushPendingRequests()
```

<a id="sym-471451"></a>

## UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit::__anon99d2dafe0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 279 · function

```
UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit::__anon99d2dafe0102(const TArray<ITmvMediaMuxer::FSampleRequest>& InRequests)
```

Лямбда AST · строки 279–285

```
278 Захват лямбды — [this]
281 Объявляет — FScopeLock InnerLock(&SampleBufferCS);
282 Вызывает PendingRequests.Append(InRequests)
284 Вызывает FlushPendingRequests()
```

<a id="sym-471452"></a>

## UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit::__anon99d2dafe0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 290 · function

```
UTmvMediaContainerTranscodeMuxer::ReceiveAccessUnit::__anon99d2dafe0202(ITmvMediaMuxer::EStatus InStatus)
```

Лямбда AST · строки 290–300

```
289 Захват лямбды — [this, ParentJobWeak]
291 Если (InStatus == ITmvMediaMuxer::EStatus::Failed && Muxer.IsValid())
293   Объявляет — const FText Message = FText::Format(LOCTEXT("MuxerFailure", "Muxer reported failure: {0}"), FText::FromString(Muxer->GetLastError()));
294   Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer: %ls.", *Message.ToString())
295   Вызывает UTmvMediaTranscodeJob::SafeReportError(ParentJobWeak.Get(), Message)
299 Вызывает MuxerFinishedEvent->Trigger()
```

<a id="sym-471453"></a>

## UTmvMediaContainerTranscodeMuxer::FlushPendingRequests

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaContainerTranscodeMuxer.cpp, строка 353 · function

```
void UTmvMediaContainerTranscodeMuxer::FlushPendingRequests()
```

AST · строки 353–418

```
357 Объявляет — TArray<int32, TInlineAllocator<16>> IndicesToRemove;
359 Цикл — for (int32 i = 0; i < PendingRequests.Num(); ++i)
361   Объявляет — const ITmvMediaMuxer::FSampleRequest& Request = PendingRequests[i];
364   Объявляет — const int32* StreamIndexPtr = MuxerTrackToStreamIndex.Find(Request.TrackIndex);
365   Если (!StreamIndexPtr || !StreamBuffers.IsValidIndex(*StreamIndexPtr) || !StreamBuffers[*StreamIndexPtr].IsValid())
367     Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::FlushPendingRequests: Failed to find StreamBuffer for track index %d." " Pending Request for frame %d will be ignored.", Request.TrackIndex, Request.SampleNumber)
370     Вызывает IndicesToRemove.Add(i)
371     Переходит к следующей итерации — continue;
374   Объявляет — FStreamBufferState& State = *StreamBuffers[*StreamIndexPtr];
377   Если (State.DeliveredSampleNumbers.Contains(Request.SampleNumber))
379     Вызывает IndicesToRemove.Add(i)
380     Переходит к следующей итерации — continue;
383   Если (const FBufferedSample* FoundSample = State.Samples.Find(Request.SampleNumber))
385     Объявляет — FTmvMediaMuxerSample Sample;
386     Записывает в Sample.Data значение MakeArrayView(FoundSample->Data->GetData(), FoundSample->Data->Num())
387     Записывает в Sample.SampleNumber значение FoundSample->SampleNumber
388     Записывает в Sample.bIsKeyframe значение true
391     Если (bStopRequested && (Request.SampleNumber + 1) >= State.HighestReceivedSampleNumber)
393       Вызывает UE_LOGF(LogTmvMedia, Verbose, "ContainerTranscodeMuxer::FlushPendingRequests: Last sample %u for track %d", FoundSample->SampleNumber, Request.TrackIndex)
394       Записывает в Sample.bIsFinalSample значение true
397     Если (Muxer->AddSample(Request.TrackIndex, Sample) != ETmvMediaContainerResult::Success)
399       Вызывает UE_LOGF(LogTmvMedia, Error, "ContainerTranscodeMuxer::FlushPendingRequests: Failed to add sample %u for track %d: %ls", FoundSample->SampleNumber, Request.TrackIndex, *Muxer->GetLastError())
402       Переходит к следующей итерации — continue;
405     Вызывает UE_LOGF(LogTmvMedia, Verbose, "ContainerTranscodeMuxer::FlushPendingRequests: Added sample %u for track %d", FoundSample->SampleNumber, Request.TrackIndex)
407     Вызывает State.Samples.Remove(Request.SampleNumber)
408     Вызывает State.DeliveredSampleNumbers.Add(Request.SampleNumber)
409     Вызывает IndicesToRemove.Add(i)
414 Цикл — for (int32 i = IndicesToRemove.Num() - 1; i >= 0; --i)
416   Вызывает PendingRequests.RemoveAtSwap(IndicesToRemove[i])
```

<a id="sym-471454"></a>

## UE::TmvMedia::ComputeFileSequenceConcurrencyLimit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 50 · function

```
int32 UE::TmvMedia::ComputeFileSequenceConcurrencyLimit(uint64 InMip0Bytes,bool bInGenerateMips,int32 InRequestedThreads)
```

AST · строки 50–73

```
52 Если (!IsMemoryAwareConcurrencyEnabled() || InMip0Bytes == 0)
54   Возвращает InRequestedThreads
61 Объявляет — const double MipChainFactor = bInGenerateMips ? (4.0 / 3.0) : 1.0;
62 Объявляет — const uint64 BytesPerFrame = (uint64)(InMip0Bytes * MipChainFactor * (double)FMath::Max(1.0f, GTmvTranscodeFileSequenceBytesPerFrameScale));
66 Объявляет — FFrameMemoryCost Cost;
67 Записывает в Cost.HostBytes значение BytesPerFrame
69 Объявляет — const FFrameMemoryBudget Budget = ComputeFrameMemoryBudget( Cost, GTmvTranscodeFileSequenceMemoryBudgetFraction);
72 Возвращает ClampConcurrencyToBudget(Budget, InRequestedThreads, TEXT("FileSequenceFrameProducer"))
```

<a id="sym-471455"></a>

## UE::TmvMedia::GetFrameNumberFromFilename

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 80 · function

```
bool UE::TmvMedia::GetFrameNumberFromFilename(const FString & InFilename,int32 & OutFrameNumber)
```

AST · строки 80–122

```
83 Объявляет — FString BaseFilename = FPaths::GetBaseFilename(InFilename);
85 Объявляет — bool bFoundNumber = false;
88 Объявляет — int32 Index = BaseFilename.Len() - 1;
89 Цикл — for (; Index >= 0; --Index)
91   Если (FChar::IsDigit(BaseFilename[Index]))
93     Выходит из ближайшего цикла или switch — break;
98 Если (Index >= 0)
100   Объявляет — int32 LastNumberIndex = Index;
102   Цикл — for (; Index >= 0; --Index)
104     Объявляет — bool bIsDigit = FChar::IsDigit(BaseFilename[Index]);
105     Если (bIsDigit == false)
107       Выходит из ближайшего цикла или switch — break;
113   Операция — Index++
114   Если (Index < BaseFilename.Len())
116     Записывает в bFoundNumber значение true
117     Объявляет — FString NumberString = BaseFilename.Mid(Index, LastNumberIndex - Index + 1);
118     Записывает в OutFrameNumber значение FCString::Atoi(*NumberString)
121 Возвращает bFoundNumber
```

<a id="sym-471456"></a>

## UTmvMediaFileSequenceFrameProducer::UTmvMediaFileSequenceFrameProducer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 125 · function

```
UTmvMediaFileSequenceFrameProducer::UTmvMediaFileSequenceFrameProducer()
```

Выполняет присваивание bHasAsyncQueue из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в bHasAsyncQueue значение true
```

<a id="sym-471457"></a>

## UTmvMediaFileSequenceFrameProducer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 130 · function

```
bool UTmvMediaFileSequenceFrameProducer::Start(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 130–152

```
132 Вызывает Super::Start(InParentJob)
136 Объявляет — FString SequencePath = InParentJob->Settings.GetAbsoluteInputPath();
138 Объявляет — TWeakObjectPtr<UTmvMediaTranscodeJob> ParentJobWeak = InParentJob;
139 Объявляет — TWeakObjectPtr<UTmvMediaFileSequenceFrameProducer> SelfWeak(this);
141 Вызывает Async(EAsyncExecution::Thread, [SelfWeak, ParentJobWeak, SequencePath]() { TStrongObjectPtr<UTmvMediaTranscodeJob> ParentJob = ParentJobWeak.Pin(); TStrongObjectPtr<UTmvMediaFileSequenceFrameProducer> Self = SelfWeak.Pin(); if (ParentJob && Self) { Self->ProcessAllImages(ParentJob.Get(), SequencePath); Self->SetStageStatus(ETmvMediaTranscodeStageStatus::Stopped, ParentJob.Get()); } })
151 Возвращает true
```

<a id="sym-471458"></a>

## UTmvMediaFileSequenceFrameProducer::Start::__anon222176cf0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 142 · function

```
UTmvMediaFileSequenceFrameProducer::Start::__anon222176cf0102()
```

Лямбда AST · строки 142–150

```
141 Захват лямбды — [SelfWeak, ParentJobWeak, SequencePath]
143 Объявляет — TStrongObjectPtr<UTmvMediaTranscodeJob> ParentJob = ParentJobWeak.Pin();
144 Объявляет — TStrongObjectPtr<UTmvMediaFileSequenceFrameProducer> Self = SelfWeak.Pin();
145 Если (ParentJob && Self)
147   Вызывает Self->ProcessAllImages(ParentJob.Get(), SequencePath)
148   Вызывает Self->SetStageStatus(ETmvMediaTranscodeStageStatus::Stopped, ParentJob.Get())
```

<a id="sym-471459"></a>

## UTmvMediaFileSequenceFrameProducer::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 154 · function

```
void UTmvMediaFileSequenceFrameProducer::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 154–164

```
156 Если (NumActiveFrames > 0)
159   Вызывает SetStageStatus(ETmvMediaTranscodeStageStatus::Stopping, InParentJob)
160   Завершает вызов без значения
163 Вызывает Super::RequestStop(InParentJob)
```

<a id="sym-471460"></a>

## UTmvMediaFileSequenceFrameProducer::ProcessAllImages

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 166 · function

```
void UTmvMediaFileSequenceFrameProducer::ProcessAllImages(UTmvMediaTranscodeJob * InParentJob,const FString & InSequencePath)
```

AST · строки 166–326

```
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaFileSequenceFrameProducer::ProcessAllImages)
171 Объявляет — FString SequencePath = InSequencePath;
172 Объявляет — FString FileExtension = TEXT("*");
174 Если (FPaths::FileExists(SequencePath))
177   Обновляет FileExtension операцией += с FPaths::GetExtension(SequencePath, /*IncludeDot*/ true)
179   Записывает в SequencePath значение FPaths::GetPath(SequencePath)
182 Если (!FPaths::DirectoryExists(SequencePath))
184   Объявляет — const FText Message = FText::Format(LOCTEXT("DirectoryNotFound", "Directory \"{0}\" does not exist"), FText::FromString(SequencePath));
185   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceFrameProducer: %ls.", *Message.ToString())
186   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
187   Завершает вызов без значения
191 Объявляет — TArray<FString> FoundFiles;
192 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SequencePath, *FileExtension)
193 Вызывает FoundFiles.RemoveAll([](const FString& FileName) { return FileName.StartsWith(TEXT(".")); })
194 Вызывает FoundFiles.Sort()
196 Если (FoundFiles.Num() == 0)
198   Объявляет — const FText Message = FText::Format(LOCTEXT("NoFiles", "No files to import in directory \"{0}\" (Extension: {1})"), FText::FromString(SequencePath), FText::FromString(FileExtension));
200   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceFrameProducer: %ls.", *Message.ToString())
201   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
202   Завершает вызов без значения
205 Вызывает UE_LOGF(LogTmvMedia, Log, "Found %i image files in %ls to import.", FoundFiles.Num(), *SequencePath)
208 Объявляет — FString Ext = FPaths::GetExtension(FoundFiles[0]);
209 Объявляет — EImageFormat ImageFormat = ImageWrapperHelper::GetImageFormat(Ext);
211 Если (ImageFormat == EImageFormat::Invalid)
213   Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidFileFormat", "Invalid file format \"{0}\""), FText::FromString(Ext));
214   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceFrameProducer: %ls.", *Message.ToString())
215   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
216   Завершает вызов без значения
220 Если (InParentJob->Settings.FrameRate.Numerator > 0 && InParentJob->Settings.FrameRate.Denominator > 0)
222   Объявляет — FTmvMediaFrameProducerTrackInfo LocalVideoTrackInfo = GetVideoTrackInfo();
223   Записывает в LocalVideoTrackInfo.FrameRate значение InParentJob->Settings.FrameRate
224   Записывает в LocalVideoTrackInfo.Duration значение FTimespan::FromSeconds(LocalVideoTrackInfo.FrameRate.AsInterval() * static_cast<double>(FoundFiles.Num()))
225   Вызывает SetVideoTrackInfo(LocalVideoTrackInfo)
229 Объявляет — int32 NumThreads = InParentJob->Settings.NumProducerThreads;
230 Если (NumThreads <= 0)
232   Записывает в NumThreads значение 8
236 Записывает в NumThreads значение FMath::Min(NumThreads, FPlatformMisc::NumberOfCores())
238 Объявляет — int32 FirstFrameIndex = 0;
239 Если (FoundFiles.Num() > 0)
241   Вызывает UE::TmvMedia::GetFrameNumberFromFilename(FoundFiles[0], FirstFrameIndex)
245 Объявляет — int NumDone = 0;
246 Объявляет — int TotalNum = FoundFiles.Num();
247 Записывает в NumActiveFrames значение 0
248 Записывает в MeasuredMip0Bytes значение 0
250 Объявляет — bool bConcurrencyClamped = !UE::TmvMedia::IsMemoryAwareConcurrencyEnabled();
251 Перебор — for (const FString& FileName : FoundFiles)
256   Цикл с условием — while (NumActiveFrames >= NumThreads)
258     Вызывает FPlatformProcess::Sleep(0.01f)
261   Операция — ++NumDone
263   Вызывает UTmvMediaTranscodeJob::SafeUpdateProgress(InParentJob, NumDone, TotalNum)
265   Операция — ++NumActiveFrames
267   Объявляет — const FString FullFileName = FPaths::Combine(SequencePath, FileName);
269   Ветка препроцессора — #if WITH_EDITOR
270     Объявляет — EAsyncExecution ExecutionTarget = EAsyncExecution::LargeThreadPool;
271     Ветка препроцессора — #else
272       Объявляет — EAsyncExecution ExecutionTarget = EAsyncExecution::ThreadPool;
275   Объявляет — TWeakObjectPtr<UTmvMediaTranscodeJob> ParentJobWeak = InParentJob;
276   Объявляет — TWeakObjectPtr<UTmvMediaFileSequenceFrameProducer> SelfWeak(this);
278   Вызывает Async(ExecutionTarget, [SelfWeak, FullFileName, ParentJobWeak, FirstFrameIndex]() mutable { if (TStrongObjectPtr<UTmvMediaFileSequenceFrameProducer> Self = SelfWeak.Pin()) { if (TStrongObjectPtr<UTmvMediaTranscodeJob> ParentJob = ParentJobWeak.Pin()) { Self->ProcessImage(ParentJob.Get(), FullFileName, FirstFrameIndex); } --Self->NumActiveFrames; } })
290   Если (!bConcurrencyClamped)
296     Цикл с условием — while (MeasuredMip0Bytes.load(std::memory_order_relaxed) == 0 && NumActiveFrames > 0 && !IsCancelled(InParentJob))
300       Вызывает FPlatformProcess::Sleep(0.01f)
305     Объявляет — const uint64 MeasuredBytes = MeasuredMip0Bytes.load(std::memory_order_relaxed);
306     Если (MeasuredBytes > 0)
308       Записывает в NumThreads значение UE::TmvMedia::ComputeFileSequenceConcurrencyLimit( MeasuredBytes, InParentJob->Settings.bEnableMipMapping, NumThreads)
310       Записывает в bConcurrencyClamped значение true
315   Если (IsCancelled(InParentJob))
317     Выходит из ближайшего цикла или switch — break;
322 Цикл с условием — while (NumActiveFrames > 0) // todo: add timeout? (there isn't one in ProcessExr either)
324   Вызывает FPlatformProcess::Sleep(0.2f)
```

<a id="sym-471461"></a>

## UTmvMediaFileSequenceFrameProducer::ProcessAllImages::__anon222176cf0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 193 · function

```
UTmvMediaFileSequenceFrameProducer::ProcessAllImages::__anon222176cf0202(const FString& FileName)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает FileName.StartsWith(TEXT("."))
```

<a id="sym-471462"></a>

## UTmvMediaFileSequenceFrameProducer::ProcessAllImages::__anon222176cf0302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 279 · function

```
UTmvMediaFileSequenceFrameProducer::ProcessAllImages::__anon222176cf0302()
```

Лямбда AST · строки 279–288

```
278 Захват лямбды — [SelfWeak, FullFileName, ParentJobWeak, FirstFrameIndex]
280 Если (TStrongObjectPtr<UTmvMediaFileSequenceFrameProducer> Self = SelfWeak.Pin())
282   Если (TStrongObjectPtr<UTmvMediaTranscodeJob> ParentJob = ParentJobWeak.Pin())
284     Вызывает Self->ProcessImage(ParentJob.Get(), FullFileName, FirstFrameIndex)
286   Операция — --Self->NumActiveFrames
```

<a id="sym-471463"></a>

## UTmvMediaFileSequenceFrameProducer::IsCancelled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 328 · function

```
bool UTmvMediaFileSequenceFrameProducer::IsCancelled(const UTmvMediaTranscodeJob * InParentJob) const
```

AST · строки 328–331

```
330 Возвращает !IsValid(InParentJob) || !InParentJob->IsRunning() || GetStageStatus() != ETmvMediaTranscodeStageStatus::Started
```

<a id="sym-471464"></a>

## UTmvMediaFileSequenceFrameProducer::ProcessImage

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceFrameProducer.cpp, строка 333 · function

```
bool UTmvMediaFileSequenceFrameProducer::ProcessImage(UTmvMediaTranscodeJob * InParentJob,const FString & InImagePath,int32 InFirstFrameIndex)
```

AST с фрагментами · строки 333–373

```
335 Объявляет — TSharedPtr<FImage> Image = MakeShared<FImage>();
339 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaFileSequenceFrameProducer::ProcessImageCustom:LoadImage)
340 Если (!FImageUtils::LoadImage(*InImagePath, *Image))
342   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to load %ls", *InImagePath)
343   Возвращает false
349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaFileSequenceFrameProducer::ProcessImageCustom:ChangeFormat)
350 Вызывает Image->ChangeFormat(ERawImageFormat::RGBA16F, EGammaSpace::Linear)
355 Если (MeasuredMip0Bytes.load(std::memory_order_relaxed) == 0)
357   Вызывает MeasuredMip0Bytes.store((uint64)Image->GetImageSizeBytes(), std::memory_order_relaxed)
361 Если (UTmvMediaFrameConverter* FrameConverter = InParentJob->GetStage<UTmvMediaFrameConverter>())
363   Объявляет — TUniquePtr<FTmvMediaFrameMips> FrameMips = MakeUnique<FTmvMediaFrameMips>();
365   Вызывает UE::TmvMedia::GetFrameNumberFromFilename(InImagePath, FrameMips->TimeInfo.FrameIndex)
366   Записывает в FrameMips->TimeInfo.FrameIndexNoOffset значение FrameMips->TimeInfo.FrameIndex - InFirstFrameIndex
367   Записывает в FrameMips->TimeInfo.FrameDuration значение FTimespan::FromSeconds(InParentJob->Settings.FrameRate.AsInterval())
368   Записывает в FrameMips->TimeInfo.FrameTime значение FrameMips->TimeInfo.FrameDuration * FrameMips->TimeInfo.FrameIndex
369   Вызывает FrameMips->Init(Image, InParentJob->Settings.bEnableMipMapping)
370   Вызывает FrameConverter->ReceiveMips(InParentJob, MoveTemp(FrameMips))
372 Возвращает true
```

<a id="sym-471465"></a>

## UTmvMediaFileSequenceTranscodeMuxer::OpenStream

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceTranscodeMuxer.cpp, строка 17 · function

```
int32 UTmvMediaFileSequenceTranscodeMuxer::OpenStream(UTmvMediaTranscodeJob * InParentJob,const FString & InStreamName,const FString & InExtension)
```

AST · строки 17–57

```
19 Если (!InParentJob)
21   Возвращает INDEX_NONE
24 Если (InStreamName.IsEmpty() || InExtension.IsEmpty())
26   Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidStream", "Invalid stream name or extension (Name=\"{0}\", Ext=\"{1}\""), FText::FromString(InStreamName), FText::FromString(InExtension));
28   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::OpenStream: %ls.", *Message.ToString())
29   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
30   Возвращает INDEX_NONE
33 Объявляет — const FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
35 Если (OutPath.IsEmpty())
37   Объявляет — const FText Message = LOCTEXT("EmptyOutputPath", "OutputPath is empty");
38   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::OpenStream: %ls.", *Message.ToString())
39   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
40   Возвращает INDEX_NONE
43 Если (!FPaths::DirectoryExists(OutPath))
45   Если (!FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*OutPath))
47     Объявляет — const FText Message = FText::Format(LOCTEXT("FailedCreateOutputDir", "Failed to create output directory \"{0}\""), FText::FromString(OutPath));
48     Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::OpenStream: %ls.", *Message.ToString())
49     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
50     Возвращает INDEX_NONE
54 Объявляет — FScopeLock Lock(&StreamsCS);
55 Вызывает Streams.Add({InStreamName, InExtension})
56 Возвращает Streams.Num() - 1
```

<a id="sym-471466"></a>

## UTmvMediaFileSequenceTranscodeMuxer::ReceiveAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFileSequenceTranscodeMuxer.cpp, строка 59 · function

```
void UTmvMediaFileSequenceTranscodeMuxer::ReceiveAccessUnit(UTmvMediaTranscodeJob * InParentJob,int32 InStreamId,const FTmvMediaFrameTimeInfo & InTimeInfo,TSharedPtr<TArray64<uint8>> && InAccessUnit)
```

AST · строки 59–118

```
65 Если (!InAccessUnit.IsValid())
67   Объявляет — const FText Message = LOCTEXT("InvalidAccessUnit", "Null access unit");
68   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
69   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
70   Завершает вызов без значения
73 Если (InAccessUnit->Num() == 0)
75   Вызывает UE_LOGF(LogTmvMedia, Warning, "ReceiveAccessUnit: Empty access unit (stream %d, frame %d).", InStreamId, InTimeInfo.FrameIndex)
76   Завершает вызов без значения
79 Объявляет — FStreamInfo StreamInfo;
81 Объявляет — FScopeLock Lock(&StreamsCS);
82 Если (!Streams.IsValidIndex(InStreamId))
84   Объявляет — const FText Message = LOCTEXT("InvalidStreamId", "Invalid stream id");
85   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
86   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
87   Завершает вызов без значения
89 Записывает в StreamInfo значение Streams[InStreamId]
92 Если (!InParentJob)
94   Вызывает UE_LOGF(LogTmvMedia, Error, "ReceiveAccessUnit: Invalid Transcode Job.")
95   Завершает вызов без значения
98 Объявляет — const FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
99 Объявляет — const FString FileName = UE::TmvMedia::PathUtils::MakeFrameFilename(*StreamInfo.StreamName, InTimeInfo.FrameIndex, InParentJob->Settings.ZeroPadFrameNumbers, *StreamInfo.Extension);
100 Объявляет — const FString FullFileName = FPaths::Combine(OutPath, FileName);
102 Объявляет — TUniquePtr<IFileHandle> File(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*FullFileName));
103 Если (File)
105   Если (!File->Write(InAccessUnit->GetData(), InAccessUnit->Num()))
107     Объявляет — const FText Message = FText::Format(LOCTEXT("WriteFailed", "Failed to write access unit to file \"{0}\""), FText::FromString(FullFileName));
108     Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
109     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
112 Иначе
114   Объявляет — const FText Message = FText::Format(LOCTEXT("OpenFailed", "Failed to open output file for writing: \"{0}\""), FText::FromString(FullFileName));
115   Вызывает UE_LOGF(LogTmvMedia, Error, "FileSequenceTranscodeMuxer::ReceiveAccessUnit: %ls.", *Message.ToString())
116   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
```

<a id="sym-471467"></a>

## UE::TmvMedia::FrameConverter::ConvertRow

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 24 · function

```
void UE::TmvMedia::FrameConverter::ConvertRow(const FFloat16Color * InSrc,const TArrayView<FLinearColor> InOutRow)
```

AST · строки 24–30

```
26 Цикл — for (int32 Index = 0; Index < InOutRow.Num(); Index++)
28   Записывает в InOutRow[Index] значение InSrc[Index].GetFloats()
```

<a id="sym-471468"></a>

## UE::TmvMedia::FrameConverter::AddRow

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 33 · function

```
void UE::TmvMedia::FrameConverter::AddRow(const FFloat16Color * InSrc,const TArrayView<FLinearColor> InOutRow)
```

AST · строки 33–41

```
35 Цикл — for (int32 Index = 0; Index < InOutRow.Num(); Index++)
37   Объявляет — FLinearColor Source = InSrc[Index].GetFloats();
38   Объявляет — VectorRegister4Float vResult = VectorAdd(VectorLoad(&InOutRow[Index].R), VectorLoad(&Source.R));
39   Вызывает VectorStore(vResult, &InOutRow[Index].R)
```

<a id="sym-471469"></a>

## UE::TmvMedia::FrameConverter::MultiplyRow

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 44 · function

```
void UE::TmvMedia::FrameConverter::MultiplyRow(const TArrayView<FLinearColor> InOutRow,float InFactor)
```

AST · строки 44–53

```
46 Объявляет — VectorRegister4Float vFactor = VectorSetFloat1(InFactor);
48 Цикл — for (int32 Index = 0; Index < InOutRow.Num(); Index++)
50   Объявляет — VectorRegister4Float vVec = VectorLoad(&InOutRow[Index].R);
51   Вызывает VectorStore(VectorMultiply(vFactor, vVec), &InOutRow[Index].R)
```

<a id="sym-471470"></a>

## UE::TmvMedia::FrameConverter::DownSampleRow

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 56 · function

```
void UE::TmvMedia::FrameConverter::DownSampleRow(const TArrayView<FLinearColor> InRow,const TArrayView<FLinearColor> OutRow)
```

AST · строки 56–76

```
58 Если (InRow.IsEmpty() || OutRow.IsEmpty())
60   Завершает вызов без значения
63 Объявляет — const int32 Ratio = InRow.Num() / OutRow.Num();
64 Объявляет — const float NormFactor = static_cast<float>(OutRow.Num()) / static_cast<float>(InRow.Num());
65 Объявляет — const VectorRegister4Float vNormFactor = VectorSetFloat1(NormFactor);
67 Цикл — for (int32 OutIndex = 0; OutIndex < OutRow.Num(); OutIndex++)
69   Объявляет — VectorRegister4Float vColorAccum = VectorLoad(&InRow[OutIndex * Ratio].R);
70   Цикл — for (int32 AccumIndex = 1; AccumIndex < Ratio; ++AccumIndex)
72     Записывает в vColorAccum значение VectorAdd(vColorAccum, VectorLoad(&InRow[OutIndex * Ratio + AccumIndex].R))
74   Вызывает VectorStore(VectorMultiply(vColorAccum, vNormFactor), &OutRow[OutIndex].R)
```

<a id="sym-471471"></a>

## UE::TmvMedia::FrameConverter::FLinearEncoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 81 · function

```
float UE::TmvMedia::FrameConverter::FLinearEncoder::Encode(float InValue)
```

AST · строки 81–84

```
83 Возвращает InValue
```

<a id="sym-471472"></a>

## UE::TmvMedia::FrameConverter::FLinearEncoder::EncodeVector

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 86 · function

```
VectorRegister4Float UE::TmvMedia::FrameConverter::FLinearEncoder::EncodeVector(VectorRegister4Float InVec)
```

AST · строки 86–89

```
88 Возвращает InVec
```

<a id="sym-471473"></a>

## UE::TmvMedia::FrameConverter::FGamma22Encoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 95 · function

```
float UE::TmvMedia::FrameConverter::FGamma22Encoder::Encode(float InValue)
```

Возвращает результат UE::Color::EncodeGamma22 с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает UE::Color::EncodeGamma22(InValue)
```

<a id="sym-471474"></a>

## UE::TmvMedia::FrameConverter::FGamma22Encoder::EncodeVector

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 100 · function

```
VectorRegister4Float UE::TmvMedia::FrameConverter::FGamma22Encoder::EncodeVector(VectorRegister4Float InVec)
```

AST · строки 100–103

```
102 Возвращает VectorPow(InVec, VectorSetFloat1(1.0f/2.2f))
```

<a id="sym-471475"></a>

## UE::TmvMedia::FrameConverter::FSRGBEncoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 109 · function

```
float UE::TmvMedia::FrameConverter::FSRGBEncoder::Encode(float InValue)
```

Возвращает результат Color::EncodeSRGB с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Color::EncodeSRGB(InValue)
```

<a id="sym-471476"></a>

## UE::TmvMedia::FrameConverter::FSRGBEncoder::EncodeVector

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 114 · function

```
VectorRegister4Float UE::TmvMedia::FrameConverter::FSRGBEncoder::EncodeVector(VectorRegister4Float InVec)
```

AST · строки 114–119

```
116 Объявляет — VectorRegister4Float LinearResult = VectorMultiply(InVec, VectorSetFloat1(12.92f));
117 Объявляет — VectorRegister4Float PowResult = VectorMultiplyAdd(VectorPow(InVec, VectorSetFloat1(1.0f/2.4f)), VectorSetFloat1(1.055f), VectorSetFloat1(-0.055f));
118 Возвращает VectorSelect(VectorCompareLE(InVec, VectorSetFloat1(0.04045f / 12.92f)), LinearResult, PowResult)
```

<a id="sym-471477"></a>

## UE::TmvMedia::FrameConverter::FSt2084Encoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 125 · function

```
float UE::TmvMedia::FrameConverter::FSt2084Encoder::Encode(float InValue)
```

Возвращает результат Color::EncodeST2084 с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Color::EncodeST2084(InValue)
```

<a id="sym-471478"></a>

## UE::TmvMedia::FrameConverter::FSt2084Encoder::EncodeVector

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 130 · function

```
VectorRegister4Float UE::TmvMedia::FrameConverter::FSt2084Encoder::EncodeVector(VectorRegister4Float InVec)
```

AST · строки 130–143

```
132 Объявляет — const float Lp = 10000.0f;
133 Объявляет — const float m1 = 2610 / 4096.0f * (1.0f / 4.0f);
134 Объявляет — const float m2 = 2523 / 4096.0f * 128.0f;
135 Объявляет — const float c1 = 3424 / 4096.0f;
136 Объявляет — const float c2 = 2413 / 4096.0f * 32.f;
137 Объявляет — const float c3 = 2392 / 4096.0f * 32.f;
139 Объявляет — VectorRegister4Float V1 = VectorPow(VectorDivide(InVec, VectorSetFloat1(Lp)), VectorSetFloat1(m1));
140 Объявляет — VectorRegister4Float Num = VectorMultiplyAdd(V1, VectorSetFloat1(c2), VectorSetFloat1(c1));
141 Объявляет — VectorRegister4Float Den = VectorMultiplyAdd(V1, VectorSetFloat1(c3), VectorSetFloat1(1.0f));
142 Возвращает VectorPow(VectorDivide(Num, Den), VectorSetFloat1(m2))
```

<a id="sym-471479"></a>

## UE::TmvMedia::FrameConverter::FHLGEncoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 149 · function

```
float UE::TmvMedia::FrameConverter::FHLGEncoder::Encode(float InValue)
```

AST · строки 149–154

```
153 Возвращает FMath::Min(Color::EncodeHLG(InValue), 1.0f)
```

<a id="sym-471480"></a>

## UE::TmvMedia::FrameConverter::FHLGEncoder::EncodeVector

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 156 · function

```
VectorRegister4Float UE::TmvMedia::FrameConverter::FHLGEncoder::EncodeVector(VectorRegister4Float InVec)
```

AST · строки 156–165

```
159 Объявляет — alignas(16) float Values[4];
160 Вызывает VectorStoreAligned(InVec, Values)
161 Записывает в Values[0] значение Encode(Values[0])
162 Записывает в Values[1] значение Encode(Values[1])
163 Записывает в Values[2] значение Encode(Values[2])
164 Возвращает VectorLoadAligned(Values)
```

<a id="sym-471481"></a>

## UE::TmvMedia::FrameConverter::FSLog3Encoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 171 · function

```
float UE::TmvMedia::FrameConverter::FSLog3Encoder::Encode(float InValue)
```

Возвращает результат Color::EncodeSLog3 с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает Color::EncodeSLog3(InValue)
```

<a id="sym-471482"></a>

## UE::TmvMedia::FrameConverter::FSLog3Encoder::EncodeVector

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 176 · function

```
VectorRegister4Float UE::TmvMedia::FrameConverter::FSLog3Encoder::EncodeVector(VectorRegister4Float InVec)
```

AST · строки 176–186

```
178 Объявляет — VectorRegister4Float LinearResult = VectorMultiplyAdd(InVec, VectorSetFloat1(76.2102946929f / (0.01125f * 1023.0f)), VectorSetFloat1(95.0f/1023.0f));
181 Объявляет — const float LogFactor = 1.0f/3.32192809489f;
183 Объявляет — VectorRegister4Float LogResultTmp = VectorMultiplyAdd(InVec, VectorSetFloat1(1.0f/0.19f), VectorSetFloat1(0.01f/0.19f));
184 Объявляет — VectorRegister4Float LogResult = VectorMultiplyAdd(VectorLog2(LogResultTmp), VectorSetFloat1(LogFactor * 261.5f / 1023.0f), VectorSetFloat1(420.0f / 1023.0f));
185 Возвращает VectorSelect(VectorCompareGE(InVec, VectorSetFloat1(0.01125000f)), LogResult, LinearResult)
```

<a id="sym-471483"></a>

## UE::TmvMedia::FrameConverter::ConvertYUVInPlaceImpl

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 193 · function

```
void UE::TmvMedia::FrameConverter::ConvertYUVInPlaceImpl(FImageView & InImage,const FMatrix44f & RGB2YUVMatrix,float LinearPreScale)
```

AST · строки 193–242

```
195 Объявляет — const bool bApplyPreScale = !FMath::IsNearlyEqual(LinearPreScale, 1.0f);
196 Объявляет — const VectorRegister4Float vPreScale = VectorSetFloat1(LinearPreScale);
197 Цикл — for (int32 PixY = 0; PixY < InImage.SizeY; ++PixY)
199   Объявляет — FFloat16Color* Row = static_cast<FFloat16Color*>(InImage.GetPixelPointer(0, PixY));
200   Цикл — for (int32 PixX = 0; PixX < InImage.SizeX; ++PixX)
202     Объявляет — FLinearColor RGBA = Row[PixX].GetFloats();
203     Объявляет — const float A = RGBA.A;
205     Ветка препроцессора — #if TMV_MEDIA_USE_VECTOR_PATH
206       Объявляет — VectorRegister4Float vRGBA = VectorLoad(&RGBA.R);
207       Если (bApplyPreScale)
211         Записывает в vRGBA значение VectorMultiply(vRGBA, vPreScale)
213       Объявляет — VectorRegister4Float vRGBAEnc = VectorMax(EncoderType::EncodeVector(vRGBA), VectorZeroFloat());
214       Объявляет — VectorRegister4Float vYUVA = VectorMax(VectorTransformVector(VectorSet_W1(vRGBAEnc), &RGB2YUVMatrix), VectorZeroFloat());
215       Записывает в vYUVA значение VectorMergeVecXYZ_VecW(vYUVA, vRGBAEnc)
217       Объявляет — FLinearColor YUVA;
218       Вызывает VectorStore(vYUVA, &YUVA.R)
219       Ветка препроцессора — #else
220         Если (bApplyPreScale)
222           Обновляет RGBA.R операцией *= с LinearPreScale
223           Обновляет RGBA.G операцией *= с LinearPreScale
224           Обновляет RGBA.B операцией *= с LinearPreScale
228         Записывает в RGBA.R значение FMath::Max(EncoderType::Encode(RGBA.R), 0.0f)
229         Записывает в RGBA.G значение FMath::Max(EncoderType::Encode(RGBA.G), 0.0f)
230         Записывает в RGBA.B значение FMath::Max(EncoderType::Encode(RGBA.B), 0.0f)
231         Записывает в RGBA.A значение 1.0f
233         Объявляет — FLinearColor YUVA = RGB2YUVMatrix.TransformFVector4(*((FVector4f*)&RGBA));
234         Записывает в YUVA.G значение FMath::Max(YUVA.G, 0.0f)
235         Записывает в YUVA.B значение FMath::Max(YUVA.B, 0.0f)
238     Записывает в YUVA.A значение A
239     Записывает в Row[PixX] значение FFloat16Color(YUVA)
```

<a id="sym-471484"></a>

## UE::TmvMedia::FrameConverter::ConvertYUVInPlaceParallelForImpl

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 245 · function

```
void UE::TmvMedia::FrameConverter::ConvertYUVInPlaceParallelForImpl(FImageView & InImage,const FMatrix44f & InRGB2YUVMatrix,float InLinearPreScale)
```

AST · строки 245–251

```
247 Вызывает FImageCore::ImageParallelFor(TEXT("TmvMediaFrameConverter::ConvertYUVInPlace"), InImage, [&InRGB2YUVMatrix, InLinearPreScale](FImageView& InImagePart, int64 InRowY) { ConvertYUVInPlaceImpl<EncoderType>(InImagePart, InRGB2YUVMatrix, InLinearPreScale); })
```

<a id="sym-471485"></a>

## UE::TmvMedia::FrameConverter::ConvertYUVInPlaceParallelForImpl::__anone884086a0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 248 · function

```
UE::TmvMedia::FrameConverter::ConvertYUVInPlaceParallelForImpl::__anone884086a0102(FImageView& InImagePart, int64 InRowY)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [&InRGB2YUVMatrix, InLinearPreScale]
249 Вызывает ConvertYUVInPlaceImpl<EncoderType>(InImagePart, InRGB2YUVMatrix, InLinearPreScale)
```

<a id="sym-471486"></a>

## UE::TmvMedia::FrameConverter::ConvertYUVInPlace

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 254 · function

```
void UE::TmvMedia::FrameConverter::ConvertYUVInPlace(FImageView & InImage,const FMatrix44f & InRGB2YUVMatrix,float InLinearPreScale=1.0f)
```

AST · строки 254–257

```
256 Вызывает ConvertYUVInPlaceParallelForImpl<EncoderType>(InImage, InRGB2YUVMatrix, InLinearPreScale)
```

<a id="sym-471487"></a>

## UE::TmvMedia::FrameConverter::ConvertYuvInPlace

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 259 · function

```
void UE::TmvMedia::FrameConverter::ConvertYuvInPlace(FImageView & InImage,const FTmvMediaFrameMipInfo & MipInfo)
```

AST · строки 259–307

```
262 Объявляет — FMatrix44f Rgb2YuvMatrix;
264 Объявляет — using namespace UE::TmvMedia::FrameUtils;
265 Объявляет — const FMatrix YuvMatrix = GetRgbToYuvMatrix(MipInfo.ColorInfo.YuvMatrix, MipInfo.ColorInfo.YuvMatrixRange);
266 Объявляет — const int BitDepth = MipInfo.Planes.IsValidIndex(0) ? MipInfo.Planes[0].BitDepth : 10;
267 Объявляет — const ETmvMediaFrameComponentType ComponentType = MipInfo.Planes.IsValidIndex(0) ? MipInfo.Planes[0].Type : ETmvMediaFrameComponentType::Int;
268 Объявляет — const FVector YuvOffset = GetYuvOffset(ComponentType, MipInfo.ColorInfo.YuvMatrixRange, BitDepth);
270 Записывает в Rgb2YuvMatrix значение static_cast<FMatrix44f>(MediaShaders::CombineColorTransformAndOffset(YuvMatrix, YuvOffset))
274 Записывает в Rgb2YuvMatrix значение Rgb2YuvMatrix.GetTransposed()
277 Объявляет — const float LinearPreScale = Color::GetReferenceWhiteLinearScale(MipInfo.ColorInfo.Encoding, MipInfo.ColorInfo.ReferenceWhiteOverride, Color::EReferenceWhiteDirection::Encode);
280 Выбор ветви — switch (MipInfo.ColorInfo.Encoding)
282   Ветка Color::EEncoding::sRGB
283     Вызывает ConvertYUVInPlace<FSRGBEncoder>(InImage, Rgb2YuvMatrix)
284     Выходит из ближайшего цикла или switch — break;
286   Ветка Color::EEncoding::Gamma22
287     Вызывает ConvertYUVInPlace<FGamma22Encoder>(InImage, Rgb2YuvMatrix)
288     Выходит из ближайшего цикла или switch — break;
290   Ветка Color::EEncoding::ST2084
291     Вызывает ConvertYUVInPlace<FSt2084Encoder>(InImage, Rgb2YuvMatrix, LinearPreScale)
292     Выходит из ближайшего цикла или switch — break;
294   Ветка Color::EEncoding::SLog3
295     Вызывает ConvertYUVInPlace<FSLog3Encoder>(InImage, Rgb2YuvMatrix)
296     Выходит из ближайшего цикла или switch — break;
298   Ветка Color::EEncoding::HLG
299     Вызывает ConvertYUVInPlace<FHLGEncoder>(InImage, Rgb2YuvMatrix, LinearPreScale)
300     Выходит из ближайшего цикла или switch — break;
302   Ветка default
304     Вызывает ConvertYUVInPlace<FLinearEncoder>(InImage, Rgb2YuvMatrix)
305     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-471488"></a>

## UE::TmvMedia::FrameConverter::SubSampleAndSwizzle

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 311 · function

```
void UE::TmvMedia::FrameConverter::SubSampleAndSwizzle(FImageView & InImage,FTmvMediaFrameMipBuffer * OutMipBuffer)
```

AST · строки 311–375

```
313 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = OutMipBuffer->GetMipInfoRef();
316 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < MipInfo.NumComponents; ++ComponentIndex)
318   Объявляет — int32 ComponentIndexInPlane = 0;
319   Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex, &ComponentIndexInPlane);
320   Если (!MipInfo.Planes.IsValidIndex(PlaneIndex))
322     Переходит к следующей итерации — continue;
325   Объявляет — uint8* PlaneBuffer = static_cast<uint8*>(OutMipBuffer->GetPlaneBufferForComponent(ComponentIndex));
326   Объявляет — const uint32 PlaneStride = MipInfo.Planes[PlaneIndex].Stride;
327   Объявляет — const uint32 PlaneNumComponents = MipInfo.Planes[PlaneIndex].NumComponents;
328   Объявляет — const int32 PlaneHeight = MipInfo.Planes[PlaneIndex].Height;
329   Объявляет — const int32 PlaneWidth = MipInfo.Planes[PlaneIndex].Width;
330   Объявляет — const uint32 BitDepth = MipInfo.Planes[PlaneIndex].BitDepth;
331   Объявляет — const float BitScale = static_cast<float>(((int32)1 << BitDepth) - 1);
333   Если (PlaneWidth <= 0 || PlaneHeight <= 0)
335     Переходит к следующей итерации — continue;
338   Объявляет — const int32 HeightRatio = InImage.SizeY / PlaneHeight;
339   Объявляет — const int32 WidthRatio = InImage.SizeX / PlaneWidth;
341   Объявляет — TArray<FLinearColor> SrcRowBuffer;
342   Вызывает SrcRowBuffer.SetNum(InImage.SizeX)
343   Объявляет — TArray<FLinearColor> PlaneRowBuffer;
344   Вызывает PlaneRowBuffer.SetNum(PlaneWidth)
346   Цикл — for (int32 DstY = 0; DstY < PlaneHeight; ++DstY)
349     Вызывает ConvertRow(static_cast<FFloat16Color*>(InImage.GetPixelPointer(0, DstY * HeightRatio)), SrcRowBuffer)
351     Цикл — for (int32 RowIndex = 1; RowIndex < HeightRatio; ++RowIndex)
353       Вызывает AddRow(static_cast<FFloat16Color*>(InImage.GetPixelPointer(0, DstY * HeightRatio + RowIndex)), SrcRowBuffer)
355     Если (HeightRatio > 1)
357       Вызывает MultiplyRow(SrcRowBuffer, 1.0f/static_cast<float>(HeightRatio))
360     Если (WidthRatio > 1)
362       Вызывает DownSampleRow(SrcRowBuffer, PlaneRowBuffer)
365     Объявляет — const FLinearColor* SrcRow = WidthRatio > 1 ? PlaneRowBuffer.GetData() : SrcRowBuffer.GetData();
367     Объявляет — uint16* DstRow = reinterpret_cast<uint16*>(PlaneBuffer + static_cast<size_t>(DstY) * PlaneStride);
368     Цикл — for (int32 DstX = 0; DstX < PlaneWidth; ++DstX)
370       Объявляет — float SrcValue = SrcRow[DstX].Component(ComponentIndex);
371       Записывает в DstRow[DstX * PlaneNumComponents + ComponentIndexInPlane] значение static_cast<uint16>(SrcValue * BitScale)
```

<a id="sym-471489"></a>

## UE::TmvMedia::FrameConverter::GetComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 377 · function

```
uint8 UE::TmvMedia::FrameConverter::GetComponent(const FColor & InColor,int32 InComponentIndex)
```

AST · строки 377–384

```
379 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
380   Возвращает ((uint8*)&InColor)[InComponentIndex]
381   Ветка препроцессора — #else // PLATFORM_LITTLE_ENDIAN
382     Возвращает ((uint8*)&InColor)[3 - InComponentIndex]
```

<a id="sym-471490"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 387 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FColor & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint8 & OutValue)
```

AST · строки 387–390

```
389 Записывает в OutValue значение GetComponent(InColor, InComponentIndex)
```

<a id="sym-471491"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 393 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FColor & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint16 & OutValue)
```

AST · строки 393–396

```
395 Записывает в OutValue значение static_cast<uint16>(GetComponent(InColor, InComponentIndex)) << InBitShift
```

<a id="sym-471492"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 399 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FColor & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,FFloat16 & OutValue)
```

AST · строки 399–402

```
401 Записывает в OutValue значение static_cast<float>(GetComponent(InColor, InComponentIndex)) / InBitScale
```

<a id="sym-471493"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 410 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FInt16Color & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint8 & OutValue)
```

AST · строки 410–413

```
412 Записывает в OutValue значение InColor.RGBA[InComponentIndex] >> InBitShift
```

<a id="sym-471494"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 416 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FInt16Color & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint16 & OutValue)
```

AST · строки 416–419

```
418 Записывает в OutValue значение InColor.RGBA[InComponentIndex]
```

<a id="sym-471495"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 422 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FInt16Color & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,FFloat16 & OutValue)
```

AST · строки 422–425

```
424 Записывает в OutValue значение static_cast<float>(InColor.RGBA[InComponentIndex]) / InBitScale
```

<a id="sym-471496"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 428 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FFloat16Color & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint8 & OutValue)
```

AST · строки 428–432

```
430 Объявляет — const float FloatValue = InColor.GetFloats().Component(InComponentIndex);
431 Записывает в OutValue значение static_cast<uint8>(FloatValue * InBitScale)
```

<a id="sym-471497"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 435 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FFloat16Color & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint16 & OutValue)
```

AST · строки 435–439

```
437 Объявляет — const float FloatValue = InColor.GetFloats().Component(InComponentIndex);
438 Записывает в OutValue значение static_cast<uint16>(FloatValue * InBitScale)
```

<a id="sym-471498"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 442 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FFloat16Color & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,FFloat16 & OutValue)
```

AST · строки 442–447

```
446 Записывает в OutValue.Encoded значение InColor.GetFourHalves()[InComponentIndex]
```

<a id="sym-471499"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 450 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FLinearColor & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint8 & OutValue)
```

AST · строки 450–454

```
452 Объявляет — const float FloatValue = InColor.Component(InComponentIndex);
453 Записывает в OutValue значение static_cast<uint8>(FloatValue * InBitScale)
```

<a id="sym-471500"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 457 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FLinearColor & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,uint16 & OutValue)
```

AST · строки 457–461

```
459 Объявляет — const float FloatValue = InColor.Component(InComponentIndex);
460 Записывает в OutValue значение static_cast<uint16>(FloatValue * InBitScale)
```

<a id="sym-471501"></a>

## UE::TmvMedia::FrameConverter::SwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 464 · function

```
void UE::TmvMedia::FrameConverter::SwizzleComponent(const FLinearColor & InColor,int32 InComponentIndex,float InBitScale,uint32 InBitShift,FFloat16 & OutValue)
```

AST · строки 464–468

```
466 Объявляет — const float FloatValue = InColor.Component(InComponentIndex);
467 Записывает в OutValue значение FloatValue
```

<a id="sym-471502"></a>

## UE::TmvMedia::FrameConverter::FastSwizzleComponentImpl

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 471 · function

```
void UE::TmvMedia::FrameConverter::FastSwizzleComponentImpl(int32 InComponentIndex,int32 InComponentIndexInPlane,const FTmvMediaFramePlaneInfo & InDstPlaneInfo,const FImageView & InImage,FTmvMediaFrameMipBuffer * OutMipBuffer)
```

AST · строки 471–501

```
473 Объявляет — uint8* PlaneBuffer = static_cast<uint8*>(OutMipBuffer->GetPlaneBufferForComponent(InComponentIndex));
474 Объявляет — const uint32 PlaneStride = InDstPlaneInfo.Stride;
475 Объявляет — const uint32 PlaneNumComponents = InDstPlaneInfo.NumComponents;
476 Объявляет — const int32 PlaneHeight = InDstPlaneInfo.Height;
477 Объявляет — const int32 PlaneWidth = InDstPlaneInfo.Width;
478 Объявляет — const uint32 BitDepth = InDstPlaneInfo.BitDepth;
481 Объявляет — const float BitScale = static_cast<float>(((int32)1 << BitDepth) - 1);
484 Объявляет — const uint32 CompBitDepth = sizeof(DstComponentType) * 8;
485 Объявляет — const uint32 BitShift = CompBitDepth > BitDepth ? CompBitDepth - BitDepth : BitDepth - CompBitDepth;
487 Объявляет — const int32 HeightRatio = InImage.SizeY / PlaneHeight;
488 Объявляет — const int32 WidthRatio = InImage.SizeX / PlaneWidth;
490 Цикл — for (int32 DstY = 0; DstY < PlaneHeight; ++DstY)
492   Объявляет — const SrcColorType* SrcRow = static_cast<SrcColorType*>(InImage.GetPixelPointer(0, DstY * HeightRatio));
493   Объявляет — DstComponentType* DstCompRow = reinterpret_cast<DstComponentType*>(PlaneBuffer + static_cast<size_t>(DstY) * PlaneStride) + InComponentIndexInPlane;
495   Цикл — for (int32 DstX = 0; DstX < PlaneWidth; ++DstX)
497     Вызывает SwizzleComponent(SrcRow[DstX*WidthRatio], InComponentIndex, BitScale, BitShift, *DstCompRow)
498     Обновляет DstCompRow операцией += с PlaneNumComponents
```

<a id="sym-471503"></a>

## UE::TmvMedia::FrameConverter::FastSwizzleComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 504 · function

```
void UE::TmvMedia::FrameConverter::FastSwizzleComponent(int32 InComponentIndex,int32 InComponentIndexInPlane,const FTmvMediaFramePlaneInfo & InPlaneInfo,const FImageView & InImage,FTmvMediaFrameMipBuffer * OutMipBuffer)
```

AST · строки 504–535

```
506 Объявляет — const uint32 DstBitDepth = InPlaneInfo.BitDepth;
508 Выбор ветви — switch (InPlaneInfo.Type)
510   Ветка ETmvMediaFrameComponentType::Float
511     Если (DstBitDepth == 16)
513       Вызывает FastSwizzleComponentImpl<SrcColorType, FFloat16>(InComponentIndex, InComponentIndexInPlane, InPlaneInfo, InImage, OutMipBuffer)
515     Иначе
517       Вызывает UE_LOGF(LogTmvMedia, Error, "FastSwizzle: Plane bit depth %d floating point is not supported.", DstBitDepth)
519     Выходит из ближайшего цикла или switch — break;
520   Ветка ETmvMediaFrameComponentType::Int
521     Если (DstBitDepth == 8)
523       Вызывает FastSwizzleComponentImpl<SrcColorType, uint8>(InComponentIndex, InComponentIndexInPlane, InPlaneInfo, InImage, OutMipBuffer)
525     Иначе
525       Если (DstBitDepth > 8 && DstBitDepth <= 16)
527         Вызывает FastSwizzleComponentImpl<SrcColorType, uint16>(InComponentIndex, InComponentIndexInPlane, InPlaneInfo, InImage, OutMipBuffer)
529       Иначе
531         Вызывает UE_LOGF(LogTmvMedia, Error, "FastSwizzle: Plane bit depth %d integer is not supported.", DstBitDepth)
533     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-471504"></a>

## UE::TmvMedia::FrameConverter::FastSwizzle

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 538 · function

```
void UE::TmvMedia::FrameConverter::FastSwizzle(const FImageView & InImage,FTmvMediaFrameMipBuffer * OutMipBuffer)
```

AST · строки 538–574

```
540 Объявляет — const FTmvMediaFrameMipInfo& DstMipInfo = OutMipBuffer->GetMipInfoRef();
542 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < DstMipInfo.NumComponents; ++ComponentIndex)
544   Объявляет — int32 ComponentIndexInPlane = 0;
545   Объявляет — const int32 PlaneIndex = DstMipInfo.GetPlaneIndexForComponent(ComponentIndex, &ComponentIndexInPlane);
546   Если (!DstMipInfo.Planes.IsValidIndex(PlaneIndex))
548     Вызывает UE_LOGF(LogTmvMedia, Error, "FastSwizzle: Invalid plane index %d for component %d.", PlaneIndex, ComponentIndex)
549     Переходит к следующей итерации — continue;
552   Выбор ветви — switch (InImage.Format)
554     Ветка ERawImageFormat::RGBA16F
555       Вызывает FastSwizzleComponent<FFloat16Color>(ComponentIndex, ComponentIndexInPlane, DstMipInfo.Planes[PlaneIndex], InImage, OutMipBuffer)
556       Выходит из ближайшего цикла или switch — break;
558     Ветка ERawImageFormat::RGBA32F
559       Вызывает FastSwizzleComponent<FLinearColor>(ComponentIndex, ComponentIndexInPlane, DstMipInfo.Planes[PlaneIndex], InImage, OutMipBuffer)
560       Выходит из ближайшего цикла или switch — break;
562     Ветка ERawImageFormat::BGRA8
563       Вызывает FastSwizzleComponent<FColor>(ComponentIndex, ComponentIndexInPlane, DstMipInfo.Planes[PlaneIndex], InImage, OutMipBuffer)
564       Выходит из ближайшего цикла или switch — break;
566     Ветка ERawImageFormat::RGBA16
567       Вызывает FastSwizzleComponent<FInt16Color>(ComponentIndex, ComponentIndexInPlane, DstMipInfo.Planes[PlaneIndex], InImage, OutMipBuffer)
568       Выходит из ближайшего цикла или switch — break;
570     Ветка default
571       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-471505"></a>

## UE::TmvMedia::FrameConverter::ConvertPacked

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 577 · function

```
bool UE::TmvMedia::FrameConverter::ConvertPacked(FImageView * InSourceImage,const FTmvMediaFrameMipInfo & SourceMipInfo,FTmvMediaFrameMipBuffer * OutMipBuffer)
```

AST · строки 577–614

```
579 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaFrameConverter::ConvertMip)
580 Если (!InSourceImage || !OutMipBuffer)
582   Возвращает false
585 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = OutMipBuffer->GetMipInfoRef();
587 Если (InSourceImage->SizeX != MipInfo.Width || InSourceImage->SizeY != MipInfo.Height)
589   Возвращает false
593 Если (SourceMipInfo.ColorModel == ETmvMediaFrameColorModel::RGB && MipInfo.ColorModel == ETmvMediaFrameColorModel::YUV)
596   Если (InSourceImage->Format != ERawImageFormat::RGBA16F)
598     Вызывает UE_LOGF(LogTmvMedia, Error, "RGB->YUV transform is only supported for rgba 16f for now.")
599     Возвращает false
602   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FrameConverter::ConvertMip::YUV)
603   Вызывает ConvertYuvInPlace(*InSourceImage, MipInfo)
608 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FrameConverter::ConvertMip::Swizzle)
610 Вызывает FastSwizzle(*InSourceImage, OutMipBuffer)
613 Возвращает true
```

<a id="sym-471506"></a>

## UE::TmvMedia::FrameConverter::Convert

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 623 · function

```
bool UE::TmvMedia::FrameConverter::Convert(FTmvMediaFrameMipBuffer * InMipBuffer,FTmvMediaFrameMipBuffer * OutMipBuffer)
```

AST · строки 623–642

```
625 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FrameConverter::ConvertMip)
626 Если (!InMipBuffer || !OutMipBuffer)
628   Возвращает false
631 Объявляет — FString ErrorMsg;
632 Объявляет — FImageInfo ImageInfo;
633 Если (FrameUtils::PopulateImageInfo(InMipBuffer->GetMipInfoRef(), ImageInfo, &ErrorMsg))
635   Объявляет — FImageView ImageView(ImageInfo, InMipBuffer->GetPlaneBufferForComponent(0));
636   Возвращает ConvertPacked(&ImageView, InMipBuffer->GetMipInfoRef(), OutMipBuffer)
640 Вызывает UE_LOGF(LogTmvMedia, Error, "Convert Not Supported: %ls", *ErrorMsg)
641 Возвращает false
```

<a id="sym-471507"></a>

## UE::TmvMedia::FrameConverter::NeedsConvert

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 644 · function

```
bool UE::TmvMedia::FrameConverter::NeedsConvert(const FTmvMediaFrameMipInfo & InMipInfoSrc,const FTmvMediaFrameMipInfo & InMipInfoDst)
```

AST · строки 644–682

```
646 Если (InMipInfoSrc.Width != InMipInfoDst.Width || InMipInfoSrc.Height != InMipInfoDst.Height || InMipInfoSrc.NumComponents != InMipInfoDst.NumComponents || InMipInfoSrc.ColorModel != InMipInfoDst.ColorModel || InMipInfoSrc.Layout != InMipInfoDst.Layout // todo: double check this. || InMipInfoSrc.Planes.Num() != InMipInfoDst.Planes.Num())
653   Возвращает true
660 Если (InMipInfoSrc.Layout == ETmvMediaFrameBufferLayout::Tiled)
662   Вызывает UE_LOGF(LogTmvMedia, Warning, "Frame Converter doesn't support input buffer being tiled.")
665 Цикл — for (int32 PlaneIndex = 0; PlaneIndex < InMipInfoSrc.Planes.Num(); ++PlaneIndex)
667   Объявляет — const FTmvMediaFramePlaneInfo& SrcPlane = InMipInfoSrc.Planes[PlaneIndex];
668   Объявляет — const FTmvMediaFramePlaneInfo& DstPlane = InMipInfoDst.Planes[PlaneIndex];
669   Если (SrcPlane.NumComponents != DstPlane.NumComponents || SrcPlane.BitDepth != DstPlane.BitDepth || SrcPlane.Type != DstPlane.Type || SrcPlane.Stride != DstPlane.Stride || SrcPlane.Width != DstPlane.Width || SrcPlane.Height != DstPlane.Height || SrcPlane.NumLines != DstPlane.NumLines || SrcPlane.ComponentLayout != DstPlane.ComponentLayout)
678     Возвращает true
681 Возвращает false
```

<a id="sym-471508"></a>

## UTmvMediaFrameConverter::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameConverter.cpp, строка 685 · function

```
void UTmvMediaFrameConverter::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

AST · строки 685–779

```
687 Если (!InParentJob)
689   Вызывает UE_LOGF(LogTmvMedia, Error, "Invalid Transcoding Job.")
690   Завершает вызов без значения
693 Если (!InMips || InMips->MipBuffers.IsEmpty())
695   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcoding Job: No mips to convert.")
696   Завершает вызов без значения
699 Объявляет — UTmvMediaFrameEncoder* FrameEncoder = InParentJob ? InParentJob->GetStage<UTmvMediaFrameEncoder>() : nullptr;
700 Если (!FrameEncoder)
702   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcoding Job: Encoding stage not found.")
703   Завершает вызов без значения
706 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FrameConverter::ReceiveMips)
709 Объявляет — TArray<FTmvMediaFrameMipInfo> EncoderFrameMipInfo;
712 Объявляет — FTmvMediaFrameMipInfo MipInfo;
713 Если (InMips->MipBuffers.IsValidIndex(0) && InMips->MipBuffers[0])
715   Записывает в MipInfo значение InMips->MipBuffers[0]->GetMipInfoRef()
717 Иначе
719   Объявляет — const FText Message = LOCTEXT("InvalidMipsParam", "Invalid Source Mips Parameter: No images or buffers to get info from");
720   Вызывает UE_LOGF(LogTmvMedia, Error, "FrameConverter: %ls.", *Message.ToString())
721   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
722   Завершает вызов без значения
725 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FrameConverter::RequestMipInfos)
726 Если (!FrameEncoder->RequestMipInfos(InParentJob, InMips->TimeInfo, MipInfo, EncoderFrameMipInfo))
728   Завершает вызов без значения
732 Объявляет — TArray<FTmvMediaFrameMipBufferHandle> NewMipBuffers;
734 Цикл — for (int32 MipIndex = 0; MipIndex < EncoderFrameMipInfo.Num(); MipIndex++)
736   Если (InMips->MipBuffers.IsValidIndex(MipIndex) && InMips->MipBuffers[MipIndex].IsValid())
738     Если (UE::TmvMedia::FrameConverter::NeedsConvert(InMips->MipBuffers[MipIndex]->GetMipInfoRef(), EncoderFrameMipInfo[MipIndex]))
740       Объявляет — TSharedPtr<FTmvMediaFrameMipBuffer> NewMip = MakeShared<FTmvMediaFrameMipMemoryBuffer>();
742       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FrameConverter::RequestAllocation)
743       Если (!NewMip->RequestAllocation(EncoderFrameMipInfo[MipIndex]))
745         Объявляет — const FText Message = FText::Format(LOCTEXT("FailedAllocateMip", "Failed to allocate mip {0}"), FText::AsNumber(MipIndex));
746         Вызывает UE_LOGF(LogTmvMedia, Error, "FrameConverter: %ls.", *Message.ToString())
747         Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
748         Завершает вызов без значения
752       Если (!UE::TmvMedia::FrameConverter::Convert(InMips->MipBuffers[MipIndex].Get(), NewMip.Get()))
754         Объявляет — const FText Message = FText::Format(LOCTEXT("FailedConvertMip", "Failed to convert mip {0}"), FText::AsNumber(MipIndex));
755         Вызывает UE_LOGF(LogTmvMedia, Error, "FrameConverter: %ls.", *Message.ToString())
756         Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
757         Завершает вызов без значения
760       Вызывает NewMipBuffers.Add(NewMip)
762     Иначе
764       Вызывает NewMipBuffers.Add(InMips->MipBuffers[MipIndex])
769 Записывает в InMips->MipBuffers значение MoveTemp(NewMipBuffers)
771 Если (InMips->MipBuffers.Num() > 0 || EncoderFrameMipInfo.Num() == 0)
773   Вызывает FrameEncoder->ReceiveMips(InParentJob, MoveTemp(InMips))
775 Иначе
777   Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcoding Job: No mips where converted.")
```

<a id="sym-471509"></a>

## FTmvMediaFrameMips::Init

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameMips.cpp, строка 8 · function

```
bool FTmvMediaFrameMips::Init(const TSharedPtr<FImage> & InMip0,bool bInGenerateMips)
```

AST · строки 8–47

```
10 Если (!InMip0)
12   Возвращает false
15 Вызывает MipBuffers.Reset()
16 Вызывает MipBuffers.Add(MakeShared<FTmvMediaFrameMipImageBuffer>(InMip0, 0))
19 Если (bInGenerateMips && (InMip0->SizeX > 1 || InMip0->SizeY > 1))
21   Объявляет — TSharedPtr<FImage> PreviousMip = InMip0;
23   Объявляет — constexpr int32 MaxMips = 32;
25   Цикл с условием — while (MipBuffers.Num() < MaxMips)
27     Объявляет — int32 MipSizeX = FMath::Max(PreviousMip->SizeX/2, 1);
28     Объявляет — int32 MipSizeY = FMath::Max(PreviousMip->SizeY/2, 1);
30     Объявляет — TSharedPtr<FImage> NewMip = MakeShared<FImage>(MipSizeX, MipSizeY, 1, InMip0->Format, InMip0->GammaSpace);
32     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TmvMediaTranscode::GenerateMip)
33     Вызывает FImageCore::ResizeImage(*PreviousMip, *NewMip)
35     Объявляет — int32 MipLevel = MipBuffers.Num();
36     Вызывает MipBuffers.Add(MakeShared<FTmvMediaFrameMipImageBuffer>(NewMip, MipLevel))
38     Записывает в PreviousMip значение NewMip
40     Если (MipSizeX == 1 && MipSizeY == 1)
42       Выходит из ближайшего цикла или switch — break;
46 Возвращает true
```

<a id="sym-471510"></a>

## UTmvMediaFrameProducer::GetVideoTrackInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameProducer.cpp, строка 7 · function

```
FTmvMediaFrameProducerTrackInfo UTmvMediaFrameProducer::GetVideoTrackInfo() const
```

AST · строки 7–11

```
9 Объявляет — FScopeLock lock(&TrackInfoLock);
10 Возвращает VideoTrackInfo
```

<a id="sym-471511"></a>

## UTmvMediaFrameProducer::SetVideoTrackInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameProducer.cpp, строка 13 · function

```
void UTmvMediaFrameProducer::SetVideoTrackInfo(const FTmvMediaFrameProducerTrackInfo & InVideoTrackInfo)
```

AST · строки 13–17

```
15 Объявляет — FScopeLock lock(&TrackInfoLock);
16 Записывает в VideoTrackInfo значение InVideoTrackInfo
```

<a id="sym-471512"></a>

## UTmvMediaFrameProducer::GetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameProducer.cpp, строка 19 · function

```
TOptional<FTimecode> UTmvMediaFrameProducer::GetStartTimecode() const
```

AST · строки 19–23

```
21 Объявляет — FScopeLock lock(&TrackInfoLock);
22 Возвращает StartTimecode
```

<a id="sym-471513"></a>

## UTmvMediaFrameProducer::GetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameProducer.cpp, строка 25 · function

```
TOptional<FFrameRate> UTmvMediaFrameProducer::GetStartTimecodeRate() const
```

AST · строки 25–29

```
27 Объявляет — FScopeLock lock(&TrackInfoLock);
28 Возвращает StartTimecodeRate
```

<a id="sym-471514"></a>

## UTmvMediaFrameProducer::SetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameProducer.cpp, строка 31 · function

```
void UTmvMediaFrameProducer::SetStartTimecode(const FTimecode & InStartTimecode)
```

AST · строки 31–35

```
33 Объявляет — FScopeLock lock(&TrackInfoLock);
34 Вызывает StartTimecode.Emplace(InStartTimecode)
```

<a id="sym-471515"></a>

## UTmvMediaFrameProducer::SetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameProducer.cpp, строка 37 · function

```
void UTmvMediaFrameProducer::SetStartTimecodeRate(const FFrameRate & InStartTimecodeRate)
```

AST · строки 37–41

```
39 Объявляет — FScopeLock lock(&TrackInfoLock);
40 Вызывает StartTimecodeRate.Emplace(InStartTimecodeRate)
```

<a id="sym-471516"></a>

## UE::TmvMedia::AddCopyTexturePass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.cpp, строка 17 · function

```
void UE::TmvMedia::AddCopyTexturePass(FRDGBuilder & InBuilder,FRDGTexture * InSourceTexture,FRDGTexture * InDestTarget)
```

AST · строки 17–30

```
19 Если (!InSourceTexture || !InDestTarget)
21   Завершает вызов без значения
24 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
27 Объявляет — FRDGDrawTextureInfo DrawInfo;
28 Записывает в DrawInfo.NumMips значение FMath::Min(InSourceTexture->Desc.NumMips, InDestTarget->Desc.NumMips)
29 Вызывает AddDrawTexturePass(InBuilder, GlobalShaderMap, InSourceTexture, InDestTarget, DrawInfo)
```

<a id="sym-471517"></a>

## UE::TmvMedia::GetMaxEncodeValue

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.cpp, строка 35 · function

```
uint32 UE::TmvMedia::GetMaxEncodeValue(uint8 InBitDepth)
```

AST · строки 35–46

```
37 Если (InBitDepth == 0)
39   Возвращает 0u
41 Если (InBitDepth >= 32)
43   Возвращает 0xFFFFFFFFu
45 Возвращает (1u << static_cast<uint32>(InBitDepth)) - 1u
```

<a id="sym-471518"></a>

## UE::TmvMedia::GetEncodeDataScale

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.cpp, строка 52 · function

```
float UE::TmvMedia::GetEncodeDataScale(ETmvMediaFrameComponentType InType,uint8 InBitDepth)
```

AST · строки 52–63

```
54 Если (InType == ETmvMediaFrameComponentType::Int && InBitDepth > 0)
56   Объявляет — const uint8 ByteAlignedBits = (InBitDepth + 7u) & ~7u;
57   Если (ByteAlignedBits > 0)
59     Возвращает static_cast<float>(GetMaxEncodeValue(InBitDepth))/static_cast<float>(GetMaxEncodeValue(ByteAlignedBits))
62 Возвращает 1.0f
```

<a id="sym-471519"></a>

## UE::TmvMedia::AddConvertTexturePass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.cpp, строка 65 · function

```
void UE::TmvMedia::AddConvertTexturePass(FRDGBuilder & InBuilder,FRDGTexture * InSourceTexture,FRDGTexture * InDestTarget,const FTmvMediaFrameMipInfo & InTargetMipInfo)
```

AST · строки 65–163

```
67 Если (!InSourceTexture || !InDestTarget)
69   Завершает вызов без значения
72 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
74 Объявляет — FRDGDrawTextureInfo DrawInfo;
75 Записывает в DrawInfo.NumMips значение FMath::Min(InSourceTexture->Desc.NumMips, InDestTarget->Desc.NumMips)
76 Объявляет — const FRDGTextureDesc& OutputDesc = InDestTarget->Desc;
78 Объявляет — const FIntPoint DrawSize = DrawInfo.Size == FIntPoint::ZeroValue ? OutputDesc.Extent : DrawInfo.Size;
81 Объявляет — const ERenderTargetLoadAction LoadAction = (DrawInfo.DestPosition == FIntPoint::ZeroValue && DrawSize == OutputDesc.Extent) ? ERenderTargetLoadAction::ENoAction : ERenderTargetLoadAction::ELoad;
85 Объявляет — TShaderMapRef<FTmvTextureYuvConverterPS> PixelShader(GlobalShaderMap);
87 Цикл — for (uint32 MipIndex = 0; MipIndex < DrawInfo.NumMips; ++MipIndex)
89   Объявляет — const int32 SourceMipIndex = MipIndex + DrawInfo.SourceMipIndex;
90   Объявляет — const int32 DestMipIndex = MipIndex + DrawInfo.DestMipIndex;
91   Объявляет — const FIntPoint MipDrawSize(FMath::Max(DrawSize.X >> MipIndex, 1), FMath::Max(DrawSize.Y >> MipIndex, 1));
93   Цикл — for (uint32 SliceIndex = 0; SliceIndex < DrawInfo.NumSlices; ++SliceIndex)
95     Объявляет — const int32 SourceSliceIndex = SliceIndex + DrawInfo.SourceSliceIndex;
96     Объявляет — const int32 DestSliceIndex = SliceIndex + DrawInfo.DestSliceIndex;
98     Объявляет — FRDGTextureSRVDesc SRVDesc = FRDGTextureSRVDesc::CreateForMipLevel(InSourceTexture, SourceMipIndex);
99     Записывает в SRVDesc.FirstArraySlice значение SourceSliceIndex
101     Объявляет — FTmvTextureYuvConverterPS::FParameters* PassParameters = InBuilder.AllocParameters<FTmvTextureYuvConverterPS::FParameters>();
103     Записывает в PassParameters->UVScaleAndOffset значение FVector4f(1.0f/MipDrawSize.X, 1.0f/MipDrawSize.Y, 0.0f, 0.0f)
104     Записывает в PassParameters->InTexture значение InBuilder.CreateSRV(SRVDesc)
105     Записывает в PassParameters->InTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
106     Записывает в PassParameters->ColorParams.AlphaScale значение 1.0f
107     Записывает в PassParameters->ColorParams.MipTint значение FLinearColor(1.0f, 1.0f, 1.0f, 0.0f)
109     Объявляет — const Color::FColorSpace& SourceCS = Color::FColorSpace::GetWorking();
110     Объявляет — Color::FColorSpace DestCS = Color::FColorSpace(InTargetMipInfo.ColorInfo.ColorSpace);
111     Объявляет — const float LinearPreScale = Color::GetReferenceWhiteLinearScale(InTargetMipInfo.ColorInfo.Encoding, InTargetMipInfo.ColorInfo.ReferenceWhiteOverride, Color::EReferenceWhiteDirection::Encode);
112     Если (SourceCS.Equals(DestCS) && LinearPreScale == 1.0f)
114       Записывает в PassParameters->ColorParams.bApplyColorTransform значение 0u
115       Записывает в PassParameters->ColorParams.ColorSpaceMatrix значение FMatrix44f::Identity
117     Иначе
119       Объявляет — Color::EChromaticAdaptationMethod Method = Color::DEFAULT_CHROMATIC_ADAPTATION_METHOD;
120       Объявляет — FMatrix44f ColorSpaceMatrix = SourceCS.Equals(DestCS) ? FMatrix44f::Identity : Color::Transpose<float>(Color::FColorSpaceTransform(SourceCS, DestCS, Method));
123       Записывает в PassParameters->ColorParams.ColorSpaceMatrix значение ColorSpaceMatrix * LinearPreScale
124       Записывает в PassParameters->ColorParams.bApplyColorTransform значение 1u
127     Записывает в PassParameters->ColorParams.EOTF значение static_cast<uint32>(InTargetMipInfo.ColorInfo.Encoding)
128     Записывает в PassParameters->ColorParams.bConvertYUV значение InTargetMipInfo.ColorModel == ETmvMediaFrameColorModel::YUV ? 1u : 0u
130     Объявляет — const int BitDepth = InTargetMipInfo.Planes.IsValidIndex(0) ? InTargetMipInfo.Planes[0].BitDepth : 16;
131     Объявляет — const ETmvMediaFrameComponentType ComponentType = InTargetMipInfo.Planes.IsValidIndex(0) ? InTargetMipInfo.Planes[0].Type : ETmvMediaFrameComponentType::Int;
133     Если (InTargetMipInfo.ColorInfo.YuvMatrix != ETmvMediaFrameColorMatrix::Identity)
135       Объявляет — const FMatrix YuvMatrix = FrameUtils::GetRgbToYuvMatrix(InTargetMipInfo.ColorInfo.YuvMatrix, InTargetMipInfo.ColorInfo.YuvMatrixRange);
136       Объявляет — const FVector YuvOffset = FrameUtils::GetYuvOffset(ComponentType, InTargetMipInfo.ColorInfo.YuvMatrixRange, BitDepth);
137       Записывает в PassParameters->ColorParams.YUVMatrix значение static_cast<FMatrix44f>( MediaShaders::CombineColorTransformAndOffset(YuvMatrix, YuvOffset))
140     Иначе
142       Записывает в PassParameters->ColorParams.YUVMatrix значение FMatrix44f::Identity
145     Объявляет — float DataScale = GetEncodeDataScale(ComponentType, BitDepth);
146     Записывает в PassParameters->DataScale значение FVector4f(DataScale, DataScale, DataScale, DataScale)
148     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(InDestTarget, LoadAction, DestMipIndex, DestSliceIndex)
150     Объявляет — const FIntRect ViewRect(DrawInfo.DestPosition, DrawInfo.DestPosition + DrawSize);
152     Вызывает FPixelShaderUtils::AddFullscreenPass( InBuilder, GlobalShaderMap, RDG_EVENT_NAME("ConvertMip ([%s, Mip: %d, Slice: %d] -> [%s, Mip: %d, Slice: %d])", InSourceTexture->Name, SourceMipIndex, SourceSliceIndex, InDestTarget->Name, DestMipIndex, DestSliceIndex), PixelShader, PassParameters, ViewRect )
```

<a id="sym-471520"></a>

## UE::TmvMedia::RDG_TEXTURE_ACCESS

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.cpp, строка 166 · function

```
FEnqueueCopyTexturePass, UE::TmvMedia::RDG_TEXTURE_ACCESS(Texture,ERHIAccess::CopySrc)
```

Границы Ctags · строки 166–185

```
171 Объявляет — FEnqueueCopyTexturePass* PassParameters = InBuilder.AllocParameters<FEnqueueCopyTexturePass>();
172 Записывает в PassParameters->Texture значение InSourceTexture
174 Объявляет — FTmvMediaTextureReadbackParams ReadbackParams;
175 Записывает в ReadbackParams.SourceMip значение InMipIndex
177 Вызывает InBuilder.AddPass( RDG_EVENT_NAME("EnqueueCopy(%s)", InSourceTexture->Name), PassParameters, ERDGPassFlags::Readback, [InReadback, InSourceTexture, ReadbackParams](FRDGAsyncTask, FRHICommandList& RHICmdList) { InReadback->EnqueueCopy(RHICmdList, InSourceTexture->GetRHI(), ReadbackParams); })
```

<a id="sym-471521"></a>

## UE::TmvMedia::RDG_TEXTURE_ACCESS::__anonca1cbc120102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.cpp, строка 182 · function

```
UE::TmvMedia::RDG_TEXTURE_ACCESS::__anonca1cbc120102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [InReadback, InSourceTexture, ReadbackParams]
183 Вызывает InReadback->EnqueueCopy(RHICmdList, InSourceTexture->GetRHI(), ReadbackParams)
```

<a id="sym-471522"></a>

## UE::TmvMedia::AddCopyTexturePass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.h, строка 19 · prototype

```
void UE::TmvMedia::AddCopyTexturePass(FRDGBuilder & InBuilder,FRDGTexture * InSourceTexture,FRDGTexture * InDestTarget)
```

[Разбор связанной реализации](symbols-0472.md#sym-471516)

Комментарий исходника

```
Add a texture copy pass from source to destination for all mips.
Can do basic format conversion with a simple "draw texture" pass.
```

<a id="sym-471523"></a>

## UE::TmvMedia::AddConvertTexturePass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.h, строка 24 · prototype

```
void UE::TmvMedia::AddConvertTexturePass(FRDGBuilder & InBuilder,FRDGTexture * InSourceTexture,FRDGTexture * InDestTarget,const FTmvMediaFrameMipInfo & InTargetMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471519)

Комментарий исходника

```
Add a texture conversion pass from source to destination.
```

<a id="sym-471524"></a>

## UE::TmvMedia::AddEnqueueCopyPass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaFrameRender.h, строка 29 · prototype

```
void UE::TmvMedia::AddEnqueueCopyPass(FRDGBuilder & InBuilder,FTmvMediaGpuTextureReadback * InReadback,FRDGTextureRef InSourceTexture,uint32 InMipIndex)
```

Комментарий исходника

```
Add a texture copy pass for readback in a staging cpu buffer.
```

<a id="sym-471525"></a>

## UE::TmvMedia::ToString

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 36 · function

```
FString UE::TmvMedia::ToString(const FTimespan & InTimespan)
```

AST · строки 36–42

```
41 Возвращает InTimespan.ToString(TEXT("%h:%m:%s.%t"))
```

<a id="sym-471526"></a>

## UE::TmvMedia::ToString

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 45 · function

```
FString UE::TmvMedia::ToString(const TRange<FTimespan>::BoundsType & InBounds)
```

AST · строки 45–53

```
48 Если (InBounds.IsClosed())
50   Возвращает ToString(InBounds.GetValue())
52 Возвращает TEXT("<open>")
```

<a id="sym-471527"></a>

## UE::TmvMedia::GetTimecodeStringFromMediaSource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 55 · function

```
FString UE::TmvMedia::GetTimecodeStringFromMediaSource(const UMediaPlayer * InMediaPlayer)
```

AST · строки 55–65

```
57 Если (UMediaPlaylist* Playlist = InMediaPlayer->GetPlaylist())
59   Если (const UMediaSource* MediaSource = Playlist->Get(InMediaPlayer->GetPlaylistIndex()))
61     Возвращает MediaSource->GetMediaOption(UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve(), FString())
64 Возвращает FString()
```

<a id="sym-471528"></a>

## UTmvMediaPlayerFrameProducer::UTmvMediaPlayerFrameProducer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 68 · function

```
UTmvMediaPlayerFrameProducer::UTmvMediaPlayerFrameProducer()
```

Выполняет присваивание bHasAsyncQueue из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в bHasAsyncQueue значение true
```

<a id="sym-471529"></a>

## UTmvMediaPlayerFrameProducer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 73 · function

```
bool UTmvMediaPlayerFrameProducer::Start(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 73–201

```
75 Если (!InParentJob)
77   Вызывает UE_LOGF(LogTmvMedia, Error, "UTmvMediaPlayerFrameProducer::Start: InParentJob is null.")
78   Возвращает false
81 Записывает в RequestedMaxProcessingFrames значение InParentJob->Settings.NumProducerThreads
82 Если (RequestedMaxProcessingFrames <= 0)
84   Записывает в RequestedMaxProcessingFrames значение 8
88 Записывает в RequestedMaxProcessingFrames значение FMath::Min(RequestedMaxProcessingFrames, FPlatformMisc::NumberOfCores())
93 Записывает в MaxProcessingFrames значение 1
94 Записывает в bConcurrencyLimitApplied значение false
97 Если (InParentJob->Settings.InputSource == ETmvMediaTranscodeInputSource::File)
99   Записывает в MediaSource значение UMediaSource::SpawnMediaSourceForString(InParentJob->Settings.GetAbsoluteInputPath(), this)
100   Если (MediaSource == nullptr)
102     Объявляет — const FText Message = FText::Format(LOCTEXT("FailedToCreateMediaSource", "Failed to create a media source from path \"{0}\""), FText::FromString(InParentJob->Settings.GetInputPath()));
105     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
106     Вызывает UE_LOGF(LogTmvMedia, Error, "MediaPlayerFrameProducer::Start: %ls.", *Message.ToString())
107     Возвращает false
110 Иначе
112   Записывает в MediaSource значение InParentJob->Settings.InputMediaSource.LoadSynchronous()
113   Если (MediaSource == nullptr)
115     Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidMediaSourceAsset", "Invalid Media Source Asset: \"{0}\""), FText::FromString(InParentJob->Settings.InputMediaSource.ToString()));
118     Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
119     Вызывает UE_LOGF(LogTmvMedia, Error, "MediaPlayerFrameProducer::Start: %ls.", *Message.ToString())
120     Возвращает false
125 Записывает в MediaPlayer значение NewObject<UMediaPlayer>(this, "MediaPlayer", RF_Transient)
126 Записывает в MediaPlayer->PlayOnOpen значение false
127 Вызывает MediaPlayer->SetLooping(false)
130 Вызывает MediaPlayer->OnMediaClosed.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaClosed)
131 Вызывает MediaPlayer->OnMediaOpened.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaOpened)
132 Вызывает MediaPlayer->OnMediaOpenFailed.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaOpenFailed)
133 Вызывает MediaPlayer->OnEndReached.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaEndReached)
134 Вызывает MediaPlayer->OnPlaybackResumed.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaResumed)
135 Вызывает MediaPlayer->OnPlaybackSuspended.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaSuspended)
136 Вызывает MediaPlayer->OnSeekCompleted.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaSeekCompleted)
137 Вызывает MediaPlayer->OnTracksChanged.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaTrackChanged)
138 Вызывает MediaPlayer->OnBufferingStart.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaBuffering)
139 Вызывает MediaPlayer->OnBufferingCompleted.AddDynamic(this, &UTmvMediaPlayerFrameProducer::OnMediaBufferingCompleted)
143 Вызывает MediaPlayer->OnMediaEvent().AddUObject(this, &UTmvMediaPlayerFrameProducer::HandleMediaPlayerEvent)
146 Записывает в MediaTexture значение NewObject<UMediaTexture>(this, "MediaTexture", RF_Transient)
147 Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
149 Записывает в MediaTexture->EnableGenMips значение InParentJob->Settings.bEnableMipMapping
150 Вызывает MediaTexture->UpdateResource()
152 Записывает в ProducerResource значение MakeShared<FTmvMediaPlayerFrameProducerResource>(InParentJob, MediaTexture)
155 Вызывает ENQUEUE_RENDER_COMMAND(InitProducerResource)([ProducerResourceWeak = ProducerResource.ToWeakPtr()](FRHICommandListImmediate& InRHICmdList) { if (TSharedPtr<FTmvMediaPlayerFrameProducerResource> ProducerResource = ProducerResourceWeak.Pin()) { ProducerResource->InitRHI(InRHICmdList); } })
164 Записывает в MediaStartTime значение CurrentTime = MediaFrameDuration = FTimespan::Zero()
165 Записывает в MediaPlaybackRange значение TRange<FTimespan>::Empty()
166 Записывает в MediaFrameRate значение FFrameRate(0, 0)
167 Записывает в PreviousRenderedSampleTime значение FTimespan::MinValue()
169 Объявляет — FMediaPlayerOptions Options;
170 Вызывает Options.SetAllAsOptional()
174 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::Environment(), MediaPlayerOptionValues::Environment_Preview())
177 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ParseTimecodeInfo(), FVariant())
179 Записывает в Options.PlayOnOpen значение EMediaPlayerOptionBooleanOverride::Disabled
180 Записывает в Options.Loop значение EMediaPlayerOptionBooleanOverride::Disabled
182 Записывает в Options.SeekTimeType значение EMediaPlayerOptionSeekTimeType::Ignored
184 Записывает в Options.Tracks.Audio значение -1
186 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheEnabled(), FVariant(true))
188 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead(), FVariant(0.0f))
189 Вызывает Options.InternalCustomOptions.Emplace(MediaPlayerOptionValues::ViewMediaTexture(), FVariant(FSoftObjectPath(MediaTexture).ToString()))
191 Записывает в CurrentState значение EState::Opening
192 Записывает в WatchdogTimeRemaining значение 10.0f
194 Если (!MediaPlayer->OpenSourceWithOptions(MediaSource, Options))
196   Вызывает Close(InParentJob)
197   Возвращает false
200 Возвращает Super::Start(InParentJob)
```

<a id="sym-471530"></a>

## UTmvMediaPlayerFrameProducer::Start::__anon0acba4830102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 156 · function

```
UTmvMediaPlayerFrameProducer::Start::__anon0acba4830102(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 156–161

```
155 Захват лямбды — [ProducerResourceWeak = ProducerResource.ToWeakPtr()]
157 Если (TSharedPtr<FTmvMediaPlayerFrameProducerResource> ProducerResource = ProducerResourceWeak.Pin())
159   Вызывает ProducerResource->InitRHI(InRHICmdList)
```

<a id="sym-471531"></a>

## UTmvMediaPlayerFrameProducer::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 203 · function

```
void UTmvMediaPlayerFrameProducer::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 203–207

```
205 Вызывает Super::RequestStop(InParentJob)
206 Вызывает Close(InParentJob)
```

<a id="sym-471532"></a>

## UTmvMediaPlayerFrameProducer::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 209 · function

```
void UTmvMediaPlayerFrameProducer::Tick(UTmvMediaTranscodeJob * InParentJob,const FTmvMediaTranscodeJobTime & InTime)
```

AST · строки 209–447

```
211 Объявляет — using namespace UE::TmvMedia;
213 Если (!InParentJob)
215   Вызывает UE_LOGF(LogTmvMedia, Error, "UTmvMediaPlayerFrameProducer::Tick: InParentJob is null. Stopping Stage.")
216   Вызывает RequestStop(InParentJob)
217   Завершает вызов без значения
220 Если (!MediaPlayer || !MediaTexture || !MediaSource)
223   Вызывает ensure(CurrentState == EState::Closed || CurrentState == EState::Errored)
224   Вызывает ensure(GetStageStatus() == ETmvMediaTranscodeStageStatus::Stopped)
225   Завершает вызов без значения
231 Объявляет — float DeltaTime = FMath::Min(InTime.DeltaTime, 0.1f);
234 Вызывает ENQUEUE_RENDER_COMMAND(ProcessPendingReadbackRequests)([ProducerResourceWeak = ProducerResource.ToWeakPtr(), InTime](FRHICommandListImmediate& InRHICmdList) { if (const TSharedPtr<FTmvMediaPlayerFrameProducerResource> ProducerResource = ProducerResourceWeak.Pin()) { ProducerResource->ProcessPendingReadbackRequests(InRHICmdList, InTime); } })
242 Выбор ветви — switch(CurrentState)
244   Ветка EState::Closed
245   Ветка EState::Errored
247     Выходит из ближайшего цикла или switch — break;
249   Ветка EState::Opening
252     Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
254       Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Timed out waiting for media to open.")
255       Записывает в CurrentState значение EState::TimedOut
257     Выходит из ближайшего цикла или switch — break;
259   Ветка EState::Open
262     Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
264       Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Timed out waiting for media to start rendering.")
265       Записывает в CurrentState значение EState::TimedOut
266       Завершает вызов без значения
269     Вызывает TryUpdateMediaInfo()
274     Если (ProducerResource)
276       Объявляет — const FTimespan RenderedFrameTime = ProducerResource->GetLastRenderedSampleTime();
278       Если (RenderedFrameTime != FTimespan::MinValue())
281         Записывает в MediaStartTime значение CurrentTime = RenderedFrameTime
282         Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Received First Frame %ls", *ToString(MediaStartTime))
286         Объявляет — const FTimespan RenderedFrameDuration = ProducerResource->GetLastRenderedSampleDuration();
289         Если (MediaFrameDuration != FTimespan::Zero() && MediaFrameDuration != RenderedFrameDuration)
291           Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Frame Producer: Frame duration mismatch: %ls (player) vs %ls (sample).", *ToString(MediaFrameDuration), *ToString(RenderedFrameDuration))
297         Объявляет — const FTimespan FrameDuration = (RenderedFrameDuration > FTimespan::Zero()) ? RenderedFrameDuration : MediaFrameDuration;
299         Если (FrameDuration <= FTimespan::Zero())
301           Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Can't safely block/advance player without a frame duration: %ls (player) vs %ls (sample).", *ToString(MediaFrameDuration), *ToString(RenderedFrameDuration))
304           Записывает в CurrentState значение EState::Failed
305           Завершает вызов без значения
309         Обновляет CurrentTime операцией += с FrameDuration
310         Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Initial SetBlockOnTimeRange [%ls, %ls) (target frame after first).", *ToString(CurrentTime), *ToString(CurrentTime + FrameDuration))
313         Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>(CurrentTime, CurrentTime + FrameDuration))
315         Вызывает MediaPlayer->Play()
316         Если (MediaPlayer->IsPreparing())
318           Записывает в CurrentState значение EState::Preparing
320         Иначе
322           Записывает в CurrentState значение EState::Playing
324         Записывает в WatchdogTimeRemaining значение 5.0f
327     Иначе
329       Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Render resource not available.")
330       Записывает в CurrentState значение EState::Failed
332     Выходит из ближайшего цикла или switch — break;
334   Ветка EState::Preparing
336     Если (MediaPlayer->IsPreparing())
338       Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
340         Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Timed out waiting for media to prepare.")
341         Записывает в CurrentState значение EState::TimedOut
342         Завершает вызов без значения
345     Иначе
347       Записывает в CurrentState значение EState::Playing
348       Записывает в WatchdogTimeRemaining значение 5.0f
349       Вызывает HandlePlaying(InParentJob, DeltaTime)
351     Выходит из ближайшего цикла или switch — break;
353   Ветка EState::Playing
355     Вызывает HandlePlaying(InParentJob, DeltaTime)
356     Выходит из ближайшего цикла или switch — break;
358   Ветка EState::MediaCompleted
368     Если (TryFailOnInsufficientMemory(InParentJob))
370       Завершает вызов без значения
373     Если ((WatchdogTimeRemaining -= DeltaTime) < 0.0f)
375       Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Timed out waiting for media to finish encoding.")
376       Записывает в CurrentState значение EState::TimedOut
379     Если (ProducerResource)
381       Объявляет — const int32 CurrentSubmittedCount = ProducerResource->GetSubmittedCount();
383       Объявляет — int32 RenderedFrameIndex = 0;
384       Объявляет — int32 TotalFrames = 0;
385       Объявляет — const FTimespan RenderedSampleTime = ProducerResource->GetLastRenderedSampleTime();
386       Если (RenderedSampleTime != FTimespan::MinValue())
388         Объявляет — const FTimespan RelativeTime = RenderedSampleTime - MediaStartTime;
389         Объявляет — const FFrameRate FrameRate = TimeUtils::GetOrComputeFrameRate(MediaFrameRate, ProducerResource->GetLastRenderedSampleDuration());
390         Если (FrameRate.IsValid() && !MediaPlaybackRange.IsEmpty())
392           Записывает в RenderedFrameIndex значение TimeUtils::RoundToFrameIndex(FrameRate, RelativeTime.GetTotalSeconds())
393           Объявляет — const FTimespan SequenceDuration = MediaPlaybackRange.Size<FTimespan>();
394           Записывает в TotalFrames значение TimeUtils::RoundToFrameIndex(FrameRate, SequenceDuration.GetTotalSeconds())
398       Если (CurrentSubmittedCount != LastSubmittedCount)
400         Записывает в LastSubmittedCount значение CurrentSubmittedCount
403         Вызывает UTmvMediaTranscodeJob::SafeUpdateProgress(InParentJob, FMath::Min(RenderedFrameIndex + 1, TotalFrames), TotalFrames)
406         Записывает в WatchdogTimeRemaining значение 10.0f
410       Вызывает ensure(CurrentSubmittedCount >= 0)
411       Если (CurrentSubmittedCount == 0)
413         Объявляет — int32 FramesProduced = RenderedFrameIndex + 1;
415         Если ((TotalFrames > 0) && (FramesProduced < TotalFrames))
417           Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Frame Producer: Completed SHORT. FramesProduced=%d TotalFrames=%d LastRendered=%ls.", FramesProduced, TotalFrames, *ToString(RenderedSampleTime))
421         Иначе
423           Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Completed. FramesProduced=%d TotalFrames=%d LastRendered=%ls.", FramesProduced, TotalFrames, *ToString(RenderedSampleTime))
428         Вызывает RequestStop(InParentJob)
431     Иначе
433       Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Render resource not available.")
434       Записывает в CurrentState значение EState::Failed
436     Выходит из ближайшего цикла или switch — break;
437   Ветка EState::TimedOut
438   Ветка EState::NotSupported
439   Ветка EState::Failed
442     Записывает в CurrentState значение EState::Errored
443     Вызывает RequestStop(InParentJob)
444     Завершает вызов без значения
```

<a id="sym-471533"></a>

## UTmvMediaPlayerFrameProducer::Tick::__anon0acba4830202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 235 · function

```
UTmvMediaPlayerFrameProducer::Tick::__anon0acba4830202(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 235–240

```
234 Захват лямбды — [ProducerResourceWeak = ProducerResource.ToWeakPtr(), InTime]
236 Если (const TSharedPtr<FTmvMediaPlayerFrameProducerResource> ProducerResource = ProducerResourceWeak.Pin())
238   Вызывает ProducerResource->ProcessPendingReadbackRequests(InRHICmdList, InTime)
```

<a id="sym-471534"></a>

## UTmvMediaPlayerFrameProducer::TryFailOnInsufficientMemory

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 449 · function

```
bool UTmvMediaPlayerFrameProducer::TryFailOnInsufficientMemory(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 449–476

```
454 Объявляет — UE::TmvMedia::FFrameMemoryBudget Budget;
455 Если (!ProducerResource.IsValid() || !ProducerResource->TryGetRefusedFrameBudget(Budget))
457   Возвращает false
460 Объявляет — const FText Message = FText::Format( LOCTEXT("InsufficientMemoryForFrame", "Not enough memory to transcode a single frame: one frame needs ~{0} MB, but only ~{1} MB of " "the ~{2} MB available can be budgeted for transcoding. Lower the source resolution, close " "other GPU applications, or transcode on a machine with more memory."), FText::AsNumber(Budget.BytesPerFrame >> 20), FText::AsNumber(Budget.BudgetedBytes >> 20), FText::AsNumber(Budget.Available >> 20));
468 Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
472 Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: %ls (%ls, fraction %.2f)", *Message.ToString(), *UE::TmvMedia::DescribeBudgetPools(Budget), Budget.Fraction)
474 Записывает в CurrentState значение EState::Failed
475 Возвращает true
```

<a id="sym-471535"></a>

## UTmvMediaPlayerFrameProducer::TryApplyMemoryAwareConcurrencyLimit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 478 · function

```
void UTmvMediaPlayerFrameProducer::TryApplyMemoryAwareConcurrencyLimit()
```

AST · строки 478–510

```
480 Если (bConcurrencyLimitApplied || !ProducerResource.IsValid())
482   Завершает вызов без значения
485 Если (!UE::TmvMedia::IsMemoryAwareConcurrencyEnabled())
487   Записывает в MaxProcessingFrames значение RequestedMaxProcessingFrames
488   Записывает в bConcurrencyLimitApplied значение true
489   Завершает вызов без значения
492 Объявляет — const uint64 StagingBytesPerFrame = ProducerResource->GetEstimatedFrameStagingBytes();
493 Если (StagingBytesPerFrame == 0)
495   Завершает вызов без значения
505 Объявляет — const UE::TmvMedia::FFrameMemoryBudget Budget = UE::TmvMedia::ComputeReadbackFrameBudget(StagingBytesPerFrame);
507 Записывает в MaxProcessingFrames значение UE::TmvMedia::ClampConcurrencyToBudget( Budget, RequestedMaxProcessingFrames, TEXT("Transcode Frame Producer"))
509 Записывает в bConcurrencyLimitApplied значение true
```

<a id="sym-471536"></a>

## UTmvMediaPlayerFrameProducer::HandlePlaying

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 512 · function

```
void UTmvMediaPlayerFrameProducer::HandlePlaying(UTmvMediaTranscodeJob * InParentJob,float InDeltaTime)
```

AST · строки 512–680

```
514 Объявляет — using namespace UE::TmvMedia;
516 Если (!ProducerResource)
518   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Render resource not available.")
519   Записывает в CurrentState значение EState::Failed
520   Завершает вызов без значения
523 Если (TryFailOnInsufficientMemory(InParentJob))
525   Завершает вызов без значения
530 Вызывает TryApplyMemoryAwareConcurrencyLimit()
533 Объявляет — const FTimespan RenderedSampleTime = ProducerResource->GetLastRenderedSampleTime();
535 Если ((WatchdogTimeRemaining -= InDeltaTime) < 0.0f)
537   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Timed out waiting for media to render the next frame.")
538   Записывает в CurrentState значение EState::TimedOut
539   Завершает вызов без значения
542 Если (RenderedSampleTime == FTimespan::MinValue())
544   Завершает вызов без значения
548 Если (RenderedSampleTime != PreviousRenderedSampleTime)
550   Записывает в WatchdogTimeRemaining значение 5.0f
553 Записывает в PreviousRenderedSampleTime значение RenderedSampleTime
555 Если (MediaFrameDuration == FTimespan::Zero())
558   Вызывает TryUpdateFrameDuration()
561   Если (MediaFrameDuration == FTimespan::Zero())
563     Вызывает UE_LOGF(LogTmvMedia, Error, "Unable to get a valid frame duration for \"%ls\". Transcoding will fail.", *MediaSource->GetUrl())
564     Вызывает UE_LOGF(LogTmvMedia, Error, "This is likely a variable frame rate media and is not supported.")
565     Записывает в CurrentState значение EState::NotSupported
566     Завершает вызов без значения
571 Объявляет — const FTimespan RenderedSampleDuration = ProducerResource->GetLastRenderedSampleDuration();
572 Объявляет — const FTimespan FrameDuration = (RenderedSampleDuration > FTimespan::Zero()) ? RenderedSampleDuration : MediaFrameDuration;
574 Если (FrameDuration <= FTimespan::Zero())
576   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Can't safely block/advance player without a frame duration: %ls (player) vs %ls (sample).", *ToString(MediaFrameDuration), *ToString(RenderedSampleDuration))
579   Записывает в CurrentState значение EState::Failed
580   Завершает вызов без значения
583 Объявляет — const FTimespan EndRenderedSampleTime = RenderedSampleTime + FrameDuration;
586 Если (EndRenderedSampleTime >= CurrentTime)
588   Объявляет — const FFrameRate FrameRate = TimeUtils::GetOrComputeFrameRate(MediaFrameRate, FrameDuration);
589   Объявляет — int32 RenderedFrameIndex = 0;
590   Объявляет — int32 TotalFrames = 0;
592   Если (FrameRate.IsValid())
594     Объявляет — const FTimespan RelativeFrameTime = RenderedSampleTime - MediaStartTime;
595     Записывает в RenderedFrameIndex значение TimeUtils::RoundToFrameIndex(FrameRate, RelativeFrameTime.GetTotalSeconds())
597     Если (!MediaPlaybackRange.IsEmpty())
599       Объявляет — const FTimespan SequenceDuration = MediaPlaybackRange.Size<FTimespan>();
600       Записывает в TotalFrames значение TimeUtils::RoundToFrameIndex(FrameRate, SequenceDuration.GetTotalSeconds())
605   Если (ProducerResource->GetSubmittedCount() < MaxProcessingFrames)
608     Вызывает UTmvMediaTranscodeJob::SafeUpdateProgress(InParentJob, FMath::Min(RenderedFrameIndex+1, TotalFrames), TotalFrames)
611     Записывает в CurrentTime значение RenderedSampleTime + FrameDuration
613     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Moving to next frame: Rendered Time:%ls (Index: %d) Rendered Duration:%ls", *ToString(RenderedSampleTime), RenderedFrameIndex, *ToString(FrameDuration))
616     Если (!MediaPlaybackRange.IsEmpty())
621       Объявляет — const FTimespan UpperBoundTolerance = FMath::Max(FrameDuration * 0.1, FTimespan(2));
622       Если (CurrentTime < MediaPlaybackRange.GetUpperBoundValue() - UpperBoundTolerance)
624         Объявляет — const TRange<FTimespan> NextBlockOnRange = TRange<FTimespan>(CurrentTime + FTimespan(1), CurrentTime + FrameDuration);
625         Вызывает MediaPlayer->SetBlockOnTimeRange(NextBlockOnRange)
627       Иначе
632         Объявляет — const int32 LastSubmittedSoFar = ProducerResource->GetSubmittedCount();
634         Если ((RenderedFrameIndex + 1) < TotalFrames)
636           Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Frame Producer: Media completed but only %d/%d frames rendered. NextTime=%ls Range=[%ls, %ls] Tolerance=%ls LastRendered=%ls Submitted=%d.", RenderedFrameIndex + 1, TotalFrames, *ToString(CurrentTime), *ToString(MediaPlaybackRange.GetLowerBound()), *ToString(MediaPlaybackRange.GetUpperBound()), *ToString(UpperBoundTolerance), *ToString(RenderedSampleTime), LastSubmittedSoFar)
645         Иначе
647           Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Media completed: NextTime=%ls Range=[%ls, %ls] Tolerance=%ls LastRendered=%ls RenderedFrame=%d/%d Submitted=%d.", *ToString(CurrentTime), *ToString(MediaPlaybackRange.GetLowerBound()), *ToString(MediaPlaybackRange.GetUpperBound()), *ToString(UpperBoundTolerance), *ToString(RenderedSampleTime), RenderedFrameIndex + 1, TotalFrames, LastSubmittedSoFar)
658         Записывает в CurrentState значение EState::MediaCompleted
659         Записывает в WatchdogTimeRemaining значение 10.0f
660         Записывает в LastSubmittedCount значение LastSubmittedSoFar
662         Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>::Empty())
666   Иначе
670     Записывает в WatchdogTimeRemaining значение 5.0f
672     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: WAITING  Player Time: %ls Rendered Time: %ls Playback Range: [%ls, %ls] Frame: %d", *ToString(CurrentTime), *ToString(RenderedSampleTime), *ToString(MediaPlaybackRange.GetLowerBound()), *ToString(MediaPlaybackRange.GetUpperBound()), RenderedFrameIndex)
```

<a id="sym-471537"></a>

## UTmvMediaPlayerFrameProducer::Close

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 682 · function

```
void UTmvMediaPlayerFrameProducer::Close(const UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 682–719

```
684 Если (ProducerResource)
687   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseProducerResource)([ProducerResource = MoveTemp(ProducerResource)](FRHICommandListImmediate& InRHICmdList) { ProducerResource->ReleaseRHI(); })
693 Если (MediaTexture)
695   Вызывает MediaTexture->SetMediaPlayer(nullptr)
696   Записывает в MediaTexture значение nullptr
699 Если (MediaPlayer)
701   Вызывает MediaPlayer->OnMediaClosed.RemoveAll(this)
702   Вызывает MediaPlayer->OnMediaOpened.RemoveAll(this)
703   Вызывает MediaPlayer->OnMediaOpenFailed.RemoveAll(this)
704   Вызывает MediaPlayer->OnEndReached.RemoveAll(this)
705   Вызывает MediaPlayer->OnPlaybackResumed.RemoveAll(this)
706   Вызывает MediaPlayer->OnPlaybackSuspended.RemoveAll(this)
707   Вызывает MediaPlayer->OnSeekCompleted.RemoveAll(this)
708   Вызывает MediaPlayer->OnTracksChanged.RemoveAll(this)
709   Вызывает MediaPlayer->OnBufferingStart.RemoveAll(this)
710   Вызывает MediaPlayer->OnBufferingCompleted.RemoveAll(this)
711   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
713   Вызывает MediaPlayer->Close()
714   Записывает в MediaPlayer значение nullptr
717 Записывает в CurrentState значение EState::Closed
718 Записывает в WatchdogTimeRemaining значение 0.0f
```

<a id="sym-471538"></a>

## UTmvMediaPlayerFrameProducer::Close::__anon0acba4830302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 688 · function

```
UTmvMediaPlayerFrameProducer::Close::__anon0acba4830302(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — [ProducerResource = MoveTemp(ProducerResource)]
689 Вызывает ProducerResource->ReleaseRHI()
```

<a id="sym-471539"></a>

## UTmvMediaPlayerFrameProducer::TryUpdateMediaInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 721 · function

```
void UTmvMediaPlayerFrameProducer::TryUpdateMediaInfo()
```

AST · строки 721–732

```
723 Если (MediaPlaybackRange.IsEmpty())
725   Вызывает TryUpdatePlaybackRange()
728 Если (MediaFrameDuration == FTimespan::Zero())
730   Вызывает TryUpdateFrameDuration()
```

<a id="sym-471540"></a>

## UTmvMediaPlayerFrameProducer::TryUpdatePlaybackRange

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 734 · function

```
void UTmvMediaPlayerFrameProducer::TryUpdatePlaybackRange()
```

AST · строки 734–812

```
736 Объявляет — using namespace UE::TmvMedia;
739 Объявляет — const FTimespan MediaDuration = MediaPlayer->GetDuration();
740 Если (MediaDuration > FTimespan::Zero() && MediaDuration < FTimespan::MaxValue())
742   Объявляет — const int32 SelectedTrack = MediaPlayer->GetSelectedTrack(EMediaPlayerTrack::Video);
743   Объявляет — const TOptional<FTimespan> TrackDuration = MediaPlayer->GetTrackDuration(EMediaPlayerTrack::Video, SelectedTrack);
746   Если (TrackDuration.IsSet())
748     Записывает в MediaPlaybackRange значение TRange<FTimespan>(FTimespan::Zero(), TrackDuration.GetValue())
750   Иначе
753     Записывает в MediaPlaybackRange значение MediaPlayer->GetPlaybackTimeRange(EMediaTimeRangeType::Absolute)
756     Если (MediaPlaybackRange.IsEmpty() || !MediaPlaybackRange.HasLowerBound() || !MediaPlaybackRange.HasUpperBound())
759       Записывает в MediaPlaybackRange значение TRange<FTimespan>(FTimespan::Zero(), MediaDuration)
763   Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Media Playback Range [%ls, %ls].", *ToString(MediaPlaybackRange.GetLowerBound()), *ToString(MediaPlaybackRange.GetUpperBound()))
767   Если (MediaPlayer->GetNumTracks(EMediaPlayerTrack::Video) <= 0 || MediaPlayer->GetTrackFormat(EMediaPlayerTrack::Video, 0) < 0)
769     Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Media has no video track.")
770     Записывает в CurrentState значение EState::NotSupported
774   Объявляет — FTmvMediaFrameProducerTrackInfo LocalVideoTrackInfo = GetVideoTrackInfo();
775   Записывает в LocalVideoTrackInfo.Duration значение MediaPlaybackRange.Size<FTimespan>()
776   Вызывает SetVideoTrackInfo(LocalVideoTrackInfo)
779   Объявляет — const FVariant Value = MediaPlayer->GetMediaInfo(UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve());
780   Объявляет — const FString TimecodeString = (Value.IsEmpty() || Value.GetType() != EVariantTypes::String) ? UE::TmvMedia::GetTimecodeStringFromMediaSource(MediaPlayer.Get()) : Value.GetValue<FString>();
783   Если (!TimecodeString.IsEmpty())
785     Объявляет — const TOptional<FTimecode> Timecode = FTimecode::ParseTimecode(*TimecodeString);
786     Если (Timecode.IsSet())
788       Вызывает SetStartTimecode(Timecode.GetValue())
791       Объявляет — const FVariant TimecodeRate = MediaPlayer->GetMediaInfo(UMediaPlayer::MediaInfoNameStartTimecodeFrameRate.Resolve());
792       Если (!TimecodeRate.IsEmpty() && TimecodeRate.GetType() == EVariantTypes::String)
794         Объявляет — FFrameRate Result;
795         Объявляет — const FString TimecodeRateString = TimecodeRate.GetValue<FString>();
796         Если (TryParseString(Result, *TimecodeRateString))
798           Вызывает SetStartTimecodeRate(Result)
800         Иначе
802           Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Producer: failed to parse time code rate \"%ls\" from player.", *TimecodeRateString )
806     Иначе
808       Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Producer: failed to parse time code \"%ls\" from player.", *TimecodeString )
```

<a id="sym-471541"></a>

## UTmvMediaPlayerFrameProducer::TryUpdateFrameDuration

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 814 · function

```
void UTmvMediaPlayerFrameProducer::TryUpdateFrameDuration()
```

AST · строки 814–841

```
818 Объявляет — const float FrameRate = MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE);
819 Если (FrameRate > 0.0f)
821   Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Media Frame Rate is %f.", FrameRate)
822   Записывает в MediaFrameDuration значение FTimespan::FromSeconds(1.0f / FrameRate)
823   Записывает в MediaFrameRate значение UE::TmvMedia::TimeUtils::GetFrameRate(FrameRate)
826   Вызывает ENQUEUE_RENDER_COMMAND(SetMediaFrameRate)([ProducerResourceWeak = ProducerResource.ToWeakPtr(), FrameRate = MediaFrameRate](FRHICommandListImmediate& InRHICmdList) { if (const TSharedPtr<FTmvMediaPlayerFrameProducerResource> ProducerResource = ProducerResourceWeak.Pin()) { ProducerResource->SetMediaFrameRate_RenderThread(FrameRate); } })
836   Объявляет — FTmvMediaFrameProducerTrackInfo LocalVideoTrackInfo = GetVideoTrackInfo();
837   Записывает в LocalVideoTrackInfo.FrameRate значение MediaFrameRate
838   Вызывает SetVideoTrackInfo(LocalVideoTrackInfo)
```

<a id="sym-471542"></a>

## UTmvMediaPlayerFrameProducer::TryUpdateFrameDuration::__anon0acba4830402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 827 · function

```
UTmvMediaPlayerFrameProducer::TryUpdateFrameDuration::__anon0acba4830402(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 827–832

```
826 Захват лямбды — [ProducerResourceWeak = ProducerResource.ToWeakPtr(), FrameRate = MediaFrameRate]
828 Если (const TSharedPtr<FTmvMediaPlayerFrameProducerResource> ProducerResource = ProducerResourceWeak.Pin())
830   Вызывает ProducerResource->SetMediaFrameRate_RenderThread(FrameRate)
```

<a id="sym-471543"></a>

## UTmvMediaPlayerFrameProducer::OnMediaClosed

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 843 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaClosed()
```

Передаёт управление UE_LOGF с аргументами LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Closed". Сам вызов записан как отдельная инструкция.

AST · строки 843–846

```
845 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Closed")
```

<a id="sym-471544"></a>

## UTmvMediaPlayerFrameProducer::OnMediaOpened

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 848 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaOpened(FString InUrl)
```

AST · строки 848–858

```
850 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media \"%ls\" Opened", *InUrl)
853 Записывает в WatchdogTimeRemaining значение 5.0f
854 Записывает в CurrentState значение EState::Open
855 Вызывает MediaPlayer->SetRate(0.0f)
857 Вызывает TryUpdateMediaInfo()
```

<a id="sym-471545"></a>

## UTmvMediaPlayerFrameProducer::OnMediaOpenFailed

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 860 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaOpenFailed(FString InUrl)
```

AST · строки 860–864

```
862 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media \"%ls\" Opened Failed", *InUrl)
863 Записывает в CurrentState значение EState::Failed
```

<a id="sym-471546"></a>

## UTmvMediaPlayerFrameProducer::OnMediaEndReached

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 866 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaEndReached()
```

AST · строки 866–879

```
868 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media End Reached")
871 Если (MediaPlaybackRange.IsEmpty())
873   Записывает в CurrentState значение EState::MediaCompleted
874   Записывает в WatchdogTimeRemaining значение 10.0f
877   Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>::Empty())
```

<a id="sym-471547"></a>

## UTmvMediaPlayerFrameProducer::OnMediaResumed

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 881 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaResumed()
```

Передаёт управление UE_LOGF с аргументами LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Resumed". Сам вызов записан как отдельная инструкция.

AST · строки 881–884

```
883 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Resumed")
```

<a id="sym-471548"></a>

## UTmvMediaPlayerFrameProducer::OnMediaSuspended

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 886 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaSuspended()
```

Передаёт управление UE_LOGF с аргументами LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Suspended". Сам вызов записан как отдельная инструкция.

AST · строки 886–889

```
888 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Suspended")
```

<a id="sym-471549"></a>

## UTmvMediaPlayerFrameProducer::OnMediaSeekCompleted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 891 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaSeekCompleted()
```

Передаёт управление UE_LOGF с аргументами LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Seek Completed". Сам вызов записан как отдельная инструкция.

AST · строки 891–894

```
893 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Seek Completed")
```

<a id="sym-471550"></a>

## UTmvMediaPlayerFrameProducer::OnMediaTrackChanged

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 896 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaTrackChanged()
```

AST · строки 896–900

```
898 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Track Changed")
899 Вызывает TryUpdateMediaInfo()
```

<a id="sym-471551"></a>

## UTmvMediaPlayerFrameProducer::OnMediaBuffering

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 902 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaBuffering()
```

Передаёт управление UE_LOGF с аргументами LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Buffering". Сам вызов записан как отдельная инструкция.

AST · строки 902–905

```
904 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Buffering")
```

<a id="sym-471552"></a>

## UTmvMediaPlayerFrameProducer::OnMediaBufferingCompleted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 907 · function

```
void UTmvMediaPlayerFrameProducer::OnMediaBufferingCompleted()
```

Передаёт управление UE_LOGF с аргументами LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Buffering Completed". Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает UE_LOGF(LogTmvMedia, Verbose, "MediaPlayerFrameProducer Media Buffering Completed")
```

<a id="sym-471553"></a>

## UTmvMediaPlayerFrameProducer::HandleMediaPlayerEvent

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducer.cpp, строка 912 · function

```
void UTmvMediaPlayerFrameProducer::HandleMediaPlayerEvent(EMediaEvent Event)
```

AST · строки 912–954

```
914 Если (Event != EMediaEvent::MediaOpened || MediaPlayer == nullptr)
916   Завершает вызов без значения
919 Если (!MediaPlayer->SupportsSeeking())
921   Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Media does not support seeking; skipping seek-on-open.")
922   Завершает вызов без значения
926 Вызывает TryUpdateMediaInfo()
929 Объявляет — const FTimespan StartTime = MediaPlaybackRange.IsEmpty() ? FTimespan::Zero() : MediaPlaybackRange.GetLowerBoundValue();
939 Объявляет — const FTimespan BlockOnDuration = (MediaFrameDuration > FTimespan::Zero()) ? MediaFrameDuration : FTimespan::FromMilliseconds(1);
943 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: HandleMediaPlayerEvent(MediaOpened) -> SetRate(0) + SetBlockOnTimeRange [%ls, %ls) + Seek(%ls).", *UE::TmvMedia::ToString(StartTime), *UE::TmvMedia::ToString(StartTime + BlockOnDuration), *UE::TmvMedia::ToString(StartTime))
951 Вызывает MediaPlayer->SetRate(0.0f)
952 Вызывает MediaPlayer->SetBlockOnTimeRange(TRange<FTimespan>(StartTime, StartTime + BlockOnDuration))
953 Вызывает MediaPlayer->Seek(StartTime)
```

<a id="sym-471554"></a>

## UE::TmvMedia::ComputeReadbackFrameBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 52 · function

```
FFrameMemoryBudget UE::TmvMedia::ComputeReadbackFrameBudget(uint64 InStagingBytesPerFrame)
```

AST · строки 52–65

```
54 Объявляет — FFrameMemoryCost Cost;
61 Записывает в Cost.GpuSharedBytes значение InStagingBytesPerFrame
62 Записывает в Cost.HostBytes значение (uint64)(InStagingBytesPerFrame * (double)FMath::Max(1.0f, GTmvTranscodeMediaPlayerHostBytesPerFrameScale))
64 Возвращает ComputeFrameMemoryBudget(Cost, GTmvTranscodeMediaPlayerMemoryBudgetFraction)
```

<a id="sym-471555"></a>

## UE::TmvMedia::CalcNumBitsPerChannel

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 71 · function

```
uint8 UE::TmvMedia::CalcNumBitsPerChannel(const FPixelFormatInfo & InPixelFormatInfo)
```

AST · строки 71–86

```
73 Если (InPixelFormatInfo.NumComponents == 0)
75   Возвращает 0
78 Объявляет — const int32 PixelsPerBlock = InPixelFormatInfo.BlockSizeX * InPixelFormatInfo.BlockSizeY * InPixelFormatInfo.BlockSizeZ;
79 Если (PixelsPerBlock == 0)
81   Возвращает 0
85 Возвращает 8 * InPixelFormatInfo.BlockBytes / (PixelsPerBlock * InPixelFormatInfo.NumComponents)
```

<a id="sym-471556"></a>

## UE::TmvMedia::PopulateMipInfoFromTexture

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 88 · function

```
void UE::TmvMedia::PopulateMipInfoFromTexture(int32 InWidth,int32 InHeight,EPixelFormat InPixelFormat,int32 InMipLevel,FTmvMediaFrameMipInfo & OutMipInfo)
```

AST · строки 88–118

```
90 Записывает в OutMipInfo.MipLevel значение InMipLevel
91 Записывает в OutMipInfo.Width значение InWidth
92 Записывает в OutMipInfo.Height значение InHeight
93 Объявляет — const FPixelFormatInfo& PixelFormatInfo = GPixelFormats[InPixelFormat];
94 Записывает в OutMipInfo.NumComponents значение PixelFormatInfo.NumComponents
95 Записывает в OutMipInfo.ColorModel значение ETmvMediaFrameColorModel::RGB
97 Записывает в OutMipInfo.ColorInfo.ColorSpace значение Color::EColorSpace::None
98 Записывает в OutMipInfo.ColorInfo.Encoding значение IsFloatFormat(InPixelFormat) ? Color::EEncoding::Linear : Color::EEncoding::sRGB
99 Записывает в OutMipInfo.ColorInfo.YuvMatrix значение ETmvMediaFrameColorMatrix::Identity
100 Записывает в OutMipInfo.ColorInfo.YuvMatrixRange значение ETmvMediaFrameColorMatrixRange::Full
101 Записывает в OutMipInfo.TileWidth значение OutMipInfo.Width
102 Записывает в OutMipInfo.TileHeight значение OutMipInfo.Height
103 Записывает в OutMipInfo.NumTiles значение FIntPoint(1,1)
105 Вызывает OutMipInfo.Planes.SetNumUninitialized(1)
107 Объявляет — FTmvMediaFramePlaneInfo& PlaneInfo = OutMipInfo.Planes[0];
109 Записывает в PlaneInfo.NumComponents значение PixelFormatInfo.NumComponents
110 Записывает в PlaneInfo.BitDepth значение CalcNumBitsPerChannel(PixelFormatInfo)
111 Записывает в PlaneInfo.Type значение IsFloatFormat(InPixelFormat) ? ETmvMediaFrameComponentType::Float : ETmvMediaFrameComponentType::Int
112 Записывает в PlaneInfo.Width значение InWidth
113 Записывает в PlaneInfo.Height значение InHeight
114 Записывает в PlaneInfo.Stride значение PixelFormatInfo.Get2DImageSizeInBytes(InWidth, 1)
115 Записывает в PlaneInfo.NumLines значение InHeight
116 Записывает в PlaneInfo.ComponentLayout значение ETmvMediaFrameComponentLayout::Packed
117 Записывает в PlaneInfo.WidthRatio значение PlaneInfo.HeightRatio = 1
```

<a id="sym-471557"></a>

## UE::TmvMedia::PopulateMipInfoFromTexture

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 120 · function

```
void UE::TmvMedia::PopulateMipInfoFromTexture(const FRHITexture * InTexture,int32 InMipLevel,FTmvMediaFrameMipInfo & OutMipInfo)
```

AST · строки 120–123

```
122 Вызывает PopulateMipInfoFromTexture(InTexture->GetSizeX(), InTexture->GetSizeY(), InTexture->GetFormat(), InMipLevel, OutMipInfo)
```

<a id="sym-471558"></a>

## UE::TmvMedia::PopulateMipInfoFromTexture

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 125 · function

```
void UE::TmvMedia::PopulateMipInfoFromTexture(const FRDGTexture * InTexture,int32 InMipLevel,FTmvMediaFrameMipInfo & OutMipInfo)
```

AST · строки 125–128

```
127 Вызывает PopulateMipInfoFromTexture(InTexture->Desc.GetSize().X, InTexture->Desc.GetSize().Y, InTexture->Desc.Format, InMipLevel, OutMipInfo)
```

<a id="sym-471559"></a>

## UE::TmvMedia::FFrameReadbackRequest::Init

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 138 · function

```
void UE::TmvMedia::FFrameReadbackRequest::Init(const FRDGTexture * InReadbackRdg,const FTmvMediaFrameTimeInfo & InTimeInfo)
```

AST · строки 138–158

```
141 Записывает в Format значение InReadbackRdg->Desc.Format
142 Записывает в TimeInfo значение InTimeInfo
145 Вызывает PopulateMipInfoFromTexture(InReadbackRdg, 0, MipInfo)
148 Объявляет — const int32 NumMips = InReadbackRdg->Desc.NumMips;
149 Если (Readbacks.Num() != NumMips)
151   Вызывает Readbacks.Reset()
152   Вызывает Readbacks.Reserve(NumMips)
153   Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
155     Вызывает Readbacks.Add(MakeUnique<FTmvMediaGpuTextureReadback>(TEXT("MediaTextureReadback")))
```

<a id="sym-471560"></a>

## UE::TmvMedia::FFrameReadbackRequest::IsReady

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 160 · function

```
bool UE::TmvMedia::FFrameReadbackRequest::IsReady() const
```

AST · строки 160–171

```
163 Перебор — for (const TUniquePtr<FTmvMediaGpuTextureReadback>& Readback : Readbacks)
165   Если (!Readback->IsReady())
167     Возвращает false
170 Возвращает true
```

<a id="sym-471561"></a>

## UE::TmvMedia::FFrameReadbackRequest::~FFrameReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 173 · prototype

```
UE::TmvMedia::FFrameReadbackRequest::~FFrameReadbackRequest()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471562"></a>

## UE::TmvMedia::SubmitReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 188 · function

```
void UE::TmvMedia::SubmitReadbackRequest(FRDGBuilder & InBuilder,FRDGTexture * InReadbackRdg,const FTmvMediaFrameTimeInfo & InTimeInfo,const TSharedPtr<FFrameReadbackRequest> & InReadbackRequest)
```

AST · строки 188–203

```
194 Объявляет — const int32 NumMips = InReadbackRdg->Desc.NumMips;
197 Вызывает InReadbackRequest->Init(InReadbackRdg, InTimeInfo)
199 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
201   Вызывает TmvMedia::AddEnqueueCopyPass(InBuilder, InReadbackRequest->Readbacks[MipIndex].Get(), InReadbackRdg, MipIndex)
```

<a id="sym-471563"></a>

## UE::TmvMedia::ProcessReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 205 · function

```
TUniquePtr<FTmvMediaFrameMips> UE::TmvMedia::ProcessReadbackRequest(const TSharedPtr<FFrameReadbackRequest> & InReadbackRequest)
```

AST · строки 205–286

```
207 Объявляет — TUniquePtr<FTmvMediaFrameMips> FrameMips = MakeUnique<FTmvMediaFrameMips>();
208 Записывает в FrameMips->TimeInfo значение InReadbackRequest->TimeInfo
211 Объявляет — int32 MipWidth = InReadbackRequest->MipInfo.Width;
212 Объявляет — int32 MipHeight = InReadbackRequest->MipInfo.Height;
214 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadGpuTextureMipsV2::CopyMips)
215 Цикл — for (int32 MipIndex = 0; MipIndex < InReadbackRequest->Readbacks.Num(); ++MipIndex)
217   Объявляет — FTmvMediaGpuTextureReadback* Readback = InReadbackRequest->Readbacks[MipIndex].Get();
218   Если (!Readback)
220     Возвращает nullptr
223   Объявляет — int32 RowPitchInPixels;
224   Объявляет — int32 BufferHeight;
225   Объявляет — const uint8* LockedData = (const uint8*)Readback->Lock(RowPitchInPixels, &BufferHeight);
227   Если (!LockedData)
229     Вызывает UE_LOGF(LogTmvMedia, Error, "Readback failed and returned null locked data")
230     Возвращает nullptr
233   Если (RowPitchInPixels == 0 || BufferHeight == 0)
235     Вызывает UE_LOGF(LogTmvMedia, Error, "Readback failed and returned data with zero pitch/buffer height")
236     Возвращает nullptr
240   Объявляет — TSharedPtr<FTmvMediaFrameMipMemoryBuffer> MipBuffer = MakeShared<FTmvMediaFrameMipMemoryBuffer>();
241   Объявляет — FTmvMediaFrameMipInfo MipBufferInfo = InReadbackRequest->MipInfo;
244   Записывает в MipBufferInfo.MipLevel значение MipIndex
245   Записывает в MipBufferInfo.Width значение MipBufferInfo.TileWidth = MipWidth
246   Записывает в MipBufferInfo.Height значение MipBufferInfo.TileHeight = MipHeight
247   Записывает в MipBufferInfo.Planes[0].Width значение MipWidth
248   Записывает в MipBufferInfo.Planes[0].Stride значение GPixelFormats[InReadbackRequest->Format].Get2DImageSizeInBytes(MipWidth, 1)
249   Записывает в MipBufferInfo.Planes[0].Height значение MipBufferInfo.Planes[0].NumLines = MipHeight
251   Если (MipBuffer->RequestAllocation(MipBufferInfo))
253     Объявляет — const SIZE_T ImageSizeInBytes = GPixelFormats[InReadbackRequest->Format].Get2DImageSizeInBytes(MipWidth, MipHeight);
255     Если (RowPitchInPixels == MipWidth && BufferHeight >= MipHeight)
257       Вызывает FMemory::Memcpy(MipBuffer->GetPlaneBufferForComponent(0), LockedData, ImageSizeInBytes)
259     Иначе
261       Объявляет — const SIZE_T SrcPitch = GPixelFormats[InReadbackRequest->Format].Get2DImageSizeInBytes(RowPitchInPixels, 1);
262       Объявляет — const SIZE_T DstPitch = MipBufferInfo.Planes[0].Stride;
263       Объявляет — const int32 HeightToCopy = FMath::Min(BufferHeight, MipHeight);
264       Объявляет — const int32 RowSizeToCopy = FMath::Min(SrcPitch, DstPitch);
265       Цикл — for (int32 RowIndex = 0; RowIndex < HeightToCopy; ++RowIndex)
267         Объявляет — const uint8* SrcRow = LockedData + RowIndex * SrcPitch;
268         Объявляет — uint8* DstRow = static_cast<uint8*>(MipBuffer->GetPlaneBufferForComponent(0)) + RowIndex * DstPitch;
269         Вызывает FMemory::Memcpy(DstRow, SrcRow, RowSizeToCopy)
272     Вызывает FrameMips->MipBuffers.Add(MipBuffer)
274   Иначе
276     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to allocate mip buffer %d (%dx%d)", MipIndex, MipWidth, MipHeight)
279   Вызывает Readback->Unlock()
281   Записывает в MipWidth значение FMath::Max(MipWidth/2, 1)
282   Записывает в MipHeight значение FMath::Max(MipHeight/2, 1)
285 Возвращает FrameMips
```

<a id="sym-471564"></a>

## FTmvMediaPlayerFrameProducerResource::FTmvMediaPlayerFrameProducerResource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 289 · function

```
FTmvMediaPlayerFrameProducerResource::FTmvMediaPlayerFrameProducerResource(UTmvMediaTranscodeJob * InParentJob,UMediaTexture * InMediaTexture)
```

AST · строки 289–295

```
290 Инициализирует — : ParentJob_RenderThread(InParentJob) , MediaTexture_RenderThread(InMediaTexture) , MediaFrameRate_RenderThread(0, 0)
294 Записывает в LastRenderedSampleTime значение FirstRenderedSampleTime = FTimespan::MinValue()
```

<a id="sym-471565"></a>

## FTmvMediaPlayerFrameProducerResource::~FTmvMediaPlayerFrameProducerResource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 297 · prototype

```
FTmvMediaPlayerFrameProducerResource::~FTmvMediaPlayerFrameProducerResource()
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471566"></a>

## FTmvMediaPlayerFrameProducerResource::InitRHI

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 299 · function

```
void FTmvMediaPlayerFrameProducerResource::InitRHI(FRHICommandListImmediate & InRHICmdList)
```

Передаёт управление FMediaDelegates::OnSampleRendered_RenderThread.AddSP с аргументами this, &FTmvMediaPlayerFrameProducerResource::OnMediaTextureRendered_RenderThread. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает FMediaDelegates::OnSampleRendered_RenderThread.AddSP(this, &FTmvMediaPlayerFrameProducerResource::OnMediaTextureRendered_RenderThread)
```

<a id="sym-471567"></a>

## FTmvMediaPlayerFrameProducerResource::ReleaseRHI

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 304 · function

```
void FTmvMediaPlayerFrameProducerResource::ReleaseRHI()
```

AST · строки 304–308

```
306 Вызывает FMediaDelegates::OnSampleRendered_RenderThread.RemoveAll(this)
307 Вызывает RenderTargetRhi.SafeRelease()
```

<a id="sym-471568"></a>

## FTmvMediaPlayerFrameProducerResource::ReleaseReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 310 · function

```
void FTmvMediaPlayerFrameProducerResource::ReleaseReadbackRequest(TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> && InReadbackRequest)
```

AST · строки 310–323

```
312 Объявляет — FScopeLock lock(&AvailableRequestsLock);
315 Если (AvailableRequests.Num() < 32)
317   Вызывает AvailableRequests.Add(MoveTemp(InReadbackRequest))
319 Иначе
321   Вызывает UE_LOGF(LogTmvMedia, Warning, "More than 32 requests where created, discarding excess. (Request throttling has failed)")
```

<a id="sym-471569"></a>

## FTmvMediaPlayerFrameProducerResource::AcquireReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 325 · function

```
TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> FTmvMediaPlayerFrameProducerResource::AcquireReadbackRequest()
```

AST · строки 325–329

```
327 Объявляет — FScopeLock lock(&AvailableRequestsLock);
328 Возвращает AvailableRequests.IsEmpty() ? MakeShared<UE::TmvMedia::FFrameReadbackRequest>() : AvailableRequests.Pop(EAllowShrinking::No)
```

<a id="sym-471570"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessPendingReadbackRequests

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 331 · function

```
void FTmvMediaPlayerFrameProducerResource::ProcessPendingReadbackRequests(FRHICommandListImmediate & InRHICmdList,const FTmvMediaTranscodeJobTime & InTime)
```

AST · строки 331–343

```
333 Объявляет — using namespace UE::TmvMedia;
334 Перебор — for (TSharedPtr<FFrameReadbackRequest>& PendingRequest : PendingRequests)
336   Если (PendingRequest->IsReady())
338     Вызывает ProcessAndDispatch(MoveTemp(PendingRequest))
342 Вызывает PendingRequests.RemoveAll([](const TSharedPtr<FFrameReadbackRequest>& InRequest) { return !InRequest.IsValid(); })
```

<a id="sym-471571"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessPendingReadbackRequests::__anonae25ed6b0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 342 · function

```
FTmvMediaPlayerFrameProducerResource::ProcessPendingReadbackRequests::__anonae25ed6b0102(const TSharedPtr<FFrameReadbackRequest>& InRequest)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — []
342 Возвращает !InRequest.IsValid()
```

<a id="sym-471572"></a>

## FTmvMediaPlayerFrameProducerResource::GetMediaTextureResource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 345 · function

```
const FTextureResource * FTmvMediaPlayerFrameProducerResource::GetMediaTextureResource() const
```

AST · строки 345–352

```
347 Если (UMediaTexture* MediaTexture = MediaTexture_RenderThread.Get())
349   Возвращает MediaTexture->GetResource()
351 Возвращает nullptr
```

<a id="sym-471573"></a>

## FTmvMediaPlayerFrameProducerResource::CreateRenderTarget_RenderThread

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 355 · function

```
void FTmvMediaPlayerFrameProducerResource::CreateRenderTarget_RenderThread(FRHICommandListImmediate & InRHICmdList,const FRHITextureDesc & InRenderTargetDesc)
```

AST · строки 355–370

```
357 Объявляет — const static FLazyName ClassName(TEXT("UTmvMediaPlayerFrameProducer"));
359 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("MediaPlayerFrameProducerOutput"), InRenderTargetDesc.GetSize().X, InRenderTargetDesc.GetSize().Y, InRenderTargetDesc.Format) .SetNumMips(InRenderTargetDesc.NumMips) .SetClearValue(InRenderTargetDesc.ClearValue) .SetClassName(ClassName) .SetFlags(InRenderTargetDesc.Flags);
369 Записывает в RenderTargetRhi значение InRHICmdList.CreateTexture(Desc)
```

<a id="sym-471574"></a>

## FTmvMediaPlayerFrameProducerResource::OnMediaTextureRendered_RenderThread

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 372 · function

```
void FTmvMediaPlayerFrameProducerResource::OnMediaTextureRendered_RenderThread(const FTextureResource * InMediaTextureResource,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> InMediaTextureSample)
```

AST · строки 372–588

```
374 Если (InMediaTextureResource == nullptr || !InMediaTextureSample.IsValid() || InMediaTextureResource != GetMediaTextureResource())
376   Завершает вызов без значения
381 Если (bInsufficientMemoryForFrame.load(std::memory_order_relaxed))
383   Завершает вызов без значения
386 Объявляет — FRHITexture* MediaTextureRhi = InMediaTextureResource->GetTexture2DRHI();
387 Если (!MediaTextureRhi)
389   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Media Texture Resource has invalid texture rhi.")
390   Завершает вызов без значения
393 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Render callback Time=%ls Duration=%ls (PrevLast=%ls).", *InMediaTextureSample->GetTime().Time.ToString(), *InMediaTextureSample->GetDuration().ToString(), *LastRenderedSampleTime.load().ToString())
404 Если (InMediaTextureSample->GetTime().Time <= LastRenderedSampleTime)
406   Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Sample Time %ls not newer than last rendered time %ls; skipping to avoid a duplicate.", *InMediaTextureSample->GetTime().Time.ToString(), *LastRenderedSampleTime.load().ToString())
410   Завершает вызов без значения
414 Если (FirstRenderedSampleTime == FTimespan::MinValue())
416   Записывает в FirstRenderedSampleTime значение InMediaTextureSample->GetTime().Time
419 Объявляет — FTmvMediaFrameTimeInfo TimeInfo;
420 Записывает в TimeInfo.FrameIndex значение INDEX_NONE
421 Записывает в LastRenderedSampleTime значение TimeInfo.FrameTime = InMediaTextureSample->GetTime().Time
422 Записывает в LastRenderedSampleDuration значение TimeInfo.FrameDuration = InMediaTextureSample->GetDuration()
424 Объявляет — const FFrameRate FrameRate = UE::TmvMedia::TimeUtils::GetOrComputeFrameRate(MediaFrameRate_RenderThread, TimeInfo.FrameDuration);
426 Если (FrameRate.IsValid())
428   Объявляет — const FTimespan RelativeFrameTime = TimeInfo.FrameTime - FirstRenderedSampleTime;
429   Записывает в TimeInfo.FrameIndex значение UE::TmvMedia::TimeUtils::RoundToFrameIndex(FrameRate, RelativeFrameTime.GetTotalSeconds())
430   Записывает в TimeInfo.FrameIndexNoOffset значение TimeInfo.FrameIndex
433 Объявляет — FRHICommandListImmediate& RhiCmdList = FRHICommandListImmediate::Get();
435 Если (!RenderTargetRhi)
438   Если (UTmvMediaTranscodeJob* ParentJob = ParentJob_RenderThread.Get())
440     Если (UTmvMediaFrameEncoder* FrameEncoder = ParentJob->GetStage<UTmvMediaFrameEncoder>())
442       Объявляет — FTmvMediaFrameMipInfo MediaTextureMipInfo;
443       Вызывает UE::TmvMedia::PopulateMipInfoFromTexture(MediaTextureRhi, 0, MediaTextureMipInfo)
445       Вызывает TargetMipInfo.Reset()
447       Если (!FrameEncoder->RequestMipInfos(ParentJob, TimeInfo, MediaTextureMipInfo, TargetMipInfo))
449         Завершает вызов без значения
454   Объявляет — FRHITextureDesc RenderTargetDesc = MediaTextureRhi->GetDesc();
456   Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Media Texture Format: %d x %d, %d mips, %ls.", RenderTargetDesc.Extent.X, RenderTargetDesc.Extent.Y, RenderTargetDesc.NumMips, GPixelFormats[RenderTargetDesc.Format].Name)
459   Если (TargetMipInfo.IsValidIndex(0))
464     Записывает в TargetMipInfo[0].Planes[0].NumComponents значение (TargetMipInfo[0].NumComponents == 1) ? 1 : 4
465     Записывает в RenderTargetDesc.Format значение UE::TmvMedia::FrameUtils::GetPlanePixelFormat(TargetMipInfo[0].Planes[0], /*bNormalized*/ true)
466     Обновляет RenderTargetDesc.Flags операцией &= с ~ETextureCreateFlags::SRGB
467     Обновляет RenderTargetDesc.Flags операцией |= с ETextureCreateFlags::RenderTargetable
469     Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Frame Producer: Conversion Format: %d x %d, %d mips, %ls.", RenderTargetDesc.Extent.X, RenderTargetDesc.Extent.Y, RenderTargetDesc.NumMips, GPixelFormats[RenderTargetDesc.Format].Name)
473   Если (RenderTargetDesc.Format != PF_Unknown)
475     Вызывает CreateRenderTarget_RenderThread(RhiCmdList, RenderTargetDesc)
479 Объявляет — bool bGpuConverted = false;
480 Объявляет — FRDGBuilder GraphBuilder(RhiCmdList);
481 Объявляет — FRDGTextureRef MediaTextureRdg = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(MediaTextureRhi, TEXT("MediaTexture")));
484 Объявляет — FRDGTextureRef ReadbackRdg = MediaTextureRdg;
487 Если (RenderTargetRhi)
489   Вызывает RHI_BREADCRUMB_EVENT_STAT_F(RhiCmdList, TmvMediaFrameProducer_ConvertFrame, "TmvMediaFrameProducer.ConvertFrame", "TmvMediaFrameProducer.ConvertFrame %d", TimeInfo.FrameIndex)
490   Объявляет — FRDGTextureRef RenderTargetRdg = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTargetRhi, TEXT("RenderTarget")));
491   Если (TargetMipInfo.IsValidIndex(0))
493     Вызывает UE::TmvMedia::AddConvertTexturePass(GraphBuilder, MediaTextureRdg, RenderTargetRdg, TargetMipInfo[0])
494     Записывает в bGpuConverted значение true
496   Иначе
498     Вызывает UE::TmvMedia::AddCopyTexturePass(GraphBuilder, MediaTextureRdg, RenderTargetRdg)
500   Записывает в ReadbackRdg значение RenderTargetRdg
506 Объявляет — const uint64 FrameStagingBytes = ReadbackRdg->Desc.CalcMemorySizeEstimate();
507 Объявляет — const uint64 PreviousStagingBytes = EstimatedFrameStagingBytes.exchange(FrameStagingBytes, std::memory_order_relaxed);
528 Если (PreviousStagingBytes != FrameStagingBytes && UE::TmvMedia::IsMemoryAwareConcurrencyEnabled())
530   Объявляет — const UE::TmvMedia::FFrameMemoryBudget Budget = UE::TmvMedia::ComputeReadbackFrameBudget(FrameStagingBytes);
531   Если (!Budget.bFitsSingleFrame)
541     Записывает в RefusedFrameBudget значение Budget
542     Вызывает bInsufficientMemoryForFrame.store(true, std::memory_order_release)
544     Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Refusing frame readback: one frame needs ~%llu MB but only ~%llu MB " "of the ~%llu MB available memory can be budgeted (%ls, fraction %.2f). Failing the job instead " "of risking a GPU fault.", Budget.BytesPerFrame >> 20, Budget.BudgetedBytes >> 20, Budget.Available >> 20, *UE::TmvMedia::DescribeBudgetPools(Budget), Budget.Fraction)
551     Вызывает GraphBuilder.Execute()
552     Завершает вызов без значения
556 Если (PendingRequests.Num() < 32)
558   Вызывает RHI_BREADCRUMB_EVENT_STAT_F(RhiCmdList, TmvMediaFrameProducer_ReadbackFrame, "TmvMediaFrameProducer.ReadbackFrame", "TmvMediaFrameProducer.ReadbackFrame %d", TimeInfo.FrameIndex)
559   Объявляет — using namespace UE::TmvMedia;
560   Если (TSharedPtr<FFrameReadbackRequest> ReadbackRequest = AcquireReadbackRequest())
562     Вызывает SubmitReadbackRequest(GraphBuilder, ReadbackRdg, TimeInfo, ReadbackRequest)
565     Если (bGpuConverted && TargetMipInfo.IsValidIndex(0))
567       Записывает в ReadbackRequest->MipInfo.ColorInfo значение TargetMipInfo[0].ColorInfo
568       Записывает в ReadbackRequest->MipInfo.ColorModel значение TargetMipInfo[0].ColorModel
570     Вызывает PendingRequests.Add(ReadbackRequest)
573     Операция — ++SubmittedCount
575   Иначе
577     Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Failed to make a readback requests for Sample Time %ls.", *InMediaTextureSample->GetTime().Time.ToString())
581 Иначе
583   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Frame Producer: Submit pipeline is overflowing. Skipping sample Time %ls.", *InMediaTextureSample->GetTime().Time.ToString())
587 Вызывает GraphBuilder.Execute()
```

<a id="sym-471575"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 590 · function

```
void FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch(TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> && InReadbackRequest)
```

AST · строки 590–669

```
592 Ветка препроцессора — #if WITH_EDITOR
593   Объявляет — EAsyncExecution ExecutionTarget = EAsyncExecution::LargeThreadPool;
594   Ветка препроцессора — #else
595     Объявляет — EAsyncExecution ExecutionTarget = EAsyncExecution::ThreadPool;
598 Если (FTmvMediaGpuTextureReadback::SupportsAnyThreadReadback())
600   Объявляет — TWeakPtr<FTmvMediaPlayerFrameProducerResource> LocalWeakThis = SharedThis(this);
603   Вызывает Async(ExecutionTarget, [LocalWeakThis, ReadbackRequest = MoveTemp(InReadbackRequest)]() { if (TSharedPtr<FTmvMediaPlayerFrameProducerResource> LocalThis = LocalWeakThis.Pin()) { TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaPlayerFrameProducer::ProcessFrame); TUniquePtr<FTmvMediaFrameMips> FrameMips = UE::TmvMedia::ProcessReadbackRequest(ReadbackRequest); // Return the request to the pool now that we are done with it. TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> ReadbackRequestMovable = ReadbackRequest; LocalThis->ReleaseReadbackRequest(MoveTemp(ReadbackRequestMovable)); if (FrameMips) { UTmvMediaTranscodeJob* ParentJob = LocalThis->ParentJob_RenderThread.Get(); if (UTmvMediaFrameConverter* FrameConverter = ParentJob ? ParentJob->GetStage<UTmvMediaFrameConverter>() : nullptr) { FrameConverter->ReceiveMips(ParentJob, MoveTemp(FrameMips)); } } --LocalThis->SubmittedCount; } })
627 Иначе
642   Объявляет — TUniquePtr<FTmvMediaFrameMips> FrameMips = UE::TmvMedia::ProcessReadbackRequest(InReadbackRequest);
645   Вызывает ReleaseReadbackRequest(MoveTemp(InReadbackRequest))
647   Если (!FrameMips)
649     Завершает вызов без значения
652   Объявляет — TWeakPtr<FTmvMediaPlayerFrameProducerResource> LocalWeakThis = SharedThis(this);
655   Вызывает Async(ExecutionTarget, [LocalWeakThis, FrameMipsMovable = MoveTemp(FrameMips)]() mutable { if (TSharedPtr<FTmvMediaPlayerFrameProducerResource> LocalThis = LocalWeakThis.Pin()) { TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaPlayerFrameProducer::ProcessFrame); UTmvMediaTranscodeJob* ParentJob = LocalThis->ParentJob_RenderThread.Get(); if (UTmvMediaFrameConverter* FrameConverter = ParentJob ? ParentJob->GetStage<UTmvMediaFrameConverter>() : nullptr) { FrameConverter->ReceiveMips(ParentJob, MoveTemp(FrameMipsMovable)); } --LocalThis->SubmittedCount; } })
```

<a id="sym-471576"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch::__anonae25ed6b0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 604 · function

```
FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch::__anonae25ed6b0202()
```

Лямбда AST · строки 604–625

```
603 Захват лямбды — [LocalWeakThis, ReadbackRequest = MoveTemp(InReadbackRequest)]
605 Если (TSharedPtr<FTmvMediaPlayerFrameProducerResource> LocalThis = LocalWeakThis.Pin())
607   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaPlayerFrameProducer::ProcessFrame)
609   Объявляет — TUniquePtr<FTmvMediaFrameMips> FrameMips = UE::TmvMedia::ProcessReadbackRequest(ReadbackRequest);
612   Объявляет — TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> ReadbackRequestMovable = ReadbackRequest;
613   Вызывает LocalThis->ReleaseReadbackRequest(MoveTemp(ReadbackRequestMovable))
615   Если (FrameMips)
617     Объявляет — UTmvMediaTranscodeJob* ParentJob = LocalThis->ParentJob_RenderThread.Get();
618     Если (UTmvMediaFrameConverter* FrameConverter = ParentJob ? ParentJob->GetStage<UTmvMediaFrameConverter>() : nullptr)
620       Вызывает FrameConverter->ReceiveMips(ParentJob, MoveTemp(FrameMips))
623   Операция — --LocalThis->SubmittedCount
```

<a id="sym-471577"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch::__anonae25ed6b0302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.cpp, строка 656 · function

```
FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch::__anonae25ed6b0302()
```

Лямбда AST · строки 656–667

```
655 Захват лямбды — [LocalWeakThis, FrameMipsMovable = MoveTemp(FrameMips)]
657 Если (TSharedPtr<FTmvMediaPlayerFrameProducerResource> LocalThis = LocalWeakThis.Pin())
659   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaPlayerFrameProducer::ProcessFrame)
660   Объявляет — UTmvMediaTranscodeJob* ParentJob = LocalThis->ParentJob_RenderThread.Get();
661   Если (UTmvMediaFrameConverter* FrameConverter = ParentJob ? ParentJob->GetStage<UTmvMediaFrameConverter>() : nullptr)
663     Вызывает FrameConverter->ReceiveMips(ParentJob, MoveTemp(FrameMipsMovable))
665   Операция — --LocalThis->SubmittedCount
```

<a id="sym-471578"></a>

## UE::TmvMedia::ComputeReadbackFrameBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 31 · prototype

```
FFrameMemoryBudget UE::TmvMedia::ComputeReadbackFrameBudget(uint64 InStagingBytesPerFrame)
```

[Разбор связанной реализации](symbols-0472.md#sym-471554)

Комментарий исходника

```
Budgets one in-flight readback frame, applying the readback stage's own peak-footprint scale to
the measured staging size. Queries live memory stats, so the result reflects conditions now.
```

<a id="sym-471579"></a>

## FTmvMediaPlayerFrameProducerResource::FTmvMediaPlayerFrameProducerResource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 41 · prototype

```
FTmvMediaPlayerFrameProducerResource::FTmvMediaPlayerFrameProducerResource(UTmvMediaTranscodeJob * InParentJob,UMediaTexture * InMediaTexture)
```

[Разбор связанной реализации](symbols-0472.md#sym-471564)

<a id="sym-471580"></a>

## FTmvMediaPlayerFrameProducerResource::~FTmvMediaPlayerFrameProducerResource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 43 · prototype

```
FTmvMediaPlayerFrameProducerResource::~FTmvMediaPlayerFrameProducerResource()
```

[Разбор связанной реализации](symbols-0472.md#sym-471565)

<a id="sym-471581"></a>

## FTmvMediaPlayerFrameProducerResource::InitRHI

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 48 · prototype

```
void FTmvMediaPlayerFrameProducerResource::InitRHI(FRHICommandListImmediate & InRHICmdList)
```

[Разбор связанной реализации](symbols-0472.md#sym-471566)

Комментарий исходника

```
Initializes the dynamic RHI resource on the render thread.
```

<a id="sym-471582"></a>

## FTmvMediaPlayerFrameProducerResource::ReleaseRHI

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 53 · prototype

```
void FTmvMediaPlayerFrameProducerResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0472.md#sym-471567)

Комментарий исходника

```
Releases the dynamic RHI resource on the render thread.
```

<a id="sym-471583"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessPendingReadbackRequests

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 58 · prototype

```
void FTmvMediaPlayerFrameProducerResource::ProcessPendingReadbackRequests(FRHICommandListImmediate & InRHICmdList,const FTmvMediaTranscodeJobTime & InTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471570)

Комментарий исходника

```
Poll all pending readback requests and process the ones that are ready.
```

<a id="sym-471584"></a>

## FTmvMediaPlayerFrameProducerResource::GetLastRenderedSampleTime

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 63 · function

```
FTimespan FTmvMediaPlayerFrameProducerResource::GetLastRenderedSampleTime() const
```

AST · строки 63–66

```
65 Возвращает LastRenderedSampleTime
```

<a id="sym-471585"></a>

## FTmvMediaPlayerFrameProducerResource::GetLastRenderedSampleDuration

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 71 · function

```
FTimespan FTmvMediaPlayerFrameProducerResource::GetLastRenderedSampleDuration() const
```

AST · строки 71–74

```
73 Возвращает LastRenderedSampleDuration
```

<a id="sym-471586"></a>

## FTmvMediaPlayerFrameProducerResource::GetSubmittedCount

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 79 · function

```
int32 FTmvMediaPlayerFrameProducerResource::GetSubmittedCount() const
```

Возвращает результат SubmittedCount.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает SubmittedCount.load(std::memory_order_relaxed)
```

<a id="sym-471587"></a>

## FTmvMediaPlayerFrameProducerResource::SetMediaFrameRate_RenderThread

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 87 · function

```
void FTmvMediaPlayerFrameProducerResource::SetMediaFrameRate_RenderThread(const FFrameRate & InFrameRate)
```

Выполняет присваивание MediaFrameRate_RenderThread из InFrameRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в MediaFrameRate_RenderThread значение InFrameRate
```

<a id="sym-471588"></a>

## FTmvMediaPlayerFrameProducerResource::GetEstimatedFrameStagingBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 99 · function

```
uint64 FTmvMediaPlayerFrameProducerResource::GetEstimatedFrameStagingBytes() const
```

Возвращает результат EstimatedFrameStagingBytes.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает EstimatedFrameStagingBytes.load(std::memory_order_relaxed)
```

<a id="sym-471589"></a>

## FTmvMediaPlayerFrameProducerResource::TryGetRefusedFrameBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 111 · function

```
bool FTmvMediaPlayerFrameProducerResource::TryGetRefusedFrameBudget(UE::TmvMedia::FFrameMemoryBudget & OutBudget) const
```

AST · строки 111–122

```
115 Если (!bInsufficientMemoryForFrame.load(std::memory_order_acquire))
117   Возвращает false
120 Записывает в OutBudget значение RefusedFrameBudget
121 Возвращает true
```

<a id="sym-471590"></a>

## FTmvMediaPlayerFrameProducerResource::GetMediaTextureResource

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 126 · prototype

```
const FTextureResource * FTmvMediaPlayerFrameProducerResource::GetMediaTextureResource() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471572)

Комментарий исходника

```
Returns the texture resource from the associated media texture.
```

<a id="sym-471591"></a>

## FTmvMediaPlayerFrameProducerResource::CreateRenderTarget_RenderThread

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 129 · prototype

```
void FTmvMediaPlayerFrameProducerResource::CreateRenderTarget_RenderThread(FRHICommandListImmediate & InRHICmdList,const FRHITextureDesc & InRenderTargetDesc)
```

[Разбор связанной реализации](symbols-0472.md#sym-471573)

Комментарий исходника

```
Create the intermediate conversion render target.
```

<a id="sym-471592"></a>

## FTmvMediaPlayerFrameProducerResource::OnMediaTextureRendered_RenderThread

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 132 · prototype

```
void FTmvMediaPlayerFrameProducerResource::OnMediaTextureRendered_RenderThread(const FTextureResource * InMediaTextureResource,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> InMediaTextureSample)
```

[Разбор связанной реализации](symbols-0472.md#sym-471574)

Комментарий исходника

```
Callback for the media texture rendering delegate.
```

<a id="sym-471593"></a>

## FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 135 · prototype

```
void FTmvMediaPlayerFrameProducerResource::ProcessAndDispatch(TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> && InReadbackRequest)
```

[Разбор связанной реализации](symbols-0472.md#sym-471575)

Комментарий исходника

```
Process the given readback request and dispatch the mips to the next transcoding stage.
```

<a id="sym-471594"></a>

## FTmvMediaPlayerFrameProducerResource::AcquireReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 138 · prototype

```
TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> FTmvMediaPlayerFrameProducerResource::AcquireReadbackRequest()
```

[Разбор связанной реализации](symbols-0472.md#sym-471569)

Комментарий исходника

```
Acquire a readback request from the pool if possible, or create a new one otherwise.
```

<a id="sym-471595"></a>

## FTmvMediaPlayerFrameProducerResource::ReleaseReadbackRequest

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaPlayerFrameProducerResource.h, строка 141 · prototype

```
void FTmvMediaPlayerFrameProducerResource::ReleaseReadbackRequest(TSharedPtr<UE::TmvMedia::FFrameReadbackRequest> && InReadbackRequest)
```

[Разбор связанной реализации](symbols-0472.md#sym-471568)

Комментарий исходника

```
Returns the request to the pool for recycling.
```

<a id="sym-471596"></a>

## UTmvMediaTestFrameEncoder::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTestFrameEncoder.cpp, строка 17 · function

```
bool UTmvMediaTestFrameEncoder::Start(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 17–34

```
19 Объявляет — const FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
20 Если (OutPath.IsEmpty())
22   Вызывает UE_LOGF(LogTmvMedia, Error, "TestFrameEncoder: OutputPath is empty; cannot write test frames.")
23   Возвращает false
26 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
27 Если (!PlatformFile.CreateDirectoryTree(*OutPath))
29   Вызывает UE_LOGF(LogTmvMedia, Error, "TestFrameEncoder: Failed to create output directory: %ls", *OutPath)
30   Возвращает false
33 Возвращает Super::Start(InParentJob)
```

<a id="sym-471597"></a>

## UTmvMediaTestFrameEncoder::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTestFrameEncoder.cpp, строка 36 · function

```
void UTmvMediaTestFrameEncoder::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

AST · строки 36–72

```
38 Объявляет — FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
39 Объявляет — int32 MipIndex = 0;
40 Перебор — for (const FTmvMediaFrameMipBufferHandle& MipBuffer : InMips->MipBuffers)
42   Если (!MipBuffer)
44     Вызывает UE_LOGF(LogTmvMedia, Warning, "TestFrameEncoder: Null mip buffer for frame %d (mip %d). Skipping.", InMips->TimeInfo.FrameIndex, MipIndex)
47     Операция — ++MipIndex
48     Переходит к следующей итерации — continue;
51   Объявляет — using namespace UE::TmvMedia::FrameUtils;
52   Объявляет — FImageInfo ImageInfo;
53   Объявляет — FString FailureReason;
54   Если (PopulateImageInfo(MipBuffer->GetMipInfoRef(), ImageInfo, &FailureReason))
56     Объявляет — FImageView ImageView(ImageInfo, MipBuffer->GetPlaneBufferForComponent(0));
57     Объявляет — FString FileName = FString::Printf(TEXT("image%05d_mip%02d"), InMips->TimeInfo.FrameIndex, MipIndex);
58     Объявляет — FString Name = FPaths::Combine(OutPath, FileName);
59     Если (!FImageUtils::SaveImageAutoFormat(*Name, ImageView))
61       Вызывает UE_LOGF(LogTmvMedia, Error, "TestFrameEncoder: Failed to save image %ls (%d x %d) format %ls.", *Name, ImageView.SizeX, ImageView.SizeY, ERawImageFormat::GetName(ImageView.Format))
65   Иначе
67     Вызывает UE_LOGF(LogTmvMedia, Error, "TestFrameEncoder: Failed to save mip buffer for frame %d: %ls", InMips->TimeInfo.FrameIndex, *FailureReason)
70   Операция — ++MipIndex
```

<a id="sym-471598"></a>

## UE::TmvMedia::FrameUtils::WriteFrameToFile

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 41 · function

```
bool UE::TmvMedia::FrameUtils::WriteFrameToFile(const UTmvMediaTranscodeJob * InParentJob,const FString & InStreamName,const FTmvMediaFrameMips & InMips)
```

AST · строки 41–58

```
43 Если (!InParentJob || !InMips.MipBuffers.IsValidIndex(0) || !InMips.MipBuffers[0])
45   Возвращает false
49 Объявляет — constexpr int32 MipIndex = 0;
50 Объявляет — const FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
51 Если (OutPath.IsEmpty())
53   Вызывает UE_LOGF(LogTmvMedia, Error, "WriteFrameToFile Failed: Empty output path.")
54   Возвращает false
56 Объявляет — FString TmpFileName = FString::Printf(TEXT("%s%05d_mip%02d_tmp"), *InStreamName, InMips.TimeInfo.FrameIndex, MipIndex);
57 Возвращает WriteMipBufferToFile(FPaths::Combine(OutPath, FPaths::MakeValidFileName(TmpFileName)), InMips.MipBuffers[MipIndex])
```

<a id="sym-471599"></a>

## FTmvMediaTmvEncoderPool::FTmvMediaTmvEncoderPool

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 67 · function

```
FTmvMediaTmvEncoderPool::FTmvMediaTmvEncoderPool(const TSharedPtr<ITmvMediaEncoderFactory> & InEncoderFactory)
```

AST · строки 67–70

```
68 Инициализирует — : EncoderFactory(InEncoderFactory)
69 Пустое тело функции.
```

<a id="sym-471600"></a>

## FTmvMediaTmvEncoderPool::AcquireEncoder

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 72 · function

```
FHandle FTmvMediaTmvEncoderPool::AcquireEncoder(const FString & InCodecFormat,const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

AST · строки 72–78

```
74 Возвращает Acquire([this, &InCodecFormat, &InOptions]() { return EncoderFactory->CreateEncoder(InCodecFormat, InOptions); })
```

<a id="sym-471601"></a>

## FTmvMediaTmvEncoderPool::AcquireEncoder::__anond99a4f490102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 75 · function

```
FTmvMediaTmvEncoderPool::AcquireEncoder::__anond99a4f490102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this, &InCodecFormat, &InOptions]
76 Возвращает EncoderFactory->CreateEncoder(InCodecFormat, InOptions)
```

<a id="sym-471602"></a>

## FTmvMediaMemoryEncoderAccessUnit::FTmvMediaMemoryEncoderAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 92 · function

```
FTmvMediaMemoryEncoderAccessUnit::FTmvMediaMemoryEncoderAccessUnit(TArray64<uint8> & InBytes,int32 InFrameId,const FString & InFilename)
```

AST · строки 92–97

```
93 Инициализирует — : MemoryWriter(InBytes, true) , FrameId(InFrameId) , Filename(InFilename)
96 Пустое тело функции.
```

<a id="sym-471603"></a>

## FTmvMediaMemoryEncoderAccessUnit::Tell

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 100 · function

```
int64 FTmvMediaMemoryEncoderAccessUnit::Tell() const
```

Возвращает результат MemoryWriter.Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает MemoryWriter.Tell()
```

<a id="sym-471604"></a>

## FTmvMediaMemoryEncoderAccessUnit::GetTotalSize

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 105 · function

```
int64 FTmvMediaMemoryEncoderAccessUnit::GetTotalSize() const
```

Возвращает результат MemoryWriter.TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает MemoryWriter.TotalSize()
```

<a id="sym-471605"></a>

## FTmvMediaMemoryEncoderAccessUnit::Seek

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 110 · function

```
bool FTmvMediaMemoryEncoderAccessUnit::Seek(int64 InOffset)
```

AST · строки 110–114

```
112 Вызывает MemoryWriter.Seek(InOffset)
113 Возвращает !MemoryWriter.IsError()
```

<a id="sym-471606"></a>

## FTmvMediaMemoryEncoderAccessUnit::Write

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 116 · function

```
int64 FTmvMediaMemoryEncoderAccessUnit::Write(const void * InBuffer,int64 InSize)
```

AST · строки 116–120

```
118 Вызывает MemoryWriter.Serialize((void *)InBuffer, InSize)
119 Возвращает MemoryWriter.IsError() ? 0 : InSize
```

<a id="sym-471607"></a>

## FTmvMediaMemoryEncoderAccessUnit::GetFrameId

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 122 · function

```
int32 FTmvMediaMemoryEncoderAccessUnit::GetFrameId() const
```

AST · строки 122–125

```
124 Возвращает FrameId
```

<a id="sym-471608"></a>

## FTmvMediaMemoryEncoderAccessUnit::GetFilename

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 127 · function

```
const FString & FTmvMediaMemoryEncoderAccessUnit::GetFilename() const
```

Границы Ctags · строки 127–130

```
129 Возвращает Filename
```

<a id="sym-471609"></a>

## FTmvMediaMemoryEncoderAccessUnit::GetUnderlyingArchive

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 132 · function

```
FArchive * FTmvMediaMemoryEncoderAccessUnit::GetUnderlyingArchive() const
```

Применяет унарный оператор & к MemoryWriter и возвращает результат.

AST · строки 132–135

```
134 Возвращает &MemoryWriter
```

<a id="sym-471610"></a>

## UTmvMediaTmvFrameEncoder::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 139 · function

```
bool UTmvMediaTmvFrameEncoder::Start(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 139–205

```
141 Записывает в StreamId значение INDEX_NONE
143 Если (!InParentJob)
145   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: Start called with invalid Parent Job.")
146   Возвращает false
149 Если (!EncoderOptions.IsValid())
151   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: Encoder options haven't been set.")
152   Возвращает false
155 Объявляет — TSharedPtr<ITmvMediaEncoderFactory> EncoderFactory;
156 Если (ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get())
158   Записывает в EncoderFactory значение TmvMediaModule->FindEncoderFactory(EncoderOptions.Get().GetEncoderName())
161 Если (!EncoderFactory)
163   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: Failed to find encoder factory \"%ls\".", *EncoderOptions.Get().GetEncoderName().ToString())
164   Возвращает false
167 Записывает в EncoderPool значение MakeShared<FTmvMediaTmvEncoderPool>(EncoderFactory)
169 Записывает в StreamName значение !InParentJob->Settings.OutputBaseName.IsEmpty() ? InParentJob->Settings.OutputBaseName : TEXT("Frame")
173 Если (EncoderFactory->SupportsMemoryAccessUnit())
175   Если (UTmvMediaTranscodeMuxer* Muxer = InParentJob->GetStage<UTmvMediaTranscodeMuxer>())
177     Записывает в StreamId значение Muxer->OpenStream(InParentJob, StreamName, EncoderOptions.Get().GetFileSequenceExtension())
180     Записывает в ContainerMuxer значение Cast<UTmvMediaContainerTranscodeMuxer>(Muxer)
181     Записывает в bContainerTrackConfigSet значение false
184   Если (StreamId == INDEX_NONE)
186     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to open stream %ls with muxer.", *StreamName)
187     Возвращает false
190 Иначе
192   Объявляет — const FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
193   Если (!FPaths::DirectoryExists(OutPath))
195     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
196     Если (!PlatformFile.CreateDirectoryTree(*OutPath))
198       Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to create output directory %ls", *OutPath)
199       Возвращает false
204 Возвращает Super::Start(InParentJob)
```

<a id="sym-471611"></a>

## UTmvMediaTmvFrameEncoder::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 207 · function

```
void UTmvMediaTmvFrameEncoder::RequestStop(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 207–211

```
209 Вызывает EncoderPool.Reset()
210 Вызывает Super::RequestStop(InParentJob)
```

<a id="sym-471612"></a>

## UTmvMediaTmvFrameEncoder::SetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 213 · function

```
void UTmvMediaTmvFrameEncoder::SetEncoderOptions(const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

AST · строки 213–221

```
215 Если (GetStageStatus() == ETmvMediaTranscodeStageStatus::Started)
217   Вызывает UE_LOGF(LogTmvMedia, Error, "Encoder options can't be set once the stage is started.")
218   Завершает вызов без значения
220 Записывает в EncoderOptions значение InOptions
```

<a id="sym-471613"></a>

## UTmvMediaTmvFrameEncoder::GetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 223 · function

```
const FTmvMediaEncoderOptions * UTmvMediaTmvFrameEncoder::GetEncoderOptions() const
```

Возвращает результат EncoderOptions.GetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает EncoderOptions.GetPtr()
```

<a id="sym-471614"></a>

## UTmvMediaTmvFrameEncoder::RequestMipInfos

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 228 · function

```
bool UTmvMediaTmvFrameEncoder::RequestMipInfos(UTmvMediaTranscodeJob * InParentJob,const FTmvMediaFrameTimeInfo & InSourceTimeInfo,const FTmvMediaFrameMipInfo & InSourceMipInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo)
```

AST · строки 228–311

```
230 Если (!InParentJob)
232   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: RequestMipInfos called with invalid Parent Job.")
233   Возвращает false
236 Объявляет — FTmvMediaEncoderMipInfo EncoderMipInfo;
237 Записывает в EncoderMipInfo.bEnableMips значение InParentJob->Settings.bEnableMipMapping
239 Если (EncoderOptions.IsValid() && EncoderOptions.Get().bEnableColorManagement)
241   Записывает в EncoderMipInfo.ColorInfo.Encoding значение static_cast<UE::Color::EEncoding>(EncoderOptions.Get().DestinationEncoding)
242   Записывает в EncoderMipInfo.ColorInfo.ReferenceWhiteOverride значение static_cast<UE::Color::EReferenceWhite>(EncoderOptions.Get().ReferenceWhite)
244   Если (EncoderOptions.Get().DestinationColorSpace != ETextureColorSpace::TCS_Custom)
246     Записывает в EncoderMipInfo.ColorInfo.ColorSpace значение static_cast<UE::Color::EColorSpace>(EncoderOptions.Get().DestinationColorSpace)
249   Записывает в EncoderMipInfo.ColorInfo.YuvMatrix значение static_cast<ETmvMediaFrameColorMatrix>(EncoderOptions.Get().YuvMatrix)
250   Записывает в EncoderMipInfo.ColorInfo.YuvMatrixRange значение static_cast<ETmvMediaFrameColorMatrixRange>(EncoderOptions.Get().YuvMatrixRange)
252 Иначе
254   Записывает в EncoderMipInfo.ColorInfo значение FTmvMediaFrameColorInfo::MakeNeutral()
257 Записывает в EncoderMipInfo.Width значение InSourceMipInfo.Width
258 Записывает в EncoderMipInfo.Height значение InSourceMipInfo.Height
260 Объявляет — TSharedPtr<FTmvMediaTmvEncoderPool> EncoderPoolRef = EncoderPool;
262 Если (!EncoderPoolRef.IsValid())
264   Вызывает UE_LOGF(LogTmvMedia, Log, "Frame Encoder Stage: Encoder Pool not available.")
265   Возвращает false
268 Объявляет — FTmvMediaTmvEncoderPool::FHandle EncoderHandle = EncoderPoolRef->AcquireEncoder(TEXT(""), EncoderOptions);
269 Если (!EncoderHandle.IsValid())
271   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: Failed to acquire encoder \"%ls\".", *EncoderOptions.Get().GetEncoderName().ToString())
272   Возвращает false
275 Объявляет — FTmvMediaMessageContext MessageContext;
276 Объявляет — const ETmvMediaEncoderResult Result = EncoderHandle->RequestMipInfos(InSourceTimeInfo, EncoderMipInfo, OutFrameMipInfo, &MessageContext);
277 Если (Result != ETmvMediaEncoderResult::Success)
279   Объявляет — const FText Message = MessageContext.ToText();
280   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage Error: %ls.", *Message.ToString())
281   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
282   Возвращает false
286 Если (ContainerMuxer && !bContainerTrackConfigSet && StreamId != INDEX_NONE)
288   Объявляет — FTmvMediaMuxerTrackConfig TrackConfig;
289   Записывает в TrackConfig.TrackType значение ETmvMediaTrackType::Video
290   Записывает в TrackConfig.SampleEntryFormat значение EncoderOptions.Get().GetCodecFourCC()
291   Записывает в TrackConfig.DisplayWidth значение static_cast<uint32>(InSourceMipInfo.Width)
292   Записывает в TrackConfig.DisplayHeight значение static_cast<uint32>(InSourceMipInfo.Height)
293   Записывает в TrackConfig.bIsAllKeyframes значение true
296   Объявляет — FFrameRate FrameRate = InParentJob->Settings.GetInputFramerate();
298   Если (UTmvMediaFrameProducer* FrameProducer = InParentJob->GetStage<UTmvMediaFrameProducer>())
300     Объявляет — const FTmvMediaFrameProducerTrackInfo VideoTrackInfo = FrameProducer->GetVideoTrackInfo();
301     Записывает в FrameRate значение VideoTrackInfo.FrameRate
303   Записывает в TrackConfig.Timescale значение static_cast<uint32>(FrameRate.Numerator)
304   Записывает в TrackConfig.ConstantSampleDuration значение static_cast<uint32>(FrameRate.Denominator)
306   Вызывает ContainerMuxer->SetStreamTrackConfig(StreamId, TrackConfig)
307   Записывает в bContainerTrackConfigSet значение true
310 Возвращает true
```

<a id="sym-471615"></a>

## UTmvMediaTmvFrameEncoder::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTmvFrameEncoder.cpp, строка 313 · function

```
void UTmvMediaTmvFrameEncoder::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

AST · строки 313–408

```
315 Если (!InParentJob)
317   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: ReceiveMips called with invalid Parent Job.")
318   Завершает вызов без значения
321 Если (!InMips)
323   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: ReceiveMips called with invalid Mips.")
324   Завершает вызов без значения
328 Если (CVarTmvEncoderEnableDumpRawFrame.GetValueOnAnyThread())
330   Если (!UE::TmvMedia::FrameUtils::WriteFrameToFile(InParentJob, StreamName, *InMips))
332     Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: Failed to Dump Raw Frame %d.", InMips->TimeInfo.FrameIndex)
337 Объявляет — TSharedPtr<FTmvMediaTmvEncoderPool> EncoderPoolRef = EncoderPool;
339 Если (!EncoderPoolRef.IsValid())
341   Вызывает UE_LOGF(LogTmvMedia, Log, "Frame Encoder Stage: Encoder Pool not available. Skipping Frame %d", InMips->TimeInfo.FrameIndex)
342   Завершает вызов без значения
345 Объявляет — const FTmvMediaTmvEncoderPool::FHandle EncoderHandle = EncoderPoolRef->AcquireEncoder(TEXT(""), EncoderOptions);
346 Если (!EncoderHandle.IsValid())
348   Объявляет — const FText Message = FText::Format(LOCTEXT("FailedAcquireEncoder", "Failed to acquire encoder \"{0}\""), FText::FromName(EncoderOptions.Get().GetEncoderName()));
349   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: %ls.", *Message.ToString())
350   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
351   Завершает вызов без значения
355 Объявляет — TSharedPtr<TArray64<uint8>> AccessUnitBuffer = MakeShared<TArray64<uint8>>();
358 Объявляет — FString OutputPath = InParentJob->Settings.GetAbsoluteOutputPath();
360 Если (OutputPath.IsEmpty())
362   Объявляет — const FText Message = LOCTEXT("EmptyOutputPath", "Empty Output Path");
363   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: %ls.", *Message.ToString())
364   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
365   Завершает вызов без значения
368 Объявляет — const FString FileName = UE::TmvMedia::PathUtils::MakeFrameFilename(*StreamName, InMips->TimeInfo.FrameIndex, InParentJob->Settings.ZeroPadFrameNumbers, *EncoderOptions.Get().GetFileSequenceExtension());
369 Объявляет — FString FullFilename = FPaths::Combine(OutputPath, FileName);
371 Объявляет — FTmvMediaMemoryEncoderAccessUnit AccessUnit(*AccessUnitBuffer, InMips->TimeInfo.FrameIndex, FullFilename);
373 Объявляет — TArray<FTmvMediaEncoderMipRequest> MipRequests;
375 Если (!InMips->MipBuffers.IsEmpty())
378   Вызывает MipRequests.Reserve(InMips->MipBuffers.Num())
379   Перебор — for (FTmvMediaFrameMipBufferHandle& MipBuffer : InMips->MipBuffers)
381     Объявляет — FTmvMediaEncoderMipRequest MipRequest;
382     Записывает в MipRequest.MipBuffer значение MipBuffer
383     Вызывает MipRequests.Add(MoveTemp(MipRequest))
387 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTmvMediaTmvFrameEncoder::Encode)
388 Объявляет — FTmvMediaMessageContext MessageContext;
389 Объявляет — const ETmvMediaEncoderResult Result = EncoderHandle->Encode(InMips->TimeInfo, AccessUnit, MipRequests, &MessageContext);
390 Если (Result != ETmvMediaEncoderResult::Success)
392   Объявляет — const FText Message = FText::Format( LOCTEXT("FailedEncodeFrame", "Failed to encode frame {0}: {1}"), FText::AsNumber(InMips->TimeInfo.FrameIndex), MessageContext.ToText());
395   Вызывает UE_LOGF(LogTmvMedia, Error, "Frame Encoder Stage: %ls.", *Message.ToString())
396   Вызывает UTmvMediaTranscodeJob::SafeReportError(InParentJob, Message)
397   Завершает вызов без значения
401 Если (UTmvMediaTranscodeMuxer* Muxer = InParentJob->GetStage<UTmvMediaTranscodeMuxer>())
403   Если (StreamId != INDEX_NONE)
405     Вызывает Muxer->ReceiveAccessUnit(InParentJob, StreamId, InMips->TimeInfo, MoveTemp(AccessUnitBuffer))
```

<a id="sym-471616"></a>

## FTmvMediaTranscodeJobSettings::GetInputPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 17 · function

```
FString FTmvMediaTranscodeJobSettings::GetInputPath() const
```

AST · строки 17–26

```
19 Если (InputSource == ETmvMediaTranscodeInputSource::File)
21   Возвращает InputPath.FilePath
25 Возвращает InputMediaSource.ToString()
```

<a id="sym-471617"></a>

## FTmvMediaTranscodeJobSettings::GetAbsoluteInputPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 28 · function

```
FString FTmvMediaTranscodeJobSettings::GetAbsoluteInputPath() const
```

AST · строки 28–50

```
30 Если (InputSource == ETmvMediaTranscodeInputSource::File)
32   Возвращает UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(InputPath.FilePath)
36 Если (UMediaSource* MediaSource = InputMediaSource.LoadSynchronous())
38   Объявляет — const FString MediaPath = UE::TmvMedia::PathUtils::GetMediaSourceMediaFullPath(MediaSource);
40   Если (MediaPath.IsEmpty())
42     Вызывает UE_LOGF(LogTmvMedia, Error, "Media Source \"%ls\" is not a supported codec for transcoding.", *MediaSource->GetUrl())
45   Возвращает MediaPath
48 Вызывает UE_LOGF(LogTmvMedia, Error, "Unable to load asset \"%ls\".", *InputMediaSource.ToString())
49 Возвращает FString()
```

<a id="sym-471618"></a>

## FTmvMediaTranscodeJobSettings::IsInputPathSet

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 53 · function

```
bool FTmvMediaTranscodeJobSettings::IsInputPathSet() const
```

AST · строки 53–61

```
55 Если (InputSource == ETmvMediaTranscodeInputSource::File)
57   Возвращает InputPath.FilePath.IsEmpty() == false
60 Возвращает InputMediaSource.IsNull() == false
```

<a id="sym-471619"></a>

## FTmvMediaTranscodeJobSettings::GetInputFramerate

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 63 · function

```
FFrameRate FTmvMediaTranscodeJobSettings::GetInputFramerate() const
```

AST · строки 63–87

```
65 Если (InputSource == ETmvMediaTranscodeInputSource::MediaSource)
68   Если (UMediaSource* MediaSource = InputMediaSource.LoadSynchronous())
70     Если (FStructProperty* const FrameRateProperty = FindFProperty<FStructProperty>(MediaSource->GetClass(), TEXT("FrameRateOverride")))
72       Если (const void* SrcPtr = FrameRateProperty->ContainerPtrToValuePtr<FFrameRate>(MediaSource, 0))
74         Объявляет — FFrameRate LocalFrameRate = FrameRate;
75         Вызывает FrameRateProperty->CopyCompleteValue(&LocalFrameRate, SrcPtr)
76         Возвращает LocalFrameRate
80   Иначе
82     Вызывает UE_LOGF(LogTmvMedia, Error, "Unable to load asset \"%ls\".", *InputMediaSource.ToString())
86 Возвращает FrameRate
```

<a id="sym-471620"></a>

## FTmvMediaTranscodeJobSettings::IsOutputPathSet

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 89 · function

```
bool FTmvMediaTranscodeJobSettings::IsOutputPathSet() const
```

AST · строки 89–92

```
91 Возвращает OutputPath.Path.IsEmpty() == false
```

<a id="sym-471621"></a>

## FTmvMediaTranscodeJobSettings::GetAbsoluteOutputPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 94 · function

```
FString FTmvMediaTranscodeJobSettings::GetAbsoluteOutputPath() const
```

Возвращает результат UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull с аргументами OutputPath.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(OutputPath.Path)
```

<a id="sym-471622"></a>

## UTmvMediaTranscodeJob::UTmvMediaTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 99 · function

```
UTmvMediaTranscodeJob::UTmvMediaTranscodeJob()
```

AST · строки 99–105

```
101 Если (!HasAnyFlags(RF_ClassDefaultObject))
103   Вызывает ITmvMediaTranscodeJobManager::SafeRegisterTranscodeJob(this)
```

<a id="sym-471623"></a>

## UTmvMediaTranscodeJob::SetId

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 107 · function

```
void UTmvMediaTranscodeJob::SetId(const FGuid & InId)
```

AST · строки 107–111

```
109 Записывает в Id значение InId
110 Вызывает ITmvMediaTranscodeJobManager::SafeRegisterTranscodeJob(this)
```

<a id="sym-471624"></a>

## UTmvMediaTranscodeJob::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 113 · function

```
bool UTmvMediaTranscodeJob::Start(double InCurrentTime)
```

AST · строки 113–157

```
115 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Job for \"%ls\" Started.", *Settings.GetInputPath())
117 Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Running
118 Записывает в StopReason значение ETmvMediaTranscodeJobStopReason::None
119 Записывает в bIsError значение false
120 Записывает в JobStats значение FTmvMediaTranscodingJobStats()
121 Записывает в JobStats.StartTime значение InCurrentTime
123 Объявляет — UTmvMediaFrameProducer* FrameProducer = GetStage<UTmvMediaFrameProducer>();
124 Если (!FrameProducer)
126   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Job for \"%ls\" failed to start: missing the Frame Producer stage.", *Settings.GetInputPath())
127   Вызывает SafeReportError(this, LOCTEXT("ErrorMissingFrameProducer", "Missing Frame Producer Stage"))
128   Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Stopped
129   Вызывает OnStopped(InCurrentTime)
130   Возвращает false
134 Перебор — for (UTmvMediaTranscodeStage* Stage : Stages)
136   Если (Stage != FrameProducer)
138     Если (!Stage->Start(this))
140       Записывает в bIsError значение true
141       Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Stopped
142       Вызывает OnStopped(InCurrentTime)
143       Возвращает false
149 Если (!FrameProducer->Start(this))
151   Записывает в bIsError значение true
152   Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Stopped
153   Вызывает OnStopped(InCurrentTime)
156 Возвращает IsRunning()
```

<a id="sym-471625"></a>

## UTmvMediaTranscodeJob::OnStopped

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 159 · function

```
void UTmvMediaTranscodeJob::OnStopped(double InCurrentTime)
```

AST · строки 159–174

```
161 Записывает в JobStats.StopTime значение InCurrentTime
163 Вызывает SafeBroadcastJobFinished(this)
165 Если (Notification.IsValid())
167   Объявляет — bool bIsCompleted;
169   Объявляет — FScopeLock lock(&JobStatsLock);
170   Записывает в bIsCompleted значение JobStats.ProcessedFrame == JobStats.TotalFramesToProcess
172   Вызывает Notification->Close(bIsCompleted && !bIsError)
```

<a id="sym-471626"></a>

## UTmvMediaTranscodeJob::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 176 · function

```
void UTmvMediaTranscodeJob::RequestStop(double InCurrentTime,ETmvMediaTranscodeJobStopReason InReason)
```

AST · строки 176–209

```
178 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Job for \"%ls\" Stopped. Reason: %ls", *Settings.GetInputPath(), *UE::TmvMedia::Utils::StaticEnumToString(InReason))
181 Если (IsRunning())
183   Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Stopping
184   Записывает в StopReason значение InReason
186 Иначе
188   Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode Job for \"%ls\" was already stopping", *Settings.GetInputPath())
192 Перебор — for (UTmvMediaTranscodeStage* Stage : Stages)
194   Вызывает Stage->RequestStop(this)
198 Если (AreStagesStopped())
200   Объявляет — ETmvMediaTranscodeJobStatus PreviousJobStatus = JobStatus;
201   Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Stopped
204   Если (PreviousJobStatus != JobStatus)
206     Вызывает OnStopped(InCurrentTime)
```

<a id="sym-471627"></a>

## UTmvMediaTranscodeJob::Discard

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 211 · function

```
void UTmvMediaTranscodeJob::Discard(double InCurrentTime)
```

AST · строки 211–233

```
213 Если (IsRunning())
215   Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode Job for \"%ls\" is being discarded while still running. Stopping... ", *Settings.GetInputPath())
216   Вызывает RequestStop(InCurrentTime, ETmvMediaTranscodeJobStopReason::Discarded)
221 Если (Notification.IsValid())
223   Если (StopReason == ETmvMediaTranscodeJobStopReason::Cancelled)
225     Вызывает Notification->SetText(LOCTEXT("TranscodeCancelled", "Transcode Cancelled"))
227   Вызывает Notification->Close(/*bInSuccess*/ false)
228   Вызывает Notification.Reset()
231 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Discarding Transcode Job for \"%ls\".", *Settings.GetInputPath())
232 Вызывает ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob(this)
```

<a id="sym-471628"></a>

## UTmvMediaTranscodeJob::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 235 · function

```
void UTmvMediaTranscodeJob::Tick(const FTmvMediaTranscodeJobTime & InTime)
```

AST · строки 235–261

```
237 Если (JobStatus != ETmvMediaTranscodeJobStatus::Stopped)
240   Если (bIsError)
242     Вызывает RequestStop(InTime.CurrentTime, ETmvMediaTranscodeJobStopReason::Cancelled)
243     Завершает вызов без значения
246   Перебор — for (UTmvMediaTranscodeStage* Stage : Stages)
248     Вызывает Stage->Tick(this, InTime)
251   Если (AreStagesStopped())
253     Если (StopReason == ETmvMediaTranscodeJobStopReason::None)
255       Записывает в StopReason значение ETmvMediaTranscodeJobStopReason::Completed
257     Записывает в JobStatus значение ETmvMediaTranscodeJobStatus::Stopped
258     Вызывает OnStopped(InTime.CurrentTime)
```

<a id="sym-471629"></a>

## UTmvMediaTranscodeJob::UpdateProgress

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 263 · function

```
void UTmvMediaTranscodeJob::UpdateProgress(int32 InCurrentFrame,int32 InTotalFrames)
```

AST · строки 263–276

```
265 Если (Notification.IsValid())
267   Вызывает Notification->SetText(FText::Format(LOCTEXT("TranscodeProgress", "Transcode Completed {0}/{1}"), FText::AsNumber(InCurrentFrame), FText::AsNumber(InTotalFrames)))
272 Объявляет — FScopeLock lock(&JobStatsLock);
273 Записывает в JobStats.ProcessedFrame значение InCurrentFrame
274 Записывает в JobStats.TotalFramesToProcess значение InTotalFrames
```

<a id="sym-471630"></a>

## UTmvMediaTranscodeJob::GetJobStats

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 278 · function

```
FTmvMediaTranscodingJobStats UTmvMediaTranscodeJob::GetJobStats() const
```

AST · строки 278–282

```
280 Объявляет — FScopeLock lock(&JobStatsLock);
281 Возвращает JobStats
```

<a id="sym-471631"></a>

## UTmvMediaTranscodeJob::IsCompleted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 284 · function

```
bool UTmvMediaTranscodeJob::IsCompleted() const
```

Результат определяет оператор == для левого операнда JobStatus и правого операнда ETmvMediaTranscodeJobStatus::Stopped.

AST · строки 284–287

```
286 Возвращает JobStatus == ETmvMediaTranscodeJobStatus::Stopped
```

<a id="sym-471632"></a>

## UTmvMediaTranscodeJob::AreStagesStopped

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 289 · function

```
bool UTmvMediaTranscodeJob::AreStagesStopped() const
```

AST · строки 289–299

```
291 Перебор — for (const UTmvMediaTranscodeStage* Stage : Stages)
293   Если (Stage->GetStageStatus() != ETmvMediaTranscodeStageStatus::Stopped)
295     Возвращает false
298 Возвращает true
```

<a id="sym-471633"></a>

## UTmvMediaTranscodeJob::BeginDestroy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJob.cpp, строка 301 · function

```
void UTmvMediaTranscodeJob::BeginDestroy()
```

AST · строки 301–305

```
303 Вызывает Super::BeginDestroy()
304 Вызывает ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob(this)
```

<a id="sym-471634"></a>

## FTmvMediaTranscodeJobBuilder::FTmvMediaTranscodeJobBuilder

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 22 · function

```
FTmvMediaTranscodeJobBuilder::FTmvMediaTranscodeJobBuilder(const FTmvMediaTranscodeListItem & InJobItem)
```

AST · строки 22–25

```
23 Инициализирует — : JobItem(InJobItem)
24 Пустое тело функции.
```

<a id="sym-471635"></a>

## FTmvMediaTranscodeJobBuilder::WithOuter

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 27 · function

```
FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithOuter(UObject * InOuter)
```

Границы Ctags · строки 27–31

```
29 Записывает в Outer значение InOuter
30 Возвращает *this
```

<a id="sym-471636"></a>

## FTmvMediaTranscodeJobBuilder::WithFrameProducerClass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 33 · function

```
FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithFrameProducerClass(TSubclassOf<UTmvMediaFrameProducer> InClass)
```

Границы Ctags · строки 33–37

```
35 Записывает в FrameProducerClass значение InClass
36 Возвращает *this
```

<a id="sym-471637"></a>

## FTmvMediaTranscodeJobBuilder::WithFrameConverterClass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 39 · function

```
FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithFrameConverterClass(TSubclassOf<UTmvMediaFrameConverter> InClass)
```

Границы Ctags · строки 39–43

```
41 Записывает в FrameConverterClass значение InClass
42 Возвращает *this
```

<a id="sym-471638"></a>

## FTmvMediaTranscodeJobBuilder::WithFrameEncoderClass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 45 · function

```
FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithFrameEncoderClass(TSubclassOf<UTmvMediaFrameEncoder> InClass)
```

Границы Ctags · строки 45–49

```
47 Записывает в FrameEncoderClass значение InClass
48 Возвращает *this
```

<a id="sym-471639"></a>

## FTmvMediaTranscodeJobBuilder::WithMuxerClass

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 51 · function

```
FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithMuxerClass(TSubclassOf<UTmvMediaTranscodeMuxer> InClass)
```

Границы Ctags · строки 51–55

```
53 Записывает в MuxerClass значение InClass
54 Возвращает *this
```

<a id="sym-471640"></a>

## FTmvMediaTranscodeJobBuilder::OnPostBuild

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 57 · function

```
FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::OnPostBuild(FOnTranscodeJobBuilt InDelegate)
```

Границы Ctags · строки 57–61

```
59 Записывает в PostBuildDelegate значение MoveTemp(InDelegate)
60 Возвращает *this
```

<a id="sym-471641"></a>

## FTmvMediaTranscodeJobBuilder::Build

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobBuilder.cpp, строка 63 · function

```
UTmvMediaTranscodeJob * FTmvMediaTranscodeJobBuilder::Build(FTmvMediaMessageContext * OutMessageContext) const
```

AST · строки 63–141

```
68 Если (JobItem.Settings.OutputFormat == ETmvMediaTranscodeOutputFormat::Container)
70   Объявляет — const FTmvMediaEncoderOptions* EncoderOptionsPtr = JobItem.EncoderOptions.GetPtr<FTmvMediaEncoderOptions>();
71   Если (EncoderOptionsPtr && EncoderOptionsPtr->GetCodecFourCC() == 0)
73     Объявляет — FText Message = FText::Format( NSLOCTEXT("TmvMediaTranscodeJobBuilder", "ContainerNotSupportedByEncoder", "Job \"{0}\": encoder \"{1}\" cannot be muxed into a container. Pick a container-capable encoder or change the Output Format to Image Sequence."), FText::FromString(JobItem.Name), FText::FromName(EncoderOptionsPtr->GetEncoderName()));
79     Вызывает UE_TMV_MEDIA_MESSAGE_LOG(OutMessageContext, LogTmvMedia, Error, TEXT("TmvMediaTranscodeJobBuilder"), Message)
80     Возвращает nullptr
84 Объявляет — UObject* EffectiveOuter = Outer ? Outer.Get() : GetTransientPackage();
86 Объявляет — UTmvMediaTranscodeJob* TranscodeJob = NewObject<UTmvMediaTranscodeJob>(EffectiveOuter, NAME_None);
87 Если (!TranscodeJob)
89   Вызывает UE_LOGF(LogTmvMedia, Error, "FTmvMediaTranscodeJobBuilder: Failed to create UTmvMediaTranscodeJob.")
90   Возвращает nullptr
93 Вызывает TranscodeJob->SetId(JobItem.Id)
94 Записывает в TranscodeJob->JobName значение JobItem.Name
95 Записывает в TranscodeJob->Settings значение JobItem.Settings
98 Объявляет — UClass* EffectiveFrameProducerClass = FrameProducerClass.Get();
99 Если (!EffectiveFrameProducerClass)
101   Записывает в EffectiveFrameProducerClass значение TranscodeJob->Settings.bUseMediaPlayer ? static_cast<UClass*>(UTmvMediaPlayerFrameProducer::StaticClass()) : static_cast<UClass*>(UTmvMediaFileSequenceFrameProducer::StaticClass())
105 Вызывает TranscodeJob->AddStage(NewObject<UTmvMediaFrameProducer>(TranscodeJob, EffectiveFrameProducerClass, NAME_None))
108 Объявляет — UClass* EffectiveFrameConverterClass = FrameConverterClass.Get();
109 Если (!EffectiveFrameConverterClass)
111   Записывает в EffectiveFrameConverterClass значение UTmvMediaFrameConverter::StaticClass()
113 Вызывает TranscodeJob->AddStage(NewObject<UTmvMediaFrameConverter>(TranscodeJob, EffectiveFrameConverterClass, NAME_None))
116 Объявляет — UClass* EffectiveFrameEncoderClass = FrameEncoderClass.Get();
117 Если (!EffectiveFrameEncoderClass)
119   Записывает в EffectiveFrameEncoderClass значение UTmvMediaTmvFrameEncoder::StaticClass()
121 Вызывает TranscodeJob->AddStage(NewObject<UTmvMediaFrameEncoder>(TranscodeJob, EffectiveFrameEncoderClass, NAME_None))
124 Объявляет — UClass* EffectiveMuxerClass = MuxerClass.Get();
125 Если (!EffectiveMuxerClass)
127   Записывает в EffectiveMuxerClass значение (TranscodeJob->Settings.OutputFormat == ETmvMediaTranscodeOutputFormat::Container) ? static_cast<UClass*>(UTmvMediaContainerTranscodeMuxer::StaticClass()) : static_cast<UClass*>(UTmvMediaFileSequenceTranscodeMuxer::StaticClass())
131 Вызывает TranscodeJob->AddStage(NewObject<UTmvMediaTranscodeMuxer>(TranscodeJob, EffectiveMuxerClass, NAME_None))
133 Если (UTmvMediaFrameEncoder* EncoderStage = TranscodeJob->GetStage<UTmvMediaFrameEncoder>())
135   Вызывает EncoderStage->SetEncoderOptions(JobItem.EncoderOptions)
138 Вызывает PostBuildDelegate.ExecuteIfBound(TranscodeJob)
140 Возвращает TranscodeJob
```

<a id="sym-471642"></a>

## ITmvMediaTranscodeJobManager::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.cpp, строка 7 · function

```
ITmvMediaTranscodeJobManager * ITmvMediaTranscodeJobManager::Get()
```

AST · строки 7–14

```
9 Если (const ITmvMediaModule* TmvModule = ITmvMediaModule::Get())
11   Возвращает TmvModule->GetTranscodeJobManager()
13 Возвращает nullptr
```

<a id="sym-471643"></a>

## FTmvMediaTranscodeJobManager::GetTranscodeJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.cpp, строка 16 · function

```
void FTmvMediaTranscodeJobManager::GetTranscodeJobs(TArray<TWeakObjectPtr<UTmvMediaTranscodeJob>> & OutTranscodeJobs) const
```

AST · строки 16–20

```
18 Объявляет — FScopeLock lock(&TranscodeJobsLock);
19 Вызывает OutTranscodeJobs.Append(TranscodeJobs)
```

<a id="sym-471644"></a>

## FTmvMediaTranscodeJobManager::GetTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.cpp, строка 22 · function

```
UTmvMediaTranscodeJob * FTmvMediaTranscodeJobManager::GetTranscodeJob(const FGuid & InJobId) const
```

AST · строки 22–27

```
24 Объявляет — FScopeLock lock(&TranscodeJobsLock);
25 Объявляет — const TWeakObjectPtr<UTmvMediaTranscodeJob>* FoundTranscodeJob = TranscodeJobsById.Find(InJobId);
26 Возвращает FoundTranscodeJob ? FoundTranscodeJob->Get() : nullptr
```

<a id="sym-471645"></a>

## FTmvMediaTranscodeJobManager::RegisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.cpp, строка 29 · function

```
void FTmvMediaTranscodeJobManager::RegisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 29–72

```
31 Если (!InTranscodeJob)
33   Завершает вызов без значения
36 Объявляет — bool bJobExisted;
39 Объявляет — FScopeLock lock(&TranscodeJobsLock);
40 Вызывает PruneStaleTranscodeJobs()
42 Записывает в bJobExisted значение TranscodeJobs.Contains(InTranscodeJob)
43 Если (!bJobExisted)
45   Вызывает TranscodeJobs.Add(InTranscodeJob)
49 Если (InTranscodeJob->GetId().IsValid())
51   Если (bJobExisted)
54     Цикл — for (TMap<FGuid, TWeakObjectPtr<UTmvMediaTranscodeJob>>::TIterator It = TranscodeJobsById.CreateIterator(); It; ++It)
56       Если (It.Value() == InTranscodeJob && It.Key() != InTranscodeJob->GetId())
58         Вызывает It.RemoveCurrent()
63   Вызывает TranscodeJobsById.Add(InTranscodeJob->GetId(), InTranscodeJob)
68 Если (!bJobExisted)
70   Вызывает OnTranscodeJobAdded.Broadcast(InTranscodeJob)
```

<a id="sym-471646"></a>

## FTmvMediaTranscodeJobManager::UnregisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.cpp, строка 74 · function

```
void FTmvMediaTranscodeJobManager::UnregisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 74–97

```
76 Если (InTranscodeJob)
79   Объявляет — FScopeLock lock(&TranscodeJobsLock);
80   Вызывает TranscodeJobs.Remove(InTranscodeJob)
83   Цикл — for (TMap<FGuid, TWeakObjectPtr<UTmvMediaTranscodeJob>>::TIterator It = TranscodeJobsById.CreateIterator(); It; ++It)
85     Если (It.Value() == InTranscodeJob)
87       Вызывает It.RemoveCurrent()
91   Вызывает PruneStaleTranscodeJobs()
95   Вызывает OnTranscodeJobRemoved.Broadcast(InTranscodeJob)
```

<a id="sym-471647"></a>

## FTmvMediaTranscodeJobManager::PruneStaleTranscodeJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.cpp, строка 99 · function

```
void FTmvMediaTranscodeJobManager::PruneStaleTranscodeJobs()
```

AST · строки 99–116

```
101 Цикл — for (TArray<TWeakObjectPtr<UTmvMediaTranscodeJob>>::TIterator Iter(TranscodeJobs); Iter; ++Iter)
103   Если (Iter->IsStale())
105     Вызывает Iter.RemoveCurrent()
109 Цикл — for (TMap<FGuid, TWeakObjectPtr<UTmvMediaTranscodeJob>>::TIterator Iter(TranscodeJobsById); Iter; ++Iter)
111   Если (Iter.Value().IsStale())
113     Вызывает Iter.RemoveCurrent()
```

<a id="sym-471648"></a>

## FTmvMediaTranscodeJobManager::~FTmvMediaTranscodeJobManager

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 15 · prototype

```
FTmvMediaTranscodeJobManager::~FTmvMediaTranscodeJobManager()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471649"></a>

## FTmvMediaTranscodeJobManager::GetTranscodeJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 18 · prototype

```
void FTmvMediaTranscodeJobManager::GetTranscodeJobs(TArray<TWeakObjectPtr<UTmvMediaTranscodeJob>> & OutTranscodeJobs) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471643)

Комментарий исходника

```
~ Begin ITmvMediaTranscodeJobManager
```

<a id="sym-471650"></a>

## FTmvMediaTranscodeJobManager::GetTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 20 · prototype

```
UTmvMediaTranscodeJob * FTmvMediaTranscodeJobManager::GetTranscodeJob(const FGuid & InJobId) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471644)

<a id="sym-471651"></a>

## FTmvMediaTranscodeJobManager::RegisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 22 · prototype

```
void FTmvMediaTranscodeJobManager::RegisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471645)

<a id="sym-471652"></a>

## FTmvMediaTranscodeJobManager::UnregisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 24 · prototype

```
void FTmvMediaTranscodeJobManager::UnregisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

[Разбор связанной реализации](symbols-0472.md#sym-471646)

<a id="sym-471653"></a>

## FTmvMediaTranscodeJobManager::GetOnTranscodeJobAdded

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 26 · function

```
FOnTranscodeJobEvent & FTmvMediaTranscodeJobManager::GetOnTranscodeJobAdded()
```

Границы Ctags · строки 26–29

```
28 Возвращает OnTranscodeJobAdded
```

<a id="sym-471654"></a>

## FTmvMediaTranscodeJobManager::GetOnTranscodeJobRemoved

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 31 · function

```
FOnTranscodeJobEvent & FTmvMediaTranscodeJobManager::GetOnTranscodeJobRemoved()
```

Границы Ctags · строки 31–34

```
33 Возвращает OnTranscodeJobRemoved
```

<a id="sym-471655"></a>

## FTmvMediaTranscodeJobManager::PruneStaleTranscodeJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobManager.h, строка 39 · prototype

```
void FTmvMediaTranscodeJobManager::PruneStaleTranscodeJobs()
```

[Разбор связанной реализации](symbols-0472.md#sym-471647)

Комментарий исходника

```
Helper function to remove stale jobs from the internal containers.
```

<a id="sym-471656"></a>

## ITmvMediaTranscodeJobRunner::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 13 · function

```
ITmvMediaTranscodeJobRunner * ITmvMediaTranscodeJobRunner::Get()
```

AST · строки 13–20

```
15 Если (const ITmvMediaModule* TmvModule = ITmvMediaModule::Get())
17   Возвращает TmvModule->GetTranscodeJobRunner()
19 Возвращает nullptr
```

<a id="sym-471657"></a>

## FTmvMediaTranscodeJobRunner::FTmvMediaTranscodeJobRunner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 22 · function

```
FTmvMediaTranscodeJobRunner::FTmvMediaTranscodeJobRunner()
```

AST · строки 22–29

```
28 Записывает в EnginePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddRaw(this, &FTmvMediaTranscodeJobRunner::OnEnginePreExit)
```

<a id="sym-471658"></a>

## FTmvMediaTranscodeJobRunner::~FTmvMediaTranscodeJobRunner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 31 · function

```
FTmvMediaTranscodeJobRunner::~FTmvMediaTranscodeJobRunner()
```

Передаёт управление FCoreDelegates::OnEnginePreExit.Remove с аргументами EnginePreExitHandle. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FCoreDelegates::OnEnginePreExit.Remove(EnginePreExitHandle)
```

<a id="sym-471659"></a>

## FTmvMediaTranscodeJobRunner::OnEnginePreExit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 36 · function

```
void FTmvMediaTranscodeJobRunner::OnEnginePreExit()
```

Передаёт управление CancelAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает CancelAll()
```

<a id="sym-471660"></a>

## FTmvMediaTranscodeJobRunner::EnqueueJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 41 · function

```
void FTmvMediaTranscodeJobRunner::EnqueueJob(UTmvMediaTranscodeJob * InJob,const FTmvMediaTranscodeJobRunOptions & InOptions)
```

AST · строки 41–54

```
43 Если (!InJob)
45   Завершает вызов без значения
48 Вызывает PendingJobs.Add(FQueuedJob{ TStrongObjectPtr<UTmvMediaTranscodeJob>(InJob), InOptions })
50 Если (!CurrentJob.IsValid())
52   Вызывает StartNextJob()
```

<a id="sym-471661"></a>

## FTmvMediaTranscodeJobRunner::CancelAll

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 56 · function

```
void FTmvMediaTranscodeJobRunner::CancelAll()
```

AST · строки 56–81

```
58 Объявляет — const double Now = FApp::GetCurrentTime();
60 Если (CurrentJob.IsValid())
67   Вызывает CurrentJob->RequestStop(Now, ETmvMediaTranscodeJobStopReason::Cancelled)
68   Вызывает DiscardCurrentJob(Now)
72 Объявляет — TArray<FQueuedJob> Drained = MoveTemp(PendingJobs);
73 Перебор — for (const FQueuedJob& Pending : Drained)
75   Если (Pending.Job.IsValid())
77     Вызывает Pending.Job->Discard(Now)
78     Вызывает OnJobFinishedDelegate.Broadcast(Pending.Job.Get())
```

<a id="sym-471662"></a>

## FTmvMediaTranscodeJobRunner::CancelJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 83 · function

```
void FTmvMediaTranscodeJobRunner::CancelJob(const FGuid & InJobId)
```

AST · строки 83–119

```
85 Если (!InJobId.IsValid())
87   Завершает вызов без значения
90 Объявляет — const double Now = FApp::GetCurrentTime();
92 Если (CurrentJob.IsValid() && CurrentJob->GetId() == InJobId)
99   Вызывает CurrentJob->RequestStop(Now, ETmvMediaTranscodeJobStopReason::Cancelled)
100   Вызывает DiscardCurrentJob(Now)
101   Если (!StartNextJob() && !HasActiveOrPendingJobs())
103     Вызывает OnAllJobsFinishedDelegate.Broadcast()
105   Завершает вызов без значения
108 Цикл — for (int32 Index = 0; Index < PendingJobs.Num(); ++Index)
110   Если (PendingJobs[Index].Job.IsValid() && PendingJobs[Index].Job->GetId() == InJobId)
112     Объявляет — FQueuedJob Removed = MoveTemp(PendingJobs[Index]);
113     Вызывает PendingJobs.RemoveAt(Index)
114     Вызывает Removed.Job->Discard(Now)
115     Вызывает OnJobFinishedDelegate.Broadcast(Removed.Job.Get())
116     Завершает вызов без значения
```

<a id="sym-471663"></a>

## FTmvMediaTranscodeJobRunner::IsJobActiveOrPending

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 121 · function

```
bool FTmvMediaTranscodeJobRunner::IsJobActiveOrPending(const FGuid & InJobId) const
```

AST · строки 121–136

```
123 Если (CurrentJob.IsValid() && CurrentJob->GetId() == InJobId)
125   Возвращает true
128 Перебор — for (const FQueuedJob& Pending : PendingJobs)
130   Если (Pending.Job.IsValid() && Pending.Job->GetId() == InJobId)
132     Возвращает true
135 Возвращает false
```

<a id="sym-471664"></a>

## FTmvMediaTranscodeJobRunner::HasActiveOrPendingJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 138 · function

```
bool FTmvMediaTranscodeJobRunner::HasActiveOrPendingJobs() const
```

AST · строки 138–141

```
140 Возвращает CurrentJob.IsValid() || !PendingJobs.IsEmpty()
```

<a id="sym-471665"></a>

## FTmvMediaTranscodeJobRunner::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 143 · function

```
void FTmvMediaTranscodeJobRunner::Tick(float InDeltaTime)
```

AST · строки 143–176

```
145 Если (!CurrentJob.IsValid())
147   Завершает вызов без значения
150 Объявляет — const double Now = FApp::GetCurrentTime();
152 Объявляет — FTmvMediaTranscodeJobTime JobTime;
153 Записывает в JobTime.CurrentTime значение Now
154 Записывает в JobTime.DeltaTime значение InDeltaTime
155 Вызывает CurrentJob->Tick(JobTime)
157 Если (!bCurrentJobTimedOut && CurrentJobOptions.TimeoutSeconds > 0.0 && (Now - CurrentJobStartTime) > CurrentJobOptions.TimeoutSeconds)
161   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Job \"%ls\" exceeded timeout of %.1fs - requesting cancel.", *CurrentJob->JobName, CurrentJobOptions.TimeoutSeconds)
163   Вызывает CurrentJob->RequestStop(Now, ETmvMediaTranscodeJobStopReason::Cancelled)
164   Записывает в bCurrentJobTimedOut значение true
167 Если (CurrentJob->IsCompleted())
169   Вызывает DiscardCurrentJob(Now)
171   Если (!StartNextJob() && !HasActiveOrPendingJobs())
173     Вызывает OnAllJobsFinishedDelegate.Broadcast()
```

<a id="sym-471666"></a>

## FTmvMediaTranscodeJobRunner::IsTickable

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 178 · function

```
bool FTmvMediaTranscodeJobRunner::IsTickable() const
```

Возвращает результат CurrentJob.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает CurrentJob.IsValid()
```

<a id="sym-471667"></a>

## FTmvMediaTranscodeJobRunner::GetStatId

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 183 · function

```
TStatId FTmvMediaTranscodeJobRunner::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTmvMediaTranscodeJobRunner, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTmvMediaTranscodeJobRunner, STATGROUP_Tickables)
```

<a id="sym-471668"></a>

## FTmvMediaTranscodeJobRunner::StartNextJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 188 · function

```
bool FTmvMediaTranscodeJobRunner::StartNextJob()
```

AST · строки 188–224

```
190 Цикл с условием — while (!PendingJobs.IsEmpty())
192   Объявляет — FQueuedJob Next = MoveTemp(PendingJobs[0]);
193   Вызывает PendingJobs.RemoveAt(0)
195   Если (!Next.Job.IsValid())
197     Переходит к следующей итерации — continue;
200   Записывает в CurrentJob значение MoveTemp(Next.Job)
201   Записывает в CurrentJobOptions значение MoveTemp(Next.Options)
202   Записывает в CurrentJobStartTime значение FApp::GetCurrentTime()
203   Записывает в bCurrentJobTimedOut значение false
205   Вызывает CurrentJobOptions.OnPreStart.ExecuteIfBound(CurrentJob.Get())
207   Если (CurrentJob->Start(CurrentJobStartTime))
209     Вызывает UE_LOGF(LogTmvMedia, Display, "Transcode Job \"%ls\" started.", *CurrentJob->JobName)
210     Вызывает OnJobStartedDelegate.Broadcast(CurrentJob.Get())
211     Возвращает true
216   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Job \"%ls\" failed to start. Skipping.", *CurrentJob->JobName)
217   Вызывает CurrentJob->Discard(FApp::GetCurrentTime())
218   Вызывает OnJobFinishedDelegate.Broadcast(CurrentJob.Get())
219   Вызывает CurrentJob.Reset()
220   Записывает в CurrentJobOptions значение FTmvMediaTranscodeJobRunOptions{}
221   Записывает в CurrentJobStartTime значение 0.0
223 Возвращает false
```

<a id="sym-471669"></a>

## FTmvMediaTranscodeJobRunner::DiscardCurrentJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.cpp, строка 226 · function

```
void FTmvMediaTranscodeJobRunner::DiscardCurrentJob(double InCurrentTime)
```

AST · строки 226–257

```
228 Если (!CurrentJob.IsValid())
230   Завершает вызов без значения
233 Объявляет — const double ElapsedSeconds = InCurrentTime - CurrentJobStartTime;
235 Если (bCurrentJobTimedOut)
237   Вызывает UE_LOGF(LogTmvMedia, Error, "Transcode Job \"%ls\" aborted after timeout in %.1fs.", *CurrentJob->JobName, ElapsedSeconds)
239 Иначе
239   Если (CurrentJob->StopReason == ETmvMediaTranscodeJobStopReason::Cancelled)
241     Вызывает UE_LOGF(LogTmvMedia, Display, "Transcode Job \"%ls\" cancelled after %.1fs.", *CurrentJob->JobName, ElapsedSeconds)
243   Иначе
245     Вызывает UE_LOGF(LogTmvMedia, Display, "Transcode Job \"%ls\" completed in %.1fs.", *CurrentJob->JobName, ElapsedSeconds)
250 Вызывает CurrentJob->Discard(InCurrentTime)
251 Вызывает OnJobFinishedDelegate.Broadcast(CurrentJob.Get())
253 Вызывает CurrentJob.Reset()
254 Записывает в CurrentJobOptions значение FTmvMediaTranscodeJobRunOptions{}
255 Записывает в CurrentJobStartTime значение 0.0
256 Записывает в bCurrentJobTimedOut значение false
```

<a id="sym-471670"></a>

## FTmvMediaTranscodeJobRunner::FTmvMediaTranscodeJobRunner

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 21 · prototype

```
FTmvMediaTranscodeJobRunner::FTmvMediaTranscodeJobRunner()
```

[Разбор связанной реализации](symbols-0472.md#sym-471657)

<a id="sym-471671"></a>

## FTmvMediaTranscodeJobRunner::EnqueueJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 25 · prototype

```
void FTmvMediaTranscodeJobRunner::EnqueueJob(UTmvMediaTranscodeJob * InJob,const FTmvMediaTranscodeJobRunOptions & InOptions={})
```

[Разбор связанной реализации](symbols-0472.md#sym-471660)

Комментарий исходника

```
~ Begin ITmvMediaTranscodeJobRunner
```

<a id="sym-471672"></a>

## FTmvMediaTranscodeJobRunner::CancelAll

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 26 · prototype

```
void FTmvMediaTranscodeJobRunner::CancelAll()
```

[Разбор связанной реализации](symbols-0472.md#sym-471661)

<a id="sym-471673"></a>

## FTmvMediaTranscodeJobRunner::CancelJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 27 · prototype

```
void FTmvMediaTranscodeJobRunner::CancelJob(const FGuid & InJobId)
```

[Разбор связанной реализации](symbols-0472.md#sym-471662)

<a id="sym-471674"></a>

## FTmvMediaTranscodeJobRunner::IsJobActiveOrPending

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 28 · prototype

```
bool FTmvMediaTranscodeJobRunner::IsJobActiveOrPending(const FGuid & InJobId) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471663)

<a id="sym-471675"></a>

## FTmvMediaTranscodeJobRunner::HasActiveOrPendingJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 29 · prototype

```
bool FTmvMediaTranscodeJobRunner::HasActiveOrPendingJobs() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471664)

<a id="sym-471676"></a>

## FTmvMediaTranscodeJobRunner::GetOnJobStarted

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 31 · function

```
FOnRunnerJobEvent & FTmvMediaTranscodeJobRunner::GetOnJobStarted()
```

Границы Ctags · строки 31–31

```
31 Возвращает OnJobStartedDelegate
```

<a id="sym-471677"></a>

## FTmvMediaTranscodeJobRunner::GetOnJobFinished

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 32 · function

```
FOnRunnerJobEvent & FTmvMediaTranscodeJobRunner::GetOnJobFinished()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnJobFinishedDelegate
```

<a id="sym-471678"></a>

## FTmvMediaTranscodeJobRunner::GetOnAllJobsFinished

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 33 · function

```
FOnAllJobsFinished & FTmvMediaTranscodeJobRunner::GetOnAllJobsFinished()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnAllJobsFinishedDelegate
```

<a id="sym-471679"></a>

## FTmvMediaTranscodeJobRunner::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 37 · prototype

```
void FTmvMediaTranscodeJobRunner::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471665)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-471680"></a>

## FTmvMediaTranscodeJobRunner::GetTickableTickType

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 38 · function

```
ETickableTickType FTmvMediaTranscodeJobRunner::GetTickableTickType() const
```

AST · строки 38–38

```
38 Возвращает ETickableTickType::Conditional
```

<a id="sym-471681"></a>

## FTmvMediaTranscodeJobRunner::IsTickable

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 39 · prototype

```
bool FTmvMediaTranscodeJobRunner::IsTickable() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471666)

<a id="sym-471682"></a>

## FTmvMediaTranscodeJobRunner::IsTickableInEditor

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 40 · function

```
bool FTmvMediaTranscodeJobRunner::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-471683"></a>

## FTmvMediaTranscodeJobRunner::IsTickableWhenPaused

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 41 · function

```
bool FTmvMediaTranscodeJobRunner::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-471684"></a>

## FTmvMediaTranscodeJobRunner::GetStatId

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 42 · prototype

```
TStatId FTmvMediaTranscodeJobRunner::GetStatId() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471667)

<a id="sym-471685"></a>

## FTmvMediaTranscodeJobRunner::StartNextJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 47 · prototype

```
bool FTmvMediaTranscodeJobRunner::StartNextJob()
```

[Разбор связанной реализации](symbols-0472.md#sym-471668)

Комментарий исходника

```
Pop and start jobs from the head of the queue until one starts or the queue is drained.
```

<a id="sym-471686"></a>

## FTmvMediaTranscodeJobRunner::DiscardCurrentJob

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 50 · prototype

```
void FTmvMediaTranscodeJobRunner::DiscardCurrentJob(double InCurrentTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471669)

Комментарий исходника

```
Discard the active job and clear active-job state. Broadcasts OnJobFinished.
```

<a id="sym-471687"></a>

## FTmvMediaTranscodeJobRunner::OnEnginePreExit

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeJobRunner.h, строка 53 · prototype

```
void FTmvMediaTranscodeJobRunner::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0472.md#sym-471659)

Комментарий исходника

```
Cancel any in-flight work while plugin modules are still loaded (pre-shutdown hook).
```

<a id="sym-471688"></a>

## UE::TmvMedia::Transcode::GetDefaultEncoderOptionsStruct

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 17 · function

```
const UScriptStruct * UE::TmvMedia::Transcode::GetDefaultEncoderOptionsStruct()
```

AST · строки 17–41

```
20 Объявляет — const UScriptStruct* BaseStruct = FTmvMediaEncoderOptions::StaticStruct();
22 Объявляет — const UScriptStruct* FoundStruct = nullptr;
24 Перебор — for (const UScriptStruct* CurrentStruct : TObjectRange<UScriptStruct>())
26   Если (CurrentStruct != BaseStruct && CurrentStruct->IsChildOf(BaseStruct))
28     Если (CurrentStruct->GetName().Contains(TEXT("apv")))
30       Записывает в FoundStruct значение CurrentStruct
31       Выходит из ближайшего цикла или switch — break;
33     Если (FoundStruct == nullptr)
35       Записывает в FoundStruct значение CurrentStruct
40 Возвращает FoundStruct
```

<a id="sym-471689"></a>

## UE::TmvMedia::Transcode::GetDefaultMuxerName

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 44 · function

```
FName UE::TmvMedia::Transcode::GetDefaultMuxerName()
```

AST · строки 44–62

```
46 Объявляет — const ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get();
47 Если (!TmvMediaModule)
49   Возвращает NAME_None
52 Объявляет — TArray<TWeakPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe>> MuxerFactories;
53 Вызывает TmvMediaModule->GetMuxerFactories(MuxerFactories)
54 Перебор — for (const TWeakPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe>& FactoryWeak : MuxerFactories)
56   Если (const TSharedPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe> MuxerFactory = FactoryWeak.Pin())
58     Возвращает MuxerFactory->GetName()
61 Возвращает NAME_None
```

<a id="sym-471690"></a>

## UTmvMediaTranscodeList::InsertItemAt

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 65 · function

```
void UTmvMediaTranscodeList::InsertItemAt(int32 InItemIndex,const FTmvMediaTranscodeListItem * InItem)
```

AST · строки 65–101

```
67 Если (InItemIndex < 0)
69   Завершает вызов без значения
72 Объявляет — FTmvMediaTranscodeListItem NewItem;
73 Записывает в NewItem.Id значение FGuid::NewGuid()
75 Если (InItem)
77   Записывает в NewItem.Name значение GenerateDuplicateName(InItem->Name)
78   Записывает в NewItem.Settings значение InItem->Settings
79   Записывает в NewItem.EncoderOptions значение InItem->EncoderOptions
81 Иначе
83   Записывает в NewItem.Name значение GenerateNewItemName()
84   Записывает в NewItem.Settings.Muxer.Name значение UE::TmvMedia::Transcode::GetDefaultMuxerName()
85   Если (const UScriptStruct* SelectedStruct = UE::TmvMedia::Transcode::GetDefaultEncoderOptionsStruct())
87     Вызывает NewItem.EncoderOptions.InitializeAsScriptStruct(SelectedStruct)
91 Если (InItemIndex >= Items.Num())
93   Вызывает Items.Add(MoveTemp(NewItem))
94   Вызывает OnItemEvent.Broadcast(this, FTmvMediaTranscodeListItemEventArgs{ETmvMediaTranscodeListItemEventType::ItemsAdded, {Items.Num()-1}})
96 Иначе
98   Вызывает Items.Insert(MoveTemp(NewItem), InItemIndex)
99   Вызывает OnItemEvent.Broadcast(this, FTmvMediaTranscodeListItemEventArgs{ETmvMediaTranscodeListItemEventType::ItemsAdded, {InItemIndex}})
```

<a id="sym-471691"></a>

## UTmvMediaTranscodeList::RemoveItemAt

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 103 · function

```
bool UTmvMediaTranscodeList::RemoveItemAt(int32 InItemIndex)
```

AST · строки 103–112

```
105 Если (Items.IsValidIndex(InItemIndex))
107   Вызывает Items.RemoveAt(InItemIndex)
108   Вызывает OnItemEvent.Broadcast(this, FTmvMediaTranscodeListItemEventArgs{ETmvMediaTranscodeListItemEventType::ItemsRemoved, {InItemIndex}})
109   Возвращает true
111 Возвращает false
```

<a id="sym-471692"></a>

## UTmvMediaTranscodeList::RemoveItems

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 114 · function

```
void UTmvMediaTranscodeList::RemoveItems(TConstArrayView<int32> InItemIndices)
```

AST · строки 114–145

```
119 Объявляет — TArray<int32> SortedIndices;
120 Вызывает SortedIndices.Append(InItemIndices)
121 Вызывает Algo::Sort(SortedIndices)
124 Вызывает SortedIndices.SetNum(Algo::Unique(SortedIndices))
126 Объявляет — TArray<int32> RemovedIndices;
127 Вызывает RemovedIndices.Reserve(SortedIndices.Num())
129 Перебор — for (int32 Index : ReverseIterate(SortedIndices))
131   Если (Items.IsValidIndex(Index))
133     Вызывает Items.RemoveAt(Index)
134     Вызывает RemovedIndices.Add(Index)
138 Если (!RemovedIndices.IsEmpty())
140   Объявляет — FTmvMediaTranscodeListItemEventArgs ItemEventArgs;
141   Записывает в ItemEventArgs.Type значение ETmvMediaTranscodeListItemEventType::ItemsRemoved
142   Записывает в ItemEventArgs.ItemIndices значение MoveTemp(RemovedIndices)
143   Вызывает OnItemEvent.Broadcast(this, ItemEventArgs)
```

<a id="sym-471693"></a>

## UTmvMediaTranscodeList::ValidateJobItem

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 147 · function

```
bool UTmvMediaTranscodeList::ValidateJobItem(const FTmvMediaTranscodeListItem & InJobItem,FString * OutError)
```

AST · строки 147–178

```
149 Объявляет — auto AppendReason = [OutError](const TCHAR* InReason) { if (OutError) { if (!OutError->IsEmpty()) { OutError->AppendChar(TEXT('\n')); } OutError->Append(InReason); } };
161 Объявляет — bool bValid = true;
162 Если (!InJobItem.Settings.IsInputPathSet())
164   Вызывает AppendReason(TEXT("Input path is not set."))
165   Записывает в bValid значение false
167 Если (!InJobItem.Settings.IsOutputPathSet())
169   Вызывает AppendReason(TEXT("Output path is not set."))
170   Записывает в bValid значение false
172 Если (InJobItem.Settings.bMakeOutputAsset && InJobItem.Settings.OutputAssetDirectory.Path.IsEmpty())
174   Вызывает AppendReason(TEXT("bMakeOutputAsset is set but OutputAssetDirectory is empty."))
175   Записывает в bValid значение false
177 Возвращает bValid
```

<a id="sym-471694"></a>

## UTmvMediaTranscodeList::ValidateJobItem::__anonfb3d7ec60102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 150 · function

```
UTmvMediaTranscodeList::ValidateJobItem::__anonfb3d7ec60102(const TCHAR* InReason)
```

Лямбда AST · строки 150–159

```
149 Захват лямбды — [OutError]
151 Если (OutError)
153   Если (!OutError->IsEmpty())
155     Вызывает OutError->AppendChar(TEXT('\n'))
157   Вызывает OutError->Append(InReason)
```

<a id="sym-471695"></a>

## UTmvMediaTranscodeList::ReorderItems

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 180 · function

```
bool UTmvMediaTranscodeList::ReorderItems(int32 InFromIndex,int32 InToIndex)
```

AST · строки 180–217

```
182 Если (!Items.IsValidIndex(InFromIndex) || InToIndex < 0)
184   Возвращает false
187 Объявляет — FTmvMediaTranscodeListItem ItemToMove = Items[InFromIndex];
189 Объявляет — int32 MovedIndex;
191 Если (InToIndex >= Items.Num())
193   Вызывает Items.Add(MoveTemp(ItemToMove))
194   Записывает в MovedIndex значение Items.Num() - 1
196 Иначе
198   Вызывает Items.Insert(MoveTemp(ItemToMove), InToIndex)
199   Записывает в MovedIndex значение InToIndex
202 Если (MovedIndex > InFromIndex)
204   Операция — --MovedIndex
205   Вызывает Items.RemoveAt(InFromIndex)
207 Иначе
209   Вызывает Items.RemoveAt(InFromIndex+1)
212 Объявляет — FTmvMediaTranscodeListItemEventArgs ItemEventArgs;
213 Записывает в ItemEventArgs.Type значение ETmvMediaTranscodeListItemEventType::ItemsReordered
214 Вызывает ItemEventArgs.ItemIndices.Add(MovedIndex)
215 Вызывает OnItemEvent.Broadcast(this, ItemEventArgs)
216 Возвращает true
```

<a id="sym-471696"></a>

## UTmvMediaTranscodeList::PostLoad

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 219 · function

```
void UTmvMediaTranscodeList::PostLoad()
```

AST · строки 219–230

```
221 Вызывает Super::PostLoad()
223 Перебор — for (FTmvMediaTranscodeListItem& Item : Items)
225   Если (!Item.Id.IsValid())
227     Записывает в Item.Id значение FGuid::NewGuid()
```

<a id="sym-471697"></a>

## UTmvMediaTranscodeList::PostEditUndo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 233 · function

```
void UTmvMediaTranscodeList::PostEditUndo()
```

AST · строки 233–239

```
235 Вызывает Super::PostEditUndo()
238 Вызывает GetOnItemEvent().Broadcast(this, {ETmvMediaTranscodeListItemEventType::ItemsModified, {}})
```

<a id="sym-471698"></a>

## UTmvMediaTranscodeList::GenerateNewItemName

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 242 · function

```
FString UTmvMediaTranscodeList::GenerateNewItemName() const
```

AST · строки 242–259

```
245 Объявляет — static const FString Prefix = TEXT("JobItem_");
246 Объявляет — int32 MaxNumber = -1;
247 Перебор — for (const FTmvMediaTranscodeListItem& Item : Items)
249   Если (Item.Name.StartsWith(Prefix))
251     Объявляет — int32 Number;
252     Если (LexTryParseString(Number, *Item.Name.RightChop(Prefix.Len())))
254       Записывает в MaxNumber значение FMath::Max(MaxNumber, Number)
258 Возвращает FString::Printf(TEXT("JobItem_%d"), MaxNumber + 1)
```

<a id="sym-471699"></a>

## UTmvMediaTranscodeList::GenerateDuplicateName

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeList.cpp, строка 261 · function

```
FString UTmvMediaTranscodeList::GenerateDuplicateName(const FString & InSourceName) const
```

AST · строки 261–309

```
263 Объявляет — static const FString DupSuffix = TEXT("_Dup");
266 Объявляет — FString BaseName = InSourceName;
267 Если (BaseName.EndsWith(DupSuffix))
269   Вызывает BaseName.LeftChopInline(DupSuffix.Len())
271 Иначе
273   Объявляет — const int32 LastDupIdx = BaseName.Find(DupSuffix, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
274   Если (LastDupIdx != INDEX_NONE)
276     Объявляет — const FString Tail = BaseName.RightChop(LastDupIdx + DupSuffix.Len());
277     Объявляет — int32 Num;
278     Если (LexTryParseString(Num, *Tail))
280       Вызывает BaseName.LeftInline(LastDupIdx)
287 Объявляет — const FString DupPrefix = BaseName + DupSuffix;
288 Объявляет — int32 MaxDupIndex = 0;
289 Перебор — for (const FTmvMediaTranscodeListItem& ExistingItem : Items)
291   Если (ExistingItem.Name == DupPrefix)
293     Записывает в MaxDupIndex значение FMath::Max(MaxDupIndex, 1)
295   Иначе
295     Если (ExistingItem.Name.StartsWith(DupPrefix))
297       Объявляет — const FString Tail = ExistingItem.Name.RightChop(DupPrefix.Len());
298       Объявляет — int32 Num;
299       Если (LexTryParseString(Num, *Tail) && Num >= 2)
301         Записывает в MaxDupIndex значение FMath::Max(MaxDupIndex, Num)
306 Возвращает MaxDupIndex == 0 ? DupPrefix : FString::Printf(TEXT("%s_Dup%d"), *BaseName, MaxDupIndex + 1)
```

<a id="sym-471700"></a>

## UE::TmvMedia::IsMemoryAwareConcurrencyEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.cpp, строка 26 · function

```
bool UE::TmvMedia::IsMemoryAwareConcurrencyEnabled()
```

Результат определяет оператор != для левого операнда GTmvTranscodeMemoryAwareConcurrency и правого операнда 0.

AST · строки 26–29

```
28 Возвращает GTmvTranscodeMemoryAwareConcurrency != 0
```

<a id="sym-471701"></a>

## UE::TmvMedia::WarnGpuSharedStatsUnavailableOnce

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.cpp, строка 40 · function

```
void UE::TmvMedia::WarnGpuSharedStatsUnavailableOnce()
```

AST · строки 40–55

```
42 Объявляет — static std::atomic<bool> bWarned = false;
43 Если (bWarned.exchange(true, std::memory_order_relaxed))
45   Завершает вызов без значения
48 Вызывает UE_LOGF(LogTmvMedia, Warning, "Transcode memory budget: the RHI reports no GPU-shared memory stats, so in-flight frames " "are budgeted against physical memory alone. Either this RHI does not implement the query, " "or this is a Shipping build - the D3D12 stats need STATS or CSV_PROFILER_STATS. Readback " "staging lives in that pool, so the concurrency clamp is less protective here: lower " "TmvMedia.Transcode.MediaPlayer.MemoryBudgetFraction if a high-resolution transcode proves " "unstable.")
```

<a id="sym-471702"></a>

## UE::TmvMedia::FramesAllowedIn

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.cpp, строка 58 · function

```
uint64 UE::TmvMedia::FramesAllowedIn(uint64 InPoolBudget,uint64 InBytesPerFrame)
```

AST · строки 58–61

```
60 Возвращает (InBytesPerFrame > 0) ? (InPoolBudget / InBytesPerFrame) : MAX_uint64
```

<a id="sym-471703"></a>

## UE::TmvMedia::ComputeFrameMemoryBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.cpp, строка 63 · function

```
FFrameMemoryBudget UE::TmvMedia::ComputeFrameMemoryBudget(const FFrameMemoryCost & InCost,float InBudgetFraction)
```

AST · строки 63–126

```
65 Объявляет — FFrameMemoryBudget Budget;
66 Записывает в Budget.Cost значение InCost
67 Записывает в Budget.Fraction значение FMath::Clamp(InBudgetFraction, 0.05f, 1.0f)
68 Записывает в Budget.AvailablePhysical значение FPlatformMemory::GetStats().AvailablePhysical
70 Если (InCost.GpuSharedBytes > 0)
76   Объявляет — FRHIMemoryStats RhiStats;
77   Вызывает RHIGetMemoryStats(RhiStats)
78   Если (RhiStats.IsValid() && RhiStats.BudgetSystem > 0)
83     Записывает в Budget.bGpuSharedConsulted значение true
84     Записывает в Budget.AvailableGpuShared значение RhiStats.AvailableSystem
85     Записывает в Budget.GpuSharedOverBudget значение RhiStats.DemotedSystem
87   Иначе
90     Вызывает WarnGpuSharedStatsUnavailableOnce()
98 Объявляет — const uint64 HostBudget = (uint64)(Budget.AvailablePhysical * Budget.Fraction);
100 Записывает в Budget.BindingPool значение EFrameMemoryPool::Host
101 Записывает в Budget.BytesPerFrame значение InCost.HostBytes
102 Записывает в Budget.BudgetedBytes значение HostBudget
103 Записывает в Budget.Available значение Budget.AvailablePhysical
104 Записывает в Budget.AllowedFrames значение FramesAllowedIn(HostBudget, InCost.HostBytes)
105 Записывает в Budget.bFitsSingleFrame значение InCost.HostBytes <= HostBudget
107 Если (Budget.bGpuSharedConsulted)
109   Объявляет — const uint64 GpuSharedBudget = (uint64)(Budget.AvailableGpuShared * Budget.Fraction);
110   Объявляет — const uint64 GpuSharedFrames = FramesAllowedIn(GpuSharedBudget, InCost.GpuSharedBytes);
112   Если (GpuSharedFrames < Budget.AllowedFrames)
114     Записывает в Budget.BindingPool значение EFrameMemoryPool::GpuShared
115     Записывает в Budget.BytesPerFrame значение InCost.GpuSharedBytes
116     Записывает в Budget.BudgetedBytes значение GpuSharedBudget
117     Записывает в Budget.Available значение Budget.AvailableGpuShared
118     Записывает в Budget.AllowedFrames значение GpuSharedFrames
122   Записывает в Budget.bFitsSingleFrame значение Budget.bFitsSingleFrame && (InCost.GpuSharedBytes <= GpuSharedBudget)
125 Возвращает Budget
```

<a id="sym-471704"></a>

## UE::TmvMedia::DescribeBudgetPools

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.cpp, строка 128 · function

```
FString UE::TmvMedia::DescribeBudgetPools(const FFrameMemoryBudget & InBudget)
```

AST · строки 128–155

```
132 Объявляет — FString Detail = FString::Printf(TEXT("physical ~%llu MB free vs ~%llu MB/frame"), InBudget.AvailablePhysical >> 20, InBudget.Cost.HostBytes >> 20);
135 Если (InBudget.bGpuSharedConsulted)
137   Обновляет Detail операцией += с FString::Printf(TEXT("; gpu-shared ~%llu MB free"), InBudget.AvailableGpuShared >> 20)
139   Если (InBudget.GpuSharedOverBudget > 0)
141     Обновляет Detail операцией += с FString::Printf(TEXT(" (over budget by ~%llu MB)"), InBudget.GpuSharedOverBudget >> 20)
144   Обновляет Detail операцией += с FString::Printf(TEXT(" vs ~%llu MB/frame"), InBudget.Cost.GpuSharedBytes >> 20)
146 Иначе
146   Если (InBudget.Cost.GpuSharedBytes > 0)
148     Обновляет Detail операцией += с TEXT("; gpu-shared not reported by this RHI/build")
151 Обновляет Detail операцией += с FString::Printf(TEXT("; %ls binding"), (InBudget.BindingPool == EFrameMemoryPool::GpuShared) ? TEXT("gpu-shared") : TEXT("physical"))
154 Возвращает Detail
```

<a id="sym-471705"></a>

## UE::TmvMedia::ClampConcurrencyToBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.cpp, строка 157 · function

```
int32 UE::TmvMedia::ClampConcurrencyToBudget(const FFrameMemoryBudget & InBudget,int32 InRequestedFrames,const TCHAR * InLogContext)
```

AST · строки 157–172

```
159 Объявляет — const int32 RequestedFrames = FMath::Max(1, InRequestedFrames);
160 Объявляет — const int32 AllowedFrames = (int32)FMath::Clamp<uint64>(InBudget.AllowedFrames, 1, (uint64)RequestedFrames);
162 Объявляет — const FString AvailableDetail = DescribeBudgetPools(InBudget);
164 Вызывает UE_LOGF(LogTmvMedia, Display, "%ls: memory-aware concurrency = %d frame(s) (requested up to %d). Binding pool: ~%llu MB " "per frame against a ~%llu MB budget of ~%llu MB available (%ls, fraction %.2f).", InLogContext, AllowedFrames, RequestedFrames, InBudget.BytesPerFrame >> 20, InBudget.BudgetedBytes >> 20, InBudget.Available >> 20, *AvailableDetail, InBudget.Fraction)
171 Возвращает AllowedFrames
```

<a id="sym-471706"></a>

## UE::TmvMedia::IsMemoryAwareConcurrencyEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.h, строка 95 · prototype

```
bool UE::TmvMedia::IsMemoryAwareConcurrencyEnabled()
```

[Разбор связанной реализации](symbols-0472.md#sym-471700)

Комментарий исходника

```
Returns whether transcode stages should size their concurrency to available memory.
```

<a id="sym-471707"></a>

## UE::TmvMedia::ComputeFrameMemoryBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.h, строка 102 · prototype

```
FFrameMemoryBudget UE::TmvMedia::ComputeFrameMemoryBudget(const FFrameMemoryCost & InCost,float InBudgetFraction)
```

[Разбор связанной реализации](symbols-0472.md#sym-471703)

Комментарий исходника

```
Budgets one in-flight frame against live memory stats, charging each pool only for the part of the
frame that lives in it. InCost is the caller's own peak estimate, since each stage holds a
different mix of buffers. The GPU-shared pool is consulted only when InCost charges it.
```

<a id="sym-471708"></a>

## UE::TmvMedia::DescribeBudgetPools

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.h, строка 108 · prototype

```
FString UE::TmvMedia::DescribeBudgetPools(const FFrameMemoryBudget & InBudget)
```

[Разбор связанной реализации](symbols-0472.md#sym-471704)

Комментарий исходника

```
Describes the pools behind the budget, naming the one that bound it. For logs and error reporting:
which pool ran out is the question every budget-driven clamp or refusal raises.
```

<a id="sym-471709"></a>

## UE::TmvMedia::ClampConcurrencyToBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMemoryBudget.h, строка 114 · prototype

```
int32 UE::TmvMedia::ClampConcurrencyToBudget(const FFrameMemoryBudget & InBudget,int32 InRequestedFrames,const TCHAR * InLogContext)
```

[Разбор связанной реализации](symbols-0472.md#sym-471705)

Комментарий исходника

```
Converts a budget into a frame count, never exceeding InRequestedFrames and never below 1, and
logs the decision. InLogContext names the calling stage.
```

<a id="sym-471710"></a>

## UTmvMediaTranscodeMuxer::GetContainerOutputFilePath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMuxer.cpp, строка 13 · function

```
FString UTmvMediaTranscodeMuxer::GetContainerOutputFilePath(const UTmvMediaTranscodeJob * InParentJob,const TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> & InMuxerFactory)
```

AST · строки 13–36

```
15 Если (!IsValid(InParentJob))
17   Возвращает FString()
20 Объявляет — TSharedPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe> MuxerFactory = InMuxerFactory;
22 Если (!MuxerFactory)
24   Объявляет — const FName MuxerName(InParentJob->Settings.Muxer.Name);
25   Записывает в MuxerFactory значение FindMuxerFactoryByName(MuxerName)
26   Если (!MuxerFactory)
28     Вызывает UE_LOGF(LogTmvMedia, Warning, "No Muxer Factory for \"%ls\".", *InParentJob->Settings.Muxer.Name.ToString())
32 Объявляет — const FString OutPath = InParentJob->Settings.GetAbsoluteOutputPath();
33 Объявляет — const FString BaseName = !InParentJob->Settings.OutputBaseName.IsEmpty() ? InParentJob->Settings.OutputBaseName : InParentJob->JobName;
34 Объявляет — const FString FileExtension = MuxerFactory ? MuxerFactory->GetFileExtension() : TEXT("tmv");
35 Возвращает FPaths::Combine(OutPath, BaseName + TEXT(".") + FileExtension)
```

<a id="sym-471711"></a>

## UTmvMediaTranscodeMuxer::FindMuxerFactoryByName

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeMuxer.cpp, строка 38 · function

```
TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> UTmvMediaTranscodeMuxer::FindMuxerFactoryByName(const FName InFactoryName)
```

AST · строки 38–59

```
40 Объявляет — const ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get();
41 Если (!TmvMediaModule)
43   Возвращает nullptr
46 Объявляет — TArray<TWeakPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe>> MuxerFactories;
47 Вызывает TmvMediaModule->GetMuxerFactories(MuxerFactories)
48 Перебор — for (const TWeakPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe>& FactoryWeak : MuxerFactories)
50   Если (TSharedPtr<ITmvMediaMuxerFactory, ESPMode::ThreadSafe> MuxerFactory = FactoryWeak.Pin())
52     Если (MuxerFactory->GetName() == InFactoryName)
54       Возвращает MuxerFactory
58 Возвращает nullptr
```

<a id="sym-471712"></a>

## UE::TmvMedia::TranscodeSerialization::SafeGetObjectField

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 19 · function

```
TSharedPtr<FJsonObject> UE::TmvMedia::TranscodeSerialization::SafeGetObjectField(const FJsonObject & InJsonRoot,FStringView InFieldName)
```

AST · строки 19–27

```
21 Объявляет — const TSharedPtr<FJsonObject>* OutObjectPtr;
22 Если (InJsonRoot.TryGetObjectField(InFieldName, OutObjectPtr))
24   Возвращает *OutObjectPtr
26 Возвращает nullptr
```

<a id="sym-471713"></a>

## UE::TmvMedia::TranscodeSerialization::SafeGetStringField

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 33 · function

```
FString UE::TmvMedia::TranscodeSerialization::SafeGetStringField(const FJsonObject & InJsonRoot,FStringView InFieldName)
```

AST · строки 33–41

```
35 Объявляет — FString OutString;
36 Если (InJsonRoot.TryGetStringField(InFieldName, OutString))
38   Возвращает OutString
40 Возвращает TEXT("")
```

<a id="sym-471714"></a>

## UE::TmvMedia::TranscodeSerialization::SerializeTranscodeJobSettingsToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 43 · function

```
bool UE::TmvMedia::TranscodeSerialization::SerializeTranscodeJobSettingsToJson(FArchive & InArchive,const FTmvMediaTranscodeJobSettings * InJobSettings,const TInstancedStruct<FTmvMediaEncoderOptions> & InEncoderOptions)
```

AST · строки 43–93

```
48 Если (!InJobSettings)
50   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode Job Settings: InJobSettings is null")
51   Возвращает false
54 Если (!InEncoderOptions.IsValid())
56   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode Job Settings: Encoder options are not initialized")
57   Возвращает false
60 Объявляет — using namespace SerializationUtils;
61 Объявляет — const TSharedPtr<FJsonObject> JsonJobSettings = SerializeToJson(FTmvMediaTranscodeJobSettings::StaticStruct(), InJobSettings);
63 Если (!JsonJobSettings.IsValid())
65   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode Job Settings: Failed to serialize Job Settings")
66   Возвращает false
69 Объявляет — const FSoftObjectPath EncoderOptionsStructPath(InEncoderOptions.GetScriptStruct());
71 Объявляет — const TSharedPtr<FJsonObject> JsonEncoderOptions = SerializeToJson(InEncoderOptions.GetScriptStruct(), InEncoderOptions.GetPtr());
73 Если (!JsonEncoderOptions.IsValid())
75   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode Job Settings: Failed to serialize Encoder Options")
76   Возвращает false
79 Объявляет — const TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
81 Вызывает JsonRoot->SetStringField(TEXT("TmvMediaTranscodeSettingsFileVersion"), TEXT("1.0"))
82 Вызывает JsonRoot->SetObjectField(TEXT("JobSettings"), JsonJobSettings)
83 Вызывает JsonRoot->SetStringField(TEXT("EncoderOptionsStruct"), EncoderOptionsStructPath.ToString())
84 Вызывает JsonRoot->SetObjectField(TEXT("EncoderOptions"), JsonEncoderOptions)
86 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&InArchive);
87 Если (!FJsonSerializer::Serialize(JsonRoot.ToSharedRef(), Writer))
89   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode Job Settings: Failed to write json string")
90   Возвращает false
92 Возвращает true
```

<a id="sym-471715"></a>

## UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeJobSettingsFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 95 · function

```
bool UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeJobSettingsFromJson(FArchive & InArchive,FTmvMediaTranscodeJobSettings * OutJobSettings,TInstancedStruct<FTmvMediaEncoderOptions> & OutEncoderOptions)
```

AST · строки 95–169

```
100 Если (!OutJobSettings)
102   Вызывает UE_LOGF(LogTmvMedia, Error, "Deserialize Transcode Job Settings: OutJobSettings is null")
103   Возвращает false
106 Объявляет — using namespace SerializationUtils;
108 Объявляет — TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
109 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(&InArchive);
110 Если (!FJsonSerializer::Deserialize(JsonReader, JsonRoot) || !JsonRoot.IsValid())
112   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't parse json data.")
113   Возвращает false
116 Объявляет — const TSharedPtr<FJsonObject> JobSettings = SafeGetObjectField(*JsonRoot, TEXT("JobSettings"));
117 Если (!JobSettings.IsValid())
119   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't find \"JobSettings\" in json.")
120   Возвращает false
123 Объявляет — FText ErrorMessage;
125 Если (!DeserializeFromJson(JobSettings.ToSharedRef(), FTmvMediaTranscodeJobSettings::StaticStruct(), OutJobSettings, ErrorMessage))
127   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't load job settings from json: %ls.", *ErrorMessage.ToString())
128   Возвращает false
131 Объявляет — FSoftObjectPath EncoderOptionsStructPath(SafeGetStringField(*JsonRoot, TEXT("EncoderOptionsStruct")));
134 Объявляет — const UScriptStruct* EncoderOptionsStruct = Cast<UScriptStruct>(EncoderOptionsStructPath.ResolveObject());
135 Если (!EncoderOptionsStruct)
137   Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Unknown Script Type: \"%ls\"", *EncoderOptionsStructPath.ToString())
138   Возвращает false
141 Если (!EncoderOptionsStruct->IsChildOf(FTmvMediaEncoderOptions::StaticStruct()))
143   Вызывает UE_LOGF(LogTmvMedia, Error, "EncoderOptionsStruct is not derived from FTmvMediaEncoderOptions: \"%ls\"", *EncoderOptionsStruct->GetPathName())
144   Возвращает false
147 Вызывает OutEncoderOptions.InitializeAsScriptStruct(EncoderOptionsStruct)
148 Если (!OutEncoderOptions.IsValid())
150   Вызывает UE_LOGF(LogTmvMedia, Error, "FInstancedStruct: Failed to create script type: \"%ls\"", *EncoderOptionsStructPath.ToString())
151   Возвращает false
154 Объявляет — const TSharedPtr<FJsonObject> EncoderOptions = SafeGetObjectField(*JsonRoot, TEXT("EncoderOptions"));
155 Если (!EncoderOptions.IsValid())
157   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't find \"EncoderOptions\" in json.")
158   Возвращает false
161 Если (!DeserializeFromJson(EncoderOptions.ToSharedRef(), EncoderOptionsStruct, OutEncoderOptions.GetMutablePtr(), ErrorMessage))
163   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't load \"EncoderOptions\" from json: %ls.", *ErrorMessage.ToString())
164   Возвращает false
167 Вызывает UE_LOGF(LogTmvMedia, Verbose, "EncoderOptions and JobSettings successfully loaded from json.")
168 Возвращает true
```

<a id="sym-471716"></a>

## UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 171 · function

```
bool UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListToJson(FArchive & InArchive,const UTmvMediaTranscodeList & InTranscodeList)
```

AST · строки 171–196

```
175 Объявляет — using namespace SerializationUtils;
176 Объявляет — const TSharedPtr<FJsonObject> TranscodeListJson = SerializeToJson(UTmvMediaTranscodeList::StaticClass(), &InTranscodeList);
178 Если (!TranscodeListJson.IsValid())
180   Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to serialize Transcode List to json")
181   Возвращает false
184 Объявляет — const TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
186 Вызывает JsonRoot->SetStringField(TEXT("TmvMediaTranscodeListFileVersion"), TEXT("1.0"))
187 Вызывает JsonRoot->SetObjectField(TEXT("TranscodeList"), TranscodeListJson)
189 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&InArchive);
190 Если (!FJsonSerializer::Serialize(JsonRoot.ToSharedRef(), Writer))
192   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode List: Failed to write json string")
193   Возвращает false
195 Возвращает true
```

<a id="sym-471717"></a>

## UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 198 · function

```
bool UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListFromJson(FArchive & InArchive,UTmvMediaTranscodeList & OutTranscodeList)
```

AST · строки 198–231

```
202 Объявляет — using namespace SerializationUtils;
204 Объявляет — TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
205 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(&InArchive);
206 Если (!FJsonSerializer::Deserialize(JsonReader, JsonRoot) || !JsonRoot.IsValid())
208   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't parse json data.")
209   Возвращает false
212 Объявляет — const TSharedPtr<FJsonObject> TranscodeListJson = SafeGetObjectField(*JsonRoot, TEXT("TranscodeList"));
213 Если (!TranscodeListJson.IsValid())
215   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't find \"TranscodeList\" field in json.")
216   Возвращает false
219 Объявляет — FText ErrorMessage;
221 Если (!DeserializeFromJson(TranscodeListJson.ToSharedRef(), UTmvMediaTranscodeList::StaticClass(), &OutTranscodeList, ErrorMessage))
223   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't load transcode list from json: %ls.", *ErrorMessage.ToString())
224   Возвращает false
227 Вызывает OutTranscodeList.PostLoad()
229 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode list successfully loaded from json.")
230 Возвращает true
```

<a id="sym-471718"></a>

## UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListItemsToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 233 · function

```
bool UE::TmvMedia::TranscodeSerialization::SerializeTranscodeListItemsToJson(FArchive & InArchive,const TArray<FTmvMediaTranscodeListItem> & InTranscodeListItems)
```

AST · строки 233–266

```
237 Объявляет — using namespace SerializationUtils;
238 Объявляет — bool bSerializeError = false;
240 Объявляет — TArray<TSharedPtr<FJsonValue>> ItemEntries;
241 Вызывает ItemEntries.Reserve(InTranscodeListItems.Num())
243 Перебор — for (const FTmvMediaTranscodeListItem& Item : InTranscodeListItems)
245   Если (TSharedPtr<FJsonObject> ItemJson = SerializeToJson(FTmvMediaTranscodeListItem::StaticStruct(), &Item))
247     Вызывает ItemEntries.Add(MakeShared<FJsonValueObject>(ItemJson))
249   Иначе
251     Вызывает UE_LOGF(LogTmvMedia, Error, "Failed to serialize Transcode Item to json")
252     Записывает в bSerializeError значение true
256 Объявляет — const TSharedRef<FJsonObject> TranscodeListItemsJson = MakeShared<FJsonObject>();
257 Вызывает TranscodeListItemsJson->SetArrayField(TEXT("Items"), ItemEntries)
259 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&InArchive);
260 Если (!FJsonSerializer::Serialize(TranscodeListItemsJson, Writer))
262   Вызывает UE_LOGF(LogTmvMedia, Error, "Serialize Transcode Items: Failed to write json string")
263   Записывает в bSerializeError значение true
265 Возвращает !bSerializeError
```

<a id="sym-471719"></a>

## UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListItemsFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeSerialization.cpp, строка 268 · function

```
bool UE::TmvMedia::TranscodeSerialization::DeserializeTranscodeListItemsFromJson(FArchive & InArchive,TArray<FTmvMediaTranscodeListItem> & OutTranscodeListItems)
```

AST · строки 268–322

```
272 Объявляет — using namespace SerializationUtils;
274 Объявляет — TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
275 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(&InArchive);
276 Если (!FJsonSerializer::Deserialize(JsonReader, JsonRoot) || !JsonRoot.IsValid())
278   Вызывает UE_LOGF(LogTmvMedia, Error, "Couldn't parse json data.")
279   Возвращает false
282 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ItemEntries;
283 Если (!JsonRoot->TryGetArrayField(TEXT("Items"), ItemEntries))
285   Вызывает UE_LOGF(LogTmvMedia, Error, "Missing \"Items\" entry field in pasted text")
286   Возвращает false
289 Вызывает OutTranscodeListItems.Reset()
290 Вызывает OutTranscodeListItems.Reserve(ItemEntries->Num())
292 Перебор — for (const TSharedPtr<FJsonValue>& ItemEntry : *ItemEntries)
294   Если (!ItemEntry.IsValid() || ItemEntry->Type != EJson::Object)
296     Вызывает UE_LOGF(LogTmvMedia, Warning, "Invalid item entry. Not an object")
297     Переходит к следующей итерации — continue;
300   Если (const TSharedPtr<FJsonObject>& ItemObject = ItemEntry->AsObject())
302     Объявляет — FTmvMediaTranscodeListItem Item;
303     Объявляет — FText ErrorMessage;
305     Если (DeserializeFromJson(ItemObject.ToSharedRef(), FTmvMediaTranscodeListItem::StaticStruct(), &Item, ErrorMessage))
307       Вызывает OutTranscodeListItems.Emplace(MoveTemp(Item))
309     Иначе
311       Вызывает UE_LOGF(LogTmvMedia, Warning, "Unable to convert Item Entry Json Object to Transcode List Item Struct.")
314   Иначе
316     Вызывает UE_LOGF(LogTmvMedia, Warning, "Item Entry is not a Json Object.")
320 Вызывает UE_LOGF(LogTmvMedia, Verbose, "Transcode list successfully loaded from json.")
321 Возвращает true
```

<a id="sym-471720"></a>

## UTmvMediaTranscodeStage::SetStageStatus

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeStage.cpp, строка 10 · function

```
void UTmvMediaTranscodeStage::SetStageStatus(ETmvMediaTranscodeStageStatus InStatus,UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 10–29

```
12 Объявляет — bool bStatusChanged = InStatus != StageStatus;
13 Записывает в StageStatus значение InStatus
15 Если (bStatusChanged)
17   Выбор ветви — switch (InStatus)
19     Ветка ETmvMediaTranscodeStageStatus::Started
20       Вызывает UTmvMediaTranscodeJob::SafeBroadcastJobEvent(InParentJob, ETmvMediaTranscodeJobEvent::StageStarted, this)
21       Выходит из ближайшего цикла или switch — break;
22     Ветка ETmvMediaTranscodeStageStatus::Stopped
23       Вызывает UTmvMediaTranscodeJob::SafeBroadcastJobEvent(InParentJob, ETmvMediaTranscodeJobEvent::StageStopped, this)
24       Выходит из ближайшего цикла или switch — break;
25     Ветка default
26       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-471721"></a>

## UTmvMediaTranscodeStage::UpdateStatusFromFrameProducer

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Transcoder/TmvMediaTranscodeStage.cpp, строка 31 · function

```
void UTmvMediaTranscodeStage::UpdateStatusFromFrameProducer(UTmvMediaTranscodeJob * InParentJob)
```

AST · строки 31–44

```
33 Если (InParentJob)
36   Если (const UTmvMediaFrameProducer* FrameProducer = InParentJob->GetStage<UTmvMediaFrameProducer>())
38     Если (FrameProducer->GetStageStatus() == ETmvMediaTranscodeStageStatus::Stopped)
40       Вызывает RequestStop(InParentJob)
```

<a id="sym-471722"></a>

## UE::TmvMedia::FrameUtils::GetYuvOffset

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 18 · function

```
FVector UE::TmvMedia::FrameUtils::GetYuvOffset(ETmvMediaFrameComponentType InType,ETmvMediaFrameColorMatrixRange InColorMatrixRange,uint8 InBitDepth)
```

AST · строки 18–40

```
20 Объявляет — bool bScaled = InColorMatrixRange == ETmvMediaFrameColorMatrixRange::Limited;
22 Если (InType == ETmvMediaFrameComponentType::Int)
24   Выбор ветви — switch (InBitDepth)
26     Ветка 8
27       Возвращает bScaled ? MediaShaders::YUVOffset8bits : MediaShaders::YUVOffsetNoScale8bits
28     Ветка 10
29       Возвращает bScaled ? MediaShaders::YUVOffset10bits : MediaShaders::YUVOffsetNoScale10bits
30     Ветка 12
31       Возвращает bScaled ? YUVOffset12bits : YUVOffsetNoScale12bits
32     Ветка 16
33       Возвращает bScaled ? MediaShaders::YUVOffset16bits : MediaShaders::YUVOffsetNoScale16bits
34     Ветка default
35       Возвращает bScaled ? MediaShaders::YUVOffset16bits : MediaShaders::YUVOffsetNoScale16bits
39 Возвращает bScaled ? MediaShaders::YUVOffsetFloat : MediaShaders::YUVOffsetNoScaleFloat
```

<a id="sym-471723"></a>

## UE::TmvMedia::FrameUtils::GetRgbToYuvMatrix

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 71 · function

```
FMatrix UE::TmvMedia::FrameUtils::GetRgbToYuvMatrix(ETmvMediaFrameColorMatrix InColorMatrix,ETmvMediaFrameColorMatrixRange InColorMatrixRange)
```

AST · строки 71–93

```
73 Объявляет — const bool bScaled = InColorMatrixRange == ETmvMediaFrameColorMatrixRange::Limited;
75 Выбор ветви — switch (InColorMatrix)
77   Ветка ETmvMediaFrameColorMatrix::None
78   Ветка ETmvMediaFrameColorMatrix::Identity
79     Возвращает FMatrix::Identity
81   Ветка ETmvMediaFrameColorMatrix::Rec709
82     Возвращает bScaled ? MediaShaders::RgbToYuvRec709Scaled : RgbToYuvRec709Unscaled
84   Ветка ETmvMediaFrameColorMatrix::Rec601
85     Возвращает bScaled ? RgbToYuvRec601Scaled : RgbToYuvRec601Unscaled
87   Ветка ETmvMediaFrameColorMatrix::Rec2020
88     Возвращает bScaled ? MediaShaders::RgbToYuvRec2020Scaled : RgbToYuvRec2020Unscaled
90   Ветка default
91     Возвращает FMatrix::Identity
```

<a id="sym-471724"></a>

## UE::TmvMedia::FrameUtils::GetYuvToRgbMatrix

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 95 · function

```
FMatrix UE::TmvMedia::FrameUtils::GetYuvToRgbMatrix(ETmvMediaFrameColorMatrix InColorMatrix,ETmvMediaFrameColorMatrixRange InColorMatrixRange)
```

AST · строки 95–117

```
97 Объявляет — const bool bScaled = InColorMatrixRange == ETmvMediaFrameColorMatrixRange::Limited;
99 Выбор ветви — switch (InColorMatrix)
101   Ветка ETmvMediaFrameColorMatrix::None
102   Ветка ETmvMediaFrameColorMatrix::Identity
103     Возвращает FMatrix::Identity
105   Ветка ETmvMediaFrameColorMatrix::Rec709
106     Возвращает bScaled ? MediaShaders::YuvToRgbRec709Scaled: MediaShaders::YuvToRgbRec709Unscaled
108   Ветка ETmvMediaFrameColorMatrix::Rec601
109     Возвращает bScaled ? MediaShaders::YuvToRgbRec601Scaled : MediaShaders::YuvToRgbRec601Unscaled
111   Ветка ETmvMediaFrameColorMatrix::Rec2020
112     Возвращает bScaled ? MediaShaders::YuvToRgbRec2020Scaled : MediaShaders::YuvToRgbRec2020Unscaled
114   Ветка default
115     Возвращает FMatrix::Identity
```

<a id="sym-471725"></a>

## UE::TmvMedia::FrameUtils::PopulateImageInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 119 · function

```
bool UE::TmvMedia::FrameUtils::PopulateImageInfo(const FTmvMediaFrameMipInfo & InMipInfo,FImageInfo & OutImageInfo,FString * OutError)
```

AST · строки 119–187

```
121 Если (InMipInfo.Planes.Num() != 1)
123   Если (OutError)
125     Записывает в *OutError значение TEXT("Converter: Planar formats are not supported in this code path.")
127   Возвращает false
130 Объявляет — const int32 NumComponents = InMipInfo.Planes[0].NumComponents;
132 Если (NumComponents != 1 && NumComponents != 4)
134   Если (OutError)
136     Записывает в *OutError значение TEXT("Converter: Only formats with 1 or 4 components are supported.")
138   Возвращает false
141 Записывает в OutImageInfo.GammaSpace значение InMipInfo.ColorInfo.Encoding == Color::EEncoding::Linear ? EGammaSpace::Linear : EGammaSpace::sRGB
142 Записывает в OutImageInfo.NumSlices значение 1
143 Записывает в OutImageInfo.SizeX значение InMipInfo.Width
144 Записывает в OutImageInfo.SizeY значение InMipInfo.Height
146 Если (InMipInfo.Planes[0].Type == ETmvMediaFrameComponentType::Float)
148   Выбор ветви — switch (InMipInfo.Planes[0].BitDepth)
150     Ветка 16
151       Записывает в OutImageInfo.Format значение NumComponents == 1 ? ERawImageFormat::R16F : ERawImageFormat::RGBA16F
152       Выходит из ближайшего цикла или switch — break;
154     Ветка 32
155       Записывает в OutImageInfo.Format значение NumComponents == 1 ? ERawImageFormat::R32F : ERawImageFormat::RGBA32F
156       Выходит из ближайшего цикла или switch — break;
158     Ветка default
159       Если (OutError)
161         Записывает в *OutError значение TEXT("Converter: Floating point frame formats other than 16 or 32 bits are not supported.")
163       Возвращает false
166 Иначе
168   Выбор ветви — switch (InMipInfo.Planes[0].BitDepth)
170     Ветка 8
171       Записывает в OutImageInfo.Format значение NumComponents == 1 ? ERawImageFormat::G8 : ERawImageFormat::BGRA8
172       Выходит из ближайшего цикла или switch — break;
174     Ветка 16
175       Записывает в OutImageInfo.Format значение NumComponents == 1 ? ERawImageFormat::G16 : ERawImageFormat::RGBA16
176       Выходит из ближайшего цикла или switch — break;
178     Ветка default
179       Если (OutError)
181         Записывает в *OutError значение TEXT("Converter: Integer frame formats other than 8 or 16 bits are not supported.")
183       Возвращает false
186 Возвращает true
```

<a id="sym-471726"></a>

## UE::TmvMedia::FrameUtils::GetColorEncoding

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 189 · function

```
Color::EEncoding UE::TmvMedia::FrameUtils::GetColorEncoding(EGammaSpace InGammaSpace)
```

AST · строки 189–205

```
191 Выбор ветви — switch (InGammaSpace)
193   Ветка EGammaSpace::Linear
194     Возвращает Color::EEncoding::Linear
196   Ветка EGammaSpace::sRGB
197     Возвращает Color::EEncoding::sRGB
199   Ветка EGammaSpace::Pow22
200     Возвращает Color::EEncoding::Gamma22
202   Ветка default
203     Возвращает Color::EEncoding::Linear
```

<a id="sym-471727"></a>

## UE::TmvMedia::FrameUtils::PopulateMipInfoFromImageInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 207 · function

```
void UE::TmvMedia::FrameUtils::PopulateMipInfoFromImageInfo(int32 InMipLevel,const FImageInfo & InImageInfo,FTmvMediaFrameMipInfo & OutMipInfo)
```

AST · строки 207–237

```
210 Записывает в OutMipInfo.MipLevel значение InMipLevel
211 Записывает в OutMipInfo.Width значение InImageInfo.GetWidth()
212 Записывает в OutMipInfo.Height значение InImageInfo.GetHeight()
213 Записывает в OutMipInfo.NumComponents значение ERawImageFormat::NumChannels(InImageInfo.Format)
214 Записывает в OutMipInfo.ColorModel значение ETmvMediaFrameColorModel::RGB
215 Записывает в OutMipInfo.ColorInfo.Encoding значение GetColorEncoding(InImageInfo.GammaSpace)
218 Записывает в OutMipInfo.ColorInfo.ColorSpace значение UE::Color::EColorSpace::sRGB
219 Записывает в OutMipInfo.TileWidth значение InImageInfo.GetWidth()
220 Записывает в OutMipInfo.TileHeight значение InImageInfo.GetHeight()
221 Записывает в OutMipInfo.NumTiles значение 1
222 Записывает в OutMipInfo.Layout значение ETmvMediaFrameBufferLayout::ScanLine
225 Вызывает OutMipInfo.Planes.SetNumUninitialized(1)
226 Объявляет — FTmvMediaFramePlaneInfo& PlaneInfo = OutMipInfo.Planes[0];
228 Записывает в PlaneInfo.NumComponents значение ERawImageFormat::NumChannels(InImageInfo.Format)
229 Записывает в PlaneInfo.BitDepth значение 8 * InImageInfo.GetBytesPerPixel() / PlaneInfo.NumComponents
230 Записывает в PlaneInfo.Width значение InImageInfo.GetWidth()
231 Записывает в PlaneInfo.Height значение InImageInfo.GetHeight()
232 Записывает в PlaneInfo.Stride значение InImageInfo.GetStrideBytes()
233 Записывает в PlaneInfo.NumLines значение InImageInfo.GetHeight()
234 Записывает в PlaneInfo.WidthRatio значение 1
235 Записывает в PlaneInfo.HeightRatio значение 1
236 Записывает в PlaneInfo.Type значение ERawImageFormat::IsHDR(InImageInfo.Format) ? ETmvMediaFrameComponentType::Float : ETmvMediaFrameComponentType::Int
```

<a id="sym-471728"></a>

## UE::TmvMedia::FrameUtils::PixelFormatMatrices::LookupPixelFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 285 · function

```
EPixelFormat UE::TmvMedia::FrameUtils::PixelFormatMatrices::LookupPixelFormat(ETmvMediaFrameComponentType Type,bool bInNormalized,int32 ComponentIndex,int32 ComponentSizeIndex)
```

AST · строки 285–300

```
287 Если (Type == ETmvMediaFrameComponentType::Float)
289   Возвращает FloatPixelFormats[ComponentIndex][ComponentSizeIndex]
292 Если (bInNormalized)
295   Возвращает NormPixelFormats[ComponentIndex][ComponentSizeIndex]
299 Возвращает IntPixelFormats[ComponentIndex][ComponentSizeIndex]
```

<a id="sym-471729"></a>

## UE::TmvMedia::FrameUtils::GetPackedPlanePixelFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 303 · function

```
EPixelFormat UE::TmvMedia::FrameUtils::GetPackedPlanePixelFormat(const FTmvMediaFramePlaneInfo & InPlaneInfo,bool bInNormalized)
```

AST · строки 303–322

```
305 Вызывает check(InPlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Packed)
307 Если (InPlaneInfo.NumComponents < 1 || InPlaneInfo.NumComponents > 4)
309   Вызывает UE_LOGF(LogTmvMedia, Verbose, "GetPackedPlanePixelFormat: Invalid Number of Components: %d, should be in [1,4].", InPlaneInfo.NumComponents)
310   Возвращает PF_Unknown
313 Объявляет — const int32 BytesPerComponent = InPlaneInfo.GetBytesPerComponent();
315 Если (BytesPerComponent < 1 || BytesPerComponent > 4)
317   Вызывает UE_LOGF(LogTmvMedia, Verbose, "GetPackedPlanePixelFormat: Invalid Number of bytes per components: %d, should be in [1,4].", BytesPerComponent)
318   Возвращает PF_Unknown
321 Возвращает PixelFormatMatrices::LookupPixelFormat(InPlaneInfo.Type, bInNormalized, InPlaneInfo.NumComponents - 1, BytesPerComponent - 1)
```

<a id="sym-471730"></a>

## UE::TmvMedia::FrameUtils::GetInterleavedPlanePixelFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 324 · function

```
EPixelFormat UE::TmvMedia::FrameUtils::GetInterleavedPlanePixelFormat(const FTmvMediaFramePlaneInfo & InPlaneInfo,bool bInNormalized)
```

AST · строки 324–339

```
326 Вызывает check(InPlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Interleaved)
328 Объявляет — const int32 BytesPerComponent = InPlaneInfo.GetBytesPerComponent();
330 Если (BytesPerComponent < 1 || BytesPerComponent > 4)
332   Вызывает UE_LOGF(LogTmvMedia, Verbose, "GetInterleavedPlanePixelFormat: Invalid Number of bytes per components: %d, should be in [1,4].", BytesPerComponent)
333   Возвращает PF_Unknown
337 Объявляет — constexpr int32 ComponentIndex = 0;
338 Возвращает PixelFormatMatrices::LookupPixelFormat(InPlaneInfo.Type, bInNormalized, ComponentIndex, BytesPerComponent - 1)
```

<a id="sym-471731"></a>

## UE::TmvMedia::FrameUtils::GetPlanePixelFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 341 · function

```
EPixelFormat UE::TmvMedia::FrameUtils::GetPlanePixelFormat(const FTmvMediaFramePlaneInfo & InPlaneInfo,bool bInNormalized)
```

AST · строки 341–352

```
343 Выбор ветви — switch (InPlaneInfo.ComponentLayout)
345   Ветка ETmvMediaFrameComponentLayout::Packed
346     Возвращает GetPackedPlanePixelFormat(InPlaneInfo, bInNormalized)
347   Ветка ETmvMediaFrameComponentLayout::Interleaved
348     Возвращает GetInterleavedPlanePixelFormat(InPlaneInfo, bInNormalized)
349   Ветка default
350     Возвращает PF_Unknown
```

<a id="sym-471732"></a>

## UE::TmvMedia::FrameUtils::WriteMipBufferToFile

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 354 · function

```
bool UE::TmvMedia::FrameUtils::WriteMipBufferToFile(const FString & InFilepath,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

AST · строки 354–418

```
356 Если (!InMipBuffer.IsValid())
358   Возвращает false
361 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = InMipBuffer->GetMipInfoRef();
362 Объявляет — FString FileFormat;
363 Объявляет — FImageInfo ImageInfo;
365 Объявляет — TFunction<bool(IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer)> WriteBufferFunction;
367 Если (MipInfo.ColorModel == ETmvMediaFrameColorModel::RGB)
370   Если (PopulateImageInfo(MipInfo, ImageInfo))
373     Записывает в FileFormat значение TEXT("pfm")
374     Записывает в WriteBufferFunction значение [&ImageInfo](IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer) -> bool { const FImageView ImageView(ImageInfo, InMipBuffer->GetPlaneBufferForComponent(0)); return Pfm::WriteFrame(InArchive, ImageView); }
381   Иначе
381     Если (Pfm::IsWriteFrameSupported(MipInfo))
383       Записывает в FileFormat значение TEXT("pfm")
384       Записывает в WriteBufferFunction значение [&ImageInfo](IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer) -> bool { return Pfm::WriteFrame(InArchive, InMipBuffer); }
390 Иначе
390   Если (MipInfo.ColorModel == ETmvMediaFrameColorModel::YUV)
393     Если (Y4M::IsWriteFrameSupported(MipInfo))
395       Записывает в FileFormat значение TEXT("y4m")
396       Записывает в WriteBufferFunction значение [](IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer) -> bool { if (Y4M::WriteHeader(InArchive, InMipBuffer->GetMipInfoRef())) { return Y4M::WriteFrame(InArchive, InMipBuffer); } return false; }
407 Если (!FileFormat.IsEmpty() && WriteBufferFunction.IsSet())
409   Объявляет — FString FullFileName = FString::Printf(TEXT("%s.%s"), *InFilepath, *FileFormat);
411   Объявляет — TUniquePtr<IFileHandle> File(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*FullFileName));
412   Если (File)
414     Возвращает WriteBufferFunction(*File, InMipBuffer)
417 Возвращает false
```

<a id="sym-471733"></a>

## UE::TmvMedia::FrameUtils::WriteMipBufferToFile::__anonfa5ac01f0102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 375 · function

```
bool UE::TmvMedia::FrameUtils::WriteMipBufferToFile::__anonfa5ac01f0102(IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer)
```

Лямбда AST · строки 375–378

```
374 Захват лямбды — [&ImageInfo]
376 Объявляет — const FImageView ImageView(ImageInfo, InMipBuffer->GetPlaneBufferForComponent(0));
377 Возвращает Pfm::WriteFrame(InArchive, ImageView)
```

<a id="sym-471734"></a>

## UE::TmvMedia::FrameUtils::WriteMipBufferToFile::__anonfa5ac01f0202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 385 · function

```
bool UE::TmvMedia::FrameUtils::WriteMipBufferToFile::__anonfa5ac01f0202(IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [&ImageInfo]
386 Возвращает Pfm::WriteFrame(InArchive, InMipBuffer)
```

<a id="sym-471735"></a>

## UE::TmvMedia::FrameUtils::WriteMipBufferToFile::__anonfa5ac01f0302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 397 · function

```
bool UE::TmvMedia::FrameUtils::WriteMipBufferToFile::__anonfa5ac01f0302(IFileHandle& InArchive, const FTmvMediaFrameMipBufferHandle& InMipBuffer)
```

Лямбда AST · строки 397–403

```
396 Захват лямбды — []
398 Если (Y4M::WriteHeader(InArchive, InMipBuffer->GetMipInfoRef()))
400   Возвращает Y4M::WriteFrame(InArchive, InMipBuffer)
402 Возвращает false
```

<a id="sym-471736"></a>

## UE::TmvMedia::FrameUtils::Y4M::GetBitDepth

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 423 · function

```
uint8 UE::TmvMedia::FrameUtils::Y4M::GetBitDepth(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 423–426

```
425 Возвращает !InMipInfo.Planes.IsEmpty() ? InMipInfo.Planes[0].BitDepth : 0
```

<a id="sym-471737"></a>

## UE::TmvMedia::FrameUtils::Y4M::GetColorFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 429 · function

```
const TCHAR * UE::TmvMedia::FrameUtils::Y4M::GetColorFormat(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 429–452

```
431 Выбор ветви — switch (InMipInfo.Planes.Num())
433   Ветка 1
434     Возвращает TEXT("mono")
435   Ветка 3
437     Если (InMipInfo.Planes[1].Height == InMipInfo.Height)
439       Если (InMipInfo.Planes[1].Width == InMipInfo.Width)
441         Возвращает TEXT("444")
443       Возвращает TEXT("422")
445     Возвращает GetBitDepth(InMipInfo) == 8 ? TEXT("420mpeg2") : TEXT("420")
446   Ветка 4
447     Возвращает TEXT("444")
448   Ветка default
449     Вызывает UE_LOGF(LogTmvMedia, Error, "Unsupported color format by Y4m")
450     Возвращает nullptr
```

<a id="sym-471738"></a>

## UE::TmvMedia::FrameUtils::Y4M::GetBitDepthFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 454 · function

```
const TCHAR * UE::TmvMedia::FrameUtils::Y4M::GetBitDepthFormat(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 454–465

```
456 Выбор ветви — switch (GetBitDepth(InMipInfo))
458   Ветка 8
458     Возвращает TEXT("")
459   Ветка 10
459     Возвращает InMipInfo.Planes.Num() == 1 ? TEXT("10") : TEXT("p10")
460   Ветка 12
460     Возвращает TEXT("p12")
461   Ветка default
462     Вызывает UE_LOGF(LogTmvMedia, Error, "Unsupported bit depth %d by Y4m.", GetBitDepth(InMipInfo))
463     Возвращает nullptr
```

<a id="sym-471739"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteHeader

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 467 · function

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteHeader(IFileHandle & InArchive,const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 467–483

```
469 Объявляет — const TCHAR* ColorFormat = GetColorFormat(InMipInfo);
470 Объявляет — const TCHAR* BitDepthFormat = GetBitDepthFormat(InMipInfo);
472 Если (!ColorFormat || !BitDepthFormat)
474   Возвращает false
477 Объявляет — FString Y4mHeader = FString::Printf(TEXT("YUV4MPEG2 W%d H%d F%d:%d Ip C%s%s\n"), InMipInfo.Width, InMipInfo.Height, 30, 1, ColorFormat, BitDepthFormat);
480 Объявляет — auto Y4mHeaderAnsi = StringCast<ANSICHAR>(*Y4mHeader, Y4mHeader.Len());
481 Вызывает InArchive.Write((const uint8*)Y4mHeaderAnsi.Get(), Y4mHeaderAnsi.Length() * sizeof(ANSICHAR))
482 Возвращает true
```

<a id="sym-471740"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteFrameHeader

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 485 · function

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteFrameHeader(IFileHandle & InArchive)
```

AST · строки 485–490

```
487 Объявляет — const ANSICHAR* FrameHeader = "FRAME\n";
488 Вызывает InArchive.Write((const uint8*)FrameHeader, 6 * sizeof(ANSICHAR))
489 Возвращает true
```

<a id="sym-471741"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteFrameBody

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 492 · function

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteFrameBody(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

AST · строки 492–509

```
494 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = InMipBuffer->GetMipInfoRef();
495 Объявляет — const int NumComponents = FMath::Min(MipInfo.NumComponents, 3);
496 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
498   Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex);
499   Объявляет — const int32 BytesPerElement = MipInfo.Planes[PlaneIndex].GetBytesPerComponent() * MipInfo.Planes[PlaneIndex].NumComponents;
501   Объявляет — const uint8* PlaneBuffer = static_cast<const uint8*>(InMipBuffer->GetPlaneBufferForComponent(ComponentIndex));
502   Цикл — for (uint32 LineIndex=0; LineIndex < MipInfo.Planes[PlaneIndex].Height; ++LineIndex)
504     Вызывает InArchive.Write(PlaneBuffer, MipInfo.Planes[PlaneIndex].Width * BytesPerElement)
505     Обновляет PlaneBuffer операцией += с MipInfo.Planes[PlaneIndex].Stride
508 Возвращает true
```

<a id="sym-471742"></a>

## UE::TmvMedia::FrameUtils::Y4M::WriteFrame

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 511 · function

```
bool UE::TmvMedia::FrameUtils::Y4M::WriteFrame(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

AST · строки 511–518

```
513 Если (!WriteFrameHeader(InArchive))
515   Возвращает false
517 Возвращает WriteFrameBody(InArchive, InMipBuffer)
```

<a id="sym-471743"></a>

## UE::TmvMedia::FrameUtils::Y4M::IsWriteFrameSupported

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 520 · function

```
bool UE::TmvMedia::FrameUtils::Y4M::IsWriteFrameSupported(const FTmvMediaFrameMipInfo & InMipInfo)
```

AST · строки 520–528

```
523 Если (InMipInfo.Planes.Num() >= 3)
525   Возвращает true
527 Возвращает false
```

<a id="sym-471744"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrameHeader

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 535 · function

```
void UE::TmvMedia::FrameUtils::Pfm::WriteFrameHeader(IFileHandle & InArchive,int32 Width,int32 Height)
```

AST · строки 535–546

```
537 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
538   Объявляет — const TCHAR* EndiannessSignature = TEXT("-1.0");
539   Ветка препроцессора — #else
540     Объявляет — const TCHAR* EndiannessSignature = TEXT("1.0");
543 Объявляет — const FString PfmHeader = FString::Printf(TEXT("PF\n%d %d\n%s\n"), Width, Height, EndiannessSignature);
544 Объявляет — const auto PfmHeaderAnsi = StringCast<ANSICHAR>(*PfmHeader, PfmHeader.Len());
545 Вызывает InArchive.Write(reinterpret_cast<const uint8*>(PfmHeaderAnsi.Get()), PfmHeaderAnsi.Length() * sizeof(ANSICHAR))
```

<a id="sym-471745"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrameBodyRGBA32F

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 549 · function

```
bool UE::TmvMedia::FrameUtils::Pfm::WriteFrameBodyRGBA32F(IFileHandle & InArchive,const FImageView & InImageView)
```

AST · строки 549–563

```
552 Цикл — for (int32 PixelY = InImageView.SizeY-1; PixelY >= 0 ; --PixelY)
554   Объявляет — const float* PixelRow = static_cast<const float*>(InImageView.GetPixelPointer(0, PixelY));
556   Цикл — for (int32 PixelX = 0; PixelX < InImageView.SizeX; ++PixelX)
558     Вызывает InArchive.Write(reinterpret_cast<const uint8*>(PixelRow), sizeof(float)*3)
559     Обновляет PixelRow операцией += с 4
562 Возвращает true
```

<a id="sym-471746"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrame

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 565 · function

```
bool UE::TmvMedia::FrameUtils::Pfm::WriteFrame(IFileHandle & InArchive,const FImageView & InImageView)
```

AST · строки 565–578

```
567 Вызывает WriteFrameHeader(InArchive, InImageView.SizeX, InImageView.SizeY)
569 Если (InImageView.Format == ERawImageFormat::RGBA32F)
571   Возвращает WriteFrameBodyRGBA32F(InArchive, InImageView)
575 Объявляет — FImage TmpImage;
576 Вызывает InImageView.CopyTo(TmpImage, ERawImageFormat::RGBA32F, InImageView.GammaSpace)
577 Возвращает WriteFrameBodyRGBA32F(InArchive, TmpImage)
```

<a id="sym-471747"></a>

## UE::TmvMedia::FrameUtils::Pfm::ConvertToFloat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 580 · function

```
float UE::TmvMedia::FrameUtils::Pfm::ConvertToFloat(float InValue)
```

AST · строки 580–583

```
582 Возвращает InValue
```

<a id="sym-471748"></a>

## UE::TmvMedia::FrameUtils::Pfm::ConvertToFloat

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 585 · function

```
float UE::TmvMedia::FrameUtils::Pfm::ConvertToFloat(FFloat16 InValue)
```

Возвращает результат InValue.GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает InValue.GetFloat()
```

<a id="sym-471749"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrameBody

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 592 · function

```
bool UE::TmvMedia::FrameUtils::Pfm::WriteFrameBody(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer)
```

AST · строки 592–637

```
594 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = InMipBuffer->GetMipInfoRef();
596 Объявляет — constexpr int32 NumComponents = 3;
599 Объявляет — const uint8* ComponentPtrs[NumComponents];
601 Цикл — for(int32 ComponentIndex = 0 ; ComponentIndex < NumComponents; ++ComponentIndex)
604   Объявляет — const uint8* PlaneBuffer = static_cast<const uint8*>(InMipBuffer->GetPlaneBufferForComponent(ComponentIndex));
608   Объявляет — int32 ComponentIndexInPlane = 0;
609   Объявляет — int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex, &ComponentIndexInPlane);
610   Записывает в ComponentPtrs[ComponentIndex] значение PlaneBuffer + MipInfo.Planes[PlaneIndex].GetStartComponentOffsetInBytes(ComponentIndexInPlane)
614 Цикл — for (int32 PixelY = MipInfo.Height-1; PixelY >= 0; --PixelY)
617   Объявляет — const ComponentType* RowPtrs[NumComponents];
618   Цикл — for(int32 ComponentIndex = 0 ; ComponentIndex < NumComponents; ++ComponentIndex)
620     Объявляет — const int32 PlaneIndex = MipInfo.GetPlaneIndexForComponent(ComponentIndex);
621     Записывает в RowPtrs[ComponentIndex] значение reinterpret_cast<const ComponentType*>(ComponentPtrs[ComponentIndex] + MipInfo.Planes[PlaneIndex].Stride * PixelY)
625   Цикл — for (int32 PixelX = 0; PixelX < MipInfo.Width; ++PixelX)
627     Объявляет — float RGB[NumComponents];
628     Цикл — for(int32 ComponentIndex = 0 ; ComponentIndex < NumComponents; ++ComponentIndex)
630       Записывает в RGB[ComponentIndex] значение ConvertToFloat(RowPtrs[ComponentIndex][PixelX])
632     Вызывает InArchive.Write((const uint8*)RGB, sizeof(float)*NumComponents)
636 Возвращает true
```

<a id="sym-471750"></a>

## UE::TmvMedia::FrameUtils::Pfm::IsWriteFrameSupported

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 639 · function

```
bool UE::TmvMedia::FrameUtils::Pfm::IsWriteFrameSupported(const FTmvMediaFrameMipInfo & MipInfo,FString * OutError)
```

AST · строки 639–704

```
641 Если (MipInfo.NumComponents < 3)
643   Если (OutError)
645     Записывает в *OutError значение TEXT("PFM requires at least 3 components (RGB).")
647   Возвращает false
650 Если (MipInfo.Planes.IsEmpty())
652   Если (OutError)
654     Записывает в *OutError значение TEXT("No memory planes defined.")
656   Возвращает false
659 Объявляет — uint8 BitDepth = MipInfo.Planes[0].BitDepth;
661 Перебор — for (const FTmvMediaFramePlaneInfo& PlaneInfo : MipInfo.Planes)
664   Если (PlaneInfo.ComponentLayout == ETmvMediaFrameComponentLayout::Interleaved)
666     Если (OutError)
668       Записывает в *OutError значение TEXT("Interleaved components are not currently supported.")
670     Возвращает false
674   Если (PlaneInfo.Type != ETmvMediaFrameComponentType::Float)
676     Если (OutError)
678       Записывает в *OutError значение TEXT("Non Float formats not supported by PFM.")
680     Возвращает false
684   Если (PlaneInfo.BitDepth != 16 && PlaneInfo.BitDepth != 32)
686     Если (OutError)
688       Записывает в *OutError значение TEXT("This implementation only supports 16 and 32 bit floats.")
690     Возвращает false
694   Если (PlaneInfo.BitDepth != BitDepth)
696     Если (OutError)
698       Записывает в *OutError значение TEXT("This implementation requires all planes to have the same bit depth.")
700     Возвращает false
703 Возвращает true
```

<a id="sym-471751"></a>

## UE::TmvMedia::FrameUtils::Pfm::WriteFrame

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaFrameUtils.cpp, строка 706 · function

```
bool UE::TmvMedia::FrameUtils::Pfm::WriteFrame(IFileHandle & InArchive,const FTmvMediaFrameMipBufferHandle & InMipBuffer,FString * OutError)
```

AST · строки 706–729

```
708 Объявляет — const FTmvMediaFrameMipInfo& MipInfo = InMipBuffer->GetMipInfoRef();
709 Объявляет — uint8 BitDepth = MipInfo.Planes[0].BitDepth;
711 Если (!IsWriteFrameSupported(MipInfo, OutError))
713   Возвращает false
716 Вызывает WriteFrameHeader(InArchive, MipInfo.Width, MipInfo.Height)
718 Если (BitDepth == 16)
720   Возвращает WriteFrameBody<FFloat16>(InArchive, InMipBuffer)
723 Если (BitDepth == 32)
725   Возвращает WriteFrameBody<float>(InArchive, InMipBuffer)
728 Возвращает false
```

<a id="sym-471752"></a>

## FTmvMediaGpuTextureReadback::SupportsAnyThreadReadback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.cpp, строка 7 · function

```
bool FTmvMediaGpuTextureReadback::SupportsAnyThreadReadback()
```

AST · строки 7–14

```
9 Ветка препроцессора — #if PLATFORM_MAC
10   Возвращает false
11   Ветка препроцессора — #else // PLATFORM_MAC
12     Возвращает true
```

<a id="sym-471753"></a>

## FTmvMediaGpuTextureReadback::FTmvMediaGpuTextureReadback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.cpp, строка 16 · function

```
FTmvMediaGpuTextureReadback::FTmvMediaGpuTextureReadback(FName InRequestName)
```

AST · строки 16–19

```
17 Инициализирует — : FTmvMediaGpuReadback(InRequestName)
18 Пустое тело функции.
```

<a id="sym-471754"></a>

## FTmvMediaGpuTextureReadback::EnqueueCopy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.cpp, строка 21 · function

```
void FTmvMediaGpuTextureReadback::EnqueueCopy(FRHICommandList & InRHICmdList,FRHITexture * InSourceTexture,const FTmvMediaTextureReadbackParams & InReadbackParams)
```

AST · строки 21–146

```
23 Вызывает Fence->Clear()
24 Записывает в LastCopyGPUMask значение InRHICmdList.GetGPUMask()
26 Если (InSourceTexture)
28   Вызывает check(!InSourceTexture->IsMultisampled())
30   Перебор — for (uint32 GPUIndex : LastCopyGPUMask)
32     Вызывает SCOPED_GPU_MASK(InRHICmdList, FRHIGPUMask::FromIndex(GPUIndex))
34     Объявляет — FIntVector StagingTextureSize;
37     Если (InReadbackParams.Size.X > 0 && InReadbackParams.Size.Y > 0)
39       Записывает в StagingTextureSize значение InReadbackParams.Size
41     Иначе
46       Записывает в StagingTextureSize значение InSourceTexture->GetMipDimensions(InReadbackParams.SourceMip)
49     Объявляет — bool bNeedTextureCreation = true;
51     Если (DestinationStagingTextures[GPUIndex])
53       Объявляет — const FRHITextureDesc& StagingDesc = DestinationStagingTextures[GPUIndex]->GetDesc();
58       Записывает в bNeedTextureCreation значение StagingDesc.Extent.X != StagingTextureSize.X || StagingDesc.Extent.Y != StagingTextureSize.Y || StagingDesc.Format != InSourceTexture->GetDesc().Format
63       Если (!bNeedTextureCreation && GRHIGlobals.SupportLinearTextureVolumeFormat)
65         Записывает в bNeedTextureCreation значение StagingDesc.Dimension != InSourceTexture->GetDesc().Dimension || (StagingDesc.Dimension == ETextureDimension::Texture3D && StagingDesc.Depth != StagingTextureSize.Z)
71     Если (bNeedTextureCreation)
73       Объявляет — FString FenceName = Fence->GetFName().ToString();
75       Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc(InSourceTexture->GetDesc(), ERHIAccess::CopyDest, *FenceName) .SetExtent(StagingTextureSize.X, StagingTextureSize.Y) .SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::HideInVisualizeTexture) // The copy targets DestMipIndex 0 with NumMips 1, so the staging resource only ever // holds one mip. Inheriting the source's mip count from its desc would size every // per-mip staging buffer for a full mip chain at this extent. .SetNumMips(1);
83       Если (GRHIGlobals.SupportLinearTextureVolumeFormat)
85         Выбор ветви — switch (Desc.Dimension)
87           Ветка ETextureDimension::Texture2DArray
88           Ветка ETextureDimension::TextureCubeArray
89             Вызывает ensureMsgf(InReadbackParams.Size.Z <= 1, TEXT("Readback for texture arrays supports only one slice at a time. Texture Name: %s, SourcePosition: (%d, %d, %d), SourceSlice: %u, Size: (%d, %d, %d)."), *InSourceTexture->GetName().ToString(), InReadbackParams.SourcePosition.X, InReadbackParams.SourcePosition.Y, InReadbackParams.SourcePosition.Z, InReadbackParams.SourceSlice, InReadbackParams.Size.X, InReadbackParams.Size.Y, InReadbackParams.Size.Z)
92             Вызывает Desc.SetArraySize(1)
93             Выходит из ближайшего цикла или switch — break;
94           Ветка ETextureDimension::Texture3D
95             Вызывает Desc.SetDepth(StagingTextureSize.Z)
96             Выходит из ближайшего цикла или switch — break;
97           Ветка default
98             Выходит из ближайшего цикла или switch — break;
101       Иначе
103         Вызывает ensureMsgf(InReadbackParams.Size.Z <= 1, TEXT("Readback for texture arrays/volume texture supports only one slice at a time. Texture Name: %s, SourcePosition: (%d, %d, %d), SourceSlice: %u, Size: (%d, %d, %d)."), *InSourceTexture->GetName().ToString(), InReadbackParams.SourcePosition.X, InReadbackParams.SourcePosition.Y, InReadbackParams.SourcePosition.Z, InReadbackParams.SourceSlice, InReadbackParams.Size.X, InReadbackParams.Size.Y, InReadbackParams.Size.Z)
108         Вызывает Desc.SetArraySize(1)
109         Вызывает Desc.SetDepth(1)
110         Вызывает Desc.SetDimension(ETextureDimension::Texture2D)
113       Записывает в DestinationStagingTextures[GPUIndex] значение InRHICmdList.CreateTexture(Desc)
115     Иначе
117       Вызывает InRHICmdList.Transition(FRHITransitionInfo(DestinationStagingTextures[GPUIndex], ERHIAccess::CPURead, ERHIAccess::CopyDest))
120     Объявляет — FRHICopyTextureInfo CopyInfo;
123     Если (InReadbackParams.SourcePosition.X >= 0 && InReadbackParams.SourcePosition.Y >= 0)
125       Записывает в CopyInfo.SourcePosition значение InReadbackParams.SourcePosition
128     Если (InReadbackParams.Size.X > 0 && InReadbackParams.Size.Y > 0)
130       Записывает в CopyInfo.Size значение InReadbackParams.Size
133     Записывает в CopyInfo.SourceSliceIndex значение InReadbackParams.SourceSlice
134     Записывает в CopyInfo.DestSliceIndex значение 0
135     Записывает в CopyInfo.NumSlices значение 1
137     Записывает в CopyInfo.SourceMipIndex значение InReadbackParams.SourceMip
138     Записывает в CopyInfo.DestMipIndex значение 0
139     Записывает в CopyInfo.NumMips значение 1
141     Вызывает InRHICmdList.CopyTexture(InSourceTexture, DestinationStagingTextures[GPUIndex], CopyInfo)
142     Вызывает InRHICmdList.Transition(FRHITransitionInfo(DestinationStagingTextures[GPUIndex], ERHIAccess::CopyDest, ERHIAccess::CPURead))
143     Вызывает InRHICmdList.WriteGPUFence(Fence)
```

<a id="sym-471755"></a>

## FTmvMediaGpuTextureReadback::Lock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.cpp, строка 148 · function

```
void * FTmvMediaGpuTextureReadback::Lock(int32 & OutRowPitchInPixels,int32 * OutBufferHeight)
```

AST · строки 148–191

```
150 Объявляет — uint32 GPUIndex = LastCopyGPUMask.GetFirstIndex();
152 Если (DestinationStagingTextures[GPUIndex])
154   Записывает в LastLockGPUIndex значение GPUIndex
156   Объявляет — void* ResultsBuffer = nullptr;
157   Объявляет — int32 BufferWidth = 0, BufferHeight = 0;
159   Если (IsInRenderingThread())
161     Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
162     Вызывает RHICmdList.MapStagingSurface(DestinationStagingTextures[GPUIndex], Fence.GetReference(), ResultsBuffer, BufferWidth, BufferHeight, LastLockGPUIndex)
164   Иначе
164     Если (GDynamicRHI && SupportsAnyThreadReadback())
167       Вызывает GDynamicRHI->RHIMapStagingSurface(DestinationStagingTextures[GPUIndex], nullptr, ResultsBuffer, BufferWidth, BufferHeight, LastLockGPUIndex)
169     Иначе
171       Вызывает UE_LOGF(LogTmvMedia, Error, "Locking Readback Staging buffer outside the render thread is not supported on this system.")
172       Возвращает nullptr
175   Если (OutBufferHeight)
177     Записывает в *OutBufferHeight значение BufferHeight
180   Записывает в OutRowPitchInPixels значение BufferWidth
182   Возвращает ResultsBuffer
185 Записывает в OutRowPitchInPixels значение 0
186 Если (OutBufferHeight)
188   Записывает в *OutBufferHeight значение 0
190 Возвращает nullptr
```

<a id="sym-471756"></a>

## FTmvMediaGpuTextureReadback::Unlock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.cpp, строка 193 · function

```
void FTmvMediaGpuTextureReadback::Unlock()
```

AST · строки 193–210

```
195 Вызывает ensure(DestinationStagingTextures[LastLockGPUIndex])
197 Если (IsInRenderingThread())
199   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
200   Вызывает RHICmdList.UnmapStagingSurface(DestinationStagingTextures[LastLockGPUIndex], LastLockGPUIndex)
202 Иначе
202   Если (GDynamicRHI && SupportsAnyThreadReadback())
204     Вызывает GDynamicRHI->RHIUnmapStagingSurface(DestinationStagingTextures[LastLockGPUIndex], LastLockGPUIndex)
206   Иначе
208     Вызывает UE_LOGF(LogTmvMedia, Fatal, "Unlocking Readback Staging buffer outside the render thread is not supported on this system.")
```

<a id="sym-471757"></a>

## FTmvMediaGpuTextureReadback::GetGPUSizeBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.cpp, строка 212 · function

```
uint64 FTmvMediaGpuTextureReadback::GetGPUSizeBytes() const
```

AST · строки 212–223

```
214 Объявляет — uint64 TotalSize = 0;
215 Цикл — for (uint32 TextureIndex = 0; TextureIndex < UE_ARRAY_COUNT(DestinationStagingTextures); TextureIndex++)
217   Если (DestinationStagingTextures[TextureIndex].IsValid())
219     Обновляет TotalSize операцией += с DestinationStagingTextures[TextureIndex]->GetDesc().CalcMemorySizeEstimate()
222 Возвращает TotalSize
```

<a id="sym-471758"></a>

## FTmvMediaGpuReadback::FTmvMediaGpuReadback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 53 · function

```
FTmvMediaGpuReadback::FTmvMediaGpuReadback(FName InRequestName)
```

AST · строки 53–57

```
55 Записывает в Fence значение RHICreateGPUFence(InRequestName)
56 Записывает в LastLockGPUIndex значение 0
```

<a id="sym-471759"></a>

## FTmvMediaGpuReadback::~FTmvMediaGpuReadback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 59 · prototype

```
FTmvMediaGpuReadback::~FTmvMediaGpuReadback()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471760"></a>

## FTmvMediaGpuReadback::IsReady

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 62 · function

```
bool FTmvMediaGpuReadback::IsReady()
```

AST · строки 62–65

```
64 Возвращает !Fence || (Fence->NumPendingWriteCommands.GetValue() == 0 && Fence->Poll())
```

<a id="sym-471761"></a>

## FTmvMediaGpuReadback::IsReady

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 68 · function

```
bool FTmvMediaGpuReadback::IsReady(FRHIGPUMask InGPUMask)
```

AST · строки 68–71

```
70 Возвращает !Fence || Fence->Poll(InGPUMask)
```

<a id="sym-471762"></a>

## FTmvMediaGpuReadback::ResetReady

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 74 · function

```
void FTmvMediaGpuReadback::ResetReady()
```

AST · строки 74–80

```
76 Если (Fence)
78   Вызывает Fence->Clear()
```

<a id="sym-471763"></a>

## FTmvMediaGpuReadback::Wait

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 83 · function

```
void FTmvMediaGpuReadback::Wait(FRHICommandListImmediate & InRHICmdList,FRHIGPUMask InGPUMask) const
```

AST · строки 83–89

```
85 Если (Fence)
87   Вызывает Fence->Wait(InRHICmdList, InGPUMask)
```

<a id="sym-471764"></a>

## FTmvMediaGpuReadback::EnqueueCopy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 97 · prototype

```
void FTmvMediaGpuReadback::EnqueueCopy(FRHICommandList & InRHICmdList,FRHITexture * InSourceTexture,const FTmvMediaTextureReadbackParams & InReadbackParams)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471765"></a>

## FTmvMediaGpuReadback::GetLastCopyGPUMask

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 99 · function

```
const FRHIGPUMask & FTmvMediaGpuReadback::GetLastCopyGPUMask() const
```

Границы Ctags · строки 99–99

```
99 Возвращает LastCopyGPUMask
```

<a id="sym-471766"></a>

## FTmvMediaGpuReadback::GetName

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 101 · function

```
FName FTmvMediaGpuReadback::GetName() const
```

AST · строки 101–101

```
101 Возвращает Fence ? Fence->GetFName() : NAME_None
```

<a id="sym-471767"></a>

## FTmvMediaGpuTextureReadback::FTmvMediaGpuTextureReadback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 120 · prototype

```
FTmvMediaGpuTextureReadback::FTmvMediaGpuTextureReadback(FName InRequestName)
```

[Разбор связанной реализации](symbols-0472.md#sym-471753)

<a id="sym-471768"></a>

## FTmvMediaGpuTextureReadback::EnqueueCopy

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 125 · prototype

```
void FTmvMediaGpuTextureReadback::EnqueueCopy(FRHICommandList & InRHICmdList,FRHITexture * InSourceTexture,const FTmvMediaTextureReadbackParams & InReadbackParams)
```

[Разбор связанной реализации](symbols-0472.md#sym-471754)

Комментарий исходника

```
~ Begin FTmvMediaGPUReadback
```

<a id="sym-471769"></a>

## FTmvMediaGpuTextureReadback::SupportsAnyThreadReadback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 132 · prototype

```
bool FTmvMediaGpuTextureReadback::SupportsAnyThreadReadback()
```

[Разбор связанной реализации](symbols-0472.md#sym-471752)

Комментарий исходника

```
Some RHI implementation support locking/unlocking the staging buffers outside the render thread.
If it is the case, this function will return true.
```

<a id="sym-471770"></a>

## FTmvMediaGpuTextureReadback::Lock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 135 · prototype

```
void * FTmvMediaGpuTextureReadback::Lock(int32 & OutRowPitchInPixels,int32 * OutBufferHeight=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471755)

Комментарий исходника

```
Locks the staging buffer and returns a memory pointer. Can be called on any thread if supported.
```

<a id="sym-471771"></a>

## FTmvMediaGpuTextureReadback::Unlock

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 138 · prototype

```
void FTmvMediaGpuTextureReadback::Unlock()
```

[Разбор связанной реализации](symbols-0472.md#sym-471756)

Комментарий исходника

```
Releases the staging buffer. Can be called on any thread if supported.
```

<a id="sym-471772"></a>

## FTmvMediaGpuTextureReadback::GetGPUSizeBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaGpuReadback.h, строка 141 · prototype

```
uint64 FTmvMediaGpuTextureReadback::GetGPUSizeBytes() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471757)

Комментарий исходника

```
Returns the total size in bytes of the memory buffer.
```

<a id="sym-471773"></a>

## FTmvMediaMessageContext::ToText

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaMessageContext.cpp, строка 6 · function

```
FText FTmvMediaMessageContext::ToText() const
```

AST · строки 6–14

```
8 Если (Messages.IsEmpty())
10   Возвращает FText::GetEmpty()
13 Возвращает FText::Join(FText::FromString("\n"), Messages)
```

<a id="sym-471774"></a>

## UE::TmvMedia::PathUtils::Private::FPathToken::IsValid

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 17 · function

```
bool UE::TmvMedia::PathUtils::Private::FPathToken::IsValid() const
```

AST · строки 17–20

```
19 Возвращает !Token.IsEmpty() && GetPathFunction.IsSet()
```

<a id="sym-471775"></a>

## UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10102

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 39 · function

```
UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10102()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает FPaths::ProjectDir()
```

<a id="sym-471776"></a>

## UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10202

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 40 · function

```
UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10202()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает FPaths::EngineDir()
```

<a id="sym-471777"></a>

## UE::TmvMedia::PathUtils::Private::ExpandPathTokensToFull

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 50 · function

```
FString UE::TmvMedia::PathUtils::Private::ExpandPathTokensToFull(const FString & InPath)
```

AST · строки 50–64

```
52 Перебор — for (const FPathToken& PathToken : PathTokens)
54   Если (InPath.StartsWith(PathToken.Token) && PathToken.GetPathFunction.IsSet())
56     Объявляет — const FString BaseDirectory = FPaths::ConvertRelativePathToFull(PathToken.GetPathFunction());
57     Объявляет — FString ExpandedPath = FPaths::Combine(BaseDirectory, InPath.RightChop(PathToken.Token.Len()));
58     Вызывает FPaths::NormalizeDirectoryName(ExpandedPath)
59     Вызывает FPaths::RemoveDuplicateSlashes(ExpandedPath)
60     Возвращает ExpandedPath
63 Возвращает InPath
```

<a id="sym-471778"></a>

## UE::TmvMedia::PathUtils::Private::FindFirstPathToken

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 70 · function

```
const FPathToken & UE::TmvMedia::PathUtils::Private::FindFirstPathToken(const FString & InPath)
```

Границы Ctags · строки 70–80

```
72 Перебор — for (const FPathToken& PathToken : PathTokens)
74   Если (InPath.StartsWith(PathToken.Token))
76     Возвращает PathToken
79 Возвращает InvalidPathToken
```

<a id="sym-471779"></a>

## UE::TmvMedia::PathUtils::Private::PathExists

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 82 · function

```
bool UE::TmvMedia::PathUtils::Private::PathExists(const FString & InPath)
```

AST · строки 82–85

```
84 Возвращает FPaths::DirectoryExists(InPath) || FPaths::FileExists(InPath)
```

<a id="sym-471780"></a>

## UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10302

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 89 · function

```
UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10302()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает FPaths::ProjectContentDir()
```

<a id="sym-471781"></a>

## UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10402

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 90 · function

```
UE::TmvMedia::PathUtils::Private::__anoncf1e1ce10402()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает FPaths::ProjectDir()
```

<a id="sym-471782"></a>

## UE::TmvMedia::PathUtils::EnsureStartWithDotSlash

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 94 · function

```
FString UE::TmvMedia::PathUtils::EnsureStartWithDotSlash(const FString & InPath)
```

AST · строки 94–101

```
96 Если (!InPath.StartsWith(TEXT("./")))
98   Возвращает FPaths::Combine(TEXT("."), InPath)
100 Возвращает InPath
```

<a id="sym-471783"></a>

## UE::TmvMedia::PathUtils::GetDirectoryFullPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 103 · function

```
FString UE::TmvMedia::PathUtils::GetDirectoryFullPath(const FString & InSanitizedPath)
```

AST · строки 103–122

```
105 Объявляет — FString PathExpanded = Private::ExpandPathTokensToFull(InSanitizedPath);
108 Если (PathExpanded.StartsWith(TEXT("./")) || FPaths::IsRelative(PathExpanded))
110   Объявляет — const FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
111   Записывает в PathExpanded значение FPaths::ConvertRelativePathToFull(ProjectDir, PathExpanded)
115 Если (FPaths::DirectoryExists(PathExpanded))
117   Возвращает PathExpanded
121 Возвращает FPaths::GetPath(PathExpanded)
```

<a id="sym-471784"></a>

## UE::TmvMedia::PathUtils::GetSanitizedPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 124 · function

```
FString UE::TmvMedia::PathUtils::GetSanitizedPath(const FString & InPath)
```

AST · строки 124–189

```
127 Если (InPath.IsEmpty())
129   Возвращает InPath
132 Объявляет — FString SanitizedPath = InPath.TrimStartAndEnd().Replace(TEXT("\""), TEXT(""));
133 Вызывает FPaths::NormalizeDirectoryName(SanitizedPath)
137 Если (SanitizedPath.StartsWith(TEXT("./")))
139   Возвращает SanitizedPath
143 Объявляет — const Private::FPathToken& FirstToken = Private::FindFirstPathToken(SanitizedPath);
144 Если (FirstToken.IsValid())
146   Возвращает SanitizedPath
150 Объявляет — const FString ProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
153 Если (FPaths::IsRelative(SanitizedPath))
155   Объявляет — const FString ContentDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
156   Объявляет — TArray<const FString*, TInlineAllocator<2>> BasePaths = { &ProjectDir, &ContentDir };
158   Перебор — for (const FString* BasePath : BasePaths)
161     Объявляет — FString ConvertedPath = FPaths::ConvertRelativePathToFull(*BasePath, SanitizedPath);
163     Если (FPaths::IsUnderDirectory(ConvertedPath, *BasePath) && Private::PathExists(ConvertedPath))
166       Если (FPaths::MakePathRelativeTo(ConvertedPath, *ProjectDir))
168         Возвращает EnsureStartWithDotSlash(ConvertedPath)
176 Объявляет — FString ConvertedPath = FPaths::ConvertRelativePathToFull(SanitizedPath);
179 Если (FPaths::IsUnderDirectory(ConvertedPath, ProjectDir))
182   Если (FPaths::MakePathRelativeTo(ConvertedPath, *ProjectDir))
184     Записывает в ConvertedPath значение EnsureStartWithDotSlash(ConvertedPath)
188 Возвращает ConvertedPath
```

<a id="sym-471785"></a>

## UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 191 · function

```
FString UE::TmvMedia::PathUtils::ConvertSanitizedPathToFull(const FString & InSanitizedPath)
```

AST · строки 191–226

```
193 Если (InSanitizedPath.IsEmpty())
195   Возвращает FString()
199 Объявляет — FString PathExpanded = Private::ExpandPathTokensToFull(InSanitizedPath);
203 Если (InSanitizedPath.StartsWith(TEXT("./")))
205   Объявляет — const FString BasePathFull = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
206   Возвращает FPaths::ConvertRelativePathToFull(BasePathFull, PathExpanded)
210 Если (FPaths::IsRelative(PathExpanded))
213   Перебор — for (const TFunction<FString()>& BasePathFunction : Private::BasePathFunctions)
215     Объявляет — const FString BasePathFull = FPaths::ConvertRelativePathToFull(BasePathFunction());
216     Объявляет — const FString PossiblePath = FPaths::ConvertRelativePathToFull(BasePathFull, PathExpanded);
217     Если (FPaths::DirectoryExists(PossiblePath) || FPaths::FileExists(PossiblePath))
219       Возвращает PossiblePath
225 Возвращает FPaths::ConvertRelativePathToFull(PathExpanded)
```

<a id="sym-471786"></a>

## UE::TmvMedia::PathUtils::MakeFrameFilename

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 228 · function

```
FString UE::TmvMedia::PathUtils::MakeFrameFilename(const FString & InBaseName,int32 InFrameIndex,int32 InZeroPadFrameNumbers,const FString & InExtension)
```

AST · строки 228–265

```
230 Объявляет — static const FString FrameNumberToken = TEXT("{frame_number}");
233 Объявляет — constexpr int32 ZeroPadFrameNumbersUpperBound = 255;
234 Объявляет — const int32 ZeroPadFrameNumber = FMath::Min(InZeroPadFrameNumbers, ZeroPadFrameNumbersUpperBound);
235 Объявляет — FString FormattedName = InBaseName;
236 Объявляет — FString FrameNumber = FString::Printf(TEXT("%0*d"), ZeroPadFrameNumber, InFrameIndex);
238 Если (FormattedName.Contains(FrameNumberToken))
240   Вызывает FormattedName.ReplaceInline(*FrameNumberToken, *FrameNumber)
242 Иначе
244   Обновляет FormattedName операцией += с FrameNumber
248 Если (!InExtension.IsEmpty())
250   Если (InExtension.StartsWith(TEXT(".")))
252     Если (FormattedName.EndsWith(TEXT(".")))
254       Вызывает FormattedName.LeftChopInline(1)
257   Иначе
257     Если (!FormattedName.EndsWith(TEXT(".")))
259       Обновляет FormattedName операцией += с TEXT(".")
261   Обновляет FormattedName операцией += с InExtension
264 Возвращает FPaths::MakeValidFileName(FormattedName)
```

<a id="sym-471787"></a>

## UE::TmvMedia::PathUtils::GetMediaSourceMediaFullPath

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaPathUtils.cpp, строка 267 · function

```
FString UE::TmvMedia::PathUtils::GetMediaSourceMediaFullPath(const UMediaSource * InMediaSource)
```

AST · строки 267–289

```
269 Если (InMediaSource)
272   Объявляет — const FString Url = InMediaSource->GetUrl();
275   Объявляет — const FString FilePrefix(TEXT("file://"));
276   Объявляет — const FString ImgPrefix(TEXT("img://"));
278   Если (Url.StartsWith(FilePrefix))
280     Возвращает ConvertSanitizedPathToFull(Url.RightChop(FilePrefix.Len()))
283   Если (Url.StartsWith(ImgPrefix))
285     Возвращает ConvertSanitizedPathToFull(Url.RightChop(ImgPrefix.Len()))
288 Возвращает FString()
```

<a id="sym-471788"></a>

## UE::TmvMedia::SerializationUtils::GetJsonTypeName

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 12 · function

```
const TCHAR * UE::TmvMedia::SerializationUtils::GetJsonTypeName(EJson InType)
```

AST · строки 12–25

```
14 Выбор ветви — switch (InType)
16   Ветка EJson::None
16     Возвращает TEXT("None")
17   Ветка EJson::Null
17     Возвращает TEXT("Null")
18   Ветка EJson::String
18     Возвращает TEXT("String")
19   Ветка EJson::Number
19     Возвращает TEXT("Number")
20   Ветка EJson::Boolean
20     Возвращает TEXT("Boolean")
21   Ветка EJson::Array
21     Возвращает TEXT("Array")
22   Ветка EJson::Object
22     Возвращает TEXT("Object")
23   Ветка default
23     Возвращает TEXT("Invalid")
```

<a id="sym-471789"></a>

## UE::TmvMedia::SerializationUtils::ExportPropertyCallback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 33 · function

```
TSharedPtr<FJsonValue> UE::TmvMedia::SerializationUtils::ExportPropertyCallback(FProperty * InProperty,const void * InValue)
```

AST · строки 33–53

```
35 Объявляет — TSharedPtr<FJsonValue> Result = nullptr;
37 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
39   Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
41     Объявляет — const FInstancedStruct& InstancedStruct = *static_cast<const FInstancedStruct*>(InValue);
42     Если (const TSharedPtr<FJsonObject> LoadedStruct = SerializeToJson(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMemory()))
44       Объявляет — const TSharedPtr<FJsonObject> InstancedStructObj = MakeShared<FJsonObject>();
45       Объявляет — const FSoftObjectPath StructPath(InstancedStruct.GetScriptStruct());
46       Вызывает InstancedStructObj->SetField(StructPath.ToString(), MakeShared<FJsonValueObject>(LoadedStruct))
48       Записывает в Result значение MakeShared<FJsonValueObject>(InstancedStructObj)
52 Возвращает Result
```

<a id="sym-471790"></a>

## UE::TmvMedia::SerializationUtils::GetInstancedStructBaseStruct

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 60 · function

```
const UScriptStruct * UE::TmvMedia::SerializationUtils::GetInstancedStructBaseStruct(const FStructProperty * InStructProperty)
```

AST · строки 60–70

```
62 Ветка препроцессора — #if WITH_METADATA
63   Объявляет — const FString& BaseStructName = InStructProperty->GetMetaData(TEXT("BaseStruct"));
64   Если (!BaseStructName.IsEmpty())
66     Возвращает UClass::TryFindTypeSlow<UScriptStruct>(BaseStructName)
69 Возвращает nullptr
```

<a id="sym-471791"></a>

## UE::TmvMedia::SerializationUtils::ImportPropertyCallback

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 82 · function

```
bool UE::TmvMedia::SerializationUtils::ImportPropertyCallback(const TSharedPtr<FJsonValue> & InJsonValue,FProperty * InProperty,void * InValue)
```

AST · строки 82–168

```
84 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
86   Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
88     Объявляет — constexpr bool bHandledButError = true;
90     Объявляет — FInstancedStruct& InstancedStruct = *static_cast<FInstancedStruct*>(InValue);
92     Если (InJsonValue->Type != EJson::Object)
94       Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Json value should be of type Object, is of type: %ls", GetJsonTypeName(InJsonValue->Type))
95       Возвращает bHandledButError
99     Объявляет — const UScriptStruct* BaseStruct = GetInstancedStructBaseStruct(StructProperty);
100     Если (!BaseStruct)
102       Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Property \"%ls\" has no base struct to validate the script type against", *StructProperty->GetName())
103       Возвращает bHandledButError
107     Объявляет — const TSharedPtr<FJsonObject>* InstancedStructObject;
108     Если (InJsonValue->TryGetObject(InstancedStructObject))
110       Если ((*InstancedStructObject)->Values.IsEmpty())
112         Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Json Object should have at least 1 field (has %d)", (*InstancedStructObject)->Values.Num())
113         Возвращает bHandledButError
116       Если ((*InstancedStructObject)->Values.Num() > 1)
118         Вызывает UE_LOGF(LogTmvMedia, Warning, "Json Parsing FInstancedStruct Property: Json Object should have only 1 field (has %d)", (*InstancedStructObject)->Values.Num())
121       Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Value : (*InstancedStructObject)->Values)
123         Если (!Value.Value.IsValid())
125           Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Json value is invalid")
126           Переходит к следующей итерации — continue;
129         Объявляет — FSoftObjectPath ScriptPath(FString(Value.Key));
130         Если (const UScriptStruct* Struct = Cast<UScriptStruct>(ScriptPath.ResolveObject()))
132           Если (!Struct->IsChildOf(BaseStruct))
134             Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Script Type \"%ls\" is not derived from \"%ls\"", *Struct->GetPathName(), *BaseStruct->GetPathName())
135             Переходит к следующей итерации — continue;
138           Если (Value.Value->Type != EJson::Object)
140             Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Json value should be of type Object, is of type: %ls", GetJsonTypeName(Value.Value->Type))
143           Объявляет — const TSharedPtr<FJsonObject>* StructObject;
144           Если (Value.Value->TryGetObject(StructObject))
146             Вызывает InstancedStruct.InitializeAs(Struct)
147             Объявляет — FText DeserializationError;
148             Если (DeserializeFromJson((*StructObject).ToSharedRef(), Struct, InstancedStruct.GetMutableMemory(), DeserializationError))
150               Объявляет — constexpr bool bHandledSuccess = true;
151               Возвращает bHandledSuccess
154             Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Failed to deserialize: \"%ls\"", *DeserializationError.ToString())
157         Иначе
159           Вызывает UE_LOGF(LogTmvMedia, Error, "Json Parsing FInstancedStruct Property: Unknown Script Type: \"%ls\"", *Value.Key)
163     Возвращает bHandledButError
167 Возвращает false
```

<a id="sym-471792"></a>

## UE::TmvMedia::SerializationUtils::SerializeToJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 171 · function

```
TSharedPtr<FJsonObject> UE::TmvMedia::SerializationUtils::SerializeToJson(const UStruct * InStruct,const void * InObject)
```

AST · строки 171–186

```
173 Если (!InStruct || !InObject)
175   Возвращает nullptr
178 Объявляет — FJsonObjectConverter::CustomExportCallback CustomCB;
179 Вызывает CustomCB.BindStatic(&ExportPropertyCallback)
181 Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
182 Объявляет — constexpr int64 CheckFlags = 0;
183 Объявляет — constexpr int64 SkipFlags = 0;
184 Объявляет — const bool bLoaded = FJsonObjectConverter::UStructToJsonObject(InStruct, InObject, JsonObject.ToSharedRef(), CheckFlags, SkipFlags, &CustomCB, EJsonObjectConversionFlags::SkipStandardizeCase);
185 Возвращает bLoaded ? JsonObject : nullptr
```

<a id="sym-471793"></a>

## UE::TmvMedia::SerializationUtils::DeserializeFromJson

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 188 · function

```
bool UE::TmvMedia::SerializationUtils::DeserializeFromJson(const TSharedRef<FJsonObject> & InJsonObject,const UStruct * InStruct,void * InNativeObject,FText & OutErrorMessage)
```

AST · строки 188–197

```
190 Объявляет — FJsonObjectConverter::CustomImportCallback CustomCB;
191 Вызывает CustomCB.BindStatic(&ImportPropertyCallback)
193 Объявляет — constexpr int64 CheckFlags = 0;
194 Объявляет — constexpr int64 SkipFlags = 0;
195 Объявляет — constexpr bool bStrictMode = false;
196 Возвращает FJsonObjectConverter::JsonObjectToUStruct(InJsonObject, InStruct, InNativeObject, CheckFlags, SkipFlags, bStrictMode, &OutErrorMessage, &CustomCB)
```

<a id="sym-471794"></a>

## UE::TmvMedia::SerializationUtils::BytesToString

Plugins/Media/TmvMedia/Source/TmvMedia/Private/Utils/TmvMediaSerializationUtils.cpp, строка 199 · function

```
FString UE::TmvMedia::SerializationUtils::BytesToString(const TArray<uint8> & InValueAsBytes)
```

AST · строки 199–216

```
202 Объявляет — const TCHAR* ValueAsChars = reinterpret_cast<const TCHAR*>(InValueAsBytes.GetData());
203 Объявляет — int32 SizeInChar = InValueAsBytes.Num() / sizeof(TCHAR);
207 Если (SizeInChar > 0 && ValueAsChars[SizeInChar-1] == 0)
209   Операция — --SizeInChar
212 Объявляет — FString OutValueAsString;
213 Вызывает OutValueAsString.Reset(SizeInChar)
214 Вызывает OutValueAsString.AppendChars(ValueAsChars, SizeInChar)
215 Возвращает OutValueAsString
```

<a id="sym-471795"></a>

## ITmvMediaDecoderAccessUnit::~ITmvMediaDecoderAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 31 · prototype

```
ITmvMediaDecoderAccessUnit::~ITmvMediaDecoderAccessUnit()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471796"></a>

## ITmvMediaDecoderAccessUnit::Tell

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 36 · prototype

```
int64 ITmvMediaDecoderAccessUnit::Tell() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471797"></a>

## ITmvMediaDecoderAccessUnit::GetTotalSize

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 41 · prototype

```
int64 ITmvMediaDecoderAccessUnit::GetTotalSize() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471798"></a>

## ITmvMediaDecoderAccessUnit::Seek

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 48 · prototype

```
bool ITmvMediaDecoderAccessUnit::Seek(int64 InOffset)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471799"></a>

## ITmvMediaDecoderAccessUnit::Read

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 57 · prototype

```
int64 ITmvMediaDecoderAccessUnit::Read(void * OutBuffer,int64 InSize)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471800"></a>

## ITmvMediaDecoderAccessUnit::GetFrameId

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 62 · prototype

```
int32 ITmvMediaDecoderAccessUnit::GetFrameId() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471801"></a>

## ITmvMediaDecoderAccessUnit::GetFilename

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 67 · prototype

```
const FString & ITmvMediaDecoderAccessUnit::GetFilename() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471802"></a>

## ITmvMediaDecoderAccessUnit::GetUnderlyingArchive

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 73 · prototype

```
FArchive * ITmvMediaDecoderAccessUnit::GetUnderlyingArchive() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471803"></a>

## ITmvMediaParser::~ITmvMediaParser

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 105 · function

```
ITmvMediaParser::~ITmvMediaParser()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-471804"></a>

## ITmvMediaParser::ParseMipInfos

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 113 · prototype

```
ETmvMediaDecoderResult ITmvMediaParser::ParseMipInfos(ITmvMediaDecoderAccessUnit & InAccessUnit,TArray<FTmvMediaFrameMipInfo> & OutMipInfos)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471805"></a>

## ITmvMediaDecoder::~ITmvMediaDecoder

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 127 · function

```
ITmvMediaDecoder::~ITmvMediaDecoder()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-471806"></a>

## ITmvMediaDecoder::Decode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoder.h, строка 135 · prototype

```
ETmvMediaDecoderResult ITmvMediaDecoder::Decode(ITmvMediaDecoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaDecoderMipRequest> InMipRequests)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471807"></a>

## ITmvMediaDecoderFactory::~ITmvMediaDecoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 20 · prototype

```
ITmvMediaDecoderFactory::~ITmvMediaDecoderFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471808"></a>

## ITmvMediaDecoderFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 25 · prototype

```
const FString & ITmvMediaDecoderFactory::GetName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471809"></a>

## ITmvMediaDecoderFactory::GetSupportedFileExtensions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 30 · prototype

```
TArray<FString> ITmvMediaDecoderFactory::GetSupportedFileExtensions() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471810"></a>

## ITmvMediaDecoderFactory::SupportsFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 38 · prototype

```
int32 ITmvMediaDecoderFactory::SupportsFormat(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471811"></a>

## ITmvMediaDecoderFactory::GetParserOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 44 · prototype

```
void ITmvMediaDecoderFactory::GetParserOptions(TMap<FString,FVariant> & OutOptions) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471812"></a>

## ITmvMediaDecoderFactory::CreateParser

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 52 · prototype

```
TSharedPtr<ITmvMediaParser,ESPMode::ThreadSafe> ITmvMediaDecoderFactory::CreateParser(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471813"></a>

## ITmvMediaDecoderFactory::GetDecoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 58 · prototype

```
void ITmvMediaDecoderFactory::GetDecoderOptions(TMap<FString,FVariant> & OutOptions) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471814"></a>

## ITmvMediaDecoderFactory::CreateDecoder

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDecoderFactory.h, строка 66 · prototype

```
TSharedPtr<ITmvMediaDecoder,ESPMode::ThreadSafe> ITmvMediaDecoderFactory::CreateDecoder(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471815"></a>

## ITmvMediaDemuxer::~ITmvMediaDemuxer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 66 · prototype

```
ITmvMediaDemuxer::~ITmvMediaDemuxer()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471816"></a>

## ITmvMediaDemuxer::OpenFile

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 74 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::OpenFile(const FString & InFilePath)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471817"></a>

## ITmvMediaDemuxer::OpenBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 81 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::OpenBuffer(TConstArrayView<uint8> InData)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471818"></a>

## ITmvMediaDemuxer::GetTrackCount

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 86 · prototype

```
int32 ITmvMediaDemuxer::GetTrackCount() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471819"></a>

## ITmvMediaDemuxer::GetTrackInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 94 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::GetTrackInfo(int32 InTrackIndex,FTmvMediaDemuxerTrackInfo & OutTrackInfo) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471820"></a>

## ITmvMediaDemuxer::ReadSample

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 103 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::ReadSample(int32 InTrackIndex,FTmvMediaDemuxerSample & OutSample)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471821"></a>

## ITmvMediaDemuxer::ReadSampleInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 112 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::ReadSampleInfo(int32 InTrackIndex,FTmvMediaDemuxerSample & OutSample)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471822"></a>

## ITmvMediaDemuxer::Seek

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 122 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::Seek(int32 InTrackIndex,FTimespan InTime,FTimespan InLaterTimeThreshold=FTimespan::Zero ())
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471823"></a>

## ITmvMediaDemuxer::SeekToSample

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 130 · prototype

```
ETmvMediaContainerResult ITmvMediaDemuxer::SeekToSample(int32 InTrackIndex,uint32 InSampleNumber)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471824"></a>

## ITmvMediaDemuxer::Close

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 135 · prototype

```
void ITmvMediaDemuxer::Close()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471825"></a>

## ITmvMediaDemuxer::GetLastError

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 140 · prototype

```
FString ITmvMediaDemuxer::GetLastError() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471826"></a>

## ITmvMediaDemuxer::GetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 146 · function

```
TOptional<FString> ITmvMediaDemuxer::GetStartTimecode() const
```

AST · строки 146–146

```
146 Возвращает {}
```

<a id="sym-471827"></a>

## ITmvMediaDemuxer::GetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxer.h, строка 152 · function

```
TOptional<FString> ITmvMediaDemuxer::GetStartTimecodeRate() const
```

AST · строки 152–152

```
152 Возвращает {}
```

<a id="sym-471828"></a>

## ITmvMediaDemuxerFactory::~ITmvMediaDemuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxerFactory.h, строка 19 · prototype

```
ITmvMediaDemuxerFactory::~ITmvMediaDemuxerFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471829"></a>

## ITmvMediaDemuxerFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxerFactory.h, строка 22 · prototype

```
FName ITmvMediaDemuxerFactory::GetName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471830"></a>

## ITmvMediaDemuxerFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxerFactory.h, строка 25 · prototype

```
FText ITmvMediaDemuxerFactory::GetDisplayName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471831"></a>

## ITmvMediaDemuxerFactory::GetSupportedContainerFormats

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxerFactory.h, строка 31 · prototype

```
TArray<FString> ITmvMediaDemuxerFactory::GetSupportedContainerFormats() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471832"></a>

## ITmvMediaDemuxerFactory::CreateDemuxer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Decoder/ITmvMediaDemuxerFactory.h, строка 37 · prototype

```
TSharedPtr<ITmvMediaDemuxer,ESPMode::ThreadSafe> ITmvMediaDemuxerFactory::CreateDemuxer()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471833"></a>

## ITmvMediaEncoderAccessUnit::~ITmvMediaEncoderAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 34 · prototype

```
ITmvMediaEncoderAccessUnit::~ITmvMediaEncoderAccessUnit()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471834"></a>

## ITmvMediaEncoderAccessUnit::Tell

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 39 · prototype

```
int64 ITmvMediaEncoderAccessUnit::Tell() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471835"></a>

## ITmvMediaEncoderAccessUnit::GetTotalSize

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 44 · prototype

```
int64 ITmvMediaEncoderAccessUnit::GetTotalSize() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471836"></a>

## ITmvMediaEncoderAccessUnit::Seek

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 51 · prototype

```
bool ITmvMediaEncoderAccessUnit::Seek(int64 InOffset)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471837"></a>

## ITmvMediaEncoderAccessUnit::Write

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 60 · prototype

```
int64 ITmvMediaEncoderAccessUnit::Write(const void * InBuffer,int64 InSize)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471838"></a>

## ITmvMediaEncoderAccessUnit::GetFrameId

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 65 · prototype

```
int32 ITmvMediaEncoderAccessUnit::GetFrameId() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471839"></a>

## ITmvMediaEncoderAccessUnit::GetFilename

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 70 · prototype

```
const FString & ITmvMediaEncoderAccessUnit::GetFilename() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471840"></a>

## ITmvMediaEncoderAccessUnit::GetUnderlyingArchive

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 76 · prototype

```
FArchive * ITmvMediaEncoderAccessUnit::GetUnderlyingArchive() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471841"></a>

## ITmvMediaEncoder::~ITmvMediaEncoder

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 125 · function

```
ITmvMediaEncoder::~ITmvMediaEncoder()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-471842"></a>

## ITmvMediaEncoder::RequestMipInfos

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 137 · prototype

```
ETmvMediaEncoderResult ITmvMediaEncoder::RequestMipInfos(const FTmvMediaFrameTimeInfo & InTimeInfo,const FTmvMediaEncoderMipInfo & InFrameInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo,FTmvMediaMessageContext * OutMessageContext)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471843"></a>

## ITmvMediaEncoder::Encode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoder.h, строка 152 · prototype

```
ETmvMediaEncoderResult ITmvMediaEncoder::Encode(const FTmvMediaFrameTimeInfo & InTimeInfo,ITmvMediaEncoderAccessUnit & InAccessUnit,TArrayView<FTmvMediaEncoderMipRequest> InMipRequests,FTmvMediaMessageContext * OutMessageContext)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471844"></a>

## ITmvMediaEncoderFactory::~ITmvMediaEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoderFactory.h, строка 18 · prototype

```
ITmvMediaEncoderFactory::~ITmvMediaEncoderFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471845"></a>

## ITmvMediaEncoderFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoderFactory.h, строка 23 · prototype

```
FName ITmvMediaEncoderFactory::GetName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471846"></a>

## ITmvMediaEncoderFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoderFactory.h, строка 28 · prototype

```
FText ITmvMediaEncoderFactory::GetDisplayName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471847"></a>

## ITmvMediaEncoderFactory::SupportsMemoryAccessUnit

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoderFactory.h, строка 35 · prototype

```
bool ITmvMediaEncoderFactory::SupportsMemoryAccessUnit() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471848"></a>

## ITmvMediaEncoderFactory::GetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoderFactory.h, строка 41 · prototype

```
void ITmvMediaEncoderFactory::GetEncoderOptions(TInstancedStruct<FTmvMediaEncoderOptions> & OutOptions) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471849"></a>

## ITmvMediaEncoderFactory::CreateEncoder

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaEncoderFactory.h, строка 49 · prototype

```
TSharedPtr<ITmvMediaEncoder,ESPMode::ThreadSafe> ITmvMediaEncoderFactory::CreateEncoder(const FString & InCodecFormat,const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471850"></a>

## ITmvMediaMuxer::~ITmvMediaMuxer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 111 · prototype

```
ITmvMediaMuxer::~ITmvMediaMuxer()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471851"></a>

## ITmvMediaMuxer::DECLARE_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 121 · prototype

```
ITmvMediaMuxer::DECLARE_DELEGATE_OneParam(FSampleRequestDelegate,const TArray<FSampleRequest> &)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (FSampleRequestDelegate,const TArray<FSampleRequest> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-471852"></a>

## ITmvMediaMuxer::DECLARE_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 131 · prototype

```
ITmvMediaMuxer::DECLARE_DELEGATE_OneParam(FStatusDelegate,EStatus)
```

Явное объявление · строки 131–131

```
Объявляет одноадресный делегат. Аргументы объявления — (FStatusDelegate,EStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-471853"></a>

## ITmvMediaMuxer::Configure

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 139 · prototype

```
ETmvMediaContainerResult ITmvMediaMuxer::Configure(const FTmvMediaMuxerConfig & InConfig)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471854"></a>

## ITmvMediaMuxer::AddTrack

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 147 · prototype

```
int32 ITmvMediaMuxer::AddTrack(const FTmvMediaMuxerTrackConfig & InTrackConfig)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471855"></a>

## ITmvMediaMuxer::SupportsStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 152 · function

```
bool ITmvMediaMuxer::SupportsStartTimecode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-471856"></a>

## ITmvMediaMuxer::SetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 163 · function

```
bool ITmvMediaMuxer::SetStartTimecode(const FTimecode & InTimecode,const FFrameRate & InFrameRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-471857"></a>

## ITmvMediaMuxer::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 172 · prototype

```
ETmvMediaContainerResult ITmvMediaMuxer::Start(FSampleRequestDelegate InSampleRequestDelegate,FStatusDelegate InStatusDelegate)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471858"></a>

## ITmvMediaMuxer::AddSample

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 181 · prototype

```
ETmvMediaContainerResult ITmvMediaMuxer::AddSample(int32 InTrackIndex,const FTmvMediaMuxerSample & InSample)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471859"></a>

## ITmvMediaMuxer::Finalize

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 187 · prototype

```
ETmvMediaContainerResult ITmvMediaMuxer::Finalize()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471860"></a>

## ITmvMediaMuxer::GetLastError

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxer.h, строка 192 · prototype

```
FString ITmvMediaMuxer::GetLastError() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471861"></a>

## ITmvMediaMuxerFactory::~ITmvMediaMuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxerFactory.h, строка 19 · prototype

```
ITmvMediaMuxerFactory::~ITmvMediaMuxerFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471862"></a>

## ITmvMediaMuxerFactory::GetName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxerFactory.h, строка 22 · prototype

```
FName ITmvMediaMuxerFactory::GetName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471863"></a>

## ITmvMediaMuxerFactory::GetDisplayName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxerFactory.h, строка 25 · prototype

```
FText ITmvMediaMuxerFactory::GetDisplayName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471864"></a>

## ITmvMediaMuxerFactory::GetSupportedContainerFormats

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxerFactory.h, строка 31 · prototype

```
TArray<FString> ITmvMediaMuxerFactory::GetSupportedContainerFormats() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471865"></a>

## ITmvMediaMuxerFactory::GetFileExtension

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxerFactory.h, строка 37 · prototype

```
FString ITmvMediaMuxerFactory::GetFileExtension() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471866"></a>

## ITmvMediaMuxerFactory::CreateMuxer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/ITmvMediaMuxerFactory.h, строка 43 · prototype

```
TSharedPtr<ITmvMediaMuxer,ESPMode::ThreadSafe> ITmvMediaMuxerFactory::CreateMuxer()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471867"></a>

## FTmvMediaEncoderOptions::GetEncoderName

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/TmvMediaEncoderOptions.h, строка 95 · function

```
FName FTmvMediaEncoderOptions::GetEncoderName() const
```

AST · строки 95–95

```
95 Возвращает NAME_None
```

<a id="sym-471868"></a>

## FTmvMediaEncoderOptions::GetFileSequenceExtension

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/TmvMediaEncoderOptions.h, строка 98 · function

```
FString FTmvMediaEncoderOptions::GetFileSequenceExtension() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FString()
```

<a id="sym-471869"></a>

## FTmvMediaEncoderOptions::GetCodecFourCC

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/TmvMediaEncoderOptions.h, строка 101 · function

```
uint32 FTmvMediaEncoderOptions::GetCodecFourCC() const
```

AST · строки 101–101

```
101 Возвращает 0
```

<a id="sym-471870"></a>

## FTmvMediaEncoderOptions::GetSupportedDestinationColorSpaces

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/TmvMediaEncoderOptions.h, строка 106 · function

```
void FTmvMediaEncoderOptions::GetSupportedDestinationColorSpaces(TArray<ETextureColorSpace> & OutSupportedColorSpaces) const
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-471871"></a>

## FTmvMediaEncoderOptions::GetSupportedDestinationEncodings

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/TmvMediaEncoderOptions.h, строка 111 · function

```
void FTmvMediaEncoderOptions::GetSupportedDestinationEncodings(TArray<ETmvMediaEncoderEncoding> & OutSupportedEncodings) const
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-471872"></a>

## FTmvMediaEncoderOptions::~FTmvMediaEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Encoder/TmvMediaEncoderOptions.h, строка 113 · prototype

```
FTmvMediaEncoderOptions::~FTmvMediaEncoderOptions()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471873"></a>

## ITmvMediaModule::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 28 · prototype

```
UE_API ITmvMediaModule * ITmvMediaModule::Get()
```

[Разбор связанной реализации](symbols-0472.md#sym-471442)

Комментарий исходника

```
Returns a pointer to the module instance if loaded, null otherwise.
```

<a id="sym-471874"></a>

## ITmvMediaModule::GetOrLoad

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 34 · prototype

```
UE_API ITmvMediaModule & ITmvMediaModule::GetOrLoad()
```

[Разбор связанной реализации](symbols-0472.md#sym-471443)

Комментарий исходника

```
Returns existing instance of the module, loads it if it was not already loaded.
Beware of calling this during the shutdown phase, though. The module might have been unloaded already.
```

<a id="sym-471875"></a>

## ITmvMediaModule::RegisterDecoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 39 · prototype

```
void ITmvMediaModule::RegisterDecoderFactory(TSharedPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe> InDecoderFactory)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471876"></a>

## ITmvMediaModule::UnregisterDecoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 44 · prototype

```
void ITmvMediaModule::UnregisterDecoderFactory(TSharedPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe> InDecoderFactory)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471877"></a>

## ITmvMediaModule::GetDecoderFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 49 · prototype

```
void ITmvMediaModule::GetDecoderFactories(TArray<TWeakPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe>> & OutDecoderFactories) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471878"></a>

## ITmvMediaModule::GetBestDecoderFactoryForFormat

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 57 · prototype

```
TSharedPtr<ITmvMediaDecoderFactory,ESPMode::ThreadSafe> ITmvMediaModule::GetBestDecoderFactoryForFormat(const FString & InCodecFormat,const TMap<FString,FVariant> & InOptions) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471879"></a>

## ITmvMediaModule::RegisterEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 62 · prototype

```
void ITmvMediaModule::RegisterEncoderFactory(TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> InEncoderFactory)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471880"></a>

## ITmvMediaModule::UnregisterEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 67 · prototype

```
void ITmvMediaModule::UnregisterEncoderFactory(TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> InEncoderFactory)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471881"></a>

## ITmvMediaModule::GetEncoderFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 72 · prototype

```
void ITmvMediaModule::GetEncoderFactories(TArray<TWeakPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe>> & OutEncoderFactories) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471882"></a>

## ITmvMediaModule::FindEncoderFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 79 · prototype

```
TSharedPtr<ITmvMediaEncoderFactory,ESPMode::ThreadSafe> ITmvMediaModule::FindEncoderFactory(FName InEncoderFactoryName) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471883"></a>

## ITmvMediaModule::RegisterMuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 84 · prototype

```
void ITmvMediaModule::RegisterMuxerFactory(TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> InMuxerFactory)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471884"></a>

## ITmvMediaModule::UnregisterMuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 89 · prototype

```
void ITmvMediaModule::UnregisterMuxerFactory(TSharedPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe> InMuxerFactory)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471885"></a>

## ITmvMediaModule::GetMuxerFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 94 · prototype

```
void ITmvMediaModule::GetMuxerFactories(TArray<TWeakPtr<ITmvMediaMuxerFactory,ESPMode::ThreadSafe>> & OutMuxerFactories) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471886"></a>

## ITmvMediaModule::RegisterDemuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 99 · prototype

```
void ITmvMediaModule::RegisterDemuxerFactory(TSharedPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe> InDemuxerFactory)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471887"></a>

## ITmvMediaModule::UnregisterDemuxerFactory

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 104 · prototype

```
void ITmvMediaModule::UnregisterDemuxerFactory(TSharedPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe> InDemuxerFactory)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471888"></a>

## ITmvMediaModule::GetDemuxerFactories

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 109 · prototype

```
void ITmvMediaModule::GetDemuxerFactories(TArray<TWeakPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe>> & OutDemuxerFactories) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471889"></a>

## ITmvMediaModule::FindDemuxerFactoryForExtension

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 116 · prototype

```
TSharedPtr<ITmvMediaDemuxerFactory,ESPMode::ThreadSafe> ITmvMediaModule::FindDemuxerFactoryForExtension(const FString & InFileExtension) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471890"></a>

## ITmvMediaModule::GetTranscodeJobManager

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 121 · prototype

```
ITmvMediaTranscodeJobManager * ITmvMediaModule::GetTranscodeJobManager() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471891"></a>

## ITmvMediaModule::GetTranscodeJobRunner

Plugins/Media/TmvMedia/Source/TmvMedia/Public/ITmvMediaModule.h, строка 127 · prototype

```
ITmvMediaTranscodeJobRunner * ITmvMediaModule::GetTranscodeJobRunner() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471892"></a>

## FTmvMediaFrameMipBufferPool::FTmvMediaFrameMipBufferPool

Plugins/Media/TmvMedia/Source/TmvMedia/Public/SampleConverter/TmvMediaFrameMipBufferPool.h, строка 26 · prototype

```
FTmvMediaFrameMipBufferPool::FTmvMediaFrameMipBufferPool()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471893"></a>

## FTmvMediaFrameMipBufferPool::~FTmvMediaFrameMipBufferPool

Plugins/Media/TmvMedia/Source/TmvMedia/Public/SampleConverter/TmvMediaFrameMipBufferPool.h, строка 27 · prototype

```
UE_API FTmvMediaFrameMipBufferPool::~FTmvMediaFrameMipBufferPool()
```

[Разбор связанной реализации](symbols-0472.md#sym-471215)

<a id="sym-471894"></a>

## FTmvMediaFrameMipBufferPool::AcquireBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/SampleConverter/TmvMediaFrameMipBufferPool.h, строка 30 · prototype

```
UE_API FTmvMediaFrameMipBufferHandle FTmvMediaFrameMipBufferPool::AcquireBuffer(const FTmvMediaFrameMipInfo & InMipInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471217)

Комментарий исходника

```
Acquire a buffer suitable for the given frame mip.
```

<a id="sym-471895"></a>

## FTmvMediaFrameMipBufferPool::ReleaseBuffer

Plugins/Media/TmvMedia/Source/TmvMedia/Public/SampleConverter/TmvMediaFrameMipBufferPool.h, строка 34 · prototype

```
void FTmvMediaFrameMipBufferPool::ReleaseBuffer(SIZE_T InAllocSize,FTmvMediaFrameMipBuffer * InBuffer)
```

[Разбор связанной реализации](symbols-0472.md#sym-471221)

Комментарий исходника

```
Either return or Add new chunk of memory to the pool based on its size.
```

<a id="sym-471896"></a>

## FTmvMediaFrameMipBufferPool::FTmvMediaFrameMipBufferPool

Plugins/Media/TmvMedia/Source/TmvMedia/Public/SampleConverter/TmvMediaFrameMipBufferPool.h, строка 37 · prototype

```
FTmvMediaFrameMipBufferPool::FTmvMediaFrameMipBufferPool(const FTmvMediaFrameMipBufferPool &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-471897"></a>

## FTmvMediaFrameMipBufferPool::operator =

Plugins/Media/TmvMedia/Source/TmvMedia/Public/SampleConverter/TmvMediaFrameMipBufferPool.h, строка 38 · prototype

```
FTmvMediaFrameMipBufferPool & FTmvMediaFrameMipBufferPool::operator =(const FTmvMediaFrameMipBufferPool &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-471898"></a>

## FTmvMediaFrameColorInfo::MakeNeutral

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameColorInfo.h, строка 71 · function

```
FTmvMediaFrameColorInfo FTmvMediaFrameColorInfo::MakeNeutral()
```

AST · строки 71–75

```
73 Объявляет — using namespace UE::Color;
74 Возвращает {EEncoding::None, EColorSpace::None, EReferenceWhite::None, ETmvMediaFrameColorMatrix::None, ETmvMediaFrameColorMatrixRange::Full}
```

<a id="sym-471899"></a>

## FTmvMediaFrameColorInfo::ApplyOverrides

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameColorInfo.h, строка 82 · function

```
void FTmvMediaFrameColorInfo::ApplyOverrides(const FTmvMediaFrameColorInfo & InOverrides)
```

AST · строки 82–101

```
84 Если (InOverrides.Encoding != UE::Color::EEncoding::None)
86   Записывает в Encoding значение InOverrides.Encoding
88 Если (InOverrides.ColorSpace != UE::Color::EColorSpace::None)
90   Записывает в ColorSpace значение InOverrides.ColorSpace
92 Если (InOverrides.ReferenceWhiteOverride != UE::Color::EReferenceWhite::None)
94   Записывает в ReferenceWhiteOverride значение InOverrides.ReferenceWhiteOverride
96 Если (InOverrides.YuvMatrix != ETmvMediaFrameColorMatrix::None)
98   Записывает в YuvMatrix значение InOverrides.YuvMatrix
99   Записывает в YuvMatrixRange значение InOverrides.YuvMatrixRange
```

<a id="sym-471900"></a>

## UE::TmvMedia::IsVirtualizationEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 21 · prototype

```
bool UE::TmvMedia::IsVirtualizationEnabled()
```

[Разбор связанной реализации](symbols-0472.md#sym-471199)

Комментарий исходника

```
True when mip-buffer virtualization (r.TmvMedia.VirtualizeMipBuffers) is on.
```

<a id="sym-471901"></a>

## UE::TmvMedia::GetMipBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 29 · prototype

```
int32 UE::TmvMedia::GetMipBudget(int32 MipLevel)
```

[Разбор связанной реализации](symbols-0472.md#sym-471200)

Комментарий исходника

```
Legacy fixed-formula per-mip slot budget:
budget(mip) = max(MipBudgetMin, MipBudgetBase >> mip).
Used only when MipBudgetBase > 0 (explicit override). Callers should
clamp against the mip's worst-case tile count themselves.
```

<a id="sym-471902"></a>

## UE::TmvMedia::ComputeHeuristicMipBudget

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 38 · prototype

```
int32 UE::TmvMedia::ComputeHeuristicMipBudget(int32 TileWidth,int32 TileHeight)
```

[Разбор связанной реализации](symbols-0472.md#sym-471201)

Комментарий исходника

```
UHD-viewport heuristic for the per-mip slot budget:
budget = K * (3840 * 2160) / (TileWidth * TileHeight),
floored by MipBudgetMin. Same value applies at every mip; per-mip
worst-case clamping (in FTmvMediaFrameMipInfo) handles small mips.
Used when MipBudgetBase == 0 (the default).
```

<a id="sym-471903"></a>

## UE::TmvMedia::IsGrowOnDemandEnabled

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 41 · prototype

```
bool UE::TmvMedia::IsGrowOnDemandEnabled()
```

[Разбор связанной реализации](symbols-0472.md#sym-471202)

Комментарий исходника

```
True when r.TmvMedia.GrowMipBuffersOnDemand allows runtime growth.
```

<a id="sym-471904"></a>

## UE::TmvMedia::GetMipBudgetMax

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 48 · prototype

```
int32 UE::TmvMedia::GetMipBudgetMax()
```

[Разбор связанной реализации](symbols-0472.md#sym-471203)

Комментарий исходника

```
Returns the per-mip slot growth ceiling (r.TmvMedia.MipBudgetMax). A
return of 0 means "no cap from the CVar"; callers must still clamp to
the mip's worst-case tile count.
```

<a id="sym-471905"></a>

## FTmvMediaFramePlaneInfo::GetBytesPerComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 176 · function

```
uint32 FTmvMediaFramePlaneInfo::GetBytesPerComponent() const
```

AST · строки 176–179

```
178 Возвращает (BitDepth+7)>>3
```

<a id="sym-471906"></a>

## FTmvMediaFramePlaneInfo::GetMemorySizeInBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 184 · function

```
SIZE_T FTmvMediaFramePlaneInfo::GetMemorySizeInBytes() const
```

AST · строки 184–187

```
186 Возвращает static_cast<SIZE_T>(Stride) * static_cast<SIZE_T>(NumLines)
```

<a id="sym-471907"></a>

## FTmvMediaFramePlaneInfo::GetStartComponentOffsetInBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 194 · function

```
uint32 FTmvMediaFramePlaneInfo::GetStartComponentOffsetInBytes(int32 InComponentIndexInPlane) const
```

AST · строки 194–212

```
196 Если (InComponentIndexInPlane <= 0 || NumComponents == 0)
198   Возвращает 0
202 Объявляет — const uint32 ClampedIndex = static_cast<uint32>(FMath::Min<int32>(InComponentIndexInPlane, static_cast<int32>(NumComponents) - 1));
204 Если (ComponentLayout == ETmvMediaFrameComponentLayout::Interleaved)
207   Возвращает ClampedIndex * (Stride / NumComponents)
211 Возвращает ClampedIndex * GetBytesPerComponent()
```

<a id="sym-471908"></a>

## FTmvMediaFrameMipInfo::GetAllPlaneMemorySizeInBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 295 · function

```
SIZE_T FTmvMediaFrameMipInfo::GetAllPlaneMemorySizeInBytes() const
```

AST · строки 295–303

```
297 Объявляет — SIZE_T TotalSize = 0;
298 Перебор — for (const FTmvMediaFramePlaneInfo& PlaneInfo : Planes)
300   Обновляет TotalSize операцией += с PlaneInfo.GetMemorySizeInBytes()
302 Возвращает TotalSize
```

<a id="sym-471909"></a>

## FTmvMediaFrameMipInfo::GetPlaneBufferOffset

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 312 · function

```
bool FTmvMediaFrameMipInfo::GetPlaneBufferOffset(int32 InPlaneIndex,SIZE_T & OutPlaneBufferOffset) const
```

AST · строки 312–328

```
314 Если (Planes.IsValidIndex(InPlaneIndex))
316   Объявляет — SIZE_T PlaneOffset = 0;
317   Цикл — for (int32 PlaneIndex = 0; PlaneIndex < Planes.Num(); ++PlaneIndex)
319     Если (InPlaneIndex == PlaneIndex)
321       Записывает в OutPlaneBufferOffset значение PlaneOffset
322       Возвращает true
324     Обновляет PlaneOffset операцией += с Planes[PlaneIndex].GetMemorySizeInBytes()
327 Возвращает false
```

<a id="sym-471910"></a>

## FTmvMediaFrameMipInfo::GetMemorySizeInBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 333 · function

```
SIZE_T FTmvMediaFrameMipInfo::GetMemorySizeInBytes() const
```

AST · строки 333–346

```
335 Выбор ветви — switch (Layout)
338   Ветка ETmvMediaFrameBufferLayout::Tiled
339     Возвращает GetAllPlaneMemorySizeInBytes() * NumTiles.X * NumTiles.Y
342   Ветка ETmvMediaFrameBufferLayout::ScanLine
343   Ветка default
344     Возвращает GetAllPlaneMemorySizeInBytes()
```

<a id="sym-471911"></a>

## FTmvMediaFrameMipInfo::GetWorstCaseTileCount

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 353 · function

```
int32 FTmvMediaFrameMipInfo::GetWorstCaseTileCount() const
```

AST · строки 353–356

```
355 Возвращает NumTiles.X * NumTiles.Y
```

<a id="sym-471912"></a>

## FTmvMediaFrameMipInfo::GetBudgetedSlotCount

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 370 · function

```
int32 FTmvMediaFrameMipInfo::GetBudgetedSlotCount() const
```

AST · строки 370–384

```
372 Объявляет — const int32 WorstCase = GetWorstCaseTileCount();
373 Если (Layout != ETmvMediaFrameBufferLayout::Tiled || !UE::TmvMedia::IsVirtualizationEnabled())
375   Возвращает WorstCase
379 Объявляет — const int32 FixedFormula = UE::TmvMedia::GetMipBudget(MipLevel);
380 Объявляет — const int32 ChosenBudget = (FixedFormula > 0) ? FixedFormula : UE::TmvMedia::ComputeHeuristicMipBudget(TileWidth, TileHeight);
383 Возвращает FMath::Min(WorstCase, ChosenBudget)
```

<a id="sym-471913"></a>

## FTmvMediaFrameMipInfo::IsVirtualized

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 393 · function

```
bool FTmvMediaFrameMipInfo::IsVirtualized() const
```

AST · строки 393–406

```
403 Возвращает Layout == ETmvMediaFrameBufferLayout::Tiled && UE::TmvMedia::IsVirtualizationEnabled() && GetBudgetedSlotCount() < GetWorstCaseTileCount()
```

<a id="sym-471914"></a>

## FTmvMediaFrameMipInfo::GetBudgetedMemorySizeInBytes

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 414 · function

```
SIZE_T FTmvMediaFrameMipInfo::GetBudgetedMemorySizeInBytes() const
```

AST · строки 414–421

```
416 Если (Layout == ETmvMediaFrameBufferLayout::Tiled)
418   Возвращает GetAllPlaneMemorySizeInBytes() * static_cast<SIZE_T>(GetBudgetedSlotCount())
420 Возвращает GetMemorySizeInBytes()
```

<a id="sym-471915"></a>

## FTmvMediaFrameMipInfo::GetMaxGrowSlotCount

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 430 · function

```
int32 FTmvMediaFrameMipInfo::GetMaxGrowSlotCount() const
```

AST · строки 430–445

```
432 Объявляет — const int32 WorstCase = GetWorstCaseTileCount();
433 Если (Layout != ETmvMediaFrameBufferLayout::Tiled || !UE::TmvMedia::IsVirtualizationEnabled())
435   Возвращает WorstCase
437 Если (!UE::TmvMedia::IsGrowOnDemandEnabled())
440   Возвращает GetBudgetedSlotCount()
442 Объявляет — const int32 CVarCap = UE::TmvMedia::GetMipBudgetMax();
443 Объявляет — const int32 EffectiveCap = (CVarCap > 0) ? FMath::Min(CVarCap, WorstCase) : WorstCase;
444 Возвращает FMath::Max(GetBudgetedSlotCount(), EffectiveCap)
```

<a id="sym-471916"></a>

## FTmvMediaFrameMipInfo::GetPlaneIndexForComponent

Plugins/Media/TmvMedia/Source/TmvMedia/Public/TmvMediaFrameInfo.h, строка 453 · function

```
int32 FTmvMediaFrameMipInfo::GetPlaneIndexForComponent(int32 InComponentIndex,int32 * OutComponentIndexInPlane=nullptr) const
```

AST · строки 453–472

```
455 Если (InComponentIndex >= 0)
457   Объявляет — int32 ComponentCount = 0;
458   Цикл — for (int32 PlaneIndex = 0; PlaneIndex < Planes.Num(); ++PlaneIndex)
460     Если (InComponentIndex < ComponentCount + Planes[PlaneIndex].NumComponents)
462       Если (OutComponentIndexInPlane)
464         Записывает в *OutComponentIndexInPlane значение InComponentIndex - ComponentCount
466       Возвращает PlaneIndex
468     Обновляет ComponentCount операцией += с Planes[PlaneIndex].NumComponents
471 Возвращает INDEX_NONE
```

<a id="sym-471917"></a>

## ITmvMediaTranscodeJobManager::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 21 · prototype

```
UE_API ITmvMediaTranscodeJobManager * ITmvMediaTranscodeJobManager::Get()
```

[Разбор связанной реализации](symbols-0472.md#sym-471642)

Комментарий исходника

```
Returns a pointer to the global transcode job manager.
```

<a id="sym-471918"></a>

## ITmvMediaTranscodeJobManager::SafeRegisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 24 · function

```
void ITmvMediaTranscodeJobManager::SafeRegisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 24–30

```
26 Если (ITmvMediaTranscodeJobManager* Manager = Get())
28   Вызывает Manager->RegisterTranscodeJob(InTranscodeJob)
```

<a id="sym-471919"></a>

## ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 33 · function

```
void ITmvMediaTranscodeJobManager::SafeUnregisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

AST · строки 33–39

```
35 Если (ITmvMediaTranscodeJobManager* Manager = Get())
37   Вызывает Manager->UnregisterTranscodeJob(InTranscodeJob)
```

<a id="sym-471920"></a>

## ITmvMediaTranscodeJobManager::GetTranscodeJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 44 · prototype

```
void ITmvMediaTranscodeJobManager::GetTranscodeJobs(TArray<TWeakObjectPtr<UTmvMediaTranscodeJob>> & OutTranscodeJobs) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471921"></a>

## ITmvMediaTranscodeJobManager::GetTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 49 · prototype

```
UTmvMediaTranscodeJob * ITmvMediaTranscodeJobManager::GetTranscodeJob(const FGuid & InJobId) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471922"></a>

## ITmvMediaTranscodeJobManager::RegisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 54 · prototype

```
void ITmvMediaTranscodeJobManager::RegisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471923"></a>

## ITmvMediaTranscodeJobManager::UnregisterTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 59 · prototype

```
void ITmvMediaTranscodeJobManager::UnregisterTranscodeJob(UTmvMediaTranscodeJob * InTranscodeJob)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471924"></a>

## ITmvMediaTranscodeJobManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 62 · prototype

```
ITmvMediaTranscodeJobManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTranscodeJobEvent,UTmvMediaTranscodeJob *)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTranscodeJobEvent,UTmvMediaTranscodeJob *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-471925"></a>

## ITmvMediaTranscodeJobManager::GetOnTranscodeJobRemoved

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 68 · prototype

```
FOnTranscodeJobEvent & ITmvMediaTranscodeJobManager::GetOnTranscodeJobRemoved()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471926"></a>

## ITmvMediaTranscodeJobManager::~ITmvMediaTranscodeJobManager

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobManager.h, строка 71 · prototype

```
ITmvMediaTranscodeJobManager::~ITmvMediaTranscodeJobManager()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471927"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTranscodeJobStarting,UTmvMediaTranscodeJob *)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTranscodeJobStarting,UTmvMediaTranscodeJob *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-471928"></a>

## ITmvMediaTranscodeJobRunner::Get

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 40 · prototype

```
UE_API ITmvMediaTranscodeJobRunner * ITmvMediaTranscodeJobRunner::Get()
```

[Разбор связанной реализации](symbols-0472.md#sym-471656)

Комментарий исходника

```
Returns a pointer to the global transcode job runner, if the TmvMedia module is loaded.
```

<a id="sym-471929"></a>

## ITmvMediaTranscodeJobRunner::EnqueueJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 47 · prototype

```
void ITmvMediaTranscodeJobRunner::EnqueueJob(UTmvMediaTranscodeJob * InJob,const FTmvMediaTranscodeJobRunOptions & InOptions={})
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471930"></a>

## ITmvMediaTranscodeJobRunner::CancelAll

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 50 · prototype

```
void ITmvMediaTranscodeJobRunner::CancelAll()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471931"></a>

## ITmvMediaTranscodeJobRunner::CancelJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 53 · prototype

```
void ITmvMediaTranscodeJobRunner::CancelJob(const FGuid & InJobId)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471932"></a>

## ITmvMediaTranscodeJobRunner::IsJobActiveOrPending

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 56 · prototype

```
bool ITmvMediaTranscodeJobRunner::IsJobActiveOrPending(const FGuid & InJobId) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471933"></a>

## ITmvMediaTranscodeJobRunner::HasActiveOrPendingJobs

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 59 · prototype

```
bool ITmvMediaTranscodeJobRunner::HasActiveOrPendingJobs() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471934"></a>

## ITmvMediaTranscodeJobRunner::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 65 · prototype

```
ITmvMediaTranscodeJobRunner::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRunnerJobEvent,UTmvMediaTranscodeJob *)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRunnerJobEvent,UTmvMediaTranscodeJob *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-471935"></a>

## ITmvMediaTranscodeJobRunner::GetOnJobStarted

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 66 · prototype

```
FOnRunnerJobEvent & ITmvMediaTranscodeJobRunner::GetOnJobStarted()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471936"></a>

## ITmvMediaTranscodeJobRunner::GetOnJobFinished

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 73 · prototype

```
FOnRunnerJobEvent & ITmvMediaTranscodeJobRunner::GetOnJobFinished()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471937"></a>

## ITmvMediaTranscodeJobRunner::DECLARE_MULTICAST_DELEGATE

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 81 · prototype

```
ITmvMediaTranscodeJobRunner::DECLARE_MULTICAST_DELEGATE(FOnAllJobsFinished)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAllJobsFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-471938"></a>

## ITmvMediaTranscodeJobRunner::GetOnAllJobsFinished

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 82 · prototype

```
FOnAllJobsFinished & ITmvMediaTranscodeJobRunner::GetOnAllJobsFinished()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471939"></a>

## ITmvMediaTranscodeJobRunner::~ITmvMediaTranscodeJobRunner

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/ITmvMediaTranscodeJobRunner.h, строка 85 · prototype

```
ITmvMediaTranscodeJobRunner::~ITmvMediaTranscodeJobRunner()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471940"></a>

## UTmvMediaFrameConverter::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameConverter.h, строка 22 · prototype

```
UE_API void UTmvMediaFrameConverter::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

[Разбор связанной реализации](symbols-0472.md#sym-471508)

Комментарий исходника

```
Receive mips for processing.
```

<a id="sym-471941"></a>

## UTmvMediaFrameEncoder::SetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameEncoder.h, строка 30 · function

```
void UTmvMediaFrameEncoder::SetEncoderOptions(const TInstancedStruct<FTmvMediaEncoderOptions> & InOptions)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-471942"></a>

## UTmvMediaFrameEncoder::GetEncoderOptions

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameEncoder.h, строка 35 · function

```
const FTmvMediaEncoderOptions * UTmvMediaFrameEncoder::GetEncoderOptions() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-471943"></a>

## UTmvMediaFrameEncoder::RequestMipInfos

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameEncoder.h, строка 45 · function

```
bool UTmvMediaFrameEncoder::RequestMipInfos(UTmvMediaTranscodeJob * InParentJob,const FTmvMediaFrameTimeInfo & InSourceTimeInfo,const FTmvMediaFrameMipInfo & InSourceMipInfo,TArray<FTmvMediaFrameMipInfo> & OutFrameMipInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-471944"></a>

## UTmvMediaFrameEncoder::ReceiveMips

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameEncoder.h, строка 55 · function

```
void UTmvMediaFrameEncoder::ReceiveMips(UTmvMediaTranscodeJob * InParentJob,TUniquePtr<FTmvMediaFrameMips> && InMips)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-471945"></a>

## FTmvMediaFrameMips::Init

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameMips.h, строка 47 · prototype

```
UE_API bool FTmvMediaFrameMips::Init(const TSharedPtr<FImage> & InMip0,bool bInGenerateMips)
```

[Разбор связанной реализации](symbols-0472.md#sym-471509)

Комментарий исходника

```
Helper to initialize the mip buffers from the provided mip0.
@param InMip0 Image to use for mip 0. Keeps a reference to the image.
@param bInGenerateMips if true, mips will be generated from mip 0.
```

<a id="sym-471946"></a>

## UTmvMediaFrameProducer::GetVideoTrackInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameProducer.h, строка 44 · prototype

```
UE_API FTmvMediaFrameProducerTrackInfo UTmvMediaFrameProducer::GetVideoTrackInfo() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471510)

Комментарий исходника

```
Returns a copy of the current video track info.
```

<a id="sym-471947"></a>

## UTmvMediaFrameProducer::SetVideoTrackInfo

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameProducer.h, строка 47 · prototype

```
UE_API void UTmvMediaFrameProducer::SetVideoTrackInfo(const FTmvMediaFrameProducerTrackInfo & InVideoTrackInfo)
```

[Разбор связанной реализации](symbols-0472.md#sym-471511)

Комментарий исходника

```
Set the video track info.
```

<a id="sym-471948"></a>

## UTmvMediaFrameProducer::GetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameProducer.h, строка 50 · prototype

```
UE_API TOptional<FTimecode> UTmvMediaFrameProducer::GetStartTimecode() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471512)

Комментарий исходника

```
Returns the start timecode for the current media, if available.
```

<a id="sym-471949"></a>

## UTmvMediaFrameProducer::GetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameProducer.h, строка 53 · prototype

```
UE_API TOptional<FFrameRate> UTmvMediaFrameProducer::GetStartTimecodeRate() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471513)

Комментарий исходника

```
Returns the start timecode rate for the current media, if available.
```

<a id="sym-471950"></a>

## UTmvMediaFrameProducer::SetStartTimecode

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameProducer.h, строка 56 · prototype

```
UE_API void UTmvMediaFrameProducer::SetStartTimecode(const FTimecode & InStartTimecode)
```

[Разбор связанной реализации](symbols-0472.md#sym-471514)

Комментарий исходника

```
Set the start timecode for the current media.
```

<a id="sym-471951"></a>

## UTmvMediaFrameProducer::SetStartTimecodeRate

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaFrameProducer.h, строка 59 · prototype

```
UE_API void UTmvMediaFrameProducer::SetStartTimecodeRate(const FFrameRate & InStartTimecodeRate)
```

[Разбор связанной реализации](symbols-0472.md#sym-471515)

Комментарий исходника

```
Set the start timecode rate for the current media.
```

<a id="sym-471952"></a>

## ITmvMediaTranscodeNotification::~ITmvMediaTranscodeNotification

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 24 · prototype

```
ITmvMediaTranscodeNotification::~ITmvMediaTranscodeNotification()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-471953"></a>

## ITmvMediaTranscodeNotification::SetText

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 27 · prototype

```
void ITmvMediaTranscodeNotification::SetText(const FText & InText)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471954"></a>

## ITmvMediaTranscodeNotification::Close

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 30 · prototype

```
void ITmvMediaTranscodeNotification::Close(bool bInSuccess)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-471955"></a>

## FTmvMediaTranscodeJobSettings::GetInputPath

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 79 · prototype

```
UE_API FString FTmvMediaTranscodeJobSettings::GetInputPath() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471616)

Комментарий исходника

```
Returns the input url (either media source or file).
```

<a id="sym-471956"></a>

## FTmvMediaTranscodeJobSettings::GetAbsoluteInputPath

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 82 · prototype

```
UE_API FString FTmvMediaTranscodeJobSettings::GetAbsoluteInputPath() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471617)

Комментарий исходника

```
Returns the absolute file path of the media.
```

<a id="sym-471957"></a>

## FTmvMediaTranscodeJobSettings::IsInputPathSet

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 85 · prototype

```
UE_API bool FTmvMediaTranscodeJobSettings::IsInputPathSet() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471618)

Комментарий исходника

```
Returns true if the input path is set.
```

<a id="sym-471958"></a>

## FTmvMediaTranscodeJobSettings::GetInputFramerate

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 91 · prototype

```
UE_API FFrameRate FTmvMediaTranscodeJobSettings::GetInputFramerate() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471619)

Комментарий исходника

```
Returns the input frame rate setting. 
@remark will return the frame rate from the media source if specified.
```

<a id="sym-471959"></a>

## FTmvMediaTranscodeJobSettings::IsOutputPathSet

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 94 · prototype

```
UE_API bool FTmvMediaTranscodeJobSettings::IsOutputPathSet() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471620)

Комментарий исходника

```
Returns true if the output path is set.
```

<a id="sym-471960"></a>

## FTmvMediaTranscodeJobSettings::GetAbsoluteOutputPath

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 97 · prototype

```
UE_API FString FTmvMediaTranscodeJobSettings::GetAbsoluteOutputPath() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471621)

Комментарий исходника

```
Returns the absolute output directory path.
```

<a id="sym-471961"></a>

## UTmvMediaTranscodeJob::UTmvMediaTranscodeJob

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 251 · prototype

```
UE_API UTmvMediaTranscodeJob::UTmvMediaTranscodeJob()
```

[Разбор связанной реализации](symbols-0472.md#sym-471622)

<a id="sym-471962"></a>

## UTmvMediaTranscodeJob::SetId

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 254 · prototype

```
UE_API void UTmvMediaTranscodeJob::SetId(const FGuid & InId)
```

[Разбор связанной реализации](symbols-0472.md#sym-471623)

Комментарий исходника

```
Update the id of a job.
```

<a id="sym-471963"></a>

## UTmvMediaTranscodeJob::GetId

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 257 · function

```
const FGuid & UTmvMediaTranscodeJob::GetId() const
```

Границы Ctags · строки 257–260

```
259 Возвращает Id
```

<a id="sym-471964"></a>

## UTmvMediaTranscodeJob::Start

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 266 · prototype

```
UE_API bool UTmvMediaTranscodeJob::Start(double InCurrentTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471624)

Комментарий исходника

```
Start the job.
@param InCurrentTime Absolute application time
```

<a id="sym-471965"></a>

## UTmvMediaTranscodeJob::RequestStop

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 276 · prototype

```
UE_API void UTmvMediaTranscodeJob::RequestStop(double InCurrentTime,ETmvMediaTranscodeJobStopReason InReason)
```

[Разбор связанной реализации](symbols-0472.md#sym-471626)

Комментарий исходника

```
Request Stop (cancel) the job.
This will request a stop for all stages and return immediately.
The async tasks will not stop immediately. The job should keep ticking until then.

@param InCurrentTime Absolute application time
@param InReason Indicate the reason for stopping (completed, cancelled, etc)
```

<a id="sym-471966"></a>

## UTmvMediaTranscodeJob::Discard

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 284 · prototype

```
UE_API void UTmvMediaTranscodeJob::Discard(double InCurrentTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471627)

Комментарий исходника

```
When the job is done and will not be used anymore, explicitly discarding it
to remove it from the job manager.

@param InCurrentTime Absolute application time
```

<a id="sym-471967"></a>

## UTmvMediaTranscodeJob::Tick

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 287 · prototype

```
UE_API void UTmvMediaTranscodeJob::Tick(const FTmvMediaTranscodeJobTime & InTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471628)

Комментарий исходника

```
Tick called in the main thread. Performs sync tasks.
```

<a id="sym-471968"></a>

## UTmvMediaTranscodeJob::IsCompleted

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 290 · prototype

```
UE_API bool UTmvMediaTranscodeJob::IsCompleted() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471631)

Комментарий исходника

```
Determine the global status of the jobs to see if it is completed or not.
```

<a id="sym-471969"></a>

## UTmvMediaTranscodeJob::AreStagesStopped

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 293 · prototype

```
UE_API bool UTmvMediaTranscodeJob::AreStagesStopped() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471632)

Комментарий исходника

```
Returns true if all the stages are stopped.
```

<a id="sym-471970"></a>

## UTmvMediaTranscodeJob::IsRunning

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 296 · function

```
bool UTmvMediaTranscodeJob::IsRunning() const
```

Результат определяет оператор == для левого операнда JobStatus и правого операнда ETmvMediaTranscodeJobStatus::Running.

AST · строки 296–299

```
298 Возвращает JobStatus == ETmvMediaTranscodeJobStatus::Running
```

<a id="sym-471971"></a>

## UTmvMediaTranscodeJob::GetStage

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 306 · function

```
TStageClass * UTmvMediaTranscodeJob::GetStage() const
```

AST · строки 306–317

```
308 Операция — static_assert(TIsDerivedFrom<TStageClass, UTmvMediaTranscodeStage>::IsDerived, "TSubsystemClass must be derived from TBaseType");
309 Перебор — for (UTmvMediaTranscodeStage* Stage : Stages)
311   Если (Stage->GetClass()->IsChildOf(TStageClass::StaticClass()))
313     Возвращает static_cast<TStageClass*>(Stage)
316 Возвращает nullptr
```

<a id="sym-471972"></a>

## UTmvMediaTranscodeJob::AddStage

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 320 · function

```
bool UTmvMediaTranscodeJob::AddStage(UTmvMediaTranscodeStage * InStage)
```

AST · строки 320–329

```
322 Если (InStage)
325   Вызывает Stages.Add(InStage)
326   Возвращает true
328 Возвращает false
```

<a id="sym-471973"></a>

## UTmvMediaTranscodeJob::SetNotificationHandler

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 332 · function

```
void UTmvMediaTranscodeJob::SetNotificationHandler(const TSharedPtr<ITmvMediaTranscodeNotification> & InNotification)
```

Выполняет присваивание Notification из InNotification. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–335

```
334 Записывает в Notification значение InNotification
```

<a id="sym-471974"></a>

## UTmvMediaTranscodeJob::SafeReportError

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 341 · function

```
void UTmvMediaTranscodeJob::SafeReportError(UTmvMediaTranscodeJob * InJob,const FText & InErrorMessage)
```

AST · строки 341–353

```
343 Если (IsValid(InJob))
345   Объявляет — const TSharedPtr<ITmvMediaTranscodeNotification> Notification = InJob->Notification;
346   Записывает в InJob->bIsError значение true
348   Если (!InErrorMessage.IsEmpty() && Notification.IsValid())
350     Вызывает Notification->SetText(InErrorMessage)
```

<a id="sym-471975"></a>

## UTmvMediaTranscodeJob::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 356 · function

```
UTmvMediaTranscodeJob::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnTranscodeJobEvent,UTmvMediaTranscodeJob *,ETmvMediaTranscodeJobEvent,UTmvMediaTranscodeStage *)
```

Границы Ctags · строки 356–360

```
359 Возвращает TranscodeJobEventDelegate
```

<a id="sym-471976"></a>

## UTmvMediaTranscodeJob::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 363 · function

```
UTmvMediaTranscodeJob::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnTranscodeJobFinished,UTmvMediaTranscodeJob *)
```

Границы Ctags · строки 363–367

```
366 Возвращает TranscodeJobFinishedDelegate
```

<a id="sym-471977"></a>

## UTmvMediaTranscodeJob::SafeBroadcastJobEvent

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 370 · function

```
void UTmvMediaTranscodeJob::SafeBroadcastJobEvent(UTmvMediaTranscodeJob * InJob,ETmvMediaTranscodeJobEvent InEvent,UTmvMediaTranscodeStage * InStage)
```

AST · строки 370–376

```
372 Если (IsValid(InJob))
374   Вызывает InJob->TranscodeJobEventDelegate.Broadcast(InJob, InEvent, InStage)
```

<a id="sym-471978"></a>

## UTmvMediaTranscodeJob::SafeBroadcastJobFinished

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 379 · function

```
void UTmvMediaTranscodeJob::SafeBroadcastJobFinished(UTmvMediaTranscodeJob * InJob)
```

AST · строки 379–385

```
381 Если (IsValid(InJob))
383   Вызывает InJob->TranscodeJobFinishedDelegate.Broadcast(InJob)
```

<a id="sym-471979"></a>

## UTmvMediaTranscodeJob::SafeUpdateProgress

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 388 · function

```
void UTmvMediaTranscodeJob::SafeUpdateProgress(UTmvMediaTranscodeJob * InJob,int32 InCurrentFrame,int32 InTotalFrames)
```

AST · строки 388–394

```
390 Если (IsValid(InJob))
392   Вызывает InJob->UpdateProgress(InCurrentFrame, InTotalFrames)
```

<a id="sym-471980"></a>

## UTmvMediaTranscodeJob::UpdateProgress

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 397 · prototype

```
UE_API void UTmvMediaTranscodeJob::UpdateProgress(int32 InCurrentFrame,int32 InTotalFrames)
```

[Разбор связанной реализации](symbols-0472.md#sym-471629)

Комментарий исходника

```
Update job progress stats.
```

<a id="sym-471981"></a>

## UTmvMediaTranscodeJob::GetJobStats

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 400 · prototype

```
UE_API FTmvMediaTranscodingJobStats UTmvMediaTranscodeJob::GetJobStats() const
```

[Разбор связанной реализации](symbols-0472.md#sym-471630)

Комментарий исходника

```
Returns a copy of job stats (thread safe).
```

<a id="sym-471982"></a>

## UTmvMediaTranscodeJob::BeginDestroy

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 403 · prototype

```
UE_API void UTmvMediaTranscodeJob::BeginDestroy()
```

[Разбор связанной реализации](symbols-0472.md#sym-471633)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-471983"></a>

## UTmvMediaTranscodeJob::OnStopped

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJob.h, строка 408 · prototype

```
void UTmvMediaTranscodeJob::OnStopped(double InCurrentTime)
```

[Разбор связанной реализации](symbols-0472.md#sym-471625)

Комментарий исходника

```
Called when the job stopped (all stages have stopped).
```

<a id="sym-471984"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTranscodeJobBuilt,UTmvMediaTranscodeJob *)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTranscodeJobBuilt,UTmvMediaTranscodeJob *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-471985"></a>

## FTmvMediaTranscodeJobBuilder::FTmvMediaTranscodeJobBuilder

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 63 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder::FTmvMediaTranscodeJobBuilder(const FTmvMediaTranscodeListItem & InJobItem)
```

[Разбор связанной реализации](symbols-0472.md#sym-471634)

Комментарий исходника

```
Construct a builder for the given job item. The item must outlive Build().
```

<a id="sym-471986"></a>

## FTmvMediaTranscodeJobBuilder::FTmvMediaTranscodeJobBuilder

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 66 · prototype

```
FTmvMediaTranscodeJobBuilder::FTmvMediaTranscodeJobBuilder(FTmvMediaTranscodeListItem &&)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-471987"></a>

## FTmvMediaTranscodeJobBuilder::WithOuter

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 69 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithOuter(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0472.md#sym-471635)

Комментарий исходника

```
Outer for the created job. Defaults to the transient package when not set.
```

<a id="sym-471988"></a>

## FTmvMediaTranscodeJobBuilder::WithFrameProducerClass

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 72 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithFrameProducerClass(TSubclassOf<UTmvMediaFrameProducer> InClass)
```

[Разбор связанной реализации](symbols-0472.md#sym-471636)

Комментарий исходника

```
Override the frame producer class.
```

<a id="sym-471989"></a>

## FTmvMediaTranscodeJobBuilder::WithFrameConverterClass

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 75 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithFrameConverterClass(TSubclassOf<UTmvMediaFrameConverter> InClass)
```

[Разбор связанной реализации](symbols-0472.md#sym-471637)

Комментарий исходника

```
Override the frame converter class.
```

<a id="sym-471990"></a>

## FTmvMediaTranscodeJobBuilder::WithFrameEncoderClass

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 78 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithFrameEncoderClass(TSubclassOf<UTmvMediaFrameEncoder> InClass)
```

[Разбор связанной реализации](symbols-0472.md#sym-471638)

Комментарий исходника

```
Override the frame encoder class.
```

<a id="sym-471991"></a>

## FTmvMediaTranscodeJobBuilder::WithMuxerClass

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 81 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::WithMuxerClass(TSubclassOf<UTmvMediaTranscodeMuxer> InClass)
```

[Разбор связанной реализации](symbols-0472.md#sym-471639)

Комментарий исходника

```
Override the muxer class.
```

<a id="sym-471992"></a>

## FTmvMediaTranscodeJobBuilder::OnPostBuild

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 84 · prototype

```
UE_API FTmvMediaTranscodeJobBuilder & FTmvMediaTranscodeJobBuilder::OnPostBuild(FOnTranscodeJobBuilt InDelegate)
```

[Разбор связанной реализации](symbols-0472.md#sym-471640)

Комментарий исходника

```
Register a hook invoked on the assembled job before Build returns.
```

<a id="sym-471993"></a>

## FTmvMediaTranscodeJobBuilder::Build

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeJobBuilder.h, строка 91 · prototype

```
UE_API UTmvMediaTranscodeJob * FTmvMediaTranscodeJobBuilder::Build(FTmvMediaMessageContext * OutMessageContext=nullptr) const
```

[Разбор связанной реализации](symbols-0472.md#sym-471641)

Комментарий исходника

```
Instantiate the job and return it. Does not call Start.
@param OutMessageContext Optional message context to accumulate build errors.
@return Instantiated job or null if there is a build error.
```

<a id="sym-471994"></a>

## UTmvMediaTranscodeList::GetNumItems

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 79 · function

```
int32 UTmvMediaTranscodeList::GetNumItems() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Items.Num()
```

<a id="sym-471995"></a>

## UTmvMediaTranscodeList::IsValidItemIndex

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 85 · function

```
bool UTmvMediaTranscodeList::IsValidItemIndex(int32 InItemIndex) const
```

Возвращает результат Items.IsValidIndex с аргументами InItemIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Items.IsValidIndex(InItemIndex)
```

<a id="sym-471996"></a>

## UTmvMediaTranscodeList::GetItem

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 91 · function

```
const FTmvMediaTranscodeListItem & UTmvMediaTranscodeList::GetItem(int32 InItemIndex) const
```

Границы Ctags · строки 91–94

```
93 Возвращает Items.IsValidIndex(InItemIndex) ? Items[InItemIndex] : InvalidItem
```

<a id="sym-471997"></a>

## UTmvMediaTranscodeList::GetItemMutable

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 97 · function

```
FTmvMediaTranscodeListItem * UTmvMediaTranscodeList::GetItemMutable(int32 InItemIndex)
```

AST · строки 97–100

```
99 Возвращает Items.IsValidIndex(InItemIndex) ? &Items[InItemIndex] : nullptr
```

<a id="sym-471998"></a>

## UTmvMediaTranscodeList::InsertItemAt

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 107 · prototype

```
UE_API void UTmvMediaTranscodeList::InsertItemAt(int32 InItemIndex,const FTmvMediaTranscodeListItem * InItem=nullptr)
```

[Разбор связанной реализации](symbols-0472.md#sym-471690)

Комментарий исходника

```
Insert a new item or duplicate provided one at the given index in the list.
@param InItemIndex Index in the list where to insert the new item.
@param InItem Item to be duplicated if provided.
```

<a id="sym-471999"></a>

## UTmvMediaTranscodeList::RemoveItemAt

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 110 · prototype

```
UE_API bool UTmvMediaTranscodeList::RemoveItemAt(int32 InItemIndex)
```

[Разбор связанной реализации](symbols-0472.md#sym-471691)

Комментарий исходника

```
Remove item at the given index.
```

<a id="sym-472000"></a>

## UTmvMediaTranscodeList::RemoveItems

Plugins/Media/TmvMedia/Source/TmvMedia/Public/Transcoder/TmvMediaTranscodeList.h, строка 113 · prototype

```
UE_API void UTmvMediaTranscodeList::RemoveItems(TConstArrayView<int32> InItemIndices)
```

[Разбор связанной реализации](symbols-0472.md#sym-471692)

Комментарий исходника

```
Remove items at given indices.
```

