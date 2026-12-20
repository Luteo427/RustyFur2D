# Записи 1355001–1356000

[По модулям](README.md) · [Предыдущий том](symbols-1355.md) · [Следующий том](symbols-1357.md)

<a id="sym-1355001"></a>

## FRenderAssetStreamingManager::FRenderAssetStreamingManager::__anon1f9cc4070302

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 233 · function

```
FRenderAssetStreamingManager::FRenderAssetStreamingManager::__anon1f9cc4070302(const FString& FileName)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Вызывает MarkMountedStateDirty(MakeIoFilenameHash(FileName))
```

<a id="sym-1355002"></a>

## FRenderAssetStreamingManager::~FRenderAssetStreamingManager

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 240 · function

```
FRenderAssetStreamingManager::~FRenderAssetStreamingManager()
```

AST с фрагментами · строки 240–254

```
242 Вызывает AsyncWork->EnsureCompletion()
243 Операция — delete AsyncWork
245 Вызывает RenderAssetInstanceAsyncWork->EnsureCompletion()
247 Вызывает FCoreDelegates::GetOnPakFileMounted2().Remove(OnPakFileMounted2Handle)
248 Вызывает FCoreDelegates::NewFileAddedDelegate.Remove(NewFileAddedDelegateHandle)
249 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
252 Вызывает DisplayedStats.Reset()
253 Вызывает STAT(DisplayedStats.Apply();)
```

<a id="sym-1355003"></a>

## FRenderAssetStreamingManager::GetStreamingRenderAssetsAsyncSafe

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 256 · function

```
TArray<FStreamingRenderAsset> & FRenderAssetStreamingManager::GetStreamingRenderAssetsAsyncSafe()
```

Границы Ctags · строки 256–266

```
258 Если (StreamingRenderAssetsSyncEvent.IsValid() && StreamingRenderAssetsSyncEvent->IsAwaitable() )
262   Вызывает StreamingRenderAssetsSyncEvent->Wait(ENamedThreads::GameThread)
265 Возвращает AsyncUnsafeStreamingRenderAssets
```

<a id="sym-1355004"></a>

## FRenderAssetStreamingManager::OnPreGarbageCollect

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 268 · function

```
void FRenderAssetStreamingManager::OnPreGarbageCollect()
```

AST · строки 268–316

```
270 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderAssetStreamingManager::OnPreGarbageCollect)
272 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
274 Если (StreamingRenderAssetsSyncEvent.IsValid())
276   Вызывает StreamingRenderAssetsSyncEvent->Wait(ENamedThreads::GameThread)
279 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRenderAssetStreamingManager_OnPreGarbageCollect)
281 Если (CVarFlushDeferredMipLevelChangeCallbacksBeforeGC.GetValueOnGameThread() != 0)
283   Вызывает TickDeferredMipLevelChangeCallbacks()
286 Если (FSimpleStreamableAssetManager::IsEnabled())
288   Завершает вызов без значения
291 Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
294 Вызывает check(!LevelRenderAssetManagersLock)
295 Цикл — for (int32 Index = 0; Index < LevelRenderAssetManagers.Num(); ++Index)
297   Если (LevelRenderAssetManagers[Index] == nullptr)
299     Переходит к следующей итерации — continue;
302   Объявляет — FLevelRenderAssetManager& LevelManager = *LevelRenderAssetManagers[Index];
303   Если (!IsValid(LevelManager.GetLevel()))
305     Вызывает LevelManager.Remove(&RemovedRenderAssets)
308     Операция — delete LevelRenderAssetManagers[Index]
309     Записывает в LevelRenderAssetManagers[Index] значение nullptr
313 Вызывает DynamicComponentManager.OnPreGarbageCollect(RemovedRenderAssets)
315 Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
```

<a id="sym-1355005"></a>

## FRenderAssetStreamingManager::MarkMountedStateDirty

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 318 · function

```
void FRenderAssetStreamingManager::MarkMountedStateDirty(FIoFilenameHash FilenameHash)
```

AST · строки 318–329

```
320 Если (!bRecacheAllFiles && FilenameHash != INVALID_IO_FILENAME_HASH)
322   Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
323   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
324   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
325   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
326   Объявляет — FScopeLock ScopeLock(&MountedStateDirtyFilesCS);
327   Вызывает MountedStateDirtyFiles.Emplace(FilenameHash)
```

<a id="sym-1355006"></a>

## FRenderAssetStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 334 · function

```
void FRenderAssetStreamingManager::CancelForcedResources()
```

AST · строки 334–364

```
336 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
338 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
341 Цикл — for ( int32 Idx=0; Idx < StreamingRenderAssets.Num(); ++Idx )
343   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[ Idx ];
346   Если (StreamingRenderAsset.RenderAsset)
349     Объявляет — float TimeLeft = (float)(StreamingRenderAsset.RenderAsset->ForceMipLevelsToBeResidentTimestamp - FApp::GetCurrentTime());
350     Если ( TimeLeft >= 0.0f )
352       Вызывает StreamingRenderAsset.RenderAsset->SetForceMipLevelsToBeResident( -1.0f )
353       Записывает в StreamingRenderAsset.InstanceRemovedTimestamp значение -FLT_MAX
354       Вызывает StreamingRenderAsset.RenderAsset->InvalidateLastRenderTimeForStreaming()
355       Ветка препроцессора — #if STREAMING_LOG_CANCELFORCED
356         Вызывает UE_LOGF(LogContentStreaming, Log, "Canceling forced texture: %ls (had %.1f seconds left)", *StreamingRenderAsset.Texture->GetFullName(), TimeLeft )
363 Записывает в ProcessingStage значение 0
```

<a id="sym-1355007"></a>

## FRenderAssetStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 369 · function

```
void FRenderAssetStreamingManager::NotifyLevelChange()
```

AST · строки 369–371

```
370 Пустое тело функции.
```

<a id="sym-1355008"></a>

## FRenderAssetStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 374 · function

```
void FRenderAssetStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 374–377

```
375 Пустое тело функции.
```

<a id="sym-1355009"></a>

## FRenderAssetStreamingManager::StreamOutRenderAssetData

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 384 · function

```
bool FRenderAssetStreamingManager::StreamOutRenderAssetData(int64 RequiredMemorySize)
```

AST · строки 384–455

```
386 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
387 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
388 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
389 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
390 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
392 Объявляет — const int64 MaxTempMemoryAllowed = static_cast<int64>(Settings.MaxTempMemoryAllowed) * 1024 * 1024;
393 Объявляет — const bool CachedPauseTextureStreaming = bPauseRenderAssetStreaming;
394 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
397 Записывает в bPauseRenderAssetStreaming значение true
398 Вызывает SyncStates(true)
401 Объявляет — TArray<int32> PrioritizedRenderAssets;
402 Вызывает PrioritizedRenderAssets.Empty(StreamingRenderAssets.Num())
403 Цикл — for (int32 Idx = 0; Idx < StreamingRenderAssets.Num(); ++Idx)
405   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[Idx];
407   Если (StreamingRenderAsset.IsMaxResolutionAffectedByGlobalBias() && (!Settings.bFullyLoadMeshes || !StreamingRenderAsset.IsMesh()))
409     Вызывает PrioritizedRenderAssets.Add(Idx)
412 Вызывает PrioritizedRenderAssets.Sort(FCompareRenderAssetByRetentionPriority(StreamingRenderAssets))
414 Объявляет — int64 TempMemoryUsed = 0;
415 Объявляет — int64 MemoryDropped = 0;
418 Цикл — for (int32 PriorityIndex = PrioritizedRenderAssets.Num() - 1; PriorityIndex >= 0 && MemoryDropped < RequiredMemorySize; --PriorityIndex)
420   Объявляет — int32 RenderAssetIndex = PrioritizedRenderAssets[PriorityIndex];
421   Если (!StreamingRenderAssets.IsValidIndex(RenderAssetIndex))
421     Переходит к следующей итерации — continue;
423   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[RenderAssetIndex];
424   Если (!StreamingRenderAsset.RenderAsset)
424     Переходит к следующей итерации — continue;
426   Объявляет — const int32 MinimalSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.MinAllowedMips);
427   Объявляет — const int32 CurrentSize = StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips);
431   Если (StreamOutProtected(StreamingRenderAsset.RenderAsset, StreamingRenderAsset.MinAllowedMips))
433     Обновляет MemoryDropped операцией += с CurrentSize - MinimalSize
434     Обновляет TempMemoryUsed операцией += с MinimalSize
436     Вызывает StreamingRenderAsset.UpdateStreamingStatus()
438     Если (TempMemoryUsed >= MaxTempMemoryAllowed)
441       Вызывает ENQUEUE_RENDER_COMMAND(FlushResourceCommand)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); })
446       Вызывает FlushRenderingCommands()
447       Записывает в TempMemoryUsed значение 0
452 Записывает в bPauseRenderAssetStreaming значение CachedPauseTextureStreaming
453 Вызывает UE_LOGF(LogContentStreaming, Log, "Streaming out texture memory! Saved %.2f MB.", float(MemoryDropped)/1024.0f/1024.0f)
454 Возвращает true
```

<a id="sym-1355010"></a>

## FRenderAssetStreamingManager::StreamOutRenderAssetData::__anon1f9cc4070402

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 443 · function

```
FRenderAssetStreamingManager::StreamOutRenderAssetData::__anon1f9cc4070402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — []
444 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1355011"></a>

## FRenderAssetStreamingManager::GetPoolSize

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 457 · function

```
int64 FRenderAssetStreamingManager::GetPoolSize() const
```

AST · строки 457–460

```
459 Возвращает GTexturePoolSize
```

<a id="sym-1355012"></a>

## FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 462 · function

```
bool FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(int32 NumElementsToProcess,int32 & OutParallelForMinBatchSize)
```

AST · строки 462–474

```
464 Ветка препроцессора — #if !WITH_EDITOR
465   Объявляет — static int32 MinNumElementsToProcess = 8;
466   Объявляет — bool bIsAllowed = UE::Private::RenderAssetStreamingManager::bAllowParallelForDuringIncrementalUpdate && FApp::ShouldUseThreadingForPerformance() && (NumElementsToProcess >= MinNumElementsToProcess);
467   Записывает в OutParallelForMinBatchSize значение (bIsAllowed && (UE::Private::RenderAssetStreamingManager::GWorkerCountForParallelForDuringIncrementalUpdate > 0) && (NumElementsToProcess > UE::Private::RenderAssetStreamingManager::GWorkerCountForParallelForDuringIncrementalUpdate)) ? FMath::DivideAndRoundUp(NumElementsToProcess, UE::Private::RenderAssetStreamingManager::GWorkerCountForParallelForDuringIncrementalUpdate) : 1
468   Возвращает bIsAllowed
469   Ветка препроцессора — #else
471     Записывает в OutParallelForMinBatchSize значение 1
472     Возвращает false
```

<a id="sym-1355013"></a>

## FRenderAssetStreamingManager::IncrementalUpdate

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 476 · function

```
void FRenderAssetStreamingManager::IncrementalUpdate(float Percentage,bool bUpdateDynamicComponents)
```

AST · строки 476–515

```
478 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderAssetStreamingManager::IncrementalUpdate)
479 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRenderAssetStreamingManager_IncrementalUpdate)
481 Если (FSimpleStreamableAssetManager::IsEnabled())
483   Вызывает FSimpleStreamableAssetManager::ProcessFallbackRegistrations_GameThread()
484   Завершает вызов без значения
487 Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
489 Объявляет — int64 NumStepsLeftForIncrementalBuild = CVarStreamingNumStaticComponentsProcessedPerFrame.GetValueOnGameThread();
490 Если (NumStepsLeftForIncrementalBuild <= 0)
492   Записывает в NumStepsLeftForIncrementalBuild значение MAX_int64
497 Объявляет — FScopedLevelRenderAssetManagersLock ScopedLevelRenderAssetManagersLock(this);
499 Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
501   Если (LevelManager != nullptr)
503     Вызывает LevelManager->IncrementalUpdate(DynamicComponentManager, RemovedRenderAssets, NumStepsLeftForIncrementalBuild, Percentage, bUseDynamicStreaming)
509 Если (bUpdateDynamicComponents && bUseDynamicStreaming)
511   Вызывает DynamicComponentManager.IncrementalUpdate(RemovedRenderAssets, Percentage)
514 Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
```

<a id="sym-1355014"></a>

## FRenderAssetStreamingManager::TickFastResponseAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 517 · function

```
void FRenderAssetStreamingManager::TickFastResponseAssets()
```

AST · строки 517–573

```
519 Если (!CVarStreamingAllowFastForceResident.GetValueOnGameThread())
521   Завершает вызов без значения
524 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
526 Цикл — for (TSet<UStreamableRenderAsset*>::TIterator It(FastResponseRenderAssets); It; ++It)
528   Объявляет — UStreamableRenderAsset* RenderAsset = *It;
530   Если (!RenderAsset || !RenderAsset->bIgnoreStreamingMipBias || (!RenderAsset->bForceMiplevelsToBeResident && RenderAsset->ForceMipLevelsToBeResidentTimestamp < FApp::GetCurrentTime()))
535     Вызывает It.RemoveCurrent()
536     Переходит к следующей итерации — continue;
539   Если (RenderAsset->GetLastRenderTimeForStreaming() < LastWorldUpdateTime_MipCalcTask)
542     Переходит к следующей итерации — continue;
545   Объявляет — const int32 StreamingIdx = RenderAsset->StreamingIndex;
546   Объявляет — FStreamingRenderAsset& Asset = StreamingRenderAssets[StreamingIdx];
548   Вызывает check(RenderAsset == Asset.RenderAsset)
550   Вызывает Asset.UpdateStreamingStatus()
552   Если (Asset.ResidentMips == Asset.RequestedMips && Asset.ResidentMips < Asset.MaxAllowedMips)
554     Вызывает RenderAsset->StreamIn(Asset.MaxAllowedMips, true)
555     Записывает в RenderAsset->bHasStreamingUpdatePending значение true
556     Вызывает Asset.SetFlag(FStreamingRenderAssetFlags::HasUpdatePending, true)
557     Вызывает VisibleFastResponseRenderAssetIndices.Add(StreamingIdx)
559     Цикл — for (int32 Idx = 0; Idx < PendingMipCopyRequests.Num(); ++Idx)
561       Объявляет — FPendingMipCopyRequest& PendingRequest = PendingMipCopyRequests[Idx];
563       Если (PendingRequest.RenderAsset == RenderAsset)
565         Записывает в PendingRequest.RenderAsset значение nullptr
569     Вызывает Asset.UpdateStreamingStatus()
570     Вызывает TrackRenderAssetEvent(&Asset, RenderAsset, true, this)
```

<a id="sym-1355015"></a>

## FRenderAssetStreamingManager::ProcessRemovedRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 575 · function

```
void FRenderAssetStreamingManager::ProcessRemovedRenderAssets()
```

AST · строки 575–602

```
577 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
579 Перебор — for (int32 AssetIndex : RemovedRenderAssetIndices)
583   Цикл с условием — while (StreamingRenderAssets.IsValidIndex(AssetIndex) && !StreamingRenderAssets[AssetIndex].RenderAsset)
585     Вызывает StreamingRenderAssets.RemoveAtSwap(AssetIndex, EAllowShrinking::No)
588   Если (StreamingRenderAssets.IsValidIndex(AssetIndex))
591     Объявляет — int32& StreamingIdx = StreamingRenderAssets[AssetIndex].RenderAsset->StreamingIndex;
593     Если (VisibleFastResponseRenderAssetIndices.Remove(StreamingIdx))
595       Вызывает VisibleFastResponseRenderAssetIndices.Add(AssetIndex)
598     Записывает в StreamingIdx значение AssetIndex
601 Вызывает RemovedRenderAssetIndices.Empty()
```

<a id="sym-1355016"></a>

## FRenderAssetStreamingManager::ProcessAddedRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 604 · function

```
void FRenderAssetStreamingManager::ProcessAddedRenderAssets()
```

AST · строки 604–621

```
607 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
608 Вызывает StreamingRenderAssets.Reserve(StreamingRenderAssets.Num() + PendingStreamingRenderAssets.Num())
610 Перебор — for (UStreamableRenderAsset* Asset : PendingStreamingRenderAssets)
613   Если (Asset)
615     Записывает в Asset->StreamingIndex значение StreamingRenderAssets.Num()
616     Объявляет — TConstArrayView<int32> NumStreamedMips = GetNumStreamedMipsArray(Asset->GetRenderAssetType());
617     Операция — new (StreamingRenderAssets) FStreamingRenderAsset(Asset, NumStreamedMips, Settings)
620 Вызывает PendingStreamingRenderAssets.Reset()
```

<a id="sym-1355017"></a>

## FRenderAssetStreamingManager::ConditionalUpdateStaticData

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 623 · function

```
void FRenderAssetStreamingManager::ConditionalUpdateStaticData()
```

AST с фрагментами · строки 623–697

```
625 Объявляет — static float PreviousLightmapStreamingFactor = GLightmapStreamingFactor;
626 Объявляет — static float PreviousShadowmapStreamingFactor = GShadowmapStreamingFactor;
627 Объявляет — static FRenderAssetStreamingSettings PreviousSettings = Settings;
629 Если (PreviousLightmapStreamingFactor != GLightmapStreamingFactor || PreviousShadowmapStreamingFactor != GShadowmapStreamingFactor || PreviousSettings != Settings)
633   Вызывает STAT(GatheredStats.SetupAsyncTaskCycles += FPlatformTime::Cycles();)
635   Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : AsyncUnsafeStreamingRenderAssets)
637     Вызывает StreamingRenderAsset.UpdateStaticData(Settings)
642     Если (PreviousSettings.MaterialQualityLevel != Settings.MaterialQualityLevel)
644       Записывает в StreamingRenderAsset.InstanceRemovedTimestamp значение FApp::GetCurrentTime()
647   Вызывает STAT(GatheredStats.SetupAsyncTaskCycles -= (int32)FPlatformTime::Cycles();)
649   Ветка препроцессора — #if !UE_BUILD_SHIPPING
651     Объявляет — const bool bDebugSettingsChanged = PreviousSettings.bUseMaterialData != Settings.bUseMaterialData || PreviousSettings.bUseNewMetrics != Settings.bUseNewMetrics || PreviousSettings.bUsePerTextureBias != Settings.bUsePerTextureBias || PreviousSettings.MaxTextureUVDensity != Settings.MaxTextureUVDensity;
656     Ветка препроцессора — #else
657       Объявляет — const bool bDebugSettingsChanged = false;
661   Если (!FSimpleStreamableAssetManager::IsEnabled() && (bDebugSettingsChanged || PreviousSettings.MaterialQualityLevel != Settings.MaterialQualityLevel))
664     Объявляет — TArray<ULevel*, TInlineAllocator<32> > Levels;
667     Вызывает check(!LevelRenderAssetManagersLock)
668     Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
670       Если (LevelManager!=nullptr)
672         Вызывает Levels.Push(LevelManager->GetLevel())
673         Вызывает LevelManager->Remove(nullptr)
674         Операция — delete LevelManager
677     Вызывает LevelRenderAssetManagers.Empty()
679     Перебор — for (ULevel* Level : Levels)
681       Вызывает AddLevel(Level)
685     Вызывает DynamicComponentManager.ForEachReferencedComponent( [this](const IPrimitiveComponent* PrimitiveComponent) { NotifyPrimitiveUpdated_Concurrent(PrimitiveComponent); })
693   Записывает в PreviousLightmapStreamingFactor значение GLightmapStreamingFactor
694   Записывает в PreviousShadowmapStreamingFactor значение GShadowmapStreamingFactor
695   Записывает в PreviousSettings значение Settings
```

<a id="sym-1355018"></a>

## FRenderAssetStreamingManager::ConditionalUpdateStaticData::__anon1f9cc4070502

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 687 · function

```
FRenderAssetStreamingManager::ConditionalUpdateStaticData::__anon1f9cc4070502(const IPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [this]
688 Вызывает NotifyPrimitiveUpdated_Concurrent(PrimitiveComponent)
```

<a id="sym-1355019"></a>

## FRenderAssetStreamingManager::ProcessLevelsToReferenceToStreamedTextures

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 699 · function

```
void FRenderAssetStreamingManager::ProcessLevelsToReferenceToStreamedTextures()
```

AST · строки 699–753

```
701 Если (FSimpleStreamableAssetManager::IsEnabled())
703   Завершает вызов без значения
707 Цикл — for (int32 LevelIndex = 0; LevelIndex < LevelRenderAssetManagers.Num(); ++LevelIndex)
709   Если (LevelRenderAssetManagers[LevelIndex] == nullptr)
711     Переходит к следующей итерации — continue;
714   Объявляет — FLevelRenderAssetManager& LevelRenderAssetManager = *LevelRenderAssetManagers[LevelIndex];
715   Если (LevelRenderAssetManager.HasBeenReferencedToStreamedTextures())
717     Переходит к следующей итерации — continue;
720   Объявляет — const FRenderAssetInstanceView* View = LevelRenderAssetManager.GetRawAsyncView();
721   Если (View == nullptr)
723     Переходит к следующей итерации — continue;
726   Вызывает LevelRenderAssetManager.SetReferencedToStreamedTextures()
728   Объявляет — FRenderAssetInstanceView::FRenderAssetIterator RenderAssetIterator = LevelRenderAssetManager.GetRawAsyncView()->GetRenderAssetIterator();
730   Цикл — for (; RenderAssetIterator; ++RenderAssetIterator)
732     Объявляет — const UStreamableRenderAsset* RenderAsset = *RenderAssetIterator;
733     Если (RenderAsset == nullptr || !ReferencedRenderAssets.Contains(RenderAsset) || !AsyncUnsafeStreamingRenderAssets.IsValidIndex(RenderAsset->StreamingIndex))
735       Переходит к следующей итерации — continue;
738     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = AsyncUnsafeStreamingRenderAssets[RenderAsset->StreamingIndex];
740     Вызывает check(StreamingRenderAsset.RenderAsset == RenderAsset)
742     Объявляет — TBitArray<>& LevelIndexUsage = StreamingRenderAsset.LevelIndexUsage;
744     Если (LevelIndex >= (int)(LevelIndexUsage.Num()))
746       Объявляет — uint32 NumBits = LevelIndex + 1 - LevelIndexUsage.Num();
747       Вызывает LevelIndexUsage.Add(false, NumBits)
750     Записывает в LevelIndexUsage[LevelIndex] значение true
```

<a id="sym-1355020"></a>

## FRenderAssetStreamingManager::UpdatePendingStates

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 755 · function

```
void FRenderAssetStreamingManager::UpdatePendingStates(bool bUpdateDynamicComponents)
```

AST · строки 755–781

```
757 Вызывает CheckUserSettings()
759 Вызывает ProcessRemovedRenderAssets()
760 Вызывает ProcessAddedRenderAssets()
762 Вызывает Settings.Update()
763 Вызывает ConditionalUpdateStaticData()
768 Вызывает IncrementalUpdate(1.f, bUpdateDynamicComponents)
770 Если (FSimpleStreamableAssetManager::IsEnabled())
772   Завершает вызов без значения
775 Если (bUpdateDynamicComponents)
777   Вызывает DynamicComponentManager.PrepareAsyncView()
780 Вызывает ProcessLevelsToReferenceToStreamedTextures()
```

<a id="sym-1355021"></a>

## FRenderAssetStreamingManager::PrepareAsyncTask

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 786 · function

```
void FRenderAssetStreamingManager::PrepareAsyncTask(bool bProcessEverything)
```

AST · строки 786–809

```
788 Объявляет — FRenderAssetStreamingMipCalcTask& AsyncTask = AsyncWork->GetTask();
789 Объявляет — FTextureMemoryStats Stats;
790 Вызывает RHIGetTextureMemoryStats(Stats)
796 Если (Stats.IsUsingLimitedPoolSize() && !bProcessEverything && !Settings.bFullyLoadUsedTextures)
798   Объявляет — const int64 TempMemoryBudget = static_cast<int64>(Settings.MaxTempMemoryAllowed) * 1024 * 1024;
799   Вызывает AsyncTask.Reset(Stats.TotalGraphicsMemory, Stats.StreamingMemorySize, Stats.TexturePoolSize, TempMemoryBudget, MemoryMargin)
801 Иначе
804   Вызывает AsyncTask.Reset(0, Stats.StreamingMemorySize, MAX_int64, MAX_int64 / 2, 0)
806 Вызывает AsyncTask.StreamingData.Init(CurrentViewInfos, LastWorldUpdateTime, LevelRenderAssetManagers, DynamicComponentManager)
808 Записывает в LastWorldUpdateTime_MipCalcTask значение LastWorldUpdateTime
```

<a id="sym-1355022"></a>

## FRenderAssetStreamingManager::BoostTextures

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 815 · function

```
void FRenderAssetStreamingManager::BoostTextures(AActor * Actor,float BoostFactor)
```

AST · строки 815–842

```
817 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
819 Если ( Actor )
821   Объявляет — TArray<UTexture*> Textures;
822   Вызывает Textures.Empty( 32 )
824   Перебор — for (UActorComponent* Component : Actor->GetComponents())
826     Объявляет — UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(Component);
827     Если (Primitive && Primitive->IsRegistered())
829       Вызывает Textures.Reset()
830       Вызывает Primitive->GetUsedTextures( Textures, EMaterialQualityLevel::Num )
831       Перебор — for ( UTexture* Texture : Textures )
833         Объявляет — FStreamingRenderAsset* StreamingTexture = GetStreamingRenderAsset(Texture);
834         Если ( StreamingTexture )
836           Записывает в StreamingTexture->DynamicBoostFactor значение FMath::Max( StreamingTexture->DynamicBoostFactor, BoostFactor )
```

<a id="sym-1355023"></a>

## FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::FScopedLevelRenderAssetManagersLock

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 844 · function

```
FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::FScopedLevelRenderAssetManagersLock(FRenderAssetStreamingManager * InStreamingManager)
```

Границы Ctags · строки 844–849

```
847 Вызывает check(!StreamingManager->LevelRenderAssetManagersLock)
848 Записывает в StreamingManager->LevelRenderAssetManagersLock значение this
```

<a id="sym-1355024"></a>

## FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::~FScopedLevelRenderAssetManagersLock

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 851 · function

```
FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::~FScopedLevelRenderAssetManagersLock()
```

Границы Ctags · строки 851–855

```
853 Вызывает StreamingManager->ProcessPendingLevelManagers()
854 Записывает в StreamingManager->LevelRenderAssetManagersLock значение nullptr
```

<a id="sym-1355025"></a>

## FRenderAssetStreamingManager::ProcessPendingLevelManagers

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 857 · function

```
void FRenderAssetStreamingManager::ProcessPendingLevelManagers()
```

AST · строки 857–872

```
859 Вызывает check(LevelRenderAssetManagersLock)
861 Вызывает LevelRenderAssetManagers.Append(LevelRenderAssetManagersLock->PendingAddLevelManagers)
863 Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
865 Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagersLock->PendingRemoveLevelManagers)
867   Вызывает LevelManager->Remove(&RemovedRenderAssets)
869   Операция — delete LevelManager
871 Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
```

<a id="sym-1355026"></a>

## FRenderAssetStreamingManager::AddLevel

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 875 · function

```
void FRenderAssetStreamingManager::AddLevel(ULevel * Level)
```

AST · строки 875–940

```
877 Если (FSimpleStreamableAssetManager::IsEnabled())
879   Завершает вызов без значения
882 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
883 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
884 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
885 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
886 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
888 Вызывает check(Level)
890 Если (GIsEditor)
894   Вызывает RemoveLevel(Level)
896 Иначе
899   Перебор — for (const FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
901     Если (LevelManager!=nullptr && LevelManager->GetLevel() == Level)
904       Завершает вызов без значения
908   Если (LevelRenderAssetManagersLock)
910     Перебор — for (const FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagersLock->PendingAddLevelManagers)
912       Вызывает check(LevelManager)
913       Если (LevelManager->GetLevel() == Level)
916         Завершает вызов без значения
923 Вызывает RenderAssetInstanceAsyncWork->EnsureCompletion()
924 Объявляет — FLevelRenderAssetManager* LevelRenderAssetManager = new FLevelRenderAssetManager(Level, RenderAssetInstanceAsyncWork->GetTask());
926 Объявляет — uint32 LevelIndex = LevelRenderAssetManagers.FindLastByPredicate([](FLevelRenderAssetManager* Ptr) { return (Ptr == nullptr); });
927 Если (LevelIndex != INDEX_NONE)
929   Записывает в LevelRenderAssetManagers[LevelIndex] значение LevelRenderAssetManager
931 Иначе
931   Если (LevelRenderAssetManagersLock)
934     Вызывает LevelRenderAssetManagersLock->PendingAddLevelManagers.Add(LevelRenderAssetManager)
936   Иначе
938     Вызывает LevelRenderAssetManagers.Add(LevelRenderAssetManager)
```

<a id="sym-1355027"></a>

## FRenderAssetStreamingManager::AddLevel::__anon1f9cc4070602

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 926 · function

```
FRenderAssetStreamingManager::AddLevel::__anon1f9cc4070602(FLevelRenderAssetManager* Ptr)
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — []
926 Возвращает (Ptr == nullptr)
```

<a id="sym-1355028"></a>

## FRenderAssetStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 943 · function

```
void FRenderAssetStreamingManager::RemoveLevel(ULevel * Level)
```

AST · строки 943–982

```
945 Если (FSimpleStreamableAssetManager::IsEnabled())
947   Завершает вызов без значения
949 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
951 Вызывает check(Level)
955 Если (GIsEditor || !IsValid(Level) || Level->HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed))
957   Цикл — for (int32 Index = 0; Index < LevelRenderAssetManagers.Num(); ++Index)
959     Объявляет — FLevelRenderAssetManager* LevelManager = LevelRenderAssetManagers[Index];
960     Если (LevelManager!=nullptr && LevelManager->GetLevel() == Level)
962       Записывает в LevelRenderAssetManagers[Index] значение nullptr
964       Если (LevelRenderAssetManagersLock)
967         Вызывает LevelRenderAssetManagersLock->PendingRemoveLevelManagers.Add(LevelManager)
969       Иначе
971         Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
972         Вызывает LevelManager->Remove(&RemovedRenderAssets)
973         Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
976         Операция — delete LevelManager
978       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1355029"></a>

## FRenderAssetStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 984 · function

```
void FRenderAssetStreamingManager::NotifyLevelOffset(ULevel * Level,const FVector & Offset)
```

AST · строки 984–1001

```
986 Если (FSimpleStreamableAssetManager::IsEnabled())
988   Завершает вызов без значения
991 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
993 Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
995   Если (LevelManager!=nullptr && LevelManager->GetLevel() == Level)
997     Вызывает LevelManager->NotifyLevelOffset(Offset)
998     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1355030"></a>

## FRenderAssetStreamingManager::AddStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1003 · function

```
void FRenderAssetStreamingManager::AddStreamingRenderAsset(UStreamableRenderAsset * InAsset)
```

AST с фрагментами · строки 1003–1024

```
1005 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1006 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
1007 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
1008 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
1009 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
1011 Вызывает STAT(GatheredStats.CallbacksCycles = -(int32)FPlatformTime::Cycles();)
1014 Вызывает check(InAsset->StreamingIndex == INDEX_NONE)
1015 Записывает в InAsset->StreamingIndex значение PendingStreamingRenderAssets.Add(InAsset)
1018 Записывает в InAsset->bHasStreamingUpdatePending значение !bPauseRenderAssetStreaming
1021 Вызывает ReferencedRenderAssets.Add(InAsset)
1023 Вызывает STAT(GatheredStats.CallbacksCycles += FPlatformTime::Cycles();)
```

<a id="sym-1355031"></a>

## FRenderAssetStreamingManager::RemoveStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1029 · function

```
void FRenderAssetStreamingManager::RemoveStreamingRenderAsset(UStreamableRenderAsset * RenderAsset)
```

AST с фрагментами · строки 1029–1073

```
1032 Вызывает FSimpleStreamableAssetManager::UnregisterAsset(RenderAsset)
1034 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1035 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
1036 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
1037 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
1038 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
1039 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
1041 Вызывает STAT(GatheredStats.CallbacksCycles = -(int32)FPlatformTime::Cycles();)
1043 Объявляет — const int32 Idx = RenderAsset->StreamingIndex;
1046 Если (PendingStreamingRenderAssets.IsValidIndex(Idx) && PendingStreamingRenderAssets[Idx] == RenderAsset)
1048   Записывает в PendingStreamingRenderAssets[Idx] значение nullptr
1050 Иначе
1050   Если (StreamingRenderAssets.IsValidIndex(Idx) && StreamingRenderAssets[Idx].RenderAsset == RenderAsset)
1052     Записывает в StreamingRenderAssets[Idx].RenderAsset значение nullptr
1053     Вызывает RemovedRenderAssetIndices.Add(Idx)
1055     Вызывает FastResponseRenderAssets.Remove(RenderAsset)
1056     Вызывает VisibleFastResponseRenderAssetIndices.Remove(Idx)
1059 Записывает в RenderAsset->StreamingIndex значение INDEX_NONE
1060 Записывает в RenderAsset->bHasStreamingUpdatePending значение false
1063 Вызывает ReferencedRenderAssets.Remove(RenderAsset)
1068 Объявляет — FRWScopeLock Lock(StreamOutProtectedAssetsLock, SLT_Write);
1069 Вызывает StreamOutProtectedAssets.RemoveSingleSwap(RenderAsset, EAllowShrinking::No)
1072 Вызывает STAT(GatheredStats.CallbacksCycles += FPlatformTime::Cycles();)
```

<a id="sym-1355032"></a>

## FRenderAssetStreamingManager::TryRegisterStreamOutProtectedAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1075 · function

```
bool FRenderAssetStreamingManager::TryRegisterStreamOutProtectedAsset(UStreamableRenderAsset * Asset)
```

AST · строки 1075–1099

```
1077 Если (!Asset)
1079   Возвращает false
1082 Объявляет — FRWScopeLock Lock(StreamOutProtectedAssetsLock, SLT_Write);
1089 Если (Asset->HasPendingInitOrStreaming())
1091   Возвращает false
1094 Если (GRenderAssetStreamingEnableStreamOutProtection)
1096   Вызывает StreamOutProtectedAssets.AddUnique(Asset)
1098 Возвращает true
```

<a id="sym-1355033"></a>

## FRenderAssetStreamingManager::UnregisterStreamOutProtectedAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1101 · function

```
void FRenderAssetStreamingManager::UnregisterStreamOutProtectedAsset(UStreamableRenderAsset * Asset)
```

AST · строки 1101–1109

```
1103 Если (!Asset)
1105   Завершает вызов без значения
1107 Объявляет — FRWScopeLock Lock(StreamOutProtectedAssetsLock, SLT_Write);
1108 Вызывает StreamOutProtectedAssets.RemoveSingleSwap(Asset, EAllowShrinking::No)
```

<a id="sym-1355034"></a>

## FRenderAssetStreamingManager::StreamOutProtected

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1111 · function

```
bool FRenderAssetStreamingManager::StreamOutProtected(UStreamableRenderAsset * Asset,int32 NewMipCount)
```

AST · строки 1111–1119

```
1113 Объявляет — FRWScopeLock Lock(StreamOutProtectedAssetsLock, SLT_ReadOnly);
1114 Если (StreamOutProtectedAssets.Contains(Asset))
1116   Возвращает false
1118 Возвращает Asset->StreamOut(NewMipCount)
```

<a id="sym-1355035"></a>

## FRenderAssetStreamingManager::IsFullyStreamedIn

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1121 · function

```
bool FRenderAssetStreamingManager::IsFullyStreamedIn(UStreamableRenderAsset * RenderAsset)
```

AST · строки 1121–1142

```
1123 Вызывает check(RenderAsset)
1125 Объявляет — const FStreamingRenderAsset* StreamingAsset = GetStreamingRenderAsset(RenderAsset);
1126 Объявляет — const FStreamableRenderResourceState& AssetState = RenderAsset->GetStreamableResourceState();
1128 Если (StreamingAsset)
1130   Объявляет — const FStreamingRenderAsset::EOptionalMipsState OptionalLODState = StreamingAsset->OptionalMipsState;
1131   Объявляет — int32 NumLODsToConsiderAsFull = AssetState.MaxNumLODs - RenderAsset->GetCachedLODBias();
1133   Если (OptionalLODState == FStreamingRenderAsset::OMS_NoOptionalMips)
1135     Записывает в NumLODsToConsiderAsFull значение FMath::Min(NumLODsToConsiderAsFull, (int32)AssetState.NumNonOptionalLODs)
1138   Возвращает AssetState.NumResidentLODs >= NumLODsToConsiderAsFull
1141 Возвращает false
```

<a id="sym-1355036"></a>

## FRenderAssetStreamingManager::NotifyActorDestroyed

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1145 · function

```
void FRenderAssetStreamingManager::NotifyActorDestroyed(AActor * Actor)
```

AST с фрагментами · строки 1145–1190

```
1147 Если (FSimpleStreamableAssetManager::IsEnabled())
1149   Завершает вызов без значения
1152 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1154 Вызывает STAT(GatheredStats.CallbacksCycles = -(int32)FPlatformTime::Cycles();)
1155 Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
1156 Вызывает check(Actor)
1158 Объявляет — TInlineComponentArray<UPrimitiveComponent*> Components;
1159 Вызывает Actor->GetComponents(Components)
1160 Вызывает Components.Remove(nullptr)
1163 Объявляет — ULevel* Level = !GIsEditor ? Actor->GetLevel() : nullptr;
1166 Вызывает check(!LevelRenderAssetManagersLock)
1167 Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
1169   Если (LevelManager!=nullptr && (!Level || LevelManager->GetLevel() == Level))
1171     Вызывает LevelManager->RemoveActorReferences(Actor)
1172     Перебор — for (UPrimitiveComponent* Component : Components)
1174       Вызывает LevelManager->RemoveComponentReferences(Component->GetPrimitiveComponentInterface(), RemovedRenderAssets)
1179 Перебор — for (UPrimitiveComponent* Component : Components)
1182   Вызывает DynamicComponentManager.Remove(Component->GetPrimitiveComponentInterface(), &RemovedRenderAssets)
1185   Вызывает Component->SetAttachedToStreamingManagerAsStatic(false)
1188 Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
1189 Вызывает STAT(GatheredStats.CallbacksCycles += FPlatformTime::Cycles();)
```

<a id="sym-1355037"></a>

## FRenderAssetStreamingManager::RemoveStaticReferences

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1192 · function

```
void FRenderAssetStreamingManager::RemoveStaticReferences(const IPrimitiveComponent * Primitive)
```

AST · строки 1192–1219

```
1194 Если (FSimpleStreamableAssetManager::IsEnabled())
1196   Завершает вызов без значения
1199 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1201 Вызывает check(Primitive)
1202 Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Primitive->GetStreamingState();
1204 Если (StreamingState.IsAttachedToStreamingManagerAsStatic())
1206   Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
1207   Объявляет — ULevel* Level = Primitive->GetComponentLevel();
1208   Вызывает check(!LevelRenderAssetManagersLock)
1209   Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
1211     Если (LevelManager != nullptr && (!Level || LevelManager->GetLevel() == Level))
1213       Вызывает LevelManager->RemoveComponentReferences(Primitive, RemovedRenderAssets)
1216   Вызывает StreamingState.SetAttachedToStreamingManagerAsStatic(false)
```

<a id="sym-1355038"></a>

## FRenderAssetStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1225 · function

```
void FRenderAssetStreamingManager::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

AST с фрагментами · строки 1225–1282

```
1227 Если (FSimpleStreamableAssetManager::IsEnabled())
1229   Завершает вызов без значения
1232 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1234 Если (!Primitive || !Primitive->GetStreamingState().IsAttachedToStreamingManager())
1236   Завершает вызов без значения
1239 Вызывает STAT(GatheredStats.CallbacksCycles = -(int32)FPlatformTime::Cycles();)
1240 Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
1242 Ветка препроцессора — #if STREAMING_LOG_DYNAMIC
1243   Вызывает UE_LOGF(LogContentStreaming, Log, "NotifyPrimitiveDetached(0x%08x \"%ls\"), IsRegistered=%d", SIZE_T(Primitive), *Primitive->GetReadableName(), Primitive->IsRegistered())
1246 Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Primitive->GetStreamingState();
1248 Если (StreamingState.IsAttachedToStreamingManagerAsStatic())
1252   Объявляет — ULevel* Level = !GIsEditor ? Primitive->GetComponentLevel() : nullptr;
1253   Если (Level && (!IsValid(Level) || Level->HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed)))
1256     Вызывает RemoveLevel(Level)
1258   Иначе
1260     Объявляет — const UObject* PrimitiveObject = Primitive->GetUObject();
1262     Если (GIsEditor || !IsValid(PrimitiveObject) || PrimitiveObject->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
1264       Вызывает check(!LevelRenderAssetManagersLock)
1265       Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
1267         Если (LevelManager != nullptr && (!Level || LevelManager->GetLevel() == Level))
1269           Вызывает LevelManager->RemoveComponentReferences(Primitive, RemovedRenderAssets)
1272       Вызывает StreamingState.SetAttachedToStreamingManagerAsStatic(false)
1278 Вызывает DynamicComponentManager.Remove(Primitive, &RemovedRenderAssets)
1280 Вызывает SetRenderAssetsRemovedTimestamp(RemovedRenderAssets)
1281 Вызывает STAT(GatheredStats.CallbacksCycles += FPlatformTime::Cycles();)
```

<a id="sym-1355039"></a>

## FRenderAssetStreamingManager::SetRenderAssetsRemovedTimestamp

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1290 · function

```
void FRenderAssetStreamingManager::SetRenderAssetsRemovedTimestamp(const FRemovedRenderAssetArray & RemovedRenderAssets)
```

AST · строки 1290–1306

```
1292 Объявляет — const double CurrentTime = FApp::GetCurrentTime();
1293 Цикл — for ( int32 Idx=0; Idx < RemovedRenderAssets.Num(); ++Idx )
1297   Объявляет — const UStreamableRenderAsset* Asset = RemovedRenderAssets[Idx];
1298   Если (!ReferencedRenderAssets.Contains(Asset))
1298     Переходит к следующей итерации — continue;
1300   Объявляет — FStreamingRenderAsset* StreamingRenderAsset = GetStreamingRenderAsset(Asset);
1301   Если (StreamingRenderAsset)
1303     Записывает в StreamingRenderAsset->InstanceRemovedTimestamp значение CurrentTime
```

<a id="sym-1355040"></a>

## FRenderAssetStreamingManager::InvalidateFileCache

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1308 · function

```
void FRenderAssetStreamingManager::InvalidateFileCache()
```

AST · строки 1308–1313

```
1310 Объявляет — FScopeLock ScopeLock(&MountedStateDirtyFilesCS);
1311 Записывает в bRecacheAllFiles значение true
1312 Вызывает MountedStateDirtyFiles.Empty()
```

<a id="sym-1355041"></a>

## FRenderAssetStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1315 · function

```
void FRenderAssetStreamingManager::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

AST с фрагментами · строки 1315–1365

```
1317 Если (FSimpleStreamableAssetManager::IsEnabled() || !Primitive)
1319   Завершает вызов без значения
1322 Вызывает STAT(GatheredStats.CallbacksCycles = -(int32)FPlatformTime::Cycles();)
1324 Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Primitive->GetStreamingState();
1328 Если (IsInGameThread() && bUseDynamicStreaming && Primitive && !StreamingState.IsIgnoreStreamingManagerUpdate())
1330   Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1334   Объявляет — const bool bHasRenderStateUpdateScheduled = !Primitive->IsRegistered() || !Primitive->IsRenderStateCreated() || Primitive->IsRenderStateDirty();
1335   Объявляет — bool bUpdatePrimitive = false;
1337   Если (StreamingState.IsHandledByStreamingManagerAsDynamic())
1340     Записывает в bUpdatePrimitive значение !bHasRenderStateUpdateScheduled
1342   Иначе
1342     Если (StreamingState.IsAttachedToStreamingManagerAsStatic())
1346       Вызывает RemoveStaticReferences(Primitive)
1348       Вызывает StreamingState.SetHandledByStreamingManagerAsDynamic(true)
1349       Записывает в bUpdatePrimitive значение !bHasRenderStateUpdateScheduled
1351     Иначе
1357   Если (bUpdatePrimitive)
1359     Объявляет — FStreamingTextureLevelContext LevelContext(GetCurrentMaterialQualityLevelChecked(), Primitive);
1360     Вызывает DynamicComponentManager.Add(Primitive, LevelContext)
1364 Вызывает STAT(GatheredStats.CallbacksCycles += FPlatformTime::Cycles();)
```

<a id="sym-1355042"></a>

## FRenderAssetStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1372 · function

```
void FRenderAssetStreamingManager::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

AST с фрагментами · строки 1372–1401

```
1374 Если (FSimpleStreamableAssetManager::IsEnabled())
1376   Завершает вызов без значения
1379 Вложенное определение — STAT(int32 CallbackCycle = -(int32)FPlatformTime::Cycles();)
1395 Вызывает STAT(CallbackCycle += (int32)FPlatformTime::Cycles();)
1397 Операция — UE_AUTORTFM_OPEN { STAT(FPlatformAtomics::InterlockedAdd(&GatheredStats.CallbacksCycles, CallbackCycle)); }
```

<a id="sym-1355043"></a>

## FRenderAssetStreamingManager::SyncStates

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1403 · function

```
void FRenderAssetStreamingManager::SyncStates(bool bCompleteFullUpdateCycle)
```

AST · строки 1403–1419

```
1406 Цикл с условием — while (ProcessingStage != 0 && bCompleteFullUpdateCycle)
1408   Вызывает UpdateResourceStreaming(0, false)
1412 Вызывает AsyncWork->EnsureCompletion()
1413 Вызывает RenderAssetInstanceAsyncWork->EnsureCompletion()
1418 Вызывает UpdatePendingStates(false)
```

<a id="sym-1355044"></a>

## FRenderAssetStreamingManager::GetStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1424 · function

```
FStreamingRenderAsset * FRenderAssetStreamingManager::GetStreamingRenderAsset(const UStreamableRenderAsset * RenderAsset)
```

AST · строки 1424–1440

```
1426 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1428 Если (RenderAsset && AsyncUnsafeStreamingRenderAssets.IsValidIndex(RenderAsset->StreamingIndex))
1430   Объявляет — FStreamingRenderAsset* StreamingRenderAsset = &AsyncUnsafeStreamingRenderAssets[RenderAsset->StreamingIndex];
1434   Возвращает StreamingRenderAsset->RenderAsset == RenderAsset ? StreamingRenderAsset : nullptr
1436 Иначе
1438   Возвращает nullptr
```

<a id="sym-1355045"></a>

## FRenderAssetStreamingManager::UpdateIndividualRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1447 · function

```
void FRenderAssetStreamingManager::UpdateIndividualRenderAsset(UStreamableRenderAsset * RenderAsset)
```

AST · строки 1447–1469

```
1449 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1451 Если (!IStreamingManager::Get().IsStreamingEnabled() || !RenderAsset)
1451   Завершает вызов без значения
1455 Вызывает SyncStates(false)
1457 Объявляет — FStreamingRenderAsset* StreamingRenderAsset = GetStreamingRenderAsset(RenderAsset);
1458 Если (!StreamingRenderAsset)
1458   Завершает вызов без значения
1460 Объявляет — const TConstArrayView<int32> NumStreamedMips = GetNumStreamedMipsArray(StreamingRenderAsset->RenderAssetType);
1461 Вызывает StreamingRenderAsset->UpdateDynamicData(NumStreamedMips, Settings)
1463 Если (StreamingRenderAsset->GetFlag(FStreamingRenderAssetFlags::ForceFullyLoad))
1465   Записывает в StreamingRenderAsset->WantedMips значение StreamingRenderAsset->BudgetedMips = StreamingRenderAsset->MaxAllowedMips
1468 Вызывает StreamingRenderAsset->StreamWantedMips(*this)
```

<a id="sym-1355046"></a>

## FRenderAssetStreamingManager::FastForceFullyResident

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1471 · function

```
bool FRenderAssetStreamingManager::FastForceFullyResident(UStreamableRenderAsset * RenderAsset)
```

AST · строки 1471–1497

```
1473 Вызывает check(IsInGameThread())
1474 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
1476 Если (CVarStreamingAllowFastForceResident.GetValueOnGameThread() && IStreamingManager::Get().IsStreamingEnabled() && !bPauseRenderAssetStreaming && RenderAsset && RenderAsset->bIgnoreStreamingMipBias && (RenderAsset->bForceMiplevelsToBeResident || RenderAsset->ForceMipLevelsToBeResidentTimestamp >= FApp::GetCurrentTime()) && StreamingRenderAssets.IsValidIndex(RenderAsset->StreamingIndex) && StreamingRenderAssets[RenderAsset->StreamingIndex].RenderAsset == RenderAsset)
1485   Объявляет — const int32 StreamingIdx = RenderAsset->StreamingIndex;
1486   Объявляет — FStreamingRenderAsset& Asset = StreamingRenderAssets[StreamingIdx];
1488   Вызывает Asset.UpdateStreamingStatus()
1490   Если (Asset.ResidentMips < Asset.MaxAllowedMips)
1492     Вызывает FastResponseRenderAssets.Add(Asset.RenderAsset)
1493     Возвращает true
1496 Возвращает false
```

<a id="sym-1355047"></a>

## FRenderAssetStreamingManager::UpdateStreamingRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1507 · function

```
void FRenderAssetStreamingManager::UpdateStreamingRenderAssets(int32 StageIndex,int32 NumUpdateStages,bool bAsync)
```

AST с фрагментами · строки 1507–1642

```
1509 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateStreamingRenderAssets)
1510 Если ( StageIndex == 0 )
1512   Записывает в CurrentUpdateStreamingRenderAssetIndex значение 0
1513   Вызывает InflightRenderAssets.Reset()
1516 Объявляет — int32 StartIndex = CurrentUpdateStreamingRenderAssetIndex;
1517 Объявляет — int32 EndIndex = AsyncUnsafeStreamingRenderAssets.Num() * (StageIndex + 1) / NumUpdateStages;
1519 Если (GAllowParallelUpdateStreamingRenderAssets)
1521   Операция — struct FPacket { FPacket(int32 InStartIndex, int32 InEndIndex, TArrayView<FStreamingRenderAsset> InStreamingRenderAssets) : StartIndex(InStartIndex) , EndIndex(InEndIndex) , StreamingRenderAssets(InStreamingRenderAssets) { } // Inputs int32 StartIndex; int32 EndIndex; TArrayView<FStreamingRenderAsset> StreamingRenderAssets; // Outputs TArray<int32> LocalInflightRenderAssets; TArray<UStreamableRenderAsset*> LocalDeferredTickCBAssets; STAT(int64 MipIOBandwidth = 0;) char FalseSharingSpacerBuffer[PLATFORM_CACHE_LINE_SIZE]; // separate Packets to avoid false sharing }
1547   Объявляет — int32 Num = EndIndex - StartIndex;
1548   Объявляет — int32 NumThreadTasks = FMath::Min<int32>(FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads()) * GParallelRenderAssetsNumWorkgroups, Num - 1);
1550   Записывает в NumThreadTasks значение FMath::Max<int32>(NumThreadTasks, 1)
1551   Объявляет — TArray<FPacket> Packets;
1552   Вызывает Packets.Reset(NumThreadTasks)
1553   Объявляет — int32 Start = StartIndex;
1554   Объявляет — int32 NumRemaining = Num;
1555   Объявляет — int32 NumItemsPerGroup = (Num / NumThreadTasks) + 1;
1556   Цикл — for (int32 i = 0; i < NumThreadTasks; ++i)
1558     Объявляет — int32 NumAssetsToProcess = FMath::Min<int32>(NumRemaining, NumItemsPerGroup);
1559     Вызывает Packets.Emplace(Start, Start + NumAssetsToProcess, AsyncUnsafeStreamingRenderAssets)
1561     Обновляет Start операцией += с NumAssetsToProcess
1562     Обновляет NumRemaining операцией -= с NumAssetsToProcess
1563     Если (NumRemaining <= 0)
1565       Выходит из ближайшего цикла или switch — break;
1569   Вызывает ParallelFor(TEXT("RenderAssetStreaming"), Packets.Num(), 1, [this, &Packets](int32 PacketIndex) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); for (int32 Index = Packets[PacketIndex].StartIndex; Index < Packets[PacketIndex].EndIndex; ++Index) { FStreamingRenderAsset& StreamingRenderAsset = Packets[PacketIndex].StreamingRenderAssets[Index]; // Is this texture/mesh marked for removal? Will get cleanup once the async task is done. if (!StreamingRenderAsset.RenderAsset) { continue; } STAT(int32 PreviousResidentMips = StreamingRenderAsset.ResidentMips;) const TConstArrayView<int32> NumStreamedMips = GetNumStreamedMipsArray(StreamingRenderAsset.RenderAssetType); StreamingRenderAsset.UpdateDynamicData(NumStreamedMips, Settings, &Packets[PacketIndex].LocalDeferredTickCBAssets); // We always use the Deferred CBs when doing the ParallelFor since those CBs are not thread safe. // Make a list of each texture/mesh that can potentially require additional UpdateStreamingStatus if (StreamingRenderAsset.RequestedMips != StreamingRenderAsset.ResidentMips) { Packets[PacketIndex].LocalInflightRenderAssets.Add(Index); } #if STATS if (StreamingRenderAsset.ResidentMips > PreviousResidentMips) { Packets[PacketIndex].MipIOBandwidth += StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips) - StreamingRenderAsset.GetSize(PreviousResidentMips); } #endif } }, EParallelForFlags::BackgroundPriority)
1604   Перебор — for (const FPacket& Packet : Packets)
1606     Вызывает InflightRenderAssets.Append(Packet.LocalInflightRenderAssets)
1607     Вызывает DeferredTickCBAssets.Append(Packet.LocalDeferredTickCBAssets)
1608     Вызывает STAT(GatheredStats.MipIOBandwidth += Packet.MipIOBandwidth;)
1611 Иначе
1613   Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
1615     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = AsyncUnsafeStreamingRenderAssets[Index];
1616     Вызывает FPlatformMisc::Prefetch(&StreamingRenderAsset + 1)
1619     Если (!StreamingRenderAsset.RenderAsset)
1619       Переходит к следующей итерации — continue;
1621     Фрагмент с неоднозначным синтаксисом — STAT(int32 PreviousResidentMips = StreamingRenderAsset.ResidentMips;) const
1623     Объявляет — TConstArrayView<int32> NumStreamedMips = GetNumStreamedMipsArray(StreamingRenderAsset.RenderAssetType);
1625     Вызывает StreamingRenderAsset.UpdateDynamicData(NumStreamedMips, Settings, bAsync ? &DeferredTickCBAssets : nullptr)
1628     Если (StreamingRenderAsset.RequestedMips != StreamingRenderAsset.ResidentMips)
1630       Вызывает InflightRenderAssets.Add(Index)
1633     Ветка препроцессора — #if STATS
1634       Если (StreamingRenderAsset.ResidentMips > PreviousResidentMips)
1636         Обновляет GatheredStats.MipIOBandwidth операцией += с StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips) - StreamingRenderAsset.GetSize(PreviousResidentMips)
1641 Записывает в CurrentUpdateStreamingRenderAssetIndex значение EndIndex
```

<a id="sym-1355048"></a>

## FRenderAssetStreamingManager::UpdateStreamingRenderAssets::FPacket::FPacket

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1523 · function

```
FRenderAssetStreamingManager::UpdateStreamingRenderAssets::FPacket::FPacket(int32 InStartIndex,int32 InEndIndex,TArrayView<FStreamingRenderAsset> InStreamingRenderAssets)
```

AST · строки 1523–1528

```
1524 Инициализирует — : StartIndex(InStartIndex) , EndIndex(InEndIndex) , StreamingRenderAssets(InStreamingRenderAssets)
1527 Пустое тело функции.
```

<a id="sym-1355049"></a>

## FRenderAssetStreamingManager::UpdateStreamingRenderAssets::FPacket::STAT

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1539 · prototype

```
FRenderAssetStreamingManager::UpdateStreamingRenderAssets::FPacket::STAT(int64 MipIOBandwidth=0;)
```

Реализация для этой записи пока не установлена.

<a id="sym-1355050"></a>

## FRenderAssetStreamingManager::UpdateStreamingRenderAssets::__anon1f9cc4070702

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1570 · function

```
FRenderAssetStreamingManager::UpdateStreamingRenderAssets::__anon1f9cc4070702(int32 PacketIndex)
```

Лямбда AST с фрагментами · строки 1570–1602

```
1569 Захват лямбды — [this, &Packets]
1571 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
1573 Цикл — for (int32 Index = Packets[PacketIndex].StartIndex; Index < Packets[PacketIndex].EndIndex; ++Index)
1575   Объявляет — FStreamingRenderAsset& StreamingRenderAsset = Packets[PacketIndex].StreamingRenderAssets[Index];
1578   Если (!StreamingRenderAsset.RenderAsset)
1580     Переходит к следующей итерации — continue;
1583   Фрагмент с неоднозначным синтаксисом — STAT(int32 PreviousResidentMips = StreamingRenderAsset.ResidentMips;) const
1585   Объявляет — TConstArrayView<int32> NumStreamedMips = GetNumStreamedMipsArray(StreamingRenderAsset.RenderAssetType);
1587   Вызывает StreamingRenderAsset.UpdateDynamicData(NumStreamedMips, Settings, &Packets[PacketIndex].LocalDeferredTickCBAssets)
1590   Если (StreamingRenderAsset.RequestedMips != StreamingRenderAsset.ResidentMips)
1592     Вызывает Packets[PacketIndex].LocalInflightRenderAssets.Add(Index)
1595   Ветка препроцессора — #if STATS
1596     Если (StreamingRenderAsset.ResidentMips > PreviousResidentMips)
1598       Обновляет Packets[PacketIndex].MipIOBandwidth операцией += с StreamingRenderAsset.GetSize(StreamingRenderAsset.ResidentMips) - StreamingRenderAsset.GetSize(PreviousResidentMips)
```

<a id="sym-1355051"></a>

## ShouldAmortizeMipCopies

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1658 · function

```
bool ShouldAmortizeMipCopies()
```

AST · строки 1658–1662

```
1660 Возвращает CVarTextureStreamingAmortizeCPUToGPUCopy.GetValueOnGameThread() && CVarTextureStreamingMaxNumTexturesToStreamPerFrame.GetValueOnGameThread() > 0
```

<a id="sym-1355052"></a>

## FRenderAssetStreamingManager::StreamRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1668 · function

```
void FRenderAssetStreamingManager::StreamRenderAssets(bool bProcessEverything)
```

AST · строки 1668–1753

```
1670 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
1671 Объявляет — const FRenderAssetStreamingMipCalcTask& AsyncTask = AsyncWork->GetTask();
1676 Если (!bPauseRenderAssetStreaming || bProcessEverything)
1678   Перебор — for (int32 AssetIndex : AsyncTask.GetCancelationRequests())
1680     Если (StreamingRenderAssets.IsValidIndex(AssetIndex) && !VisibleFastResponseRenderAssetIndices.Contains(AssetIndex))
1682       Вызывает StreamingRenderAssets[AssetIndex].CancelStreamingRequest()
1686   Если (!bProcessEverything && ShouldAmortizeMipCopies())
1689     Вызывает PendingMipCopyRequests.Reset()
1690     Записывает в CurrentPendingMipCopyRequestIdx значение 0
1693     Перебор — for (int32 AssetIndex : AsyncTask.GetLoadRequests())
1695       Если (StreamingRenderAssets.IsValidIndex(AssetIndex) && StreamingRenderAssets[AssetIndex].RenderAsset && !VisibleFastResponseRenderAssetIndices.Contains(AssetIndex))
1699         Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
1700         Вызывает StreamingRenderAsset.CacheStreamingMetaData()
1701         Операция — new (PendingMipCopyRequests) FPendingMipCopyRequest(StreamingRenderAsset.RenderAsset, AssetIndex)
1705   Иначе
1707     Перебор — for (int32 AssetIndex : AsyncTask.GetLoadRequests())
1709       Если (StreamingRenderAssets.IsValidIndex(AssetIndex) && !VisibleFastResponseRenderAssetIndices.Contains(AssetIndex))
1711         Вызывает StreamingRenderAssets[AssetIndex].StreamWantedMips(*this)
1717 Перебор — for (int32 AssetIndex : AsyncTask.GetPendingUpdateDirties())
1719   Если (StreamingRenderAssets.IsValidIndex(AssetIndex) && !VisibleFastResponseRenderAssetIndices.Contains(AssetIndex))
1721     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
1722     Объявляет — const bool bNewState = StreamingRenderAsset.HasUpdatePending(bPauseRenderAssetStreaming, AsyncTask.HasAnyView());
1725     Вызывает StreamingRenderAsset.SetFlag(FStreamingRenderAssetFlags::HasUpdatePending, bNewState)
1726     Если (StreamingRenderAsset.RenderAsset)
1728       Записывает в StreamingRenderAsset.RenderAsset->bHasStreamingUpdatePending значение bNewState
1734 Цикл — for (TSet<int32>::TConstIterator It(VisibleFastResponseRenderAssetIndices); It; ++It)
1736   Объявляет — const int32 Idx = *It;
1738   Если (StreamingRenderAssets.IsValidIndex(Idx))
1740     Объявляет — FStreamingRenderAsset& Asset = StreamingRenderAssets[Idx];
1741     Записывает в Asset.BudgetMipBias значение 0
1742     Вызывает Asset.SetFlag(FStreamingRenderAssetFlags::IgnoreStreamingMipBias, true)
1745     Если (Asset.RenderAsset)
1747       Записывает в Asset.MaxAllowedMips значение FMath::Max<int32>(Asset.MaxAllowedMips, Asset.RenderAsset->GetStreamableResourceState().NumNonOptionalLODs)
1752 Вызывает VisibleFastResponseRenderAssetIndices.Empty()
```

<a id="sym-1355053"></a>

## FRenderAssetStreamingManager::ProcessPendingMipCopyRequests

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1755 · function

```
void FRenderAssetStreamingManager::ProcessPendingMipCopyRequests()
```

AST · строки 1755–1793

```
1757 Если (!ShouldAmortizeMipCopies())
1759   Завершает вызов без значения
1762 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
1763 Объявляет — int32 NumRemainingRequests = CVarTextureStreamingMaxNumTexturesToStreamPerFrame.GetValueOnGameThread();
1765 Цикл с условием — while (NumRemainingRequests && CurrentPendingMipCopyRequestIdx < PendingMipCopyRequests.Num())
1768   Объявляет — const FPendingMipCopyRequest& Request = PendingMipCopyRequests[CurrentPendingMipCopyRequestIdx++];
1770   Если (Request.RenderAsset)
1772     Объявляет — FStreamingRenderAsset* StreamingRenderAsset = nullptr;
1774     Если (StreamingRenderAssets.IsValidIndex(Request.CachedIdx) && StreamingRenderAssets[Request.CachedIdx].RenderAsset == Request.RenderAsset)
1777       Записывает в StreamingRenderAsset значение &StreamingRenderAssets[Request.CachedIdx]
1779     Иначе
1779       Если (ReferencedRenderAssets.Contains(Request.RenderAsset))
1782         Вызывает check(StreamingRenderAssets.IsValidIndex(Request.RenderAsset->StreamingIndex))
1783         Записывает в StreamingRenderAsset значение &StreamingRenderAssets[Request.RenderAsset->StreamingIndex]
1786     Если (StreamingRenderAsset)
1788       Вызывает StreamingRenderAsset->StreamWantedMipsUsingCachedData(*this)
1789       Операция — --NumRemainingRequests
```

<a id="sym-1355054"></a>

## FRenderAssetStreamingManager::TickDeferredMipLevelChangeCallbacks

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1795 · function

```
void FRenderAssetStreamingManager::TickDeferredMipLevelChangeCallbacks()
```

AST · строки 1795–1816

```
1797 Если (DeferredTickCBAssets.Num() > 0)
1799   Вызывает check(IsInGameThread())
1801   Если (StreamingRenderAssetsSyncEvent.IsValid())
1803     Вызывает StreamingRenderAssetsSyncEvent->Wait(ENamedThreads::GameThread)
1806   Цикл — for (int32 AssetIdx = 0; AssetIdx < DeferredTickCBAssets.Num(); ++AssetIdx)
1808     Объявляет — UStreamableRenderAsset* Asset = DeferredTickCBAssets[AssetIdx];
1809     Если (Asset)
1811       Вызывает Asset->TickMipLevelChangeCallbacks(nullptr)
1814   Вызывает DeferredTickCBAssets.Empty()
```

<a id="sym-1355055"></a>

## FRenderAssetStreamingManager::CheckUserSettings

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1818 · function

```
void FRenderAssetStreamingManager::CheckUserSettings()
```

AST · строки 1818–1846

```
1820 Если (CVarStreamingUseFixedPoolSize.GetValueOnGameThread() == 0)
1822   Объявляет — const int32 PoolSizeSetting = CVarStreamingPoolSize.GetValueOnGameThread();
1824   Объявляет — int64 TexturePoolSize = GTexturePoolSize;
1825   Если (PoolSizeSetting == -1)
1827     Объявляет — FTextureMemoryStats Stats;
1828     Вызывает RHIGetTextureMemoryStats(Stats)
1829     Если (GPoolSizeVRAMPercentage > 0 && Stats.TotalGraphicsMemory > 0)
1831       Записывает в TexturePoolSize значение Stats.TotalGraphicsMemory * GPoolSizeVRAMPercentage / 100
1834   Иначе
1836     Записывает в TexturePoolSize значение int64(PoolSizeSetting) * 1024ll * 1024ll
1839   Если (TexturePoolSize != GTexturePoolSize)
1841     Вызывает UE_LOGF(LogContentStreaming,Log,"Texture pool size now %d MB", int32(TexturePoolSize/1024/1024))
1842     Вызывает CSV_METADATA(TEXT("StreamingPoolSizeMB"), *WriteToString<32>(int32(TexturePoolSize / 1024 / 1024)))
1843     Записывает в GTexturePoolSize значение TexturePoolSize
```

<a id="sym-1355056"></a>

## FRenderAssetStreamingManager::SetLastUpdateTime

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1848 · function

```
void FRenderAssetStreamingManager::SetLastUpdateTime()
```

AST · строки 1848–1888

```
1851 Объявляет — float WorldTime = 0;
1853 Если (FSimpleStreamableAssetManager::IsEnabled())
1855   Если (FSimpleStreamableAssetManager::ShouldConsiderVisibility())
1857     Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1859       Записывает в WorldTime значение FRenderAssetStreamingManagerHelper::GetWorldTime(Context.World())
1860       Если (WorldTime > 0)
1862         Выходит из ближайшего цикла или switch — break;
1867 Иначе
1869   Перебор — for (FLevelRenderAssetManager* LevelRenderAssetManager : LevelRenderAssetManagers)
1872     Записывает в WorldTime значение LevelRenderAssetManager ? LevelRenderAssetManager->GetWorldTime() : 0.f
1873     Если (WorldTime > 0)
1875       Выходит из ближайшего цикла или switch — break;
1880 Если (WorldTime > 0)
1882   Записывает в LastWorldUpdateTime значение WorldTime - .5f
1884 Иначе
1884   Если (GIsEditor)
1886     Записывает в LastWorldUpdateTime значение -FLT_MAX
```

<a id="sym-1355057"></a>

## FRenderAssetStreamingManager::UpdateStats

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1890 · function

```
void FRenderAssetStreamingManager::UpdateStats()
```

AST · строки 1890–1902

```
1892 Объявляет — float DeltaStatTime = (float)(GatheredStats.Timestamp - DisplayedStats.Timestamp);
1893 Если (DeltaStatTime > UE_SMALL_NUMBER)
1895   Записывает в GatheredStats.MipIOBandwidth значение DeltaStatTime > UE_SMALL_NUMBER ? GatheredStats.MipIOBandwidth / DeltaStatTime : 0
1897 Записывает в DisplayedStats значение GatheredStats
1898 Записывает в GatheredStats.CallbacksCycles значение 0
1899 Записывает в GatheredStats.MipIOBandwidth значение 0
1900 Записывает в MemoryOverBudget значение DisplayedStats.OverBudget
1901 Записывает в MaxEverRequired значение FMath::Max<int64>(MaxEverRequired, DisplayedStats.RequiredPool)
```

<a id="sym-1355058"></a>

## FRenderAssetStreamingManager::UpdateCSVOnlyStats

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1904 · function

```
void FRenderAssetStreamingManager::UpdateCSVOnlyStats()
```

Выполняет присваивание DisplayedStats из GatheredStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1904–1907

```
1906 Записывает в DisplayedStats значение GatheredStats
```

<a id="sym-1355059"></a>

## FRenderAssetStreamingManager::LogViewLocationChange

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1909 · function

```
void FRenderAssetStreamingManager::LogViewLocationChange()
```

AST · строки 1909–1929

```
1911 Ветка препроцессора — #if STREAMING_LOG_VIEWCHANGES
1912   Объявляет — static bool bWasLocationOveridden = false;
1913   Объявляет — bool bIsLocationOverridden = false;
1914   Цикл — for ( int32 ViewIndex=0; ViewIndex < CurrentViewInfos.Num(); ++ViewIndex )
1916     Объявляет — FStreamingViewInfo& ViewInfo = CurrentViewInfos[ViewIndex];
1917     Если ( ViewInfo.bOverrideLocation )
1919       Записывает в bIsLocationOverridden значение true
1920       Выходит из ближайшего цикла или switch — break;
1923   Если ( bIsLocationOverridden != bWasLocationOveridden )
1925     Вызывает UE_LOGF(LogContentStreaming, Log, "Texture streaming view location is now %ls.", bIsLocationOverridden ? TEXT("OVERRIDDEN") : TEXT("normal") )
1926     Записывает в bWasLocationOveridden значение bIsLocationOverridden
```

<a id="sym-1355060"></a>

## FUpdateStreamingRenderAssetsTask::FUpdateStreamingRenderAssetsTask

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1950 · function

```
FUpdateStreamingRenderAssetsTask::FUpdateStreamingRenderAssetsTask(FRenderAssetStreamingManager * InManager,int32 InStageIdx,int32 InNumUpdateStages)
```

AST · строки 1950–1955

```
1951 Инициализирует — : Manager(InManager) , StageIdx(InStageIdx) , NumUpdateStages(InNumUpdateStages)
1954 Пустое тело функции.
```

<a id="sym-1355061"></a>

## FUpdateStreamingRenderAssetsTask::GetStatId

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1956 · function

```
TStatId FUpdateStreamingRenderAssetsTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FUpdateStreamingRenderAssetsTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 1956–1959

```
1958 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FUpdateStreamingRenderAssetsTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1355062"></a>

## FUpdateStreamingRenderAssetsTask::GetDesiredThread

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1960 · function

```
ENamedThreads::Type FUpdateStreamingRenderAssetsTask::GetDesiredThread()
```

Границы Ctags · строки 1960–1963

```
1962 Возвращает ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1355063"></a>

## FUpdateStreamingRenderAssetsTask::GetSubsequentsMode

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1964 · function

```
ESubsequentsMode::Type FUpdateStreamingRenderAssetsTask::GetSubsequentsMode()
```

Границы Ctags · строки 1964–1967

```
1966 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1355064"></a>

## FUpdateStreamingRenderAssetsTask::DoTask

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1968 · function

```
void FUpdateStreamingRenderAssetsTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1968–1972

```
1970 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
1971 Вызывает Manager->UpdateStreamingRenderAssets(StageIdx, NumUpdateStages, true)
```

<a id="sym-1355065"></a>

## FRenderAssetStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 1975 · function

```
void FRenderAssetStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST с фрагментами · строки 1975–2163

```
1977 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
1978 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
1980 Вызывает SCOPE_CYCLE_COUNTER(STAT_RenderAssetStreaming_GameThreadUpdateTime)
1981 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RenderAssetStreaming)
1982 Вызывает CSV_SCOPED_SET_WAIT_STAT(RenderAssetStreaming)
1984 Объявляет — const bool bUseThreadingForPerf = FApp::ShouldUseThreadingForPerformance();
1986 Вызывает LogViewLocationChange()
1987 Вызывает STAT(DisplayedStats.Apply();)
1989 Объявляет — float StreamingPoolStat = ((float)(DisplayedStats.RequiredPool + (GPoolSizeVRAMPercentage > 0 ? 0 : DisplayedStats.NonStreamingMips)));
1990 Вызывает CSV_CUSTOM_STAT(TextureStreaming, StreamingPool, StreamingPoolStat / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1991 Вызывает CSV_CUSTOM_STAT(TextureStreaming, SafetyPool, ((float)DisplayedStats.SafetyPool) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1992 Вызывает CSV_CUSTOM_STAT(TextureStreaming, TemporaryPool, ((float)DisplayedStats.TemporaryPool) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1993 Вызывает CSV_CUSTOM_STAT(TextureStreaming, CachedMips, ((float)DisplayedStats.CachedMips) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1994 Вызывает CSV_CUSTOM_STAT(TextureStreaming, WantedMips, ((float)DisplayedStats.WantedMips) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1995 Вызывает CSV_CUSTOM_STAT(TextureStreaming, ResidentMeshMem, ((float)DisplayedStats.ResidentMeshMem) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1996 Вызывает CSV_CUSTOM_STAT(TextureStreaming, StreamedMeshMem, ((float)DisplayedStats.StreamedMeshMem) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1997 Вызывает CSV_CUSTOM_STAT(TextureStreaming, NonStreamingMips, ((float)DisplayedStats.NonStreamingMips) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
1998 Вызывает CSV_CUSTOM_STAT(TextureStreaming, PendingStreamInData, ((float)DisplayedStats.PendingRequests) / (1024.0f * 1024.0f), ECsvCustomStatOp::Set)
2000 Объявляет — float DesiredDataLoadedPct = StreamingPoolStat == 0.0f ? 0.0f : 100.0f * (float)DisplayedStats.WantedMips / StreamingPoolStat;
2001 Вызывает CSV_CUSTOM_STAT(TextureStreaming, DesiredDataLoadedPercent, DesiredDataLoadedPct, ECsvCustomStatOp::Set)
2003 Вызывает RenderAssetInstanceAsyncWork->EnsureCompletion()
2005 Если (NumRenderAssetProcessingStages <= 0 || bProcessEverything)
2007   Если (!AsyncWork->IsDone())
2009     Вызывает AsyncWork->EnsureCompletion()
2012   Записывает в ProcessingStage значение 0
2013   Записывает в NumRenderAssetProcessingStages значение Settings.FramesForFullUpdate
2016   Вызывает SetLastUpdateTime()
2017   Вызывает UpdateStreamingRenderAssets(0, 1)
2019   Вызывает UpdatePendingStates(true)
2020   Вызывает PrepareAsyncTask(bProcessEverything || Settings.bStressTest)
2021   Вызывает AsyncWork->StartSynchronousTask()
2023   Вызывает TickFastResponseAssets()
2025   Вызывает StreamRenderAssets(bProcessEverything)
2028   Вызывает AsyncWork->GetTask().ReleaseAsyncViews()
2030   Вызывает STAT(GatheredStats.SetupAsyncTaskCycles = 0)
2031   Вызывает STAT(GatheredStats.UpdateStreamingDataCycles = 0)
2032   Вызывает STAT(GatheredStats.StreamRenderAssetsCycles = 0)
2033   Вызывает STAT(GatheredStats.CallbacksCycles = 0)
2034   Ветка препроцессора — #if STATS
2035     Вызывает UpdateStats()
2036     Ветка препроцессора — #elif UE_WITH_RENDER_ASSET_STREAMING_CSV_STATS
2037       Вызывает UpdateCSVOnlyStats()
2040 Иначе
2040   Если (ProcessingStage == 0)
2042     Вызывает STAT(GatheredStats.SetupAsyncTaskCycles = -(int32)FPlatformTime::Cycles();)
2044     Записывает в NumRenderAssetProcessingStages значение Settings.FramesForFullUpdate
2046     Если (!AsyncWork->IsDone())
2048       Вызывает AsyncWork->EnsureCompletion()
2052     Вызывает UpdatePendingStates(false)
2053     Вызывает PrepareAsyncTask(bProcessEverything || Settings.bStressTest)
2054     Вызывает AsyncWork->StartBackgroundTask(CVarUseBackgroundThreadPool.GetValueOnGameThread() ? GBackgroundPriorityThreadPool : GThreadPool)
2055     Вызывает TickFastResponseAssets()
2056     Операция — ++ProcessingStage
2058     Вызывает STAT(GatheredStats.SetupAsyncTaskCycles += FPlatformTime::Cycles();)
2060   Иначе
2060     Если (ProcessingStage <= NumRenderAssetProcessingStages)
2062       Фрагмент с неоднозначным синтаксисом — STAT(int32 StartTime = (int32)FPlatformTime::Cycles();)
2064       Если (PendingStreamingRenderAssets.Num() > 0 && CVarProcessAddedRenderAssetsAfterAsyncWork.GetValueOnGameThread() && AsyncWork->IsDone())
2068         Вызывает ProcessAddedRenderAssets()
2071       Если (ProcessingStage == 1)
2073         Вызывает SetLastUpdateTime()
2076       Вызывает TickFastResponseAssets()
2083       Объявляет — const bool bOverlappedExecution = bUseThreadingForPerf && CVarStreamingOverlapAssetAndLevelTicks.GetValueOnGameThread();
2084       Если (bOverlappedExecution)
2086         Если (StreamingRenderAssetsSyncEvent.IsValid() && StreamingRenderAssetsSyncEvent->IsComplete())
2088           Записывает в StreamingRenderAssetsSyncEvent значение nullptr
2091         Записывает в StreamingRenderAssetsSyncEvent значение TGraphTask<FUpdateStreamingRenderAssetsTask>::CreateTask(nullptr, ENamedThreads::GameThread) .ConstructAndDispatchWhenReady(this, ProcessingStage - 1, NumRenderAssetProcessingStages)
2094       Иначе
2096         Вызывает UpdateStreamingRenderAssets(ProcessingStage - 1, NumRenderAssetProcessingStages)
2099       Вызывает IncrementalUpdate(1.f / (float)FMath::Max(NumRenderAssetProcessingStages - 1, 1), true)
2100       Операция — ++ProcessingStage
2102       Вызывает STAT(GatheredStats.UpdateStreamingDataCycles = FMath::Max<uint32>(ProcessingStage > 2 ? GatheredStats.UpdateStreamingDataCycles : 0, FPlatformTime::Cycles() - StartTime);)
2104     Иначе
2104       Если (AsyncWork->IsDone())
2106         Вызывает STAT(GatheredStats.StreamRenderAssetsCycles = -(int32)FPlatformTime::Cycles();)
2108         Если (PendingStreamingRenderAssets.Num() > 0 && CVarProcessAddedRenderAssetsAfterAsyncWork.GetValueOnGameThread())
2112           Вызывает ProcessAddedRenderAssets()
2116         Перебор — for (int32 TextureIndex : InflightRenderAssets)
2118           Вызывает StreamingRenderAssets[TextureIndex].UpdateStreamingStatus()
2121         Вызывает TickFastResponseAssets()
2123         Вызывает StreamRenderAssets(bProcessEverything)
2125         Вызывает AsyncWork->GetTask().ReleaseAsyncViews()
2126         Вызывает IncrementalUpdate(1.f / (float)FMath::Max(NumRenderAssetProcessingStages - 1, 1), true)
2128         Если (!FSimpleStreamableAssetManager::IsEnabled())
2130           Вызывает DynamicComponentManager.PrepareAsyncView()
2133         Записывает в ProcessingStage значение 0
2135         Вызывает STAT(GatheredStats.StreamRenderAssetsCycles += FPlatformTime::Cycles();)
2136         Ветка препроцессора — #if STATS
2137           Вызывает UpdateStats()
2138           Ветка препроцессора — #elif UE_WITH_RENDER_ASSET_STREAMING_CSV_STATS
2139             Вызывает UpdateCSVOnlyStats()
2143 Если (!bProcessEverything)
2145   Вызывает ProcessPendingMipCopyRequests()
2148 Вызывает TickDeferredMipLevelChangeCallbacks()
2150 Если (GEnableAssetUpdateAbandons && GTickAbandonedRenderAssetUpdatesOnStreamingUpdate)
2152   Вызывает AbandonedRenderAssetUpdateManager.TickAbandoned()
2155 Если (bUseThreadingForPerf)
2157   Вызывает RenderAssetInstanceAsyncWork->StartBackgroundTask(GThreadPool)
2159 Иначе
2161   Вызывает RenderAssetInstanceAsyncWork->StartSynchronousTask()
```

<a id="sym-1355066"></a>

## FRenderAssetStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2172 · function

```
int32 FRenderAssetStreamingManager::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST · строки 2172–2218

```
2174 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2175 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
2176 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRenderAssetStreamingManager_BlockTillAllRequestsFinished)
2178 Объявляет — double StartTime = FPlatformTime::Seconds();
2180 Цикл с условием — while (ensure(!IsAssetStreamingSuspended()))
2183   Если (CVarSyncStatesWhenBlocking.GetValueOnGameThread() != 0)
2185     Вызывает SyncStates(true)
2188   Объявляет — int32 NumOfInFlights = 0;
2190   Перебор — for (FStreamingRenderAsset& StreamingRenderAsset : StreamingRenderAssets)
2192     Объявляет — const bool bValid = StreamingRenderAsset.UpdateStreamingStatus().IsValid();
2193     Если (bValid && StreamingRenderAsset.RequestedMips != StreamingRenderAsset.ResidentMips)
2195       Операция — ++NumOfInFlights
2199   Если (NumOfInFlights && (TimeLimit == 0 || (float)(FPlatformTime::Seconds() - StartTime) < TimeLimit))
2201     Вызывает FlushRenderingCommands()
2202     Вызывает FPlatformProcess::Sleep(RENDER_ASSET_STREAMING_SLEEP_DT)
2204   Иначе
2206     Если (bLogResults)
2208       Объявляет — float BlockedMillis = (float)(FPlatformTime::Seconds() - StartTime) * 1000;
2209       Если ( BlockedMillis > 0.1f )
2211         Вызывает UE_LOGF(LogContentStreaming, Log, "Blocking on texture streaming: %.1f ms (%d still in flight)", BlockedMillis, NumOfInFlights)
2214     Возвращает NumOfInFlights
2217 Возвращает 0
```

<a id="sym-1355067"></a>

## FRenderAssetStreamingManager::GetObjectReferenceBounds

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2220 · function

```
void FRenderAssetStreamingManager::GetObjectReferenceBounds(const UObject * RefObject,TArray<FBox> & AssetBoxes)
```

AST · строки 2220–2259

```
2222 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2223 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRenderAssetStreamingManager_GetObjectReferenceBounds)
2225 Объявляет — const UStreamableRenderAsset* RenderAsset = Cast<const UStreamableRenderAsset>(RefObject);
2226 Если (RenderAsset && !FSimpleStreamableAssetManager::IsEnabled())
2228   Перебор — for (FLevelRenderAssetManager *LevelManager : LevelRenderAssetManagers)
2230     Если (LevelManager == nullptr)
2232       Переходит к следующей итерации — continue;
2235     Объявляет — const FRenderAssetInstanceView* View = LevelManager->GetRawAsyncView();
2236     Если (View)
2238       Цикл — for (auto It = View->GetElementIterator(RenderAsset); It; ++It)
2240         Вызывает AssetBoxes.Add(It.GetBounds().GetBox())
2245   Объявляет — const FRenderAssetInstanceView* View = DynamicComponentManager.GetAsyncView(false);
2246   Если (View)
2248     Цикл — for (auto It = View->GetElementIterator(RenderAsset); It; ++It)
2250       Вызывает AssetBoxes.Add(It.GetBounds().GetBox())
2255 Если (RenderAsset && FSimpleStreamableAssetManager::IsEnabled())
2257   Вызывает FSimpleStreamableAssetManager::GetAssetReferenceBounds(RenderAsset, AssetBoxes)
```

<a id="sym-1355068"></a>

## IsLevelManagerValid

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2261 · function

```
bool IsLevelManagerValid(const FLevelRenderAssetManager * LevelManager)
```

AST · строки 2261–2264

```
2263 Возвращает LevelManager && LevelManager->IsInitialized() && LevelManager->HasRenderAssetReferences() && LevelManager->GetLevel()->bIsVisible
```

<a id="sym-1355069"></a>

## GatherComponentsFromView

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2266 · function

```
void GatherComponentsFromView(const UStreamableRenderAsset * RenderAsset,const FRenderAssetInstanceView * View,const TFunction<bool (const IPrimitiveComponent *)> & ShouldChoose,TArray<const IPrimitiveComponent * > & OutComps)
```

AST · строки 2266–2283

```
2272 Если (View)
2274   Цикл — for (FRenderAssetInstanceView::FRenderAssetLinkConstIterator It = View->GetElementIterator(RenderAsset); It; ++It)
2276     Объявляет — const IPrimitiveComponent* Comp = It.GetComponent();
2277     Если (Comp && ShouldChoose(Comp))
2279       Вызывает OutComps.Add(Comp)
```

<a id="sym-1355070"></a>

## FRenderAssetStreamingManager::GetAssetComponents

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2285 · function

```
void FRenderAssetStreamingManager::GetAssetComponents(const UStreamableRenderAsset * RenderAsset,TArray<const IPrimitiveComponent * > & OutComps,TFunction<bool (const IPrimitiveComponent *)> ShouldChoose)
```

AST · строки 2285–2319

```
2287 Вызывает checkSlow(IsInGameThread())
2289 Если (FSimpleStreamableAssetManager::IsEnabled())
2291   Завершает вызов без значения
2294 Если (RenderAsset && RenderAsset->StreamingIndex >= 0)
2296   Объявляет — UE::TScopeLock Lock(CriticalSection);
2297   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRenderAssetStreamingManager_GetAssetComponents)
2299   Объявляет — const int32 Idx = RenderAsset->StreamingIndex;
2300   Вызывает check(AsyncUnsafeStreamingRenderAssets.IsValidIndex(Idx) && AsyncUnsafeStreamingRenderAssets[Idx].RenderAsset == RenderAsset)
2301   Объявляет — const FStreamingRenderAsset& StreamingRenderAsset = AsyncUnsafeStreamingRenderAssets[Idx];
2303   Цикл — for (TConstSetBitIterator<> It(StreamingRenderAsset.LevelIndexUsage); It; ++It)
2305     Объявляет — const int32 LevelIdx = It.GetIndex();
2306     Вызывает check(LevelRenderAssetManagers.IsValidIndex(LevelIdx))
2307     Объявляет — FLevelRenderAssetManager* LevelManager = LevelRenderAssetManagers[LevelIdx];
2309     Если (IsLevelManagerValid(LevelManager))
2311       Объявляет — const FRenderAssetInstanceView* StaticInstancesView = LevelManager->GetRawAsyncView();
2312       Вызывает GatherComponentsFromView(RenderAsset, StaticInstancesView, ShouldChoose, OutComps)
2316   Объявляет — const FRenderAssetInstanceView* DynamicInstancesView = DynamicComponentManager.GetGameThreadView();
2317   Вызывает GatherComponentsFromView(RenderAsset, DynamicInstancesView, ShouldChoose, OutComps)
```

<a id="sym-1355071"></a>

## FRenderAssetStreamingManager::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2321 · function

```
void FRenderAssetStreamingManager::PropagateLightingScenarioChange()
```

AST · строки 2321–2351

```
2323 Если (FSimpleStreamableAssetManager::IsEnabled())
2325   Завершает вызов без значения
2328 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2329 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRenderAssetStreamingManager_PropagateLightingScenarioChange)
2333 Объявляет — TArray<ULevel*, TInlineAllocator<32> > Levels;
2334 Вызывает check(!LevelRenderAssetManagersLock)
2335 Перебор — for (FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
2337   Если (LevelManager!=nullptr)
2339     Вызывает Levels.Push(LevelManager->GetLevel())
2340     Вызывает LevelManager->Remove(nullptr)
2341     Операция — delete LevelManager
2345 Вызывает LevelRenderAssetManagers.Empty()
2347 Перебор — for (ULevel* Level : Levels)
2349   Вызывает AddLevel(Level)
```

<a id="sym-1355072"></a>

## FRenderAssetStreamingManager::AddRenderedTextureStats

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2353 · function

```
void FRenderAssetStreamingManager::AddRenderedTextureStats(TMap<FString,FRenderedTextureStats> & OutRenderedTextureStats)
```

AST · строки 2353–2381

```
2355 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2357 Перебор — for (const FStreamingRenderAsset& StreamingRenderAsset : AsyncUnsafeStreamingRenderAssets)
2359   Объявляет — const UStreamableRenderAsset* RenderAsset = StreamingRenderAsset.RenderAsset;
2360   Если (RenderAsset == nullptr || StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::UseUnkownRefHeuristic) || StreamingRenderAsset.RenderAssetType != EStreamableRenderAssetType::Texture || StreamingRenderAsset.LastRenderTime == UE_MAX_FLT)
2363     Переходит к следующей итерации — continue;
2366   Объявляет — const int32 MipArrayIndex = FMath::Max(0, StreamingRenderAsset.MaxAllowedMips - StreamingRenderAsset.ResidentMips);
2367   Объявляет — FRenderedTextureStats* Stats = OutRenderedTextureStats.Find(RenderAsset->GetName());
2368   Если (Stats != nullptr)
2371     Записывает в Stats->MaxMipLevelShown значение MipArrayIndex < Stats->MaxMipLevelShown ? MipArrayIndex : Stats->MaxMipLevelShown
2373   Иначе
2375     Объявляет — FRenderedTextureStats NewStats;
2376     Записывает в NewStats.MaxMipLevelShown значение MipArrayIndex
2377     Записывает в NewStats.TextureGroup значение UTexture::GetTextureGroupString(static_cast<TextureGroup>(StreamingRenderAsset.LODGroup))
2378     Вызывает OutRenderedTextureStats.Add(RenderAsset->GetName(), NewStats)
```

<a id="sym-1355073"></a>

## FRenderAssetStreamingManager::OnRenderAssetUpdateAbandoned

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2383 · function

```
void FRenderAssetStreamingManager::OnRenderAssetUpdateAbandoned(UStreamableRenderAsset * OwningRenderAsset,TRefCountPtr<class FRenderAssetUpdate> & RenderAssetUpdate)
```

AST · строки 2383–2387

```
2385 Вызывает check(GEnableAssetUpdateAbandons)
2386 Вызывает AbandonedRenderAssetUpdateManager.OnAbandoned(OwningRenderAsset, RenderAssetUpdate)
```

<a id="sym-1355074"></a>

## FRenderAssetStreamingManager::HandleDumpTextureStreamingStatsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2391 · function

```
bool FRenderAssetStreamingManager::HandleDumpTextureStreamingStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2391–2416

```
2393 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2395 Объявляет — float CurrentOccupancyPct = 0.f;
2396 Объявляет — float TargetOccupancyPct = 0.f;
2397 Если (DisplayedStats.StreamingPool > 0)
2399   Записывает в CurrentOccupancyPct значение 100.f * (DisplayedStats.WantedMips / (float)DisplayedStats.StreamingPool)
2400   Записывает в TargetOccupancyPct значение 100.f * (DisplayedStats.RequiredPool / (float)DisplayedStats.StreamingPool)
2403 Объявляет — float StreamingPoolMB = DisplayedStats.StreamingPool / 1024.f / 1024.f;
2406 Вызывает Ar.Logf(TEXT("--------------------------------------------------------"))
2407 Вызывает Ar.Logf(TEXT("Texture Streaming Stats:") )
2408 Вызывает Ar.Logf(TEXT("Total Pool Size (aka RenderAssetPool) = %.2f MB"), DisplayedStats.RenderAssetPool / 1024.f / 1024.f)
2409 Вызывает Ar.Logf(TEXT("Non-Streaming Mips = %.2f MB"), DisplayedStats.NonStreamingMips / 1024.f / 1024.f)
2410 Вызывает Ar.Logf(TEXT("Remaining Streaming Pool Size = %.2f MB"), StreamingPoolMB)
2411 Вызывает Ar.Logf(TEXT("Streaming Assets, Current/Pool = %.2f / %.2f MB (%d%%)"), DisplayedStats.WantedMips / 1024.f / 1024.f, StreamingPoolMB, FMath::RoundToInt(CurrentOccupancyPct))
2412 Вызывает Ar.Logf(TEXT("Streaming Assets, Target/Pool =  %.2f / %.2f MB (%d%%)"), DisplayedStats.RequiredPool / 1024.f / 1024.f, StreamingPoolMB, FMath::RoundToInt(TargetOccupancyPct))
2413 Вызывает Ar.Logf(TEXT("--------------------------------------------------------"))
2415 Возвращает true
```

<a id="sym-1355075"></a>

## FRenderAssetStreamingManager::HandleListStreamingRenderAssetsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2418 · function

```
bool FRenderAssetStreamingManager::HandleListStreamingRenderAssetsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2418–2569

```
2420 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2421 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
2423 Вызывает SyncStates(true)
2425 Объявляет — const bool bShouldOnlyListUnkownRef = FParse::Command(&Cmd, TEXT("UNKOWNREF"));
2426 Объявляет — EStreamableRenderAssetType ListAssetType = EStreamableRenderAssetType::None;
2428 Объявляет — FString AssetTypeStr;
2429 Если (FParse::Value(Cmd, TEXT("AssetType="), AssetTypeStr))
2431   Если (AssetTypeStr == TEXT("Texture"))
2433     Записывает в ListAssetType значение EStreamableRenderAssetType::Texture
2435   Иначе
2435     Если (AssetTypeStr == TEXT("StaticMesh"))
2437       Записывает в ListAssetType значение EStreamableRenderAssetType::StaticMesh
2439     Иначе
2439       Если (AssetTypeStr == TEXT("SkeletalMesh"))
2441         Записывает в ListAssetType значение EStreamableRenderAssetType::SkeletalMesh
2447 Объявляет — TMap<FString, int32> SortedRenderAssets;
2448 Цикл — for ( int32 Idx=0; Idx < StreamingRenderAssets.Num(); ++Idx)
2450   Объявляет — const FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[Idx];
2451   Если (!StreamingRenderAsset.RenderAsset)
2451     Переходит к следующей итерации — continue;
2452   Если (bShouldOnlyListUnkownRef && !StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::UseUnkownRefHeuristic))
2452     Переходит к следующей итерации — continue;
2454   Вызывает SortedRenderAssets.Add(StreamingRenderAsset.RenderAsset->GetFullName(), Idx)
2457 Вызывает SortedRenderAssets.KeySort(TLess<FString>())
2459 Цикл — for (TMap<FString, int32>::TConstIterator It(SortedRenderAssets); It; ++It)
2461   Объявляет — const FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[It.Value()];
2462   Объявляет — const UStreamableRenderAsset* RenderAsset = StreamingRenderAsset.RenderAsset;
2463   Объявляет — const FStreamableRenderResourceState ResourceState = RenderAsset->GetStreamableResourceState();
2464   Объявляет — const EStreamableRenderAssetType AssetType = StreamingRenderAsset.RenderAssetType;
2466   Если (ListAssetType != EStreamableRenderAssetType::None && ListAssetType != AssetType)
2468     Переходит к следующей итерации — continue;
2471   Вызывает UE_LOGF(LogContentStreaming, Log, "%ls [%d] : %ls", FStreamingRenderAsset::GetStreamingAssetTypeStr(AssetType), It.Value(), *RenderAsset->GetFullName())
2476   Объявляет — const int32 CurrentMipIndex = ResourceState.LODCountToAssetFirstLODIdx(ResourceState.NumResidentLODs);
2477   Объявляет — const int32 WantedMipIndex = ResourceState.LODCountToAssetFirstLODIdx(StreamingRenderAsset.GetPerfectWantedMips());
2478   Объявляет — const int32 MaxAllowedMipIndex = ResourceState.LODCountToAssetFirstLODIdx(StreamingRenderAsset.MaxAllowedMips);
2480   Объявляет — FTexturePlatformData** TexturePlatformData = Cast<UTexture>(RenderAsset) ? const_cast<UTexture*>(Cast<UTexture>(RenderAsset))->GetRunningPlatformData() : nullptr;
2481   Если (AssetType == EStreamableRenderAssetType::Texture && TexturePlatformData && *TexturePlatformData)
2483     Если ((*TexturePlatformData)->VTData)
2489       Объявляет — const UTexture2D* Texture2D = Cast<UTexture2D>(RenderAsset);
2490       Объявляет — const int32 SizeX = Texture2D ? Texture2D->GetSizeX() : 0;
2491       Объявляет — const int32 SizeY = Texture2D ? Texture2D->GetSizeY() : 0;
2492       Объявляет — const int32 NumVTMips = (*TexturePlatformData)->GetNumVTMips();
2493       Объявляет — const float LastRenderTime = StreamingRenderAsset.LastRenderTime;
2495       Вызывает UE_LOGF(LogContentStreaming, Log, "    [VT] Size=%dx%d NumVTMips=%d CurrentLOD=%d WantedLOD=%d MaxAllowedLOD=%d LastRenderTime=%ls BudgetBias=%d Group=%ls", SizeX, SizeY, NumVTMips, CurrentMipIndex, WantedMipIndex, MaxAllowedMipIndex, LastRenderTime == UE_MAX_FLT ? TEXT("NotTracked") : *FString::Printf(TEXT("%.3f"), LastRenderTime), StreamingRenderAsset.BudgetMipBias, UTexture::GetTextureGroupString(static_cast<TextureGroup>(StreamingRenderAsset.LODGroup)))
2502     Иначе
2504       Объявляет — const UTexture2D* Texture2D = Cast<UTexture2D>(RenderAsset);
2505       Объявляет — const UVolumeTexture* VolumeTexture = Cast<UVolumeTexture>(RenderAsset);
2506       Объявляет — const UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(RenderAsset);
2507       Объявляет — const TIndirectArray<struct FTexture2DMipMap>& TextureMips = (*TexturePlatformData)->Mips;
2509       Объявляет — auto OutputMipsString = [&](int32 OutputIndex)->FString { const FTexture2DMipMap& OutputMips = TextureMips[OutputIndex]; if (Texture2D) { return FString::Printf(TEXT("%dx%d"), OutputMips.SizeX, OutputMips.SizeY); } else if (VolumeTexture) { return FString::Printf(TEXT("%dx%dx%d"), OutputMips.SizeX, OutputMips.SizeY, OutputMips.SizeZ); } else if (Texture2DArray) { return FString::Printf(TEXT("%dx%d*%d"), OutputMips.SizeX, OutputMips.SizeY, OutputMips.SizeZ); } else // Unkown type fallback { return FString::Printf(TEXT("%d?%d?%d"), OutputMips.SizeX, OutputMips.SizeY, OutputMips.SizeZ); } };
2530       Если (StreamingRenderAsset.LastRenderTime != UE_MAX_FLT)
2532         Вызывает UE_LOGF(LogContentStreaming, Log, "    Current=%ls  Wanted=%ls MaxAllowed=%ls LastRenderTime=%.3f BudgetBias=%d Group=%ls", *OutputMipsString(CurrentMipIndex), *OutputMipsString(WantedMipIndex), *OutputMipsString(MaxAllowedMipIndex), StreamingRenderAsset.LastRenderTime, StreamingRenderAsset.BudgetMipBias, UTexture::GetTextureGroupString(static_cast<TextureGroup>(StreamingRenderAsset.LODGroup)))
2537       Иначе
2539         Вызывает UE_LOGF(LogContentStreaming, Log, "    Current=%ls Wanted=%ls MaxAllowed=%ls BudgetBias=%d Group=%ls", *OutputMipsString(CurrentMipIndex), *OutputMipsString(WantedMipIndex), *OutputMipsString(MaxAllowedMipIndex), StreamingRenderAsset.BudgetMipBias, UTexture::GetTextureGroupString(static_cast<TextureGroup>(StreamingRenderAsset.LODGroup)))
2546   Иначе
2548     Объявляет — const float LastRenderTime = StreamingRenderAsset.LastRenderTime;
2549     Объявляет — const UStaticMesh* StaticMesh = Cast<UStaticMesh>(RenderAsset);
2550     Объявляет — FString LODGroupName = "Unknown";
2551     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2552       Если (StaticMesh)
2554         Записывает в LODGroupName значение StaticMesh->GetLODGroup().ToString()
2557     Вызывает UE_LOGF(LogContentStreaming, Log, "    CurrentLOD=%d WantedLOD=%d MaxAllowedLOD=%d NumLODs=%d NumForcedLODs=%d LastRenderTime=%ls BudgetBias=%d Group=%ls", CurrentMipIndex, WantedMipIndex, MaxAllowedMipIndex, ResourceState.MaxNumLODs, StreamingRenderAsset.NumForcedMips, LastRenderTime == UE_MAX_FLT ? TEXT("NotTracked") : *FString::Printf(TEXT("%.3f"), LastRenderTime), StreamingRenderAsset.BudgetMipBias, *LODGroupName)
2568 Возвращает true
```

<a id="sym-1355076"></a>

## FRenderAssetStreamingManager::HandleListStreamingRenderAssetsCommand::__anon1f9cc4070802

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2510 · function

```
FString FRenderAssetStreamingManager::HandleListStreamingRenderAssetsCommand::__anon1f9cc4070802(int32 OutputIndex)
```

Лямбда AST · строки 2510–2528

```
2509 Захват лямбды — [&]
2511 Объявляет — const FTexture2DMipMap& OutputMips = TextureMips[OutputIndex];
2512 Если (Texture2D)
2514   Возвращает FString::Printf(TEXT("%dx%d"), OutputMips.SizeX, OutputMips.SizeY)
2516 Иначе
2516   Если (VolumeTexture)
2518     Возвращает FString::Printf(TEXT("%dx%dx%d"), OutputMips.SizeX, OutputMips.SizeY, OutputMips.SizeZ)
2520   Иначе
2520     Если (Texture2DArray)
2522       Возвращает FString::Printf(TEXT("%dx%d*%d"), OutputMips.SizeX, OutputMips.SizeY, OutputMips.SizeZ)
2524     Иначе
2526       Возвращает FString::Printf(TEXT("%d?%d?%d"), OutputMips.SizeX, OutputMips.SizeY, OutputMips.SizeZ)
```

<a id="sym-1355077"></a>

## FRenderAssetStreamingManager::HandleResetMaxEverRequiredRenderAssetMemoryCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2571 · function

```
bool FRenderAssetStreamingManager::HandleResetMaxEverRequiredRenderAssetMemoryCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2571–2578

```
2573 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2575 Вызывает Ar.Logf(TEXT("OldMax: %u MaxEverRequired Reset."), MaxEverRequired)
2576 Вызывает ResetMaxEverRequired()
2577 Возвращает true
```

<a id="sym-1355078"></a>

## FRenderAssetStreamingManager::HandleLightmapStreamingFactorCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2580 · function

```
bool FRenderAssetStreamingManager::HandleLightmapStreamingFactorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2580–2592

```
2582 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2584 Объявляет — FString FactorString(FParse::Token(Cmd, 0));
2585 Объявляет — float NewFactor = ( FactorString.Len() > 0 ) ? FCString::Atof(*FactorString) : GLightmapStreamingFactor;
2586 Если ( NewFactor >= 0.0f )
2588   Записывает в GLightmapStreamingFactor значение NewFactor
2590 Вызывает Ar.Logf( TEXT("Lightmap streaming factor: %.3f (lower values makes streaming more aggressive)."), GLightmapStreamingFactor )
2591 Возвращает true
```

<a id="sym-1355079"></a>

## FRenderAssetStreamingManager::HandleCancelRenderAssetStreamingCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2594 · function

```
bool FRenderAssetStreamingManager::HandleCancelRenderAssetStreamingCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2594–2602

```
2596 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2598 Вызывает UTexture::CancelPendingTextureStreaming()
2599 Вызывает UStaticMesh::CancelAllPendingStreamingActions()
2600 Вызывает USkeletalMesh::CancelAllPendingStreamingActions()
2601 Возвращает true
```

<a id="sym-1355080"></a>

## FRenderAssetStreamingManager::HandleShadowmapStreamingFactorCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2604 · function

```
bool FRenderAssetStreamingManager::HandleShadowmapStreamingFactorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2604–2616

```
2606 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2608 Объявляет — FString FactorString(FParse::Token(Cmd, 0));
2609 Объявляет — float NewFactor = ( FactorString.Len() > 0 ) ? FCString::Atof(*FactorString) : GShadowmapStreamingFactor;
2610 Если ( NewFactor >= 0.0f )
2612   Записывает в GShadowmapStreamingFactor значение NewFactor
2614 Вызывает Ar.Logf( TEXT("Shadowmap streaming factor: %.3f (lower values makes streaming more aggressive)."), GShadowmapStreamingFactor )
2615 Возвращает true
```

<a id="sym-1355081"></a>

## FRenderAssetStreamingManager::HandleNumStreamedMipsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2618 · function

```
bool FRenderAssetStreamingManager::HandleNumStreamedMipsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2618–2651

```
2620 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2622 Объявляет — FString NumTextureString(FParse::Token(Cmd, 0));
2623 Объявляет — FString NumMipsString(FParse::Token(Cmd, 0));
2624 Объявляет — FString LODGroupType(FParse::Token(Cmd, false));
2625 Объявляет — int32 LODGroup = ( NumTextureString.Len() > 0 ) ? FCString::Atoi(*NumTextureString) : MAX_int32;
2626 Объявляет — int32 NumMips = ( NumMipsString.Len() > 0 ) ? FCString::Atoi(*NumMipsString) : MAX_int32;
2627 Если ((LODGroupType == TEXT("") || LODGroupType == TEXT("Texture")) && LODGroup >= 0 && LODGroup < TEXTUREGROUP_MAX)
2629   Объявляет — FTextureLODGroup& TexGroup = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetTextureLODGroup(TextureGroup(LODGroup));
2630   Если ( NumMips >= -1 && NumMips <= MAX_TEXTURE_MIP_COUNT )
2632     Записывает в TexGroup.NumStreamedMips значение NumMips
2634   Вызывает Ar.Logf( TEXT("%s.NumStreamedMips = %d"), UTexture::GetTextureGroupString(TextureGroup(LODGroup)), TexGroup.NumStreamedMips )
2636 Иначе
2636   Если (LODGroupType == TEXT("StaticMesh"))
2639     Вызывает Ar.Logf(TEXT("NumStreamedMips command is not implemented for static mesh yet"))
2641   Иначе
2641     Если (LODGroupType == TEXT("SkeletalMesh"))
2644       Вызывает Ar.Logf(TEXT("NumStreamedMips command is not implemented for skeletal mesh yet"))
2646     Иначе
2648       Вызывает Ar.Logf( TEXT("Usage: NumStreamedMips LODGroupIndex <N> [Texture|StaticMesh|SkeletalMesh]") )
2650 Возвращает true
```

<a id="sym-1355082"></a>

## FRenderAssetStreamingManager::HandleTrackRenderAssetCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2653 · function

```
bool FRenderAssetStreamingManager::HandleTrackRenderAssetCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2653–2663

```
2655 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2657 Объявляет — FString AssetName(FParse::Token(Cmd, 0));
2658 Если ( TrackRenderAsset(AssetName) )
2660   Вызывает Ar.Logf(TEXT("Textures or meshes containing \"%s\" are now tracked."), *AssetName)
2662 Возвращает true
```

<a id="sym-1355083"></a>

## FRenderAssetStreamingManager::HandleListTrackedRenderAssetsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2665 · function

```
bool FRenderAssetStreamingManager::HandleListTrackedRenderAssetsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2665–2673

```
2667 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2669 Объявляет — FString NumAssetString(FParse::Token(Cmd, 0));
2670 Объявляет — int32 NumAssets = (NumAssetString.Len() > 0) ? FCString::Atoi(*NumAssetString) : -1;
2671 Вызывает ListTrackedRenderAssets(Ar, NumAssets)
2672 Возвращает true
```

<a id="sym-1355084"></a>

## SqrtKeepMax

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2675 · function

```
float SqrtKeepMax(float V)
```

AST · строки 2675–2678

```
2677 Возвращает V == FLT_MAX ? FLT_MAX : FMath::Sqrt(V)
```

<a id="sym-1355085"></a>

## FRenderAssetStreamingManager::HandleDebugTrackedRenderAssetsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2680 · function

```
bool FRenderAssetStreamingManager::HandleDebugTrackedRenderAssetsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2680–2784

```
2682 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2685 Ветка препроцессора — #ifdef ENABLE_TEXTURE_TRACKING_BROKEN
2686   Объявляет — int32 NumTrackedTextures = GTrackedTextureNames.Num();
2687   Если ( NumTrackedTextures )
2689     Цикл — for (int32 StreamingIndex = 0; StreamingIndex < StreamingTextures.Num(); ++StreamingIndex)
2691       Объявляет — FStreamingRenderAsset& StreamingTexture = StreamingTextures[StreamingIndex];
2692       Если (StreamingTexture.Texture)
2695         Объявляет — FString TextureNameString = StreamingTexture.Texture->GetFullName();
2696         Объявляет — const TCHAR* TextureName = *TextureNameString;
2697         Цикл — for ( int32 TrackedTextureIndex=0; TrackedTextureIndex < NumTrackedTextures; ++TrackedTextureIndex )
2699           Объявляет — const FString& TrackedTextureName = GTrackedTextureNames[TrackedTextureIndex];
2700           Если ( FCString::Stristr(TextureName, *TrackedTextureName) != NULL )
2702             Объявляет — FTrackedTextureEvent* LastEvent = NULL;
2703             Цикл — for ( int32 LastEventIndex=0; LastEventIndex < GTrackedTextures.Num(); ++LastEventIndex )
2705               Объявляет — FTrackedTextureEvent* Event = &GTrackedTextures[LastEventIndex];
2706               Если ( FCString::Strcmp(TextureName, Event->TextureName) == 0 )
2708                 Записывает в LastEvent значение Event
2709                 Выходит из ближайшего цикла или switch — break;
2713             Если (LastEvent)
2715               Вызывает Ar.Logf( TEXT("Texture: \"%s\", ResidentMips: %d/%d, RequestedMips: %d, WantedMips: %d, DynamicWantedMips: %d, StreamingStatus: %d, StreamType: %s, Boost: %.1f"), TextureName, LastEvent->NumResidentMips, StreamingTexture.Texture->GetNumMips(), LastEvent->NumRequestedMips, LastEvent->WantedMips, LastEvent->DynamicWantedMips.ComputeMip(&StreamingTexture, MipBias, false), LastEvent->StreamingStatus, GStreamTypeNames[StreamingTexture.GetStreamingType()], StreamingTexture.BoostFactor )
2728             Иначе
2730               Вызывает Ar.Logf(TEXT("Texture: \"%s\", StreamType: %s, Boost: %.1f"), TextureName, GStreamTypeNames[StreamingTexture.GetStreamingType()], StreamingTexture.BoostFactor )
2736             Цикл — for( int32 HandlerIndex=0; HandlerIndex<TextureStreamingHandlers.Num(); HandlerIndex++ )
2738               Объявляет — FStreamingHandlerTextureBase* TextureStreamingHandler = TextureStreamingHandlers[HandlerIndex];
2739               Объявляет — float MaxSize = 0;
2740               Объявляет — float MaxSize_VisibleOnly = 0;
2741               Объявляет — FFloatMipLevel HandlerWantedMips = TextureStreamingHandler->GetWantedSize(*this, StreamingTexture, HandlerDistance);
2742               Вызывает Ar.Logf( TEXT("    Handler %s: WantedMips: %d, PerfectWantedMips: %d, Distance: %f"), TextureStreamingHandler->HandlerName, HandlerWantedMips.ComputeMip(&StreamingTexture, MipBias, false), HandlerWantedMips.ComputeMip(&StreamingTexture, MipBias, true), HandlerDistance )
2751             Цикл — for ( int32 LevelIndex=0; LevelIndex < ThreadSettings.LevelData.Num(); ++LevelIndex )
2753               Объявляет — FRenderAssetStreamingManager::FThreadLevelData& LevelData = ThreadSettings.LevelData[ LevelIndex ].Value;
2754               Объявляет — TArray<FStreamableTextureInstance4>* TextureInstances = LevelData.ThreadTextureInstances.Find( StreamingTexture.Texture );
2755               Если ( TextureInstances )
2757                 Цикл — for ( int32 InstanceIndex=0; InstanceIndex < TextureInstances->Num(); ++InstanceIndex )
2759                   Объявляет — const FStreamableTextureInstance4& TextureInstance = (*TextureInstances)[InstanceIndex];
2760                   Цикл — for (int32 i = 0; i < 4; i++)
2762                     Вызывает Ar.Logf( TEXT("    Instance: %f,%f,%f Radius: %f Range: [%f, %f] TexelFactor: %f"), TextureInstance.BoundsOriginX[i], TextureInstance.BoundsOriginY[i], TextureInstance.BoundsOriginZ[i], TextureInstance.BoundingSphereRadius[i], FMath::Sqrt(TextureInstance.MinDistanceSq[i]), SqrtKeepMax(TextureInstance.MaxDistanceSq[i]), TextureInstance.TexelFactor[i] )
2783 Возвращает true
```

<a id="sym-1355086"></a>

## FRenderAssetStreamingManager::HandleUntrackRenderAssetCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2786 · function

```
bool FRenderAssetStreamingManager::HandleUntrackRenderAssetCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2786–2796

```
2788 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2790 Объявляет — FString AssetName(FParse::Token(Cmd, 0));
2791 Если (UntrackRenderAsset(AssetName))
2793   Вызывает Ar.Logf(TEXT("Textures or meshes containing \"%s\" are no longer tracked."), *AssetName)
2795 Возвращает true
```

<a id="sym-1355087"></a>

## FRenderAssetStreamingManager::HandleStreamOutCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2798 · function

```
bool FRenderAssetStreamingManager::HandleStreamOutCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2798–2814

```
2800 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2802 Объявляет — FString Parameter(FParse::Token(Cmd, 0));
2803 Объявляет — int64 FreeMB = (Parameter.Len() > 0) ? FCString::Atoi(*Parameter) : 0;
2804 Если ( FreeMB > 0 )
2806   Объявляет — bool bSucceeded = StreamOutRenderAssetData( FreeMB * 1024 * 1024 );
2807   Вызывает Ar.Logf( TEXT("Tried to stream out %llu MB of texture/mesh data: %s"), FreeMB, bSucceeded ? TEXT("Succeeded") : TEXT("Failed") )
2809 Иначе
2811   Вызывает Ar.Logf( TEXT("Usage: StreamOut <N> (in MB)") )
2813 Возвращает true
```

<a id="sym-1355088"></a>

## FRenderAssetStreamingManager::HandlePauseRenderAssetStreamingCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2816 · function

```
bool FRenderAssetStreamingManager::HandlePauseRenderAssetStreamingCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2816–2823

```
2818 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2820 Записывает в bPauseRenderAssetStreaming значение !bPauseRenderAssetStreaming
2821 Вызывает Ar.Logf( TEXT("Render asset streaming is now \"%s\"."), bPauseRenderAssetStreaming ? TEXT("PAUSED") : TEXT("UNPAUSED") )
2822 Возвращает true
```

<a id="sym-1355089"></a>

## FRenderAssetStreamingManager::HandleStreamingManagerMemoryCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2825 · function

```
bool FRenderAssetStreamingManager::HandleStreamingManagerMemoryCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 2825–2853

```
2827 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2828 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
2830 Вызывает SyncStates(true)
2832 Объявляет — uint32 MemSize = sizeof(FRenderAssetStreamingManager);
2833 Обновляет MemSize операцией += с StreamingRenderAssets.GetAllocatedSize()
2834 Обновляет MemSize операцией += с DynamicComponentManager.GetAllocatedSize()
2835 Обновляет MemSize операцией += с PendingStreamingRenderAssets.GetAllocatedSize() + RemovedRenderAssetIndices.GetAllocatedSize()
2837 Обновляет MemSize операцией += с LevelRenderAssetManagers.GetAllocatedSize()
2838 Обновляет MemSize операцией += с AsyncWork->GetTask().StreamingData.GetAllocatedSize()
2840 Перебор — for (const FLevelRenderAssetManager* LevelManager : LevelRenderAssetManagers)
2842   Если (LevelManager!=nullptr)
2844     Обновляет MemSize операцией += с LevelManager->GetAllocatedSize()
2848 Обновляет MemSize операцией += с FSimpleStreamableAssetManager::GetAllocatedSize()
2850 Вызывает Ar.Logf(TEXT("StreamingManagerTexture: %.2f KB used"), MemSize / 1024.0f)
2852 Возвращает true
```

<a id="sym-1355090"></a>

## FRenderAssetStreamingManager::HandleLODGroupsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2855 · function

```
bool FRenderAssetStreamingManager::HandleLODGroupsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2855–2960

```
2857 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2858 Вызывает SyncStates(true)
2860 Операция — struct FTextureGroupStats { // Streaming texture stats int32 NumStreamingTextures = 0; uint64 CurrentTextureSize = 0; uint64 WantedTextureSize = 0; uint64 MaxTextureSize = 0; // Non Streaming texture stats int32 NumNonStreamingTextures = 0; uint64 NonStreamingSize = 0; // No resource texture int32 NumNoResourceTextures = 0; }
2873 Объявляет — FTextureGroupStats TextureGroupStats[TEXTUREGROUP_MAX];
2876 Цикл — for (TObjectIterator<UTexture> It; It; ++It)
2878   Объявляет — UTexture* Texture = *It;
2879   Вызывает check(Texture)
2881   Объявляет — FTextureGroupStats& LODStats = TextureGroupStats[Texture->LODGroup];
2883   Объявляет — const EPixelFormat PixelFormat = [&]()->EPixelFormat { if (Texture->GetRunningPlatformData() && *Texture->GetRunningPlatformData()) { return (*Texture->GetRunningPlatformData())->PixelFormat; } else if (Texture->GetResource() && Texture->GetResource()->TextureRHI) { return Texture->GetResource()->TextureRHI->GetFormat(); } else { return PF_Unknown; } }();
2900   Если (!Texture->GetResource())
2902     Операция — LODStats.NumNoResourceTextures++
2904   Иначе
2904     Если (Texture->IsStreamable())
2906       Объявляет — FStreamingRenderAsset* StreamingTexture = GetStreamingRenderAsset(Texture);
2907       Если (ensure(StreamingTexture))
2909         Операция — LODStats.NumStreamingTextures++
2910         Обновляет LODStats.CurrentTextureSize операцией += с StreamingTexture->GetSize(StreamingTexture->ResidentMips)
2910         Операция — ;
2911         Обновляет LODStats.WantedTextureSize операцией += с StreamingTexture->GetSize(StreamingTexture->WantedMips)
2912         Обновляет LODStats.MaxTextureSize операцией += с StreamingTexture->GetSize(StreamingTexture->MaxAllowedMips)
2915     Иначе
2917       Операция — LODStats.NumNonStreamingTextures++
2918       Обновляет LODStats.NonStreamingSize операцией += с Texture->CalcTextureMemorySizeEnum(TMC_ResidentMips)
2924 Вызывает UE_LOGF(LogContentStreaming, Log, "Texture memory usage:")
2925 Объявляет — FTextureGroupStats TotalStats;
2926 Цикл — for (int32 GroupIndex = 0; GroupIndex < TEXTUREGROUP_MAX; ++GroupIndex)
2928   Объявляет — FTextureGroupStats& Stat = TextureGroupStats[GroupIndex];
2929   Если (Stat.NumStreamingTextures || Stat.NumNonStreamingTextures || Stat.NumNoResourceTextures)
2931     Обновляет TotalStats.NumStreamingTextures операцией += с Stat.NumStreamingTextures
2932     Обновляет TotalStats.NumNonStreamingTextures операцией += с Stat.NumNonStreamingTextures
2933     Обновляет TotalStats.CurrentTextureSize операцией += с Stat.CurrentTextureSize
2934     Обновляет TotalStats.WantedTextureSize операцией += с Stat.WantedTextureSize
2935     Обновляет TotalStats.MaxTextureSize операцией += с Stat.MaxTextureSize
2936     Обновляет TotalStats.NonStreamingSize операцией += с Stat.NonStreamingSize
2937     Обновляет TotalStats.NumNoResourceTextures операцией += с Stat.NumNoResourceTextures
2938     Вызывает UE_LOGF(LogContentStreaming, Log, "%34ls: NumStreamingTextures=%4d { Current=%8.1f KB, Wanted=%8.1f KB, OnDisk=%8.1f KB }, NumNonStreaming=%4d { Size=%8.1f KB }, NumWithNoResource=%4d", UTexture::GetTextureGroupString((TextureGroup)GroupIndex), Stat.NumStreamingTextures, Stat.CurrentTextureSize / 1024.0f, Stat.WantedTextureSize / 1024.0f, Stat.MaxTextureSize / 1024.0f, Stat.NumNonStreamingTextures, Stat.NonStreamingSize / 1024.0f, Stat.NumNoResourceTextures)
2949 Вызывает UE_LOGF(LogContentStreaming, Log, "%34ls: NumStreamingTextures=%4d { Current=%8.1f KB, Wanted=%8.1f KB, OnDisk=%8.1f KB }, NumNonStreaming=%4d { Size=%8.1f KB }, NumWithNoResource=%4d", TEXT("Total"), TotalStats.NumStreamingTextures, TotalStats.CurrentTextureSize / 1024.0f, TotalStats.WantedTextureSize / 1024.0f, TotalStats.MaxTextureSize / 1024.0f, TotalStats.NumNonStreamingTextures, TotalStats.NonStreamingSize / 1024.0f, TotalStats.NumNoResourceTextures)
2959 Возвращает true
```

<a id="sym-1355091"></a>

## FRenderAssetStreamingManager::HandleLODGroupsCommand::__anon1f9cc4070902

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2884 · function

```
EPixelFormat FRenderAssetStreamingManager::HandleLODGroupsCommand::__anon1f9cc4070902()
```

Лямбда AST · строки 2884–2897

```
2883 Захват лямбды — [&]
2885 Если (Texture->GetRunningPlatformData() && *Texture->GetRunningPlatformData())
2887   Возвращает (*Texture->GetRunningPlatformData())->PixelFormat
2889 Иначе
2889   Если (Texture->GetResource() && Texture->GetResource()->TextureRHI)
2891     Возвращает Texture->GetResource()->TextureRHI->GetFormat()
2893   Иначе
2895     Возвращает PF_Unknown
```

<a id="sym-1355092"></a>

## FRenderAssetStreamingManager::HandleInvestigateRenderAssetCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 2962 · function

```
bool FRenderAssetStreamingManager::HandleInvestigateRenderAssetCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 2962–3216

```
2964 Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
2965 Объявляет — TArray<FStreamingRenderAsset>& StreamingRenderAssets = GetStreamingRenderAssetsAsyncSafe();
2966 Вызывает SyncStates(true)
2968 Объявляет — FString InvestigateAssetName(FParse::Token(Cmd, 0));
2969 Если (InvestigateAssetName.Len())
2971   Объявляет — FAsyncRenderAssetStreamingData& StreamingData = AsyncWork->GetTask().StreamingData;
2973   Объявляет — FSimpleStreamableAssetManager::FScopedLock ScopedLock(FSimpleStreamableAssetManager::GetCriticalSection(), FSimpleStreamableAssetManager::IsEnabled());
2974   Вызывает FSimpleStreamableAssetManager::Process()
2976   Если (FSimpleStreamableAssetManager::IsEnabled())
2978     Вызывает StreamingData.Init(CurrentViewInfos, LastWorldUpdateTime)
2980   Иначе
2982     Вызывает StreamingData.Init(CurrentViewInfos, LastWorldUpdateTime, LevelRenderAssetManagers, DynamicComponentManager)
2985   Вызывает StreamingData.ComputeViewInfoExtras(Settings)
2986   Вызывает StreamingData.UpdateBoundSizes_Async(Settings)
2988   Объявляет — const bool bInvestigateAll = InvestigateAssetName == TEXT("*");
2989   Объявляет — TArray<int32> AssetIndices;
2990   Вызывает AssetIndices.Reserve(StreamingRenderAssets.Num())
2991   Цикл — for (int32 AssetIndex = 0; AssetIndex < StreamingRenderAssets.Num(); ++AssetIndex)
2993     Вызывает AssetIndices.Add(AssetIndex)
2997   Если (bInvestigateAll)
2999     Вызывает AssetIndices.Sort([&StreamingRenderAssets](const int32& A, const int32& B) { return StreamingRenderAssets[A].RenderAsset->GetFullName() < StreamingRenderAssets[B].RenderAsset->GetFullName(); })
3005   Цикл — for (int32 i = 0; i < AssetIndices.Num(); ++i)
3007     Объявляет — int32 AssetIndex = AssetIndices[i];
3008     Объявляет — FStreamingRenderAsset& StreamingRenderAsset = StreamingRenderAssets[AssetIndex];
3009     Объявляет — FString AssetName = StreamingRenderAsset.RenderAsset->GetFullName();
3010     Если (bInvestigateAll || AssetName.Contains(InvestigateAssetName))
3012       Объявляет — UStreamableRenderAsset* RenderAsset = StreamingRenderAsset.RenderAsset;
3013       Если (!RenderAsset)
3013         Переходит к следующей итерации — continue;
3014       Объявляет — const EStreamableRenderAssetType AssetType = StreamingRenderAsset.RenderAssetType;
3015       Объявляет — const FStreamableRenderResourceState ResourceState = RenderAsset->GetStreamableResourceState();
3016       Объявляет — UTexture* Texture = Cast<UTexture>(RenderAsset);
3017       Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(RenderAsset);
3018       Объявляет — int32 CurrentMipIndex = ResourceState.LODCountToAssetFirstLODIdx(StreamingRenderAsset.ResidentMips);
3019       Объявляет — int32 WantedMipIndex = ResourceState.LODCountToAssetFirstLODIdx(StreamingRenderAsset.GetPerfectWantedMips());
3020       Объявляет — int32 MaxMipIndex = ResourceState.LODCountToAssetFirstLODIdx(StreamingRenderAsset.MaxAllowedMips);
3022       Вызывает UE_LOGF(LogContentStreaming, Log, "%ls: %ls", FStreamingRenderAsset::GetStreamingAssetTypeStr(AssetType), *AssetName)
3023       Объявляет — FString LODGroupName = Texture ? UTexture::GetTextureGroupString((TextureGroup)StreamingRenderAsset.LODGroup) : TEXT("Unknown");
3024       Ветка препроцессора — #if WITH_EDITORONLY_DATA
3025         Если (StaticMesh)
3027           Записывает в LODGroupName значение StaticMesh->GetLODGroup().ToString()
3031       Объявляет — const TCHAR* BucketNames[] = { TEXT("Largest"), TEXT("Larger"), TEXT("Default"), TEXT("Smaller"), TEXT("Smallest"), TEXT("Tiniest") };
3032       Если ((int32)FPlatformMemory::GetMemorySizeBucket() < UE_ARRAY_COUNT(BucketNames))
3034         Вызывает UE_LOGF(LogContentStreaming, Log, "  LOD group:       %ls [Bucket=%ls]", *LODGroupName, BucketNames[(int32)FPlatformMemory::GetMemorySizeBucket()])
3036       Иначе
3038         Вызывает UE_LOGF(LogContentStreaming, Log, "  LOD group:       %ls [Unkown Bucket]", *LODGroupName)
3040       Если (Texture && Texture->GetRunningPlatformData() && *Texture->GetRunningPlatformData())
3042         Вызывает UE_LOGF(LogContentStreaming, Log, "  Format:          %ls", GPixelFormats[(*Texture->GetRunningPlatformData())->PixelFormat].Name)
3044       Если (RenderAsset->bGlobalForceMipLevelsToBeResident)
3046         Вызывает UE_LOGF(LogContentStreaming, Log, "  Force all mips:  bGlobalForceMipLevelsToBeResident")
3048       Иначе
3048         Если (RenderAsset->bForceMiplevelsToBeResident)
3050           Вызывает UE_LOGF(LogContentStreaming, Log, "  Force all mips:  bForceMiplevelsToBeResident")
3052         Иначе
3052           Если (RenderAsset->ShouldMipLevelsBeForcedResident())
3054             Объявляет — float TimeLeft = (float)(RenderAsset->ForceMipLevelsToBeResidentTimestamp - FApp::GetCurrentTime());
3055             Вызывает UE_LOGF(LogContentStreaming, Log, "  Force all mips:  %.1f seconds left", FMath::Max(TimeLeft, 0.0f))
3057           Иначе
3057             Если (StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic))
3059               Вызывает UE_LOGF(LogContentStreaming, Log, "  Force all mips:  bForceFullyLoad")
3061             Иначе
3061               Если (ResourceState.MaxNumLODs == 1)
3063                 Вызывает UE_LOGF(LogContentStreaming, Log, "  Force all mips:  No mip-maps")
3066       Если (Texture && !Texture->IsCurrentlyVirtualTextured() && Texture->GetRunningPlatformData() && *Texture->GetRunningPlatformData())
3068         Объявляет — const TIndirectArray<struct FTexture2DMipMap>& TextureMips = (*Texture->GetRunningPlatformData())->Mips;
3069         Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
3070         Объявляет — UVolumeTexture* VolumeTexture = Cast<UVolumeTexture>(Texture);
3071         Объявляет — UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(Texture);
3072         Если (Texture2D)
3074           Вызывает UE_LOGF(LogContentStreaming, Log, "  Current size [2D Mips]: %dx%d [%d]", TextureMips[CurrentMipIndex].SizeX, TextureMips[CurrentMipIndex].SizeY, StreamingRenderAsset.ResidentMips)
3075           Вызывает UE_LOGF(LogContentStreaming, Log, "  Wanted size [2D Mips]:  %dx%d [%d]", TextureMips[WantedMipIndex].SizeX, TextureMips[WantedMipIndex].SizeY, StreamingRenderAsset.GetPerfectWantedMips())
3077         Иначе
3077           Если (VolumeTexture)
3079             Вызывает UE_LOGF(LogContentStreaming, Log, "  Current size [3D Mips]: %dx%dx%d [%d]", TextureMips[CurrentMipIndex].SizeX, TextureMips[CurrentMipIndex].SizeY, TextureMips[CurrentMipIndex].SizeZ, StreamingRenderAsset.ResidentMips)
3080             Вызывает UE_LOGF(LogContentStreaming, Log, "  Wanted size [3D Mips]:  %dx%dx%d [%d]", TextureMips[WantedMipIndex].SizeX, TextureMips[WantedMipIndex].SizeY, TextureMips[CurrentMipIndex].SizeZ, StreamingRenderAsset.GetPerfectWantedMips())
3082           Иначе
3082             Если (Texture2DArray)
3084               Вызывает UE_LOGF(LogContentStreaming, Log, "  Current size [2D Array Mips]: %dx%d*%d [%d]", TextureMips[CurrentMipIndex].SizeX, TextureMips[CurrentMipIndex].SizeY, TextureMips[CurrentMipIndex].SizeZ, StreamingRenderAsset.ResidentMips)
3085               Вызывает UE_LOGF(LogContentStreaming, Log, "  Wanted size [2D Array Mips]:  %dx%d*%d [%d]", TextureMips[WantedMipIndex].SizeX, TextureMips[WantedMipIndex].SizeY, TextureMips[CurrentMipIndex].SizeZ, StreamingRenderAsset.GetPerfectWantedMips())
3088       Иначе
3090         Вызывает UE_LOGF(LogContentStreaming, Log, "  Current LOD index: %d", CurrentMipIndex)
3091         Вызывает UE_LOGF(LogContentStreaming, Log, "  Wanted LOD index: %d", WantedMipIndex)
3093       Вызывает UE_LOGF(LogContentStreaming, Log, "  Allowed mips:        %d-%d [%d]", StreamingRenderAsset.MinAllowedMips, StreamingRenderAsset.MaxAllowedMips, ResourceState.MaxNumLODs)
3094       Вызывает UE_LOGF(LogContentStreaming, Log, "  LoadOrder Priority:  %d", StreamingRenderAsset.LoadOrderPriority)
3095       Вызывает UE_LOGF(LogContentStreaming, Log, "  Retention Priority:  %d", StreamingRenderAsset.RetentionPriority)
3096       Вызывает UE_LOGF(LogContentStreaming, Log, "  Boost factor:        %.1f", StreamingRenderAsset.BoostFactor)
3098       Объявляет — FString BiasDesc;
3100       Объявляет — int32 CumuBias = 0;
3101       Если (!Settings.bUseAllMips)
3104         Объявляет — extern int32 GUITextureLODBias;
3105         Если (StreamingRenderAsset.LODGroup == TEXTUREGROUP_UI && GUITextureLODBias)
3107           Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [UI:%d]"), GUITextureLODBias)
3108           Обновляет CumuBias операцией += с GUITextureLODBias
3112         Объявляет — const FTextureLODGroup& LODGroupInfo = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->TextureLODGroups[StreamingRenderAsset.LODGroup];
3113         Объявляет — const bool bIsVirtualTexture = Texture && Texture->IsCurrentlyVirtualTextured();
3114         Объявляет — const int32 GroupLODBias = bIsVirtualTexture ? LODGroupInfo.LODBias_VT : LODGroupInfo.LODBias;
3115         Если (GroupLODBias)
3117           Если (FPlatformProperties::RequiresCookedData())
3119             Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [LODGroup.Bias:0(%d)]"), GroupLODBias)
3121           Иначе
3123             Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [LODGroup.Bias:%d]"), GroupLODBias)
3124             Обновляет CumuBias операцией += с GroupLODBias
3129         Объявляет — const int32 MipCountBeforeMaxRes = ResourceState.MaxNumLODs - RenderAsset->NumCinematicMipLevels - (StreamingRenderAsset.LODGroup == TEXTUREGROUP_UI ? GUITextureLODBias : 0) - (FPlatformProperties::RequiresCookedData() ? 0 : (GroupLODBias + (Texture ? Texture->LODBias : 0)));
3132         Объявляет — const int32 MaxResBias = MipCountBeforeMaxRes - (LODGroupInfo.MaxLODMipCount + 1);
3133         Если (MaxResBias > 0)
3135           Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [LODGroup.MaxRes:%d]"), MaxResBias)
3136           Обновляет CumuBias операцией += с MaxResBias
3140         Если (Texture && Texture->LODBias)
3142           Если (FPlatformProperties::RequiresCookedData())
3144             Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [Asset.Bias:0(%d)]"), Texture->LODBias)
3146           Иначе
3148             Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [Asset.Bias:%d]"), Texture->LODBias)
3149             Обновляет CumuBias операцией += с Texture->LODBias
3154         Если (RenderAsset->NumCinematicMipLevels && !(StreamingRenderAsset.GetFlag(FStreamingRenderAssetFlags::ForceFullyLoad) && RenderAsset->bUseCinematicMipLevels))
3156           Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [Asset.Cine:%d]"), RenderAsset->NumCinematicMipLevels)
3157           Обновляет CumuBias операцией += с RenderAsset->NumCinematicMipLevels
3163       Объявляет — const int32 OptMipBias = ResourceState.MaxNumLODs - CumuBias - RenderAsset->GetStreamableResourceState().NumNonOptionalLODs;
3164       Если (StreamingRenderAsset.OptionalMipsState != FStreamingRenderAsset::EOptionalMipsState::OMS_HasOptionalMips && OptMipBias > 0)
3166         Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [Asset.Opt:%d]"), OptMipBias)
3167         Обновляет CumuBias операцией += с OptMipBias
3170       Объявляет — const int32 RHIMaxResBias = ResourceState.MaxNumLODs - CumuBias - GMaxTextureMipCount;
3171       Если (RHIMaxResBias > 0)
3173         Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [RHI.MaxRes:%d]"), RHIMaxResBias)
3174         Обновляет CumuBias операцией += с RHIMaxResBias
3180       Если (StreamingRenderAsset.IsMaxResolutionAffectedByGlobalBias() && !Settings.bUsePerTextureBias && Settings.GlobalMipBias)
3182         Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [Global:%d]"), Settings.GlobalMipBias)
3183         Обновляет CumuBias операцией += с Settings.GlobalMipBias
3186       Если (StreamingRenderAsset.BudgetMipBias)
3188         Обновляет BiasDesc операцией += с FString::Printf(TEXT(" [Budget:%d]"), StreamingRenderAsset.BudgetMipBias)
3189         Обновляет CumuBias операцией += с StreamingRenderAsset.BudgetMipBias
3193       Вызывает UE_LOGF(LogContentStreaming, Log, "  Mip bias:			  %d %ls", ResourceState.MaxNumLODs - StreamingRenderAsset.MaxAllowedMips, !BiasDesc.IsEmpty() ? *BiasDesc : TEXT("") )
3195       Если (InWorld && !GIsEditor)
3197         Вызывает UE_LOGF(LogContentStreaming, Log, "  Time: World=%.3f LastUpdate=%.3f ", InWorld->GetTimeSeconds(), LastWorldUpdateTime)
3200       Цикл — for (int32 ViewIndex = 0; ViewIndex < StreamingData.GetViewInfos().Num(); ViewIndex++)
3203         Объявляет — const FStreamingViewInfo& ViewInfo = StreamingData.GetViewInfos()[ViewIndex];
3204         Вызывает UE_LOGF(LogContentStreaming, Log, "  View%d: Position=(%ls) ScreenSize=%f MaxEffectiveScreenSize=%f Boost=%f", ViewIndex, *ViewInfo.ViewOrigin.ToString(), ViewInfo.ScreenSize, Settings.MaxEffectiveScreenSize, ViewInfo.BoostFactor)
3207       Вызывает StreamingData.UpdatePerfectWantedMips_Async(StreamingRenderAsset, Settings, true)
3211 Иначе
3213   Вызывает Ar.Logf(TEXT("Usage: InvestigateTexture <name>"))
3215 Возвращает true
```

<a id="sym-1355093"></a>

## FRenderAssetStreamingManager::HandleInvestigateRenderAssetCommand::__anon1f9cc4070a02

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 3000 · function

```
FRenderAssetStreamingManager::HandleInvestigateRenderAssetCommand::__anon1f9cc4070a02(const int32& A, const int32& B)
```

Лямбда AST · строки 3000–3002

```
2999 Захват лямбды — [&StreamingRenderAssets]
3001 Возвращает StreamingRenderAssets[A].RenderAsset->GetFullName() < StreamingRenderAssets[B].RenderAsset->GetFullName()
```

<a id="sym-1355094"></a>

## FRenderAssetStreamingManager::Exec

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 3225 · function

```
bool FRenderAssetStreamingManager::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3225–3322

```
3227 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3228   Если (FParse::Command(&Cmd,TEXT("DumpTextureStreamingStats")) || FParse::Command(&Cmd, TEXT("DumpRenderAssetStreamingStats")))
3231     Возвращает HandleDumpTextureStreamingStatsCommand( Cmd, Ar )
3233   Если (FParse::Command(&Cmd,TEXT("ListStreamingTextures")) || FParse::Command(&Cmd, TEXT("ListStreamingRenderAssets")))
3236     Возвращает HandleListStreamingRenderAssetsCommand( Cmd, Ar )
3238   Если (FParse::Command(&Cmd, TEXT("ResetMaxEverRequiredTextures")) || FParse::Command(&Cmd, TEXT("ResetMaxEverRequiredRenderAssetMemory")))
3241     Возвращает HandleResetMaxEverRequiredRenderAssetMemoryCommand(Cmd, Ar)
3243   Если (FParse::Command(&Cmd,TEXT("LightmapStreamingFactor")))
3245     Возвращает HandleLightmapStreamingFactorCommand( Cmd, Ar )
3247   Иначе
3247     Если (FParse::Command(&Cmd,TEXT("CancelTextureStreaming")) || FParse::Command(&Cmd, TEXT("CancelRenderAssetStreaming")))
3250       Возвращает HandleCancelRenderAssetStreamingCommand( Cmd, Ar )
3252     Иначе
3252       Если (FParse::Command(&Cmd,TEXT("ShadowmapStreamingFactor")))
3254         Возвращает HandleShadowmapStreamingFactorCommand( Cmd, Ar )
3256       Иначе
3256         Если (FParse::Command(&Cmd,TEXT("NumStreamedMips")))
3258           Возвращает HandleNumStreamedMipsCommand( Cmd, Ar )
3260         Иначе
3260           Если (FParse::Command(&Cmd,TEXT("TrackTexture")) || FParse::Command(&Cmd, TEXT("TrackRenderAsset")))
3263             Возвращает HandleTrackRenderAssetCommand( Cmd, Ar )
3265           Иначе
3265             Если (FParse::Command(&Cmd,TEXT("ListTrackedTextures")) || FParse::Command(&Cmd, TEXT("ListTrackedRenderAssets")))
3268               Возвращает HandleListTrackedRenderAssetsCommand( Cmd, Ar )
3270             Иначе
3270               Если (FParse::Command(&Cmd,TEXT("DebugTrackedTextures")) || FParse::Command(&Cmd, TEXT("DebugTrackedRenderAssets")))
3273                 Возвращает HandleDebugTrackedRenderAssetsCommand( Cmd, Ar )
3275               Иначе
3275                 Если (FParse::Command(&Cmd,TEXT("UntrackTexture")) || FParse::Command(&Cmd, TEXT("UntrackRenderAsset")))
3278                   Возвращает HandleUntrackRenderAssetCommand( Cmd, Ar )
3280                 Иначе
3280                   Если (FParse::Command(&Cmd,TEXT("StreamOut")))
3282                     Возвращает HandleStreamOutCommand( Cmd, Ar )
3284                   Иначе
3284                     Если (FParse::Command(&Cmd,TEXT("PauseTextureStreaming")) || FParse::Command(&Cmd, TEXT("PauseRenderAssetStreaming")))
3287                       Возвращает HandlePauseRenderAssetStreamingCommand( Cmd, Ar )
3289                     Иначе
3289                       Если (FParse::Command(&Cmd,TEXT("StreamingManagerMemory")))
3291                         Возвращает HandleStreamingManagerMemoryCommand( Cmd, Ar, InWorld )
3293                       Иначе
3293                         Если (FParse::Command(&Cmd,TEXT("TextureGroups")) || FParse::Command(&Cmd, TEXT("LODGroups")))
3296                           Возвращает HandleLODGroupsCommand( Cmd, Ar )
3298                         Иначе
3298                           Если (FParse::Command(&Cmd,TEXT("InvestigateTexture")) || FParse::Command(&Cmd, TEXT("InvestigateRenderAsset")))
3301                             Возвращает HandleInvestigateRenderAssetCommand( Cmd, Ar, InWorld )
3303                           Иначе
3303                             Если (FParse::Command(&Cmd,TEXT("ListMaterialsWithMissingTextureStreamingData")))
3305                               Вызывает Ar.Logf(TEXT("Listing all materials with not texture streaming data."))
3306                               Вызывает Ar.Logf(TEXT("Run \"BuildMaterialTextureStreamingData\" in the editor to fix the issue"))
3307                               Вызывает Ar.Logf(TEXT("Note that some materials might have no that even after rebuild."))
3308                               Цикл — for( TObjectIterator<UMaterialInterface> It; It; ++It )
3310                                 Объявляет — UMaterialInterface* Material = *It;
3311                                 Если (Material && Material->GetOutermost() != GetTransientPackage() && Material->HasAnyFlags(RF_Public) && Material->UseAnyStreamingTexture() && !Material->HasTextureStreamingData())
3313                                   Объявляет — FString TextureName = Material->GetFullName();
3314                                   Вызывает Ar.Logf(TEXT("%s"), *TextureName)
3317                               Возвращает true
3321 Возвращает false
```

<a id="sym-1355095"></a>

## FRenderAssetStreamingManagerHelper::GetWorldTime

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.cpp, строка 3324 · function

```
float FRenderAssetStreamingManagerHelper::GetWorldTime(UWorld * InWorld)
```

AST · строки 3324–3337

```
3327 Если (InWorld && !InWorld->IsPaused())
3330   Если (!GIsEditor || (InWorld->IsPlayInEditor() && InWorld->Scene && InWorld->Scene->GetFrameNumber()))
3332     Возвращает InWorld->GetTimeSeconds()
3336 Возвращает 0.f
```

<a id="sym-1355096"></a>

## FRenderAssetStreamingManager::FRenderAssetStreamingManager

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 34 · prototype

```
FRenderAssetStreamingManager::FRenderAssetStreamingManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354999)

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-1355097"></a>

## FRenderAssetStreamingManager::~FRenderAssetStreamingManager

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 36 · prototype

```
FRenderAssetStreamingManager::~FRenderAssetStreamingManager()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355002)

<a id="sym-1355098"></a>

## FRenderAssetStreamingManager::OnPreGarbageCollect

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 39 · prototype

```
void FRenderAssetStreamingManager::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355004)

Комментарий исходника

```
Called before GC to clear pending kill levels.
```

<a id="sym-1355099"></a>

## FRenderAssetStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 47 · prototype

```
void FRenderAssetStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355065)

Комментарий исходника

```
Updates streaming, taking into account all current view infos. Can be called multiple times per frame.

@param DeltaTime				Time since last call in seconds
@param bProcessEverything	[opt] If true, process all resources with no throttling limits
```

<a id="sym-1355100"></a>

## FRenderAssetStreamingManager::UpdateIndividualRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 54 · prototype

```
void FRenderAssetStreamingManager::UpdateIndividualRenderAsset(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355045)

Комментарий исходника

```
Updates streaming for an individual texture/mesh, taking into account all view infos.

@param RenderAsset	Texture or mesh to update
```

<a id="sym-1355101"></a>

## FRenderAssetStreamingManager::FastForceFullyResident

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 64 · prototype

```
bool FRenderAssetStreamingManager::FastForceFullyResident(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355046)

Комментарий исходника

```
Register an asset whose non-resident mips need to be loaded ASAP when visible.
bIgnoreStreamingMipBias must be set on the asset.
Either bForceMiplevelsToBeResident or ForceMipLevelsToBeResidentTimestamp need to be set on the asset.

@param RenderAsset The asset to register
@return bool True if the streaming request is successful
```

<a id="sym-1355102"></a>

## FRenderAssetStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 73 · prototype

```
int32 FRenderAssetStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355066)

Комментарий исходника

```
Blocks till all pending requests are fulfilled.

@param TimeLimit		Optional time limit for processing, in seconds. Specifying 0 means infinite time limit.
@param bLogResults	Whether to dump the results to the log.
@return				Number of streaming requests still in flight, if the time limit was reached before they were finished.
```

<a id="sym-1355103"></a>

## FRenderAssetStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 78 · prototype

```
void FRenderAssetStreamingManager::CancelForcedResources()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355006)

Комментарий исходника

```
Cancels the timed Forced resources (i.e used the Kismet action "Stream In Textures").
```

<a id="sym-1355104"></a>

## FRenderAssetStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 83 · prototype

```
void FRenderAssetStreamingManager::NotifyLevelChange()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355007)

Комментарий исходника

```
Notifies manager of "level" change so it can prioritize character textures for a few frames.
```

<a id="sym-1355105"></a>

## FRenderAssetStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 86 · prototype

```
void FRenderAssetStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355008)

Комментарий исходника

```
Don't stream world resources for the next NumFrames.
```

<a id="sym-1355106"></a>

## FRenderAssetStreamingManager::StreamOutRenderAssetData

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 93 · prototype

```
bool FRenderAssetStreamingManager::StreamOutRenderAssetData(int64 RequiredMemorySize)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355009)

Комментарий исходника

```
Try to stream out texture/mesh mip-levels to free up more memory.
@param RequiredMemorySize	- Required minimum available texture memory
@return						- Whether it succeeded or not
```

<a id="sym-1355107"></a>

## FRenderAssetStreamingManager::GetMemoryOverBudget

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 95 · function

```
int64 FRenderAssetStreamingManager::GetMemoryOverBudget() const
```

AST · строки 95–95

```
95 Возвращает MemoryOverBudget
```

<a id="sym-1355108"></a>

## FRenderAssetStreamingManager::GetPoolSize

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 98 · prototype

```
int64 FRenderAssetStreamingManager::GetPoolSize() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355011)

Комментарий исходника

```
Pool size for streaming.
```

<a id="sym-1355109"></a>

## FRenderAssetStreamingManager::GetRequiredPoolSize

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 100 · function

```
int64 FRenderAssetStreamingManager::GetRequiredPoolSize() const
```

AST · строки 100–100

```
100 Возвращает DisplayedStats.RequiredPool
```

<a id="sym-1355110"></a>

## FRenderAssetStreamingManager::GetMaxEverRequired

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 102 · function

```
int64 FRenderAssetStreamingManager::GetMaxEverRequired() const
```

AST · строки 102–102

```
102 Возвращает MaxEverRequired
```

<a id="sym-1355111"></a>

## FRenderAssetStreamingManager::GetCachedMips

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 104 · function

```
float FRenderAssetStreamingManager::GetCachedMips() const
```

AST · строки 104–104

```
104 Возвращает DisplayedStats.CachedMips
```

<a id="sym-1355112"></a>

## FRenderAssetStreamingManager::ResetMaxEverRequired

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 106 · function

```
void FRenderAssetStreamingManager::ResetMaxEverRequired()
```

Выполняет присваивание MaxEverRequired из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в MaxEverRequired значение 0
```

<a id="sym-1355113"></a>

## FRenderAssetStreamingManager::Exec

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 116 · prototype

```
bool FRenderAssetStreamingManager::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355094)

Комментарий исходника

```
Allows the streaming manager to process exec commands.

@param InWorld World context
@param Cmd	Exec command
@param Ar	Output device for feedback
@return		true if the command was handled
```

<a id="sym-1355114"></a>

## FRenderAssetStreamingManager::HandleDumpTextureStreamingStatsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 122 · prototype

```
bool FRenderAssetStreamingManager::HandleDumpTextureStreamingStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355074)

<a id="sym-1355115"></a>

## FRenderAssetStreamingManager::HandleListStreamingRenderAssetsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 123 · prototype

```
bool FRenderAssetStreamingManager::HandleListStreamingRenderAssetsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355075)

<a id="sym-1355116"></a>

## FRenderAssetStreamingManager::HandleResetMaxEverRequiredRenderAssetMemoryCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 124 · prototype

```
bool FRenderAssetStreamingManager::HandleResetMaxEverRequiredRenderAssetMemoryCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355077)

<a id="sym-1355117"></a>

## FRenderAssetStreamingManager::HandleLightmapStreamingFactorCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 125 · prototype

```
bool FRenderAssetStreamingManager::HandleLightmapStreamingFactorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355078)

<a id="sym-1355118"></a>

## FRenderAssetStreamingManager::HandleCancelRenderAssetStreamingCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 126 · prototype

```
bool FRenderAssetStreamingManager::HandleCancelRenderAssetStreamingCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355079)

<a id="sym-1355119"></a>

## FRenderAssetStreamingManager::HandleShadowmapStreamingFactorCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 127 · prototype

```
bool FRenderAssetStreamingManager::HandleShadowmapStreamingFactorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355080)

<a id="sym-1355120"></a>

## FRenderAssetStreamingManager::HandleNumStreamedMipsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 128 · prototype

```
bool FRenderAssetStreamingManager::HandleNumStreamedMipsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355081)

<a id="sym-1355121"></a>

## FRenderAssetStreamingManager::HandleTrackRenderAssetCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 129 · prototype

```
bool FRenderAssetStreamingManager::HandleTrackRenderAssetCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355082)

<a id="sym-1355122"></a>

## FRenderAssetStreamingManager::HandleListTrackedRenderAssetsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 130 · prototype

```
bool FRenderAssetStreamingManager::HandleListTrackedRenderAssetsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355083)

<a id="sym-1355123"></a>

## FRenderAssetStreamingManager::HandleDebugTrackedRenderAssetsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 131 · prototype

```
bool FRenderAssetStreamingManager::HandleDebugTrackedRenderAssetsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355085)

<a id="sym-1355124"></a>

## FRenderAssetStreamingManager::HandleUntrackRenderAssetCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 132 · prototype

```
bool FRenderAssetStreamingManager::HandleUntrackRenderAssetCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355086)

<a id="sym-1355125"></a>

## FRenderAssetStreamingManager::HandleStreamOutCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 133 · prototype

```
bool FRenderAssetStreamingManager::HandleStreamOutCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355087)

<a id="sym-1355126"></a>

## FRenderAssetStreamingManager::HandlePauseRenderAssetStreamingCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 134 · prototype

```
bool FRenderAssetStreamingManager::HandlePauseRenderAssetStreamingCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355088)

<a id="sym-1355127"></a>

## FRenderAssetStreamingManager::HandleStreamingManagerMemoryCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 135 · prototype

```
bool FRenderAssetStreamingManager::HandleStreamingManagerMemoryCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355089)

<a id="sym-1355128"></a>

## FRenderAssetStreamingManager::HandleLODGroupsCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 136 · prototype

```
bool FRenderAssetStreamingManager::HandleLODGroupsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355090)

<a id="sym-1355129"></a>

## FRenderAssetStreamingManager::HandleInvestigateRenderAssetCommand

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 137 · prototype

```
bool FRenderAssetStreamingManager::HandleInvestigateRenderAssetCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355092)

<a id="sym-1355130"></a>

## FRenderAssetStreamingManager::AddStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 141 · prototype

```
void FRenderAssetStreamingManager::AddStreamingRenderAsset(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355030)

Комментарий исходника

```
Adds a new texture/mesh to the streaming manager.
```

<a id="sym-1355131"></a>

## FRenderAssetStreamingManager::RemoveStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 144 · prototype

```
void FRenderAssetStreamingManager::RemoveStreamingRenderAsset(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355031)

Комментарий исходника

```
Removes a texture/mesh from the streaming manager.
```

<a id="sym-1355132"></a>

## FRenderAssetStreamingManager::IsFullyStreamedIn

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 147 · prototype

```
bool FRenderAssetStreamingManager::IsFullyStreamedIn(UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355035)

Комментарий исходника

```
Only call on the game thread.
```

<a id="sym-1355133"></a>

## FRenderAssetStreamingManager::TryRegisterStreamOutProtectedAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 149 · prototype

```
bool FRenderAssetStreamingManager::TryRegisterStreamOutProtectedAsset(UStreamableRenderAsset * Asset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355032)

<a id="sym-1355134"></a>

## FRenderAssetStreamingManager::UnregisterStreamOutProtectedAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 150 · prototype

```
void FRenderAssetStreamingManager::UnregisterStreamOutProtectedAsset(UStreamableRenderAsset * Asset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355033)

<a id="sym-1355135"></a>

## FRenderAssetStreamingManager::StreamOutProtected

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 155 · prototype

```
bool FRenderAssetStreamingManager::StreamOutProtected(UStreamableRenderAsset * Asset,int32 NewMipCount)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355034)

Комментарий исходника

```
Calls Asset->StreamOut() unless the asset is registered as protected.
 The read lock is held across the StreamOut call.
 Returns Asset->StreamOut()'s result, or false if the asset is protected.
```

<a id="sym-1355136"></a>

## FRenderAssetStreamingManager::AddLevel

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 158 · prototype

```
void FRenderAssetStreamingManager::AddLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355026)

Комментарий исходника

```
Adds a ULevel to the streaming manager.
```

<a id="sym-1355137"></a>

## FRenderAssetStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 161 · prototype

```
void FRenderAssetStreamingManager::RemoveLevel(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355028)

Комментарий исходника

```
Removes a ULevel from the streaming manager.
```

<a id="sym-1355138"></a>

## FRenderAssetStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 164 · prototype

```
void FRenderAssetStreamingManager::NotifyLevelOffset(ULevel * Level,const FVector & Offset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355029)

Комментарий исходника

```
Notifies manager that level primitives were shifted
```

<a id="sym-1355139"></a>

## FRenderAssetStreamingManager::NotifyActorDestroyed

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 166 · prototype

```
void FRenderAssetStreamingManager::NotifyActorDestroyed(AActor * Actor)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355036)

Комментарий исходника

```
Called when a spawned actor is destroyed.
```

<a id="sym-1355140"></a>

## FRenderAssetStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 169 · prototype

```
void FRenderAssetStreamingManager::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355038)

Комментарий исходника

```
Called when a primitive is detached from an actor or another component.
```

<a id="sym-1355141"></a>

## FRenderAssetStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 172 · prototype

```
void FRenderAssetStreamingManager::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355041)

Комментарий исходника

```
Called when a primitive streaming data needs to be updated.
```

<a id="sym-1355142"></a>

## FRenderAssetStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 175 · prototype

```
void FRenderAssetStreamingManager::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355042)

Комментарий исходника

```
Called when a primitive streaming data needs to be updated in the last stage of the frame.
```

<a id="sym-1355143"></a>

## FRenderAssetStreamingManager::GetStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 178 · prototype

```
FStreamingRenderAsset * FRenderAssetStreamingManager::GetStreamingRenderAsset(const UStreamableRenderAsset * RenderAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355044)

Комментарий исходника

```
Returns the corresponding FStreamingRenderAsset for a texture or mesh.
```

<a id="sym-1355144"></a>

## FRenderAssetStreamingManager::PauseRenderAssetStreaming

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 181 · function

```
void FRenderAssetStreamingManager::PauseRenderAssetStreaming(bool bInShouldPause)
```

Выполняет присваивание bPauseRenderAssetStreaming из bInShouldPause. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в bPauseRenderAssetStreaming значение bInShouldPause
```

<a id="sym-1355145"></a>

## FRenderAssetStreamingManager::GetObjectReferenceBounds

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 187 · prototype

```
void FRenderAssetStreamingManager::GetObjectReferenceBounds(const UObject * RefObject,TArray<FBox> & AssetBoxes)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355067)

Комментарий исходника

```
Return all bounds related to the ref object
```

<a id="sym-1355146"></a>

## FRenderAssetStreamingManager::GetAssetComponents

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 189 · prototype

```
void FRenderAssetStreamingManager::GetAssetComponents(const UStreamableRenderAsset * RenderAsset,TArray<const IPrimitiveComponent * > & OutComps,TFunction<bool (const IPrimitiveComponent *)> ShouldChoose)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355070)

<a id="sym-1355147"></a>

## FRenderAssetStreamingManager::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 192 · prototype

```
void FRenderAssetStreamingManager::PropagateLightingScenarioChange()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355071)

Комментарий исходника

```
Propagates a change to the active lighting scenario.
```

<a id="sym-1355148"></a>

## FRenderAssetStreamingManager::AddRenderedTextureStats

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 194 · prototype

```
void FRenderAssetStreamingManager::AddRenderedTextureStats(TMap<FString,FRenderedTextureStats> & InOutRenderedTextureStats)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355072)

<a id="sym-1355149"></a>

## FRenderAssetStreamingManager::OnRenderAssetUpdateAbandoned

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 196 · prototype

```
void FRenderAssetStreamingManager::OnRenderAssetUpdateAbandoned(UStreamableRenderAsset * OwningRenderAsset,TRefCountPtr<class FRenderAssetUpdate> & RenderAssetUpdate)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355073)

<a id="sym-1355150"></a>

## FRenderAssetStreamingManager::SetRenderAssetsRemovedTimestamp

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 204 · prototype

```
void FRenderAssetStreamingManager::SetRenderAssetsRemovedTimestamp(const FRemovedRenderAssetArray & RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355039)

Комментарий исходника

```
Mark the textures/meshes with a timestamp. They're about to lose their location-based heuristic and we don't want them to
start using LastRenderTime heuristic for a few seconds until they are garbage collected!

@param RemovedRenderAssets	List of removed textures or meshes.
```

<a id="sym-1355151"></a>

## FRenderAssetStreamingManager::InvalidateFileCache

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 207 · prototype

```
void FRenderAssetStreamingManager::InvalidateFileCache()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355040)

Комментарий исходника

```
Schedules file recache
```

<a id="sym-1355152"></a>

## FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 210 · prototype

```
bool FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(int32 NumElementsToProcess,int32 & OutParallelForMinBatchSize)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355012)

Комментарий исходника

```
Whether it is allowed for this manager to use more cores using ParallelFor when doing the incremental update.
```

<a id="sym-1355153"></a>

## FRenderAssetStreamingManager::RemoveStaticReferences

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 218 · prototype

```
void FRenderAssetStreamingManager::RemoveStaticReferences(const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355037)

Комментарий исходника

```
Remove any references in level managers to this component
```

<a id="sym-1355154"></a>

## FRenderAssetStreamingManager::UpdateStreamingRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 228 · prototype

```
void FRenderAssetStreamingManager::UpdateStreamingRenderAssets(int32 StageIndex,int32 NumStages,bool bAsync=false)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355047)

Комментарий исходника

```
Not thread-safe: Updates a portion (as indicated by 'StageIndex') of all streaming textures/meshes,
allowing their streaming state to progress.

@param StageIndex		Current stage index
@param NumUpdateStages	Number of texture/mesh update stages
@Param bAsync			Whether this is called on an async task
```

<a id="sym-1355155"></a>

## FRenderAssetStreamingManager::TickFastResponseAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 231 · prototype

```
void FRenderAssetStreamingManager::TickFastResponseAssets()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355014)

Комментарий исходника

```
Check visibility of fast response assets and initiate stream-in requests if necessary.
```

<a id="sym-1355156"></a>

## FRenderAssetStreamingManager::ProcessRemovedRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 233 · prototype

```
void FRenderAssetStreamingManager::ProcessRemovedRenderAssets()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355015)

<a id="sym-1355157"></a>

## FRenderAssetStreamingManager::ProcessAddedRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 234 · prototype

```
void FRenderAssetStreamingManager::ProcessAddedRenderAssets()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355016)

<a id="sym-1355158"></a>

## FRenderAssetStreamingManager::ConditionalUpdateStaticData

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 235 · prototype

```
void FRenderAssetStreamingManager::ConditionalUpdateStaticData()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355017)

<a id="sym-1355159"></a>

## FRenderAssetStreamingManager::ProcessLevelsToReferenceToStreamedTextures

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 236 · prototype

```
void FRenderAssetStreamingManager::ProcessLevelsToReferenceToStreamedTextures()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355019)

<a id="sym-1355160"></a>

## FRenderAssetStreamingManager::PrepareAsyncTask

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 239 · prototype

```
void FRenderAssetStreamingManager::PrepareAsyncTask(bool bProcessEverything)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355021)

Комментарий исходника

```
Adds new textures/meshes and level data on the gamethread (while the worker thread isn't active).
```

<a id="sym-1355161"></a>

## FRenderAssetStreamingManager::CheckUserSettings

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 242 · prototype

```
void FRenderAssetStreamingManager::CheckUserSettings()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355055)

Комментарий исходника

```
Checks for updates in the user settings (CVars, etc).
```

<a id="sym-1355162"></a>

## FRenderAssetStreamingManager::BoostTextures

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 248 · prototype

```
void FRenderAssetStreamingManager::BoostTextures(AActor * Actor,float BoostFactor)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355022)

Комментарий исходника

```
Temporarily boosts the streaming distance factor by the specified number.
This factor is automatically reset to 1.0 after it's been used for mip-calculations.
```

<a id="sym-1355163"></a>

## FRenderAssetStreamingManager::SetOptionalBulkData

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 253 · prototype

```
void FRenderAssetStreamingManager::SetOptionalBulkData(UTexture * Texture,bool bHasOptionalBulkData)
```

Комментарий исходника

```
Updates the state of a texture with information about it's optional bulkdata
```

<a id="sym-1355164"></a>

## FRenderAssetStreamingManager::StreamRenderAssets

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 260 · prototype

```
void FRenderAssetStreamingManager::StreamRenderAssets(bool bProcessEverything)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355052)

Комментарий исходника

```
Stream textures/meshes in/out, based on the priorities calculated by the async work.

@param bProcessEverything	Whether we're processing all textures in one go
```

<a id="sym-1355165"></a>

## FRenderAssetStreamingManager::GetNumStreamedMipsArray

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 262 · function

```
TConstArrayView<int32> FRenderAssetStreamingManager::GetNumStreamedMipsArray(EStreamableRenderAssetType AssetType) const
```

AST · строки 262–276

```
264 Выбор ветви — switch (AssetType)
266   Ветка EStreamableRenderAssetType::Texture
267     Возвращает MakeArrayView(NumStreamedMips_Texture)
268   Ветка EStreamableRenderAssetType::StaticMesh
269     Возвращает MakeArrayView(NumStreamedMips_StaticMesh)
270   Ветка EStreamableRenderAssetType::SkeletalMesh
271     Возвращает MakeArrayView(NumStreamedMips_SkeletalMesh)
272   Ветка default
273     Вызывает check(false)
274     Возвращает TConstArrayView<int32>()
```

<a id="sym-1355166"></a>

## FRenderAssetStreamingManager::FPointerKeyFunc::GetSetKey

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 291 · function

```
KeyInitType FRenderAssetStreamingManager::FPointerKeyFunc::GetSetKey(ElementInitType & Element)
```

AST · строки 291–291

```
291 Возвращает Element
```

<a id="sym-1355167"></a>

## FRenderAssetStreamingManager::FPointerKeyFunc::GetSetKey

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 292 · function

```
KeyInitType FRenderAssetStreamingManager::FPointerKeyFunc::GetSetKey(const TObjectPtr<UStreamableRenderAsset> & Element)
```

Возвращает результат Element.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает Element.Get()
```

<a id="sym-1355168"></a>

## FRenderAssetStreamingManager::FPointerKeyFunc::Matches

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 293 · function

```
bool FRenderAssetStreamingManager::FPointerKeyFunc::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 293–293

```
293 Возвращает A == B
```

<a id="sym-1355169"></a>

## FRenderAssetStreamingManager::FPointerKeyFunc::GetKeyHash

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 294 · function

```
uint32 FRenderAssetStreamingManager::FPointerKeyFunc::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает GetTypeHash(Key)
```

<a id="sym-1355170"></a>

## FRenderAssetStreamingManager::SetLastUpdateTime

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 307 · prototype

```
void FRenderAssetStreamingManager::SetLastUpdateTime()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355056)

<a id="sym-1355171"></a>

## FRenderAssetStreamingManager::UpdateStats

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 308 · prototype

```
void FRenderAssetStreamingManager::UpdateStats()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355057)

<a id="sym-1355172"></a>

## FRenderAssetStreamingManager::UpdateCSVOnlyStats

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 309 · prototype

```
void FRenderAssetStreamingManager::UpdateCSVOnlyStats()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355058)

<a id="sym-1355173"></a>

## FRenderAssetStreamingManager::LogViewLocationChange

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 310 · prototype

```
void FRenderAssetStreamingManager::LogViewLocationChange()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355059)

<a id="sym-1355174"></a>

## FRenderAssetStreamingManager::IncrementalUpdate

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 312 · prototype

```
void FRenderAssetStreamingManager::IncrementalUpdate(float Percentage,bool bUpdateDynamicComponents)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355013)

<a id="sym-1355175"></a>

## FRenderAssetStreamingManager::UpdatePendingStates

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 319 · prototype

```
void FRenderAssetStreamingManager::UpdatePendingStates(bool bUpdateDynamicComponents)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355020)

Комментарий исходника

```
Update all pending states.

@param bUpdateDynamicComponents		Whether dynamic component state should also be updated.
```

<a id="sym-1355176"></a>

## FRenderAssetStreamingManager::SyncStates

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 326 · prototype

```
void FRenderAssetStreamingManager::SyncStates(bool bCompleteFullUpdateCycle)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355043)

Комментарий исходника

```
Complete all pending async work and complete all pending state updates.

@param bCompleteFullUpdateCycle		Whether to complete the full update cycle usually spread accross several frames.
```

<a id="sym-1355177"></a>

## FRenderAssetStreamingManager::ProcessPendingMipCopyRequests

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 333 · prototype

```
void FRenderAssetStreamingManager::ProcessPendingMipCopyRequests()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355053)

Комментарий исходника

```
Called on game thread when no new elements are added to the StreamingRenderAssets array and
the elements in the array are not removed or reordered. This runs in parrallel with the
async update task so the streaming meta data in each FStreamingRenderAsset can change
```

<a id="sym-1355178"></a>

## FRenderAssetStreamingManager::TickDeferredMipLevelChangeCallbacks

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 339 · prototype

```
void FRenderAssetStreamingManager::TickDeferredMipLevelChangeCallbacks()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355054)

Комментарий исходника

```
Mip-change callbacks can only be called on the game thread.
When asset streamign status is updated on an async task, we need to tick their callabcks later.
```

<a id="sym-1355179"></a>

## FRenderAssetStreamingManager::ProcessPendingLevelManagers

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 341 · prototype

```
void FRenderAssetStreamingManager::ProcessPendingLevelManagers()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355025)

<a id="sym-1355180"></a>

## FRenderAssetStreamingManager::FPendingMipCopyRequest::FPendingMipCopyRequest

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 381 · prototype

```
FRenderAssetStreamingManager::FPendingMipCopyRequest::FPendingMipCopyRequest()
```

Явное объявление · строки 381–381

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355181"></a>

## FRenderAssetStreamingManager::FPendingMipCopyRequest::FPendingMipCopyRequest

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 383 · function

```
FRenderAssetStreamingManager::FPendingMipCopyRequest::FPendingMipCopyRequest(const UStreamableRenderAsset * InAsset,int32 InCachedIdx)
```

AST · строки 383–386

```
384 Инициализирует — : RenderAsset(InAsset) , CachedIdx(InCachedIdx)
386 Пустое тело функции.
```

<a id="sym-1355182"></a>

## FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::FScopedLevelRenderAssetManagersLock

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 403 · prototype

```
FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::FScopedLevelRenderAssetManagersLock(FRenderAssetStreamingManager * InStreamingManager)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355023)

<a id="sym-1355183"></a>

## FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::~FScopedLevelRenderAssetManagersLock

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 405 · prototype

```
FRenderAssetStreamingManager::FScopedLevelRenderAssetManagersLock::~FScopedLevelRenderAssetManagersLock()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355024)

<a id="sym-1355184"></a>

## FRenderAssetStreamingManager::MarkMountedStateDirty

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 459 · prototype

```
void FRenderAssetStreamingManager::MarkMountedStateDirty(FIoFilenameHash FilenameHash)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355005)

<a id="sym-1355185"></a>

## FRenderAssetStreamingManager::GetStreamingRenderAssetsAsyncSafe

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 466 · prototype

```
TArray<FStreamingRenderAsset> & FRenderAssetStreamingManager::GetStreamingRenderAssetsAsyncSafe()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355003)

<a id="sym-1355186"></a>

## FRenderAssetStreamingManagerHelper::GetWorldTime

Source/Runtime/Engine/Private/Streaming/StreamingManagerTexture.h, строка 480 · prototype

```
float FRenderAssetStreamingManagerHelper::GetWorldTime(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355095)

<a id="sym-1355187"></a>

## FStreamingRenderAsset::FStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 27 · function

```
FStreamingRenderAsset::FStreamingRenderAsset(UStreamableRenderAsset * InRenderAsset,TConstArrayView<int32> NumStreamedMips,const FRenderAssetStreamingSettings & Settings)
```

AST · строки 27–60

```
31 Инициализирует — : RenderAsset(InRenderAsset) , SSAMAssetHandle(InRenderAsset->GetSSAMAssetHandle()) , RenderAssetType(InRenderAsset->GetRenderAssetType())
35 Вызывает UpdateStaticData(Settings)
36 Вызывает UpdateDynamicData(NumStreamedMips, Settings)
41 Записывает в InstanceRemovedTimestamp значение GIsEditor ? FApp::GetCurrentTime() : -FLT_MAX
42 Записывает в DynamicBoostFactor значение 1.f
44 Вызывает SetFlag(FStreamingRenderAssetFlags::HasUpdatePending, InRenderAsset && InRenderAsset->bHasStreamingUpdatePending)
45 Вызывает SetFlag(FStreamingRenderAssetFlags::WasSSAMRegistered, FSimpleStreamableAssetManager::IsAssetRegistered(SSAMAssetHandle))
47 Вызывает SetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic, false)
48 Вызывает SetFlag(FStreamingRenderAssetFlags::UseUnkownRefHeuristic, false)
49 Записывает в NumMissingMips значение 0
50 Вызывает SetFlag(FStreamingRenderAssetFlags::LooksLowRes, false)
51 Вызывает SetFlag(FStreamingRenderAssetFlags::MissingTooManyMips, false)
52 Записывает в VisibleWantedMips значение MinAllowedMips
53 Записывает в HiddenWantedMips значение MinAllowedMips
54 Записывает в RetentionPriority значение 0
55 Записывает в NormalizedScreenSize значение 0.f
56 Записывает в BudgetedMips значение MinAllowedMips
57 Записывает в NumForcedMips значение 0
58 Записывает в LoadOrderPriority значение 0
59 Записывает в WantedMips значение MinAllowedMips
```

<a id="sym-1355188"></a>

## FStreamingRenderAsset::UpdateStaticData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 62 · function

```
void FStreamingRenderAsset::UpdateStaticData(const FRenderAssetStreamingSettings & Settings)
```

AST · строки 62–150

```
64 Вызывает FMemory::Memzero(CumulativeLODSizes)
66 Если (RenderAsset)
68   Объявляет — const FStreamableRenderResourceState ResourceState = RenderAsset->GetStreamableResourceState();
70   Записывает в LODGroup значение RenderAsset->GetLODGroupForStreaming()
71   Записывает в BudgetMipBias значение 0
73   Если (IsTexture())
75     Если (!ensureMsgf(FMath::IsWithin(LODGroup, 0, (int32)TEXTUREGROUP_MAX), TEXT("Invalid LODGroup %d for %s"), LODGroup, *RenderAsset->GetName()))
77       Записывает в LODGroup значение 0
80     Вызывает check(ResourceState.MaxNumLODs <= UE_ARRAY_COUNT(CumulativeLODSizes))
81     Объявляет — const TextureGroup TextureLODGroup = static_cast<TextureGroup>(LODGroup);
82     Записывает в BoostFactor значение GetExtraBoost(TextureLODGroup, Settings)
83     Вызывает SetFlag(FStreamingRenderAssetFlags::LoadWithHigherPriority, Settings.HighPriorityLoad_Texture[LODGroup])
84     Вызывает SetFlag(FStreamingRenderAssetFlags::IsTerrainTexture, (TextureLODGroup == TEXTUREGROUP_Terrain_Heightmap || TextureLODGroup == TEXTUREGROUP_Terrain_Weightmap))
85     Вызывает SetFlag(FStreamingRenderAssetFlags::IsVirtualTexture, ResourceState.bSupportsVirtualStreaming)
87   Иначе
89     Вызывает check(ResourceState.MaxNumLODs <= UE_ARRAY_COUNT(CumulativeLODSizes_Mesh))
90     Вызывает check(ResourceState.MaxNumLODs <= UE_ARRAY_COUNT(LODScreenSizes))
93     Записывает в BoostFactor значение 1.f
94     Вызывает SetFlag(FStreamingRenderAssetFlags::LoadWithHigherPriority, false)
95     Вызывает SetFlag(FStreamingRenderAssetFlags::IsTerrainTexture, false)
96     Вызывает SetFlag(FStreamingRenderAssetFlags::IsVirtualTexture, false)
97     Если (RenderAssetType == EStreamableRenderAssetType::StaticMesh)
99       Объявляет — const UStaticMesh* StaticMesh = CastChecked<UStaticMesh>(RenderAsset);
100       Цикл — for (int32 LODIndex = 0; LODIndex < ResourceState.MaxNumLODs; ++LODIndex)
102         Вызывает check(LODIndex < UE_ARRAY_COUNT(LODScreenSizes))
106         Записывает в LODScreenSizes[ResourceState.MaxNumLODs - LODIndex - 1] значение StaticMesh->GetRenderData()->ScreenSize[LODIndex + ResourceState.AssetLODBias].GetValue() * 0.5f
109     Иначе
109       Если (RenderAssetType == EStreamableRenderAssetType::SkeletalMesh)
111         Объявляет — USkeletalMesh* SkeletalMesh = CastChecked<USkeletalMesh>(RenderAsset);
112         Цикл — for (int32 LODIndex = 0; LODIndex < ResourceState.MaxNumLODs; ++LODIndex)
114           Объявляет — const FSkeletalMeshLODInfo* AssetLODInfo = SkeletalMesh->GetLODInfo(LODIndex + ResourceState.AssetLODBias);
115           Записывает в LODScreenSizes[ResourceState.MaxNumLODs - LODIndex - 1] значение AssetLODInfo->ScreenSize.GetValue() * 0.5f
120   Цикл — for (int32 LODIndex = 0; LODIndex < ResourceState.MaxNumLODs; ++LODIndex)
122     Записывает в CumulativeLODSizes[LODIndex] значение RenderAsset->CalcCumulativeLODSize(LODIndex + 1)
126   Если (ResourceState.NumNonOptionalLODs < ResourceState.MaxNumLODs)
129     Записывает в OptionalMipsState значение EOptionalMipsState::OMS_NotCached
130     Записывает в OptionalFileHash значение RenderAsset->GetMipIoFilenameHash(ResourceState.LODCountToAssetFirstLODIdx(ResourceState.NumNonOptionalLODs + 1))
132   Иначе
134     Записывает в OptionalMipsState значение EOptionalMipsState::OMS_NoOptionalMips
135     Записывает в OptionalFileHash значение INVALID_IO_FILENAME_HASH
138 Иначе
140   Записывает в LODGroup значение TEXTUREGROUP_World
141   Записывает в RenderAssetType значение EStreamableRenderAssetType::None
142   Записывает в BudgetMipBias значение 0
143   Записывает в BoostFactor значение 1.f
144   Записывает в OptionalMipsState значение EOptionalMipsState::OMS_NoOptionalMips
145   Записывает в OptionalFileHash значение INVALID_IO_FILENAME_HASH
147   Вызывает SetFlag(FStreamingRenderAssetFlags::LoadWithHigherPriority, false)
148   Вызывает SetFlag(FStreamingRenderAssetFlags::IsTerrainTexture, false)
```

<a id="sym-1355189"></a>

## FStreamingRenderAsset::UpdateOptionalMipsState_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 152 · function

```
void FStreamingRenderAsset::UpdateOptionalMipsState_Async()
```

AST · строки 152–168

```
155 Объявляет — UStreamableRenderAsset* CachedRenderAsset = RenderAsset;
156 Если (CachedRenderAsset && OptionalMipsState == EOptionalMipsState::OMS_NotCached && OptionalFileHash != INVALID_IO_FILENAME_HASH)
158   Объявляет — FStreamableRenderResourceState ResourceState = CachedRenderAsset->GetStreamableResourceState();
159   Если (ResourceState.IsValid() && CachedRenderAsset->DoesMipDataExist(ResourceState.AssetLODBias))
161     Записывает в OptionalMipsState значение EOptionalMipsState::OMS_HasOptionalMips
163   Иначе
165     Записывает в OptionalMipsState значение EOptionalMipsState::OMS_NoOptionalMips
```

<a id="sym-1355190"></a>

## FStreamingRenderAsset::UpdateDynamicData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 170 · function

```
void FStreamingRenderAsset::UpdateDynamicData(TConstArrayView<int32> NumStreamedMips,const FRenderAssetStreamingSettings & Settings,TArray<UStreamableRenderAsset * > * DeferredTickCBAssets)
```

AST · строки 170–261

```
173 Если (RenderAsset)
176   Объявляет — const FStreamableRenderResourceState ResourceState = UpdateStreamingStatus(DeferredTickCBAssets);
179   Объявляет — const float LastRenderTimeForTexture = RenderAsset->GetLastRenderTimeForStreaming();
180   Записывает в LastRenderTime значение (FApp::GetCurrentTime() > LastRenderTimeForTexture) ? float( FApp::GetCurrentTime() - LastRenderTimeForTexture ) : 0.0f
182   Объявляет — const bool bForceFullyLoadFlag = RenderAsset->ShouldMipLevelsBeForcedResident();
183   Вызывает SetFlag(FStreamingRenderAssetFlags::ForceFullyLoad, bForceFullyLoadFlag)
185   Вызывает SetFlag(FStreamingRenderAssetFlags::IgnoreStreamingMipBias, RenderAsset->bIgnoreStreamingMipBias)
187   Объявляет — const int32 NumCinematicMipLevels = (bForceFullyLoadFlag && RenderAsset->bUseCinematicMipLevels) ? RenderAsset->NumCinematicMipLevels : 0;
189   Объявляет — int32 LODBias = 0;
190   Если (!Settings.bUseAllMips)
192     Объявляет — const int32 ResourceLODBias = FMath::Max<int32>(0, RenderAsset->GetCachedLODBias() - ResourceState.AssetLODBias);
193     Записывает в LODBias значение FMath::Max<int32>(ResourceLODBias - NumCinematicMipLevels, 0)
196     Если (IsMaxResolutionAffectedByGlobalBias() && !Settings.bUsePerTextureBias)
198       Обновляет LODBias операцией += с Settings.GlobalMipBias
201     Обновляет LODBias операцией += с BudgetMipBias
203     Ветка препроцессора — #if PLATFORM_DESKTOP
204       Если (GUseMobileLODBiasOnDesktopES31 != 0 && GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1)
206         Обновляет LODBias операцией += с ResourceState.LODBiasModifier
211   Объявляет — int32 LocalNoRefBias = 0;
212   Если (RenderAssetType == EStreamableRenderAssetType::StaticMesh || RenderAssetType == EStreamableRenderAssetType::SkeletalMesh)
214     Записывает в LocalNoRefBias значение RenderAsset->GetCurrentNoRefStreamingLODBias()
215     Если (LocalNoRefBias < 0)
217       Записывает в LocalNoRefBias значение GDefaultNoRefBias
220   Записывает в NoRefLODBias значение LocalNoRefBias
222   Вызывает check( ResourceState.MaxNumLODs >= ResourceState.NumNonOptionalLODs )
223   Вызывает check( ResourceState.NumNonOptionalLODs >= ResourceState.NumNonStreamingLODs )
228   Если (OptionalMipsState != EOptionalMipsState::OMS_HasOptionalMips || ResidentMips < ResourceState.NumNonOptionalLODs)
230     Записывает в MaxAllowedMips значение FMath::Clamp<int32>(ResourceState.MaxNumLODs - LODBias, ResourceState.NumNonStreamingLODs, ResourceState.NumNonOptionalLODs)
232   Иначе
234     Записывает в MaxAllowedMips значение FMath::Clamp<int32>(ResourceState.MaxNumLODs - LODBias, ResourceState.NumNonStreamingLODs, ResourceState.MaxNumLODs)
237   Вызывает check( MaxAllowedMips >= ResourceState.NumNonStreamingLODs )
239   Вызывает check(LODGroup < NumStreamedMips.Num())
240   Если (NumStreamedMips[LODGroup] > 0)
242     Записывает в MinAllowedMips значение FMath::Clamp<int32>(ResourceState.MaxNumLODs - NumStreamedMips[LODGroup], ResourceState.NumNonStreamingLODs, MaxAllowedMips)
244   Иначе
246     Записывает в MinAllowedMips значение ResourceState.NumNonStreamingLODs
249 Иначе
251   Вызывает SetFlag(FStreamingRenderAssetFlags::ForceFullyLoad, false)
252   Вызывает SetFlag(FStreamingRenderAssetFlags::IgnoreStreamingMipBias, false)
253   Записывает в ResidentMips значение 0
254   Записывает в RequestedMips значение 0
255   Записывает в MinAllowedMips значение 0
256   Записывает в MaxAllowedMips значение 0
257   Записывает в NoRefLODBias значение 0
258   Записывает в OptionalMipsState значение EOptionalMipsState::OMS_NotCached
259   Записывает в LastRenderTime значение FLT_MAX
```

<a id="sym-1355191"></a>

## FStreamingRenderAsset::UpdateStreamingStatus

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 263 · function

```
FStreamableRenderResourceState FStreamingRenderAsset::UpdateStreamingStatus(TArray<UStreamableRenderAsset * > * DeferredTickCBAssets)
```

AST · строки 263–279

```
265 Объявляет — FStreamableRenderResourceState ResourceState;
267 Если (RenderAsset)
269   Вызывает RenderAsset->TickStreaming(UStreamableRenderAsset::ETickStreamingFlags::SendCompletionEvents, DeferredTickCBAssets)
272   Записывает в ResourceState значение RenderAsset->GetStreamableResourceState()
275   Записывает в ResidentMips значение ResourceState.NumResidentLODs
276   Записывает в RequestedMips значение ResourceState.NumRequestedLODs
278 Возвращает ResourceState
```

<a id="sym-1355192"></a>

## FStreamingRenderAsset::GetExtraBoost

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 281 · function

```
float FStreamingRenderAsset::GetExtraBoost(TextureGroup LODGroup,const FRenderAssetStreamingSettings & Settings)
```

AST · строки 281–303

```
283 Объявляет — const float DistanceScale = GetDefaultExtraBoost(Settings.bUseNewMetrics);
285 Если (LODGroup == TEXTUREGROUP_Terrain_Heightmap || LODGroup == TEXTUREGROUP_Terrain_Weightmap)
289   Возвращает DistanceScale
291 Иначе
291   Если (LODGroup == TEXTUREGROUP_Lightmap)
293     Возвращает FMath::Min<float>(DistanceScale, GLightmapStreamingFactor)
295   Иначе
295     Если (LODGroup == TEXTUREGROUP_Shadowmap)
297       Возвращает FMath::Min<float>(DistanceScale, GShadowmapStreamingFactor)
299     Иначе
301       Возвращает DistanceScale
```

<a id="sym-1355193"></a>

## FStreamingRenderAsset::GetWantedMipsFromSize

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 305 · function

```
int32 FStreamingRenderAsset::GetWantedMipsFromSize(float Size,float InvMaxScreenSizeOverAllViews) const
```

AST · строки 305–332

```
307 Если (IsTexture())
309   Объявляет — float WantedMipsFloat = 1.0f + FMath::Log2(FMath::Max(1.f, Size));
310   Объявляет — int32 WantedMipsInt = FMath::CeilToInt(WantedMipsFloat);
311   Возвращает FMath::Clamp<int32>(WantedMipsInt, MinAllowedMips, MaxAllowedMips)
313 Иначе
315   Вызывает check(RenderAssetType == EStreamableRenderAssetType::StaticMesh || RenderAssetType == EStreamableRenderAssetType::SkeletalMesh)
316   Если (Size == FLT_MAX)
318     Возвращает MaxAllowedMips
320   Объявляет — int32 Result = MaxAllowedMips;
321   Объявляет — const float NormalizedSize = Size * InvMaxScreenSizeOverAllViews;
322   Цикл — for (int32 NumMips = MinAllowedMips; NumMips <= MaxAllowedMips; ++NumMips)
324     Если (GetNormalizedScreenSize(NumMips) >= NormalizedSize)
326       Записывает в Result значение NumMips
327       Выходит из ближайшего цикла или switch — break;
330   Возвращает GetFlag(FStreamingRenderAssetFlags::UseUnkownRefHeuristic) ? FMath::Max(Result - NoRefLODBias, MinAllowedMips) : Result
330   Операция — ;
```

<a id="sym-1355194"></a>

## FStreamingRenderAsset::SetPerfectWantedMips_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 335 · function

```
void FStreamingRenderAsset::SetPerfectWantedMips_Async(float MaxSize,float MaxSize_VisibleOnly,float MaxScreenSizeOverAllViews,int32 MaxNumForcedLODs,bool InLooksLowRes,const FRenderAssetStreamingSettings & Settings)
```

AST · строки 335–376

```
343 Вызывает SetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic, (MaxSize == FLT_MAX || MaxSize_VisibleOnly == FLT_MAX))
344 Вызывает SetFlag(FStreamingRenderAssetFlags::LooksLowRes, InLooksLowRes)
345 Записывает в NormalizedScreenSize значение 0.f
347 Если (MaxNumForcedLODs >= MaxAllowedMips)
349   Записывает в VisibleWantedMips значение HiddenWantedMips = NumForcedMips = MaxAllowedMips
350   Записывает в NumMissingMips значение 0
351   Завершает вызов без значения
354 Объявляет — float InvMaxScreenSizeOverAllViews = 1.f;
355 Если (IsMesh())
357   Записывает в InvMaxScreenSizeOverAllViews значение 1.f / MaxScreenSizeOverAllViews
358   Записывает в NormalizedScreenSize значение FMath::Max(MaxSize, MaxSize_VisibleOnly) * InvMaxScreenSizeOverAllViews
361 Записывает в NumForcedMips значение FMath::Min(MaxNumForcedLODs, MaxAllowedMips)
362 Записывает в VisibleWantedMips значение FMath::Max(GetWantedMipsFromSize(MaxSize_VisibleOnly, InvMaxScreenSizeOverAllViews), NumForcedMips)
365 Если (GetFlag(FStreamingRenderAssetFlags::IsTerrainTexture) || GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic) || GetFlag(FStreamingRenderAssetFlags::LooksLowRes))
367   Записывает в HiddenWantedMips значение FMath::Max(GetWantedMipsFromSize(MaxSize, InvMaxScreenSizeOverAllViews), NumForcedMips)
368   Записывает в NumMissingMips значение 0
370 Иначе
372   Записывает в HiddenWantedMips значение FMath::Max(GetWantedMipsFromSize(MaxSize * Settings.HiddenPrimitiveScale, InvMaxScreenSizeOverAllViews), NumForcedMips)
374   Записывает в NumMissingMips значение FMath::Max<int32>(GetWantedMipsFromSize(MaxSize, InvMaxScreenSizeOverAllViews) - FMath::Max<int32>(VisibleWantedMips, HiddenWantedMips), 0)
```

<a id="sym-1355195"></a>

## FStreamingRenderAsset::UpdateRetentionPriority_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 382 · function

```
int64 FStreamingRenderAsset::UpdateRetentionPriority_Async(bool bPrioritizeMesh)
```

AST · строки 382–414

```
385 Записывает в BudgetedMips значение GetPerfectWantedMips()
386 Записывает в RetentionPriority значение 0
388 Если (RenderAsset)
390   Объявляет — const bool bIsHuge = GetSize(BudgetedMips) >= 8 * 1024 * 1024 && LODGroup != TEXTUREGROUP_Lightmap && LODGroup != TEXTUREGROUP_Shadowmap;
391   Объявляет — const bool bIsTerrainTextureFlag = GetFlag(FStreamingRenderAssetFlags::IsTerrainTexture);
392   Объявляет — const bool bForceFullyLoadHeuristicFlag = GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic);
393   Объявляет — const bool bLooksLowResFlag = GetFlag(FStreamingRenderAssetFlags::LooksLowRes);
394   Объявляет — const bool bShouldKeep = bIsTerrainTextureFlag || bForceFullyLoadHeuristicFlag || (bLooksLowResFlag && !bIsHuge);
395   Объявляет — const bool bIsSmall = GetSize(BudgetedMips) <= 200 * 1024;
396   Объявляет — const bool bIsVisible = VisibleWantedMips >= HiddenWantedMips;
401   Если (bPrioritizeMesh && IsMesh())
401     Обновляет RetentionPriority операцией += с 4096
402   Если (bShouldKeep)
402     Обновляет RetentionPriority операцией += с 2048
403   Если (bIsVisible)
403     Обновляет RetentionPriority операцией += с 1024
404   Если (!bIsHuge)
404     Обновляет RetentionPriority операцией += с 512
405   Если (GetFlag(FStreamingRenderAssetFlags::LoadWithHigherPriority) || bIsSmall)
405     Обновляет RetentionPriority операцией += с 256
406   Если (!bIsVisible)
406     Обновляет RetentionPriority операцией += с FMath::Clamp<int32>(255 - (int32)LastRenderTime, 1, 255)
408   Возвращает GetSize(BudgetedMips)
410 Иначе
412   Возвращает 0
```

<a id="sym-1355196"></a>

## FStreamingRenderAsset::ClampMaxResChange_Internal

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 416 · function

```
int32 FStreamingRenderAsset::ClampMaxResChange_Internal(int32 NumMipDropRequested) const
```

Возвращает результат FMath::Min с аргументами MaxAllowedMips - MinAllowedMips - 1, NumMipDropRequested. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–420

```
419 Возвращает FMath::Min(MaxAllowedMips - MinAllowedMips - 1, NumMipDropRequested)
```

<a id="sym-1355197"></a>

## FStreamingRenderAsset::DropMaxResolution_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 422 · function

```
int64 FStreamingRenderAsset::DropMaxResolution_Async(int32 NumDroppedMips)
```

AST · строки 422–451

```
424 Если (RenderAsset)
426   Записывает в NumDroppedMips значение ClampMaxResChange_Internal(NumDroppedMips)
428   Если (NumDroppedMips > 0)
431     Обновляет MaxAllowedMips операцией -= с NumDroppedMips
432     Обновляет BudgetMipBias операцией += с NumDroppedMips
434     Если (BudgetedMips > MaxAllowedMips)
436       Объявляет — const int64 FreedMemory = GetSize(BudgetedMips) - GetSize(MaxAllowedMips);
438       Записывает в BudgetedMips значение MaxAllowedMips
439       Записывает в VisibleWantedMips значение FMath::Min<int32>(VisibleWantedMips, MaxAllowedMips)
440       Записывает в HiddenWantedMips значение FMath::Min<int32>(HiddenWantedMips, MaxAllowedMips)
442       Возвращает FreedMemory
445   Иначе
447     Возвращает DropOneMip_Async()
450 Возвращает 0
```

<a id="sym-1355198"></a>

## FStreamingRenderAsset::DropOneMip_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 453 · function

```
int64 FStreamingRenderAsset::DropOneMip_Async()
```

AST · строки 453–464

```
455 Если (RenderAsset && BudgetedMips > MinAllowedMips)
457   Операция — --BudgetedMips
458   Возвращает GetSize(BudgetedMips + 1) - GetSize(BudgetedMips)
460 Иначе
462   Возвращает 0
```

<a id="sym-1355199"></a>

## FStreamingRenderAsset::KeepOneMip_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 466 · function

```
int64 FStreamingRenderAsset::KeepOneMip_Async()
```

AST · строки 466–477

```
468 Если (RenderAsset && BudgetedMips < FMath::Min<int32>(ResidentMips, MaxAllowedMips))
470   Операция — ++BudgetedMips
471   Возвращает GetSize(BudgetedMips) - GetSize(BudgetedMips - 1)
473 Иначе
475   Возвращает 0
```

<a id="sym-1355200"></a>

## FStreamingRenderAsset::GetDropMaxResMemDelta

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 479 · function

```
int64 FStreamingRenderAsset::GetDropMaxResMemDelta(int32 NumDroppedMips) const
```

AST · строки 479–488

```
481 Если (RenderAsset)
483   Записывает в NumDroppedMips значение ClampMaxResChange_Internal(NumDroppedMips)
484   Возвращает GetSize(MaxAllowedMips) - GetSize(MaxAllowedMips - NumDroppedMips)
487 Возвращает 0
```

<a id="sym-1355201"></a>

## FStreamingRenderAsset::GetDropOneMipMemDelta

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 490 · function

```
int64 FStreamingRenderAsset::GetDropOneMipMemDelta() const
```

AST · строки 490–493

```
492 Возвращает GetSize(BudgetedMips + 1) - GetSize(BudgetedMips)
```

<a id="sym-1355202"></a>

## FStreamingRenderAsset::UpdateLoadOrderPriority_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 495 · function

```
bool FStreamingRenderAsset::UpdateLoadOrderPriority_Async(const FRenderAssetStreamingSettings & Settings)
```

AST · строки 495–544

```
497 Записывает в LoadOrderPriority значение 0
498 Вызывает SetFlag(FStreamingRenderAssetFlags::MissingTooManyMips, false)
500 Объявляет — const bool bIsTerrainTextureFlag = GetFlag(FStreamingRenderAssetFlags::IsTerrainTexture);
503 Если (ResidentMips < VisibleWantedMips && VisibleWantedMips < BudgetedMips && BudgetedMips >= Settings.MinMipForSplitRequest && !bIsTerrainTextureFlag)
505   Записывает в WantedMips значение VisibleWantedMips
507 Иначе
509   Записывает в WantedMips значение BudgetedMips
513 Если (RenderAsset && WantedMips != RequestedMips)
515   Объявляет — const bool bIsVisible = ResidentMips < VisibleWantedMips;
516   Объявляет — const bool bMustLoadFirst = GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic) || bIsTerrainTextureFlag || GetFlag(FStreamingRenderAssetFlags::LoadWithHigherPriority);
518   Если (WantedMips > RequestedMips)
520     Объявляет — const bool bMipIsImportant = WantedMips - ResidentMips > (GetFlag(FStreamingRenderAssetFlags::LooksLowRes) || IsMesh() ? 1 : 2);
523     Вызывает SetFlag(FStreamingRenderAssetFlags::MissingTooManyMips, bIsVisible && bMipIsImportant && Settings.LowResHandlingMode != FRenderAssetStreamingSettings::LRHM_DoNothing)
525     Если (bIsVisible)
525       Обновляет LoadOrderPriority операцией += с 1024
526     Если (bMustLoadFirst)
526       Обновляет LoadOrderPriority операцией += с 512
527     Если (bMipIsImportant)
527       Обновляет LoadOrderPriority операцией += с 256
528     Если (!bIsVisible)
528       Обновляет LoadOrderPriority операцией += с FMath::Clamp<int32>(255 - (int32)LastRenderTime, 1, 255)
530   Иначе
534     Если (!bMustLoadFirst)
534       Обновляет LoadOrderPriority операцией += с 1024
535     Если (!bIsVisible)
535       Обновляет LoadOrderPriority операцией += с 512
538   Возвращает true
540 Иначе
542   Возвращает false
```

<a id="sym-1355203"></a>

## FStreamingRenderAsset::CancelStreamingRequest

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 546 · function

```
void FStreamingRenderAsset::CancelStreamingRequest()
```

AST · строки 546–553

```
548 Если (RenderAsset)
550   Вызывает RenderAsset->CancelPendingStreamingRequest()
551   Вызывает UpdateStreamingStatus()
```

<a id="sym-1355204"></a>

## FStreamingRenderAsset::StreamWantedMips

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 555 · function

```
void FStreamingRenderAsset::StreamWantedMips(FRenderAssetStreamingManager & Manager)
```

Передаёт управление StreamWantedMips_Internal с аргументами Manager, false. Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает StreamWantedMips_Internal(Manager, false)
```

<a id="sym-1355205"></a>

## FStreamingRenderAsset::CacheStreamingMetaData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 560 · function

```
void FStreamingRenderAsset::CacheStreamingMetaData()
```

AST · строки 560–565

```
562 Вызывает SetFlag(FStreamingRenderAssetFlags::CachedForceFullyLoadHeuristic, GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic))
563 Записывает в CachedWantedMips значение WantedMips
564 Записывает в CachedVisibleWantedMips значение VisibleWantedMips
```

<a id="sym-1355206"></a>

## FStreamingRenderAsset::StreamWantedMipsUsingCachedData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 567 · function

```
void FStreamingRenderAsset::StreamWantedMipsUsingCachedData(FRenderAssetStreamingManager & Manager)
```

Передаёт управление StreamWantedMips_Internal с аргументами Manager, true. Сам вызов записан как отдельная инструкция.

AST · строки 567–570

```
569 Вызывает StreamWantedMips_Internal(Manager, true)
```

<a id="sym-1355207"></a>

## FStreamingRenderAsset::StreamWantedMips_Internal

Source/Runtime/Engine/Private/Streaming/StreamingTexture.cpp, строка 572 · function

```
void FStreamingRenderAsset::StreamWantedMips_Internal(FRenderAssetStreamingManager & Manager,bool bUseCachedData)
```

AST · строки 572–616

```
574 Если (RenderAsset && !RenderAsset->HasPendingInitOrStreaming())
576   Объявляет — const FStreamableRenderResourceState ResourceState = RenderAsset->GetStreamableResourceState();
578   Объявляет — const uint32 bLocalForceFullyLoadHeuristic = bUseCachedData ? GetFlag(FStreamingRenderAssetFlags::CachedForceFullyLoadHeuristic) : GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic);
579   Объявляет — const int32 LocalVisibleWantedMips = bUseCachedData ? CachedVisibleWantedMips : VisibleWantedMips;
581   Записывает в ResidentMips значение ResourceState.NumResidentLODs
584   Объявляет — int32 LocalWantedMips = bUseCachedData ? CachedWantedMips : WantedMips;
585   Если (ResidentMips < ResourceState.NumNonOptionalLODs && LocalWantedMips > ResourceState.NumNonOptionalLODs)
587     Записывает в LocalWantedMips значение ResourceState.NumNonOptionalLODs
590   Ветка препроцессора — #if !UE_BUILD_SHIPPING
591     Записывает в RenderAsset->CachedNumWantedLODs значение static_cast<uint8>(LocalWantedMips)
594   Если (LocalWantedMips != ResidentMips)
596     Если (LocalWantedMips < ResidentMips)
602       Если (!Manager.StreamOutProtected(RenderAsset, LocalWantedMips))
604         Завершает вызов без значения
607     Иначе
609       Объявляет — const bool bShouldPrioritizeAsyncIORequest = (bLocalForceFullyLoadHeuristic || GetFlag(FStreamingRenderAssetFlags::IsTerrainTexture) || GetFlag(FStreamingRenderAssetFlags::LoadWithHigherPriority) || IsMissingTooManyMips()) && LocalWantedMips <= LocalVisibleWantedMips;
610       Вызывает RenderAsset->StreamIn(LocalWantedMips, bShouldPrioritizeAsyncIORequest)
612     Вызывает UpdateStreamingStatus()
613     Вызывает TrackRenderAssetEvent(this, RenderAsset, bLocalForceFullyLoadHeuristic != 0, &Manager)
```

<a id="sym-1355208"></a>

## FStreamingRenderAssetFlags::FStreamingRenderAssetFlags

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 42 · prototype

```
FStreamingRenderAssetFlags::FStreamingRenderAssetFlags()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355209"></a>

## FStreamingRenderAssetFlags::FStreamingRenderAssetFlags

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 43 · function

```
FStreamingRenderAssetFlags::FStreamingRenderAssetFlags(const FStreamingRenderAssetFlags & Other)
```

AST · строки 43–43

```
43 Инициализирует — : Storage(Other.Storage.load(std::memory_order_relaxed))
43 Пустое тело функции.
```

<a id="sym-1355210"></a>

## FStreamingRenderAssetFlags::FStreamingRenderAssetFlags

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 44 · function

```
FStreamingRenderAssetFlags::FStreamingRenderAssetFlags(FStreamingRenderAssetFlags && Other)
```

AST · строки 44–44

```
44 Инициализирует — : Storage(Other.Storage.load(std::memory_order_relaxed))
44 Пустое тело функции.
```

<a id="sym-1355211"></a>

## FStreamingRenderAssetFlags::operator =

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 46 · function

```
FStreamingRenderAssetFlags & FStreamingRenderAssetFlags::operator =(const FStreamingRenderAssetFlags & Other)
```

Границы Ctags · строки 46–46

```
46 Вызывает Storage.store(Other.Storage.load(std::memory_order_relaxed), std::memory_order_relaxed)
46 Возвращает *this
```

<a id="sym-1355212"></a>

## FStreamingRenderAssetFlags::operator =

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 47 · function

```
FStreamingRenderAssetFlags & FStreamingRenderAssetFlags::operator =(FStreamingRenderAssetFlags && Other)
```

Границы Ctags · строки 47–47

```
47 Вызывает Storage.store(Other.Storage.load(std::memory_order_relaxed), std::memory_order_relaxed)
47 Возвращает *this
```

<a id="sym-1355213"></a>

## FStreamingRenderAssetFlags::Get

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 49 · function

```
bool FStreamingRenderAssetFlags::Get(EBit Bit) const
```

AST · строки 49–52

```
51 Возвращает (Storage.load(std::memory_order_relaxed) & (uint16(1) << Bit)) != 0
```

<a id="sym-1355214"></a>

## FStreamingRenderAssetFlags::Set

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 54 · function

```
void FStreamingRenderAssetFlags::Set(EBit Bit,bool Value)
```

AST · строки 54–65

```
56 Объявляет — const uint16 Mask = uint16(1) << Bit;
57 Если (Value)
59   Вызывает Storage.fetch_or(Mask, std::memory_order_relaxed)
61 Иначе
63   Вызывает Storage.fetch_and(static_cast<uint16>(~Mask), std::memory_order_relaxed)
```

<a id="sym-1355215"></a>

## FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 91 · prototype

```
FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355216"></a>

## FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 92 · function

```
FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp(double V)
```

AST · строки 92–92

```
92 Инициализирует — : Value(V)
92 Пустое тело функции.
```

<a id="sym-1355217"></a>

## FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 93 · function

```
FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp(const FAtomicTimestamp & Other)
```

AST · строки 93–93

```
93 Инициализирует — : Value(Other.Value.load(std::memory_order_relaxed))
93 Пустое тело функции.
```

<a id="sym-1355218"></a>

## FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 94 · function

```
FStreamingRenderAsset::FAtomicTimestamp::FAtomicTimestamp(FAtomicTimestamp && Other)
```

AST · строки 94–94

```
94 Инициализирует — : Value(Other.Value.load(std::memory_order_relaxed))
94 Пустое тело функции.
```

<a id="sym-1355219"></a>

## FStreamingRenderAsset::FAtomicTimestamp::operator =

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 96 · function

```
FAtomicTimestamp & FStreamingRenderAsset::FAtomicTimestamp::operator =(double V)
```

Границы Ctags · строки 96–96

```
96 Вызывает Value.store(V, std::memory_order_relaxed)
96 Возвращает *this
```

<a id="sym-1355220"></a>

## FStreamingRenderAsset::FAtomicTimestamp::operator =

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 97 · function

```
FAtomicTimestamp & FStreamingRenderAsset::FAtomicTimestamp::operator =(const FAtomicTimestamp & Other)
```

Границы Ctags · строки 97–97

```
97 Вызывает Value.store(Other.Value.load(std::memory_order_relaxed), std::memory_order_relaxed)
97 Возвращает *this
```

<a id="sym-1355221"></a>

## FStreamingRenderAsset::FAtomicTimestamp::operator =

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 98 · function

```
FAtomicTimestamp & FStreamingRenderAsset::FAtomicTimestamp::operator =(FAtomicTimestamp && Other)
```

Границы Ctags · строки 98–98

```
98 Вызывает Value.store(Other.Value.load(std::memory_order_relaxed), std::memory_order_relaxed)
98 Возвращает *this
```

<a id="sym-1355222"></a>

## FStreamingRenderAsset::FAtomicTimestamp::operator double

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 100 · function

```
FStreamingRenderAsset::FAtomicTimestamp::operator double() const
```

Возвращает результат Value.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–100

```
100 Возвращает Value.load(std::memory_order_relaxed)
```

<a id="sym-1355223"></a>

## FStreamingRenderAsset::FStreamingRenderAsset

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 103 · prototype

```
FStreamingRenderAsset::FStreamingRenderAsset(UStreamableRenderAsset * InRenderAsset,TConstArrayView<int32> NumStreamedMips,const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355187)

<a id="sym-1355224"></a>

## FStreamingRenderAsset::UpdateStaticData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 109 · prototype

```
void FStreamingRenderAsset::UpdateStaticData(const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355188)

Комментарий исходника

```
Update data that should not change unless changing settings.
```

<a id="sym-1355225"></a>

## FStreamingRenderAsset::UpdateDynamicData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 112 · prototype

```
void FStreamingRenderAsset::UpdateDynamicData(TConstArrayView<int32> NumStreamedMips,const FRenderAssetStreamingSettings & Settings,TArray<UStreamableRenderAsset * > * DeferredTickCBAssets=nullptr)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355190)

Комментарий исходника

```
Update data that the engine could change through gameplay.
```

<a id="sym-1355226"></a>

## FStreamingRenderAsset::UpdateStreamingStatus

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 115 · prototype

```
FStreamableRenderResourceState FStreamingRenderAsset::UpdateStreamingStatus(TArray<UStreamableRenderAsset * > * DeferredTickCBAssets=nullptr)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355191)

Комментарий исходника

```
Lightweight version of UpdateDynamicData.
```

<a id="sym-1355227"></a>

## FStreamingRenderAsset::GetSize

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 123 · function

```
int32 FStreamingRenderAsset::GetSize(int32 InMipCount) const
```

AST · строки 123–128

```
125 Вызывает check(InMipCount > 0)
126 Вызывает check((uint32)InMipCount <= (IsTexture() ? UE_ARRAY_COUNT(CumulativeLODSizes) : UE_ARRAY_COUNT(CumulativeLODSizes_Mesh)))
127 Возвращает CumulativeLODSizes[InMipCount - 1]
```

<a id="sym-1355228"></a>

## FStreamingRenderAsset::GetStreamingAssetTypeStr

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 130 · function

```
const TCHAR * FStreamingRenderAsset::GetStreamingAssetTypeStr(EStreamableRenderAssetType InAssetType)
```

AST · строки 130–143

```
132 Выбор ветви — switch (InAssetType)
134   Ветка EStreamableRenderAssetType::Texture
135     Возвращает TEXT("Texture")
136   Ветка EStreamableRenderAssetType::StaticMesh
137     Возвращает TEXT("StaticMesh")
138   Ветка EStreamableRenderAssetType::SkeletalMesh
139     Возвращает TEXT("SkeletalMesh")
140   Ветка default
141     Возвращает TEXT("Unkown")
```

<a id="sym-1355229"></a>

## FStreamingRenderAsset::GetDefaultExtraBoost

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 145 · function

```
float FStreamingRenderAsset::GetDefaultExtraBoost(bool bUseNewMetrics)
```

AST · строки 145–149

```
148 Возвращает bUseNewMetrics ? .71f : 1.f
```

<a id="sym-1355230"></a>

## FStreamingRenderAsset::GetExtraBoost

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 151 · prototype

```
float FStreamingRenderAsset::GetExtraBoost(TextureGroup LODGroup,const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355192)

<a id="sym-1355231"></a>

## FStreamingRenderAsset::GetWantedMipsFromSize

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 153 · prototype

```
int32 FStreamingRenderAsset::GetWantedMipsFromSize(float Size,float InvMaxScreenSizeOverAllViews) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355193)

<a id="sym-1355232"></a>

## FStreamingRenderAsset::SetPerfectWantedMips_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 156 · prototype

```
void FStreamingRenderAsset::SetPerfectWantedMips_Async(float MaxSize,float MaxSize_VisibleOnly,float MaxScreenSizeOverAllViews,int32 MaxNumForcedLODs,bool InLooksLowRes,const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355194)

Комментарий исходника

```
Set the wanted mips from the async task data
```

<a id="sym-1355233"></a>

## FStreamingRenderAsset::UpdateRetentionPriority_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 165 · prototype

```
int64 FStreamingRenderAsset::UpdateRetentionPriority_Async(bool bPrioritizeMesh)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355195)

Комментарий исходника

```
Init BudgetedMip and update RetentionPriority. Returns the size that would be taken if all budgeted mips where loaded.
```

<a id="sym-1355234"></a>

## FStreamingRenderAsset::DropMaxResolution_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 168 · prototype

```
int64 FStreamingRenderAsset::DropMaxResolution_Async(int32 NumDroppedMips)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355197)

Комментарий исходника

```
Reduce the maximum allowed resolution by 1 mip. Return the size freed by doing so.
```

<a id="sym-1355235"></a>

## FStreamingRenderAsset::DropOneMip_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 171 · prototype

```
int64 FStreamingRenderAsset::DropOneMip_Async()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355198)

Комментарий исходника

```
Reduce BudgetedMip by 1 and return the size freed by doing so.
```

<a id="sym-1355236"></a>

## FStreamingRenderAsset::KeepOneMip_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 174 · prototype

```
int64 FStreamingRenderAsset::KeepOneMip_Async()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355199)

Комментарий исходника

```
Increase BudgetedMip by 1, up to resident mips, and return the size taken.
```

<a id="sym-1355237"></a>

## FStreamingRenderAsset::GetDropMaxResMemDelta

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 177 · prototype

```
int64 FStreamingRenderAsset::GetDropMaxResMemDelta(int32 NumDroppedMips) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355200)

Комментарий исходника

```
Return the memory delta in bytes caused by max resolution change. Actual memory reduction is smaller or equal. *
```

<a id="sym-1355238"></a>

## FStreamingRenderAsset::GetDropOneMipMemDelta

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 180 · prototype

```
int64 FStreamingRenderAsset::GetDropOneMipMemDelta() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355201)

Комментарий исходника

```
Return the memory delta in bytes if a mip is successfully dropped.
```

<a id="sym-1355239"></a>

## FStreamingRenderAsset::GetMaxAllowedSize

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 182 · function

```
float FStreamingRenderAsset::GetMaxAllowedSize(float MaxScreenSizeOverAllViews) const
```

AST · строки 182–185

```
184 Возвращает IsTexture() ? (float)(0x1 << (MaxAllowedMips - 1)) : MaxScreenSizeOverAllViews
```

<a id="sym-1355240"></a>

## FStreamingRenderAsset::GetNormalizedScreenSize

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 187 · function

```
float FStreamingRenderAsset::GetNormalizedScreenSize(int32 NumMips) const
```

AST · строки 187–192

```
189 Вызывает check(IsMesh())
190 Вызывает check(NumMips > 0 && (uint32)NumMips <= UE_ARRAY_COUNT(LODScreenSizes))
191 Возвращает LODScreenSizes[NumMips - 1]
```

<a id="sym-1355241"></a>

## FStreamingRenderAsset::GetLODScreenSize

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 194 · function

```
float FStreamingRenderAsset::GetLODScreenSize(int32 NumMips,float MaxScreenSizeOverAllViews) const
```

AST · строки 194–199

```
196 Возвращает IsTexture() ? static_cast<float>(1 << (NumMips - 1)) : GetNormalizedScreenSize(NumMips) * MaxScreenSizeOverAllViews
```

<a id="sym-1355242"></a>

## FStreamingRenderAsset::UpdateLoadOrderPriority_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 202 · prototype

```
bool FStreamingRenderAsset::UpdateLoadOrderPriority_Async(const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355202)

Комментарий исходника

```
Init load order. Return wether this texture has any load/unload request
```

<a id="sym-1355243"></a>

## FStreamingRenderAsset::UpdateOptionalMipsState_Async

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 204 · prototype

```
void FStreamingRenderAsset::UpdateOptionalMipsState_Async()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355189)

<a id="sym-1355244"></a>

## FStreamingRenderAsset::CancelStreamingRequest

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 206 · prototype

```
void FStreamingRenderAsset::CancelStreamingRequest()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355203)

<a id="sym-1355245"></a>

## FStreamingRenderAsset::StreamWantedMips

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 207 · prototype

```
void FStreamingRenderAsset::StreamWantedMips(FRenderAssetStreamingManager & Manager)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355204)

<a id="sym-1355246"></a>

## FStreamingRenderAsset::CacheStreamingMetaData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 210 · prototype

```
void FStreamingRenderAsset::CacheStreamingMetaData()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355205)

Комментарий исходника

```
Cache meta data (e.g. WantedMips) for StreamWantedMipsUsingCachedData to use later on
```

<a id="sym-1355247"></a>

## FStreamingRenderAsset::StreamWantedMipsUsingCachedData

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 214 · prototype

```
void FStreamingRenderAsset::StreamWantedMipsUsingCachedData(FRenderAssetStreamingManager & Manager)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355206)

Комментарий исходника

```
Stream using the meta data produced by last run of FRenderAssetStreamingMipCalcTask.
This allows streaming to happen in parallel with the async update task
```

<a id="sym-1355248"></a>

## FStreamingRenderAsset::IsTexture

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 216 · function

```
bool FStreamingRenderAsset::IsTexture() const
```

Результат определяет оператор == для левого операнда RenderAssetType и правого операнда EStreamableRenderAssetType::Texture.

AST · строки 216–219

```
218 Возвращает RenderAssetType == EStreamableRenderAssetType::Texture
```

<a id="sym-1355249"></a>

## FStreamingRenderAsset::IsVirtualTexture

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 221 · function

```
bool FStreamingRenderAsset::IsVirtualTexture() const
```

AST · строки 221–224

```
223 Возвращает RenderAssetType == EStreamableRenderAssetType::Texture && GetFlag(FStreamingRenderAssetFlags::IsVirtualTexture)
```

<a id="sym-1355250"></a>

## FStreamingRenderAsset::IsMesh

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 226 · function

```
bool FStreamingRenderAsset::IsMesh() const
```

Результат определяет оператор != для левого операнда RenderAssetType и правого операнда EStreamableRenderAssetType::Texture.

AST · строки 226–230

```
229 Возвращает RenderAssetType != EStreamableRenderAssetType::Texture
```

<a id="sym-1355251"></a>

## FStreamingRenderAsset::IsMissingTooManyMips

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 232 · function

```
bool FStreamingRenderAsset::IsMissingTooManyMips() const
```

Возвращает результат GetFlag с аргументами FStreamingRenderAssetFlags::MissingTooManyMips. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает GetFlag(FStreamingRenderAssetFlags::MissingTooManyMips)
```

<a id="sym-1355252"></a>

## FStreamingRenderAsset::GetFlag

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 237 · function

```
bool FStreamingRenderAsset::GetFlag(FStreamingRenderAssetFlags::EBit Bit) const
```

Возвращает результат Flags.Get с аргументами Bit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Flags.Get(Bit)
```

<a id="sym-1355253"></a>

## FStreamingRenderAsset::SetFlag

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 242 · function

```
void FStreamingRenderAsset::SetFlag(FStreamingRenderAssetFlags::EBit Bit,bool Value)
```

Передаёт управление Flags.Set с аргументами Bit, Value. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает Flags.Set(Bit, Value)
```

<a id="sym-1355254"></a>

## FStreamingRenderAsset::GetPerfectWantedMips

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 247 · function

```
int32 FStreamingRenderAsset::GetPerfectWantedMips() const
```

AST · строки 247–247

```
247 Возвращает FMath::Max<int32>(VisibleWantedMips, HiddenWantedMips)
```

<a id="sym-1355255"></a>

## FStreamingRenderAsset::IsMaxResolutionAffectedByGlobalBias

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 251 · function

```
bool FStreamingRenderAsset::IsMaxResolutionAffectedByGlobalBias() const
```

AST · строки 251–258

```
254 Возвращает (IsMesh() || LODGroup != TEXTUREGROUP_HierarchicalLOD) && !GetFlag(FStreamingRenderAssetFlags::IsTerrainTexture) && !(GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic) && GetFlag(FStreamingRenderAssetFlags::IgnoreStreamingMipBias)) && !(GIsEditor && GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic))
```

<a id="sym-1355256"></a>

## FStreamingRenderAsset::HasUpdatePending

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 260 · function

```
bool FStreamingRenderAsset::HasUpdatePending(bool bIsStreamingPaused,bool bHasViewPoint) const
```

AST · строки 260–267

```
262 Объявляет — const bool bBudgetedMipsIsValid = bHasViewPoint || GetFlag(FStreamingRenderAssetFlags::ForceFullyLoadHeuristic);
266 Возвращает !bIsStreamingPaused && (BudgetedMips > ResidentMips || !bBudgetedMipsIsValid)
```

<a id="sym-1355257"></a>

## FStreamingRenderAsset::StreamWantedMips_Internal

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 393 · prototype

```
void FStreamingRenderAsset::StreamWantedMips_Internal(FRenderAssetStreamingManager & Manager,bool bUseCachedData)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355207)

<a id="sym-1355258"></a>

## FStreamingRenderAsset::ClampMaxResChange_Internal

Source/Runtime/Engine/Private/Streaming/StreamingTexture.h, строка 395 · prototype

```
int32 FStreamingRenderAsset::ClampMaxResChange_Internal(int32 NumMipDropRequested) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355196)

<a id="sym-1355259"></a>

## FTexture2DArrayMipAllocator_Reallocate::FTexture2DArrayMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.cpp, строка 18 · function

```
FTexture2DArrayMipAllocator_Reallocate::FTexture2DArrayMipAllocator_Reallocate(UTexture * Texture)
```

AST · строки 18–21

```
19 Инициализирует — : FTextureMipAllocator(Texture, ETickState::AllocateMips, ETickThread::Async)
20 Пустое тело функции.
```

<a id="sym-1355260"></a>

## FTexture2DArrayMipAllocator_Reallocate::~FTexture2DArrayMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.cpp, строка 23 · function

```
FTexture2DArrayMipAllocator_Reallocate::~FTexture2DArrayMipAllocator_Reallocate()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1355261"></a>

## FTexture2DArrayMipAllocator_Reallocate::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.cpp, строка 27 · function

```
bool FTexture2DArrayMipAllocator_Reallocate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 27–58

```
29 Вызывает OutMipInfos.AddDefaulted(CurrentFirstLODIdx)
30 Вызывает StreamedMipData.AddDefaulted(CurrentFirstLODIdx)
31 Вызывает StreamedSliceSize.AddZeroed(CurrentFirstLODIdx)
34 Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
36   Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIdx];
37   Объявляет — FTextureMipInfo& MipInfo = OutMipInfos[MipIdx];
40   Записывает в MipInfo.Format значение Context.Resource->GetPixelFormat()
41   Записывает в MipInfo.SizeX значение OwnerMip.SizeX
42   Записывает в MipInfo.SizeY значение OwnerMip.SizeY
43   Записывает в MipInfo.ArraySize значение OwnerMip.SizeZ
45   Объявляет — uint32 TextureAlign = 0;
47   Записывает в MipInfo.DataSize значение MipInfo.ArraySize * CalcTextureMipMapSize(MipInfo.SizeX, MipInfo.SizeY, MipInfo.Format, 0)
48   Записывает в MipInfo.DestData значение FMemory::Malloc(MipInfo.DataSize, 16)
50   Вызывает check(MipInfo.DataSize % MipInfo.ArraySize == 0)
52   Вызывает StreamedMipData[MipIdx].Reset((uint8*)MipInfo.DestData)
53   Записывает в StreamedSliceSize[MipIdx] значение MipInfo.DataSize / MipInfo.ArraySize
56 Вызывает AdvanceTo(ETickState::UploadMips, ETickThread::Render)
57 Возвращает true
```

<a id="sym-1355262"></a>

## FTexture2DArrayMipAllocator_Reallocate::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.cpp, строка 60 · function

```
bool FTexture2DArrayMipAllocator_Reallocate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 60–111

```
62 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
64 Объявляет — const uint32 NumSlices = Context.Resource->GetSizeZ();
68 Объявляет — const FTexture2DMipMap& FirstMip = *Context.MipsView[PendingFirstLODIdx];
70 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2DArray(TEXT("FinalizeMips"), FirstMip.SizeX, FirstMip.SizeY, FirstMip.SizeZ, Context.Resource->GetPixelFormat()) .SetNumMips(ResourceState.NumRequestedLODs) .SetFlags(Context.Resource->GetCreationFlags()) .SetExtData(Context.Resource->GetExtData());
76 Записывает в IntermediateTextureRHI значение RHICmdList.CreateTexture(Desc)
81 Объявляет — FRHITexture* SrcTexture = Context.Resource->GetTexture2DArrayRHI();
82 Объявляет — FRHITexture* DstTexture = IntermediateTextureRHI.GetReference();
84 Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState(RHICmdList, SrcTexture, DstTexture)
88 Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
90   Объявляет — const FTexture2DMipMap& Mip = *Context.MipsView[MipIdx];
91   Объявляет — const uint8* MipData = StreamedMipData[MipIdx].Get();
92   Объявляет — const uint64 SlizeSize = StreamedSliceSize[MipIdx];
93   Если (MipData && SlizeSize)
95     Объявляет — const int32 RHIMipIndex = MipIdx - PendingFirstLODIdx;
96     Цикл — for (uint32 SliceIdx = 0; SliceIdx < NumSlices; ++SliceIdx)
98       Объявляет — uint32 DestStride = 0;
99       Объявляет — void* DestData = RHICmdList.LockTexture2DArray(IntermediateTextureRHI, SliceIdx, RHIMipIndex, RLM_WriteOnly, DestStride, false);
100       Вызывает FMemory::Memcpy(DestData, MipData + SliceIdx * SlizeSize, SlizeSize)
101       Вызывает RHICmdList.UnlockTexture2DArray(IntermediateTextureRHI, SliceIdx, RHIMipIndex, false)
106 Вызывает StreamedMipData.Empty()
107 Вызывает StreamedSliceSize.Empty()
109 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
110 Возвращает true
```

<a id="sym-1355263"></a>

## FTexture2DArrayMipAllocator_Reallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.cpp, строка 113 · function

```
void FTexture2DArrayMipAllocator_Reallocate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 113–118

```
116 Вызывает StreamedMipData.Empty()
117 Вызывает StreamedSliceSize.Empty()
```

<a id="sym-1355264"></a>

## FTexture2DArrayMipAllocator_Reallocate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.cpp, строка 120 · function

```
FTextureMipAllocator::ETickThread FTexture2DArrayMipAllocator_Reallocate::GetCancelThread() const
```

AST · строки 120–132

```
123 Если (StreamedMipData.Num())
125   Возвращает ETickThread::Async
128 Иначе
130   Возвращает ETickThread::None
```

<a id="sym-1355265"></a>

## FTexture2DArrayMipAllocator_Reallocate::FTexture2DArrayMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 30 · prototype

```
FTexture2DArrayMipAllocator_Reallocate::FTexture2DArrayMipAllocator_Reallocate(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355259)

<a id="sym-1355266"></a>

## FTexture2DArrayMipAllocator_Reallocate::~FTexture2DArrayMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 31 · prototype

```
FTexture2DArrayMipAllocator_Reallocate::~FTexture2DArrayMipAllocator_Reallocate()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355260)

<a id="sym-1355267"></a>

## FTexture2DArrayMipAllocator_Reallocate::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 37 · prototype

```
bool FTexture2DArrayMipAllocator_Reallocate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355261)

<a id="sym-1355268"></a>

## FTexture2DArrayMipAllocator_Reallocate::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 38 · prototype

```
bool FTexture2DArrayMipAllocator_Reallocate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355262)

<a id="sym-1355269"></a>

## FTexture2DArrayMipAllocator_Reallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 39 · prototype

```
void FTexture2DArrayMipAllocator_Reallocate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355263)

<a id="sym-1355270"></a>

## FTexture2DArrayMipAllocator_Reallocate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 40 · prototype

```
ETickThread FTexture2DArrayMipAllocator_Reallocate::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355264)

<a id="sym-1355271"></a>

## FTexture2DArrayMipAllocator_Reallocate::FMallocDeleter::operator () 

Source/Runtime/Engine/Private/Streaming/Texture2DArrayStreaming.h, строка 47 · function

```
void FTexture2DArrayMipAllocator_Reallocate::FMallocDeleter::operator () (uint8 * Buffer)
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FMemory::Free(Buffer)
```

<a id="sym-1355272"></a>

## FTexture2DMipAllocator_AsyncCreate::FTexture2DMipAllocator_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 12 · function

```
FTexture2DMipAllocator_AsyncCreate::FTexture2DMipAllocator_AsyncCreate(UTexture * Texture)
```

AST · строки 12–15

```
13 Инициализирует — : FTextureMipAllocator(Texture, ETickState::AllocateMips, ETickThread::Async)
14 Пустое тело функции.
```

<a id="sym-1355273"></a>

## FTexture2DMipAllocator_AsyncCreate::~FTexture2DMipAllocator_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 17 · function

```
FTexture2DMipAllocator_AsyncCreate::~FTexture2DMipAllocator_AsyncCreate()
```

AST · строки 17–20

```
19 Вызывает check(!FinalMipData.Num())
```

<a id="sym-1355274"></a>

## FTexture2DMipAllocator_AsyncCreate::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 22 · function

```
bool FTexture2DMipAllocator_AsyncCreate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 22–68

```
27 Вызывает check(PendingFirstLODIdx < CurrentFirstLODIdx)
29 Если (!Context.Resource)
31   Возвращает false
34 Вызывает OutMipInfos.AddDefaulted(CurrentFirstLODIdx)
37 Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
39   Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIndex];
40   Объявляет — FTextureMipInfo& MipInfo = OutMipInfos[MipIndex];
42   Записывает в MipInfo.Format значение Context.Resource->GetPixelFormat()
43   Записывает в MipInfo.SizeX значение OwnerMip.SizeX
44   Записывает в MipInfo.SizeY значение OwnerMip.SizeY
45   Записывает в MipInfo.DataSize значение CalcTextureMipMapSize(MipInfo.SizeX, MipInfo.SizeY, MipInfo.Format, 0)
47   Записывает в MipInfo.DestData значение FMemory::Malloc(MipInfo.DataSize)
50   Вызывает FinalMipData.Add(MipInfo.DestData)
54 Если (OutMipInfos.IsValidIndex(PendingFirstLODIdx))
56   Записывает в FinalSizeX значение OutMipInfos[PendingFirstLODIdx].SizeX
57   Записывает в FinalSizeY значение OutMipInfos[PendingFirstLODIdx].SizeY
58   Записывает в FinalFormat значение OutMipInfos[PendingFirstLODIdx].Format
61   Вызывает AdvanceTo(ETickState::UploadMips, ETickThread::Async)
62   Возвращает true
64 Иначе
66   Возвращает false
```

<a id="sym-1355275"></a>

## FTexture2DMipAllocator_AsyncCreate::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 73 · function

```
bool FTexture2DMipAllocator_AsyncCreate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 73–128

```
75 Объявляет — FRHITexture* Texture2DRHI = Context.Resource ? Context.Resource->GetTexture2DRHI() : nullptr;
76 Если (!Texture2DRHI)
78   Возвращает false
82 Если (!IntermediateTextureRHI)
85   Объявляет — FGraphEventRef CompletionEvent;
86   Записывает в IntermediateTextureRHI значение RHIAsyncCreateTexture2D( FinalSizeX, FinalSizeY, FinalFormat, ResourceState.NumRequestedLODs, Context.Resource->GetCreationFlags(), ERHIAccess::Unknown, FinalMipData.GetData(), FinalMipData.Num(), *Context.Resource->GetTextureName().ToString(), CompletionEvent)
98   Если (CompletionEvent)
100     Вызывает SyncOptions.Counter->Increment()
101     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [SyncCounter = SyncOptions.Counter]() { SyncCounter->Decrement(); }, TStatId{}, CompletionEvent)
111   Вызывает ReleaseAllocatedMipData()
114   Вызывает AdvanceTo(ETickState::UploadMips, ETickThread::Render)
117 Иначе
120   Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState( FRHICommandListExecutor::GetImmediateCommandList(), Texture2DRHI, IntermediateTextureRHI)
125   Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
127 Возвращает true
```

<a id="sym-1355276"></a>

## FTexture2DMipAllocator_AsyncCreate::UploadMips::__anon26a76c500102

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 103 · function

```
FTexture2DMipAllocator_AsyncCreate::UploadMips::__anon26a76c500102()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [SyncCounter = SyncOptions.Counter]
104 Вызывает SyncCounter->Decrement()
```

<a id="sym-1355277"></a>

## FTexture2DMipAllocator_AsyncCreate::UploadMips::__anon26a76c500202

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 106 · function

```
FTexture2DMipAllocator_AsyncCreate::UploadMips::__anon26a76c500202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1355277)

<a id="sym-1355278"></a>

## FTexture2DMipAllocator_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 130 · function

```
void FTexture2DMipAllocator_AsyncCreate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление ReleaseAllocatedMipData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–134

```
133 Вызывает ReleaseAllocatedMipData()
```

<a id="sym-1355279"></a>

## FTexture2DMipAllocator_AsyncCreate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 136 · function

```
FTextureMipAllocator::ETickThread FTexture2DMipAllocator_AsyncCreate::GetCancelThread() const
```

AST · строки 136–148

```
139 Если (FinalMipData.Num())
141   Возвращает ETickThread::Async
144 Иначе
146   Возвращает ETickThread::None
```

<a id="sym-1355280"></a>

## FTexture2DMipAllocator_AsyncCreate::ReleaseAllocatedMipData

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.cpp, строка 150 · function

```
void FTexture2DMipAllocator_AsyncCreate::ReleaseAllocatedMipData()
```

AST · строки 150–161

```
153 Перебор — for (void* NewData : FinalMipData)
155   Если (NewData)
157     Вызывает FMemory::Free(NewData)
160 Вызывает FinalMipData.Empty()
```

<a id="sym-1355281"></a>

## FTexture2DMipAllocator_AsyncCreate::FTexture2DMipAllocator_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 26 · prototype

```
FTexture2DMipAllocator_AsyncCreate::FTexture2DMipAllocator_AsyncCreate(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355272)

<a id="sym-1355282"></a>

## FTexture2DMipAllocator_AsyncCreate::~FTexture2DMipAllocator_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 27 · prototype

```
FTexture2DMipAllocator_AsyncCreate::~FTexture2DMipAllocator_AsyncCreate()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355273)

<a id="sym-1355283"></a>

## FTexture2DMipAllocator_AsyncCreate::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 33 · prototype

```
bool FTexture2DMipAllocator_AsyncCreate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355274)

<a id="sym-1355284"></a>

## FTexture2DMipAllocator_AsyncCreate::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 34 · prototype

```
bool FTexture2DMipAllocator_AsyncCreate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355275)

<a id="sym-1355285"></a>

## FTexture2DMipAllocator_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 35 · prototype

```
void FTexture2DMipAllocator_AsyncCreate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355278)

<a id="sym-1355286"></a>

## FTexture2DMipAllocator_AsyncCreate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 36 · prototype

```
ETickThread FTexture2DMipAllocator_AsyncCreate::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355279)

<a id="sym-1355287"></a>

## FTexture2DMipAllocator_AsyncCreate::ReleaseAllocatedMipData

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncCreate.h, строка 41 · prototype

```
void FTexture2DMipAllocator_AsyncCreate::ReleaseAllocatedMipData()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355280)

Комментарий исходника

```
Release the temporary buffers referenced in FinalMipData.
```

<a id="sym-1355288"></a>

## FTexture2DMipAllocator_AsyncReallocate::FTexture2DMipAllocator_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 14 · function

```
FTexture2DMipAllocator_AsyncReallocate::FTexture2DMipAllocator_AsyncReallocate(UTexture * Texture)
```

AST · строки 14–17

```
15 Инициализирует — : FTextureMipAllocator(Texture, ETickState::AllocateMips, ETickThread::Render)
16 Пустое тело функции.
```

<a id="sym-1355289"></a>

## FTexture2DMipAllocator_AsyncReallocate::~FTexture2DMipAllocator_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 19 · function

```
FTexture2DMipAllocator_AsyncReallocate::~FTexture2DMipAllocator_AsyncReallocate()
```

AST · строки 19–22

```
21 Вызывает check(!LockedMipIndices.Num())
```

<a id="sym-1355290"></a>

## FTexture2DMipAllocator_AsyncReallocate::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 28 · function

```
bool FTexture2DMipAllocator_AsyncReallocate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 28–92

```
33 Вызывает check(PendingFirstLODIdx < CurrentFirstLODIdx)
35 Объявляет — FRHITexture* Texture2DRHI = Context.Resource ? Context.Resource->GetTexture2DRHI() : nullptr;
36 Если (!Texture2DRHI)
38   Возвращает false
41 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
44 Если (!IntermediateTextureRHI)
46   Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[PendingFirstLODIdx];
47   Вызывает check(SyncOptions.Counter)
49   Вызывает SyncOptions.Counter->Increment()
51   Записывает в IntermediateTextureRHI значение RHICmdList.AsyncReallocateTexture2D( Texture2DRHI, ResourceState.NumRequestedLODs, OwnerMip.SizeX, OwnerMip.SizeY, SyncOptions.Counter)
59   Вызывает AdvanceTo(ETickState::AllocateMips, ETickThread::Render)
60   Возвращает true
63 Иначе
65   Объявляет — const bool bFlushRHIThread = CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0;
67   Вызывает OutMipInfos.AddDefaulted(CurrentFirstLODIdx)
69   Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
71     Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIndex];
72     Объявляет — FTextureMipInfo& MipInfo = OutMipInfos[MipIndex];
74     Записывает в MipInfo.Format значение Context.Resource->GetPixelFormat()
75     Записывает в MipInfo.SizeX значение OwnerMip.SizeX
76     Записывает в MipInfo.SizeY значение OwnerMip.SizeY
77     Ветка препроцессора — #if WITH_EDITORONLY_DATA
78       Записывает в MipInfo.DataSize значение CalcTextureMipMapSize(MipInfo.SizeX, MipInfo.SizeY, MipInfo.Format, 0)
79       Ветка препроцессора — #else // Hasn't really been used on console. To investigate!
80         Записывает в MipInfo.DataSize значение 0
82     Записывает в MipInfo.DestData значение RHICmdList.LockTexture2D(IntermediateTextureRHI, MipIndex - PendingFirstLODIdx, RLM_WriteOnly, MipInfo.RowPitch, false, bFlushRHIThread)
85     Вызывает LockedMipIndices.Add(MipIndex - PendingFirstLODIdx)
89   Вызывает AdvanceTo(ETickState::UploadMips, ETickThread::Render)
90   Возвращает true
```

<a id="sym-1355291"></a>

## FTexture2DMipAllocator_AsyncReallocate::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 94 · function

```
bool FTexture2DMipAllocator_AsyncReallocate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 94–106

```
96 Если (!IntermediateTextureRHI)
98   Возвращает false
102 Вызывает UnlockNewMips()
104 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
105 Возвращает true
```

<a id="sym-1355292"></a>

## FTexture2DMipAllocator_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 108 · function

```
void FTexture2DMipAllocator_AsyncReallocate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление UnlockNewMips без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–112

```
111 Вызывает UnlockNewMips()
```

<a id="sym-1355293"></a>

## FTexture2DMipAllocator_AsyncReallocate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 114 · function

```
FTextureMipAllocator::ETickThread FTexture2DMipAllocator_AsyncReallocate::GetCancelThread() const
```

AST · строки 114–118

```
117 Возвращает ETickThread::None
```

<a id="sym-1355294"></a>

## FTexture2DMipAllocator_AsyncReallocate::UnlockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.cpp, строка 124 · function

```
void FTexture2DMipAllocator_AsyncReallocate::UnlockNewMips()
```

AST · строки 124–138

```
127 Если (IntermediateTextureRHI)
129   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
131   Объявляет — const bool bFlushRHIThread = CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0;
132   Перебор — for (int32 MipIndex : LockedMipIndices)
134     Вызывает RHICmdList.UnlockTexture2D(IntermediateTextureRHI, MipIndex, false, bFlushRHIThread)
136   Вызывает LockedMipIndices.Empty()
```

<a id="sym-1355295"></a>

## FTexture2DMipAllocator_AsyncReallocate::FTexture2DMipAllocator_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 20 · prototype

```
FTexture2DMipAllocator_AsyncReallocate::FTexture2DMipAllocator_AsyncReallocate(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355288)

<a id="sym-1355296"></a>

## FTexture2DMipAllocator_AsyncReallocate::~FTexture2DMipAllocator_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 21 · prototype

```
FTexture2DMipAllocator_AsyncReallocate::~FTexture2DMipAllocator_AsyncReallocate()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355289)

<a id="sym-1355297"></a>

## FTexture2DMipAllocator_AsyncReallocate::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 27 · prototype

```
bool FTexture2DMipAllocator_AsyncReallocate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355290)

<a id="sym-1355298"></a>

## FTexture2DMipAllocator_AsyncReallocate::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 28 · prototype

```
bool FTexture2DMipAllocator_AsyncReallocate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355291)

<a id="sym-1355299"></a>

## FTexture2DMipAllocator_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 29 · prototype

```
void FTexture2DMipAllocator_AsyncReallocate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355292)

<a id="sym-1355300"></a>

## FTexture2DMipAllocator_AsyncReallocate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 30 · prototype

```
ETickThread FTexture2DMipAllocator_AsyncReallocate::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355293)

<a id="sym-1355301"></a>

## FTexture2DMipAllocator_AsyncReallocate::UnlockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_AsyncReallocate.h, строка 35 · prototype

```
void FTexture2DMipAllocator_AsyncReallocate::UnlockNewMips()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355294)

Комментарий исходника

```
Unlock the mips referenced in LockedMipIndices.
```

<a id="sym-1355302"></a>

## FTexture2DMipAllocator_Virtual::FTexture2DMipAllocator_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 15 · function

```
FTexture2DMipAllocator_Virtual::FTexture2DMipAllocator_Virtual(UTexture * Texture)
```

AST · строки 15–18

```
16 Инициализирует — : FTextureMipAllocator(Texture, ETickState::AllocateMips, ETickThread::Render)
17 Пустое тело функции.
```

<a id="sym-1355303"></a>

## FTexture2DMipAllocator_Virtual::~FTexture2DMipAllocator_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 20 · function

```
FTexture2DMipAllocator_Virtual::~FTexture2DMipAllocator_Virtual()
```

AST · строки 20–23

```
22 Вызывает check(!LockedMipIndices.Num())
```

<a id="sym-1355304"></a>

## FTexture2DMipAllocator_Virtual::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 29 · function

```
bool FTexture2DMipAllocator_Virtual::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 29–85

```
34 Вызывает check(PendingFirstLODIdx < CurrentFirstLODIdx)
36 Объявляет — FRHITexture* Texture2DRHI = Context.Resource ? Context.Resource->GetTexture2DRHI() : nullptr;
37 Если (!Texture2DRHI)
39   Возвращает false
42 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
45 Если (!IntermediateTextureRHI)
47   Вызывает DoConvertToVirtualWithNewMips(RHICmdList, Context)
49   Вызывает AdvanceTo(ETickState::AllocateMips, ETickThread::Render)
50   Возвращает true
53 Иначе
55   Объявляет — const bool bFlushRHIThread = CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0;
57   Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, PendingFirstLODIdx)
59   Вызывает OutMipInfos.AddDefaulted(CurrentFirstLODIdx)
61   Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
63     Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIndex];
64     Объявляет — FTextureMipInfo& MipInfo = OutMipInfos[MipIndex];
66     Записывает в MipInfo.Format значение Context.Resource->GetPixelFormat()
67     Записывает в MipInfo.SizeX значение OwnerMip.SizeX
68     Записывает в MipInfo.SizeY значение OwnerMip.SizeY
69     Ветка препроцессора — #if WITH_EDITORONLY_DATA
70       Записывает в MipInfo.DataSize значение CalcTextureMipMapSize(MipInfo.SizeX, MipInfo.SizeY, MipInfo.Format, 0)
71       Ветка препроцессора — #else // Hasn't really been used on console. To investigate!
72         Записывает в MipInfo.DataSize значение 0
75     Записывает в MipInfo.DestData значение RHICmdList.LockTexture2D(IntermediateTextureRHI, MipIndex, RLM_WriteOnly, MipInfo.RowPitch, false, bFlushRHIThread)
78     Вызывает LockedMipIndices.Add(MipIndex)
82   Вызывает AdvanceTo(ETickState::UploadMips, ETickThread::Render)
83   Возвращает true
```

<a id="sym-1355305"></a>

## FTexture2DMipAllocator_Virtual::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 87 · function

```
bool FTexture2DMipAllocator_Virtual::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 87–106

```
89 Если (!IntermediateTextureRHI)
91   Возвращает false
94 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
97 Вызывает UnlockNewMips(RHICmdList)
99 Если (IntermediateTextureRHI)
101   Вызывает RHICmdList.VirtualTextureSetFirstMipVisible(IntermediateTextureRHI, PendingFirstLODIdx)
104 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
105 Возвращает true
```

<a id="sym-1355306"></a>

## FTexture2DMipAllocator_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 108 · function

```
void FTexture2DMipAllocator_Virtual::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 108–119

```
110 Если (IntermediateTextureRHI)
112   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
115   Вызывает UnlockNewMips(RHICmdList)
117   Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, CurrentFirstLODIdx)
```

<a id="sym-1355307"></a>

## FTexture2DMipAllocator_Virtual::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 121 · function

```
FTextureMipAllocator::ETickThread FTexture2DMipAllocator_Virtual::GetCancelThread() const
```

AST · строки 121–125

```
124 Возвращает ETickThread::None
```

<a id="sym-1355308"></a>

## FTexture2DMipAllocator_Virtual::UnlockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 131 · function

```
void FTexture2DMipAllocator_Virtual::UnlockNewMips(FRHICommandListImmediate & RHICmdList)
```

AST · строки 131–143

```
134 Если (IntermediateTextureRHI)
136   Объявляет — const bool bFlushRHIThread = CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0;
137   Перебор — for (int32 MipIndex : LockedMipIndices)
139     Вызывает RHICmdList.UnlockTexture2D(IntermediateTextureRHI, MipIndex, false, CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0 )
141   Вызывает LockedMipIndices.Empty()
```

<a id="sym-1355309"></a>

## FTexture2DMipAllocator_Virtual::DoConvertToVirtualWithNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.cpp, строка 145 · function

```
void FTexture2DMipAllocator_Virtual::DoConvertToVirtualWithNewMips(FRHICommandListImmediate & RHICmdList,const FTextureUpdateContext & Context)
```

AST · строки 145–182

```
147 Если (Context.Resource)
150   Если (!Context.Resource->GetTexture2DRHI() || (Context.Resource->GetTexture2DRHI()->GetFlags() & ETextureCreateFlags::Virtual) != ETextureCreateFlags::Virtual)
152     Объявляет — const FTexture2DMipMap& MipMap0 = *Context.MipsView[0];
154     Объявляет — FTexture2DResource* Resource2D = Context.Resource->GetTexture2DResource();
157     Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("FTexture2DUpdate"), MipMap0.SizeX, MipMap0.SizeY, Context.Resource->GetPixelFormat()) .SetNumMips(ResourceState.MaxNumLODs) .SetFlags(Context.Resource->GetCreationFlags() | ETextureCreateFlags::Virtual);
161     Если (Resource2D->ResourceMem)
163       Вызывает CreateDesc.SetInitActionBulkData(Resource2D->ResourceMem)
166     Записывает в IntermediateTextureRHI значение RHICmdList.CreateTexture(CreateDesc)
168     Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, CurrentFirstLODIdx)
169     Вызывает RHICmdList.VirtualTextureSetFirstMipVisible(IntermediateTextureRHI, CurrentFirstLODIdx)
171     Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState( RHICmdList, Context.Resource->GetTexture2DRHI(), IntermediateTextureRHI)
176   Иначе
179     Записывает в IntermediateTextureRHI значение Context.Resource->GetTexture2DRHI()
```

<a id="sym-1355310"></a>

## FTexture2DMipAllocator_Virtual::FTexture2DMipAllocator_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 19 · prototype

```
FTexture2DMipAllocator_Virtual::FTexture2DMipAllocator_Virtual(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355302)

<a id="sym-1355311"></a>

## FTexture2DMipAllocator_Virtual::~FTexture2DMipAllocator_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 20 · prototype

```
FTexture2DMipAllocator_Virtual::~FTexture2DMipAllocator_Virtual()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355303)

<a id="sym-1355312"></a>

## FTexture2DMipAllocator_Virtual::AllocateMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 26 · prototype

```
bool FTexture2DMipAllocator_Virtual::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355304)

<a id="sym-1355313"></a>

## FTexture2DMipAllocator_Virtual::UploadMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 27 · prototype

```
bool FTexture2DMipAllocator_Virtual::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355305)

<a id="sym-1355314"></a>

## FTexture2DMipAllocator_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 28 · prototype

```
void FTexture2DMipAllocator_Virtual::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355306)

<a id="sym-1355315"></a>

## FTexture2DMipAllocator_Virtual::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 29 · prototype

```
ETickThread FTexture2DMipAllocator_Virtual::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355307)

<a id="sym-1355316"></a>

## FTexture2DMipAllocator_Virtual::UnlockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 34 · prototype

```
void FTexture2DMipAllocator_Virtual::UnlockNewMips(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355308)

Комментарий исходника

```
Unlock the mips referenced in LockedMipIndices.
```

<a id="sym-1355317"></a>

## FTexture2DMipAllocator_Virtual::DoConvertToVirtualWithNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipAllocator_Virtual.h, строка 36 · prototype

```
void FTexture2DMipAllocator_Virtual::DoConvertToVirtualWithNewMips(FRHICommandListImmediate & RHICmdList,const FTextureUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355309)

<a id="sym-1355318"></a>

## FTexture2DMipDataProvider_DDC::FTexture2DMipDataProvider_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 17 · function

```
FTexture2DMipDataProvider_DDC::FTexture2DMipDataProvider_DDC(UTexture * InTexture)
```

AST · строки 17–22

```
18 Инициализирует — : FTextureMipDataProvider(InTexture, ETickState::Init, ETickThread::Async) , DDCRequestOwner(UE::DerivedData::EPriority::Normal) , Texture(InTexture)
21 Пустое тело функции.
```

<a id="sym-1355319"></a>

## FTexture2DMipDataProvider_DDC::~FTexture2DMipDataProvider_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 24 · function

```
FTexture2DMipDataProvider_DDC::~FTexture2DMipDataProvider_DDC()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1355320"></a>

## FTexture2DMipDataProvider_DDC::Init

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 28 · function

```
void FTexture2DMipDataProvider_DDC::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 28–123

```
30 Если (DDCBuffers.IsEmpty())
32   Вызывает DDCBuffers.AddZeroed(CurrentFirstLODIdx)
34   Объявляет — FTexturePlatformData*const * PtrPlatformData = const_cast<UTexture*>(Context.Texture)->GetRunningPlatformData();
35   Если (PtrPlatformData && *PtrPlatformData)
37     Объявляет — const FTexturePlatformData* PlatformData = *PtrPlatformData;
38     Объявляет — const int32 LODBias = static_cast<int32>(Context.MipsView.GetData() - PlatformData->Mips.GetData());
40     Объявляет — using namespace UE::DerivedData;
41     Объявляет — TArray<FCacheGetChunkRequest> MipKeys;
43     Объявляет — TStringBuilder<256> MipNameBuilder;
44     Вызывает Context.Texture->GetPathName(nullptr, MipNameBuilder)
45     Объявляет — const int32 TextureNameLen = MipNameBuilder.Len();
47     Если (PlatformData->DerivedDataKey.IsType<FString>())
49       Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
51         Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIndex];
52         Если (OwnerMip.IsPagedToDerivedData())
54           Объявляет — FCacheGetChunkRequest& Request = MipKeys.AddDefaulted_GetRef();
55           Вызывает MipNameBuilder.Appendf(TEXT(" [MIP %d]"), MipIndex + LODBias)
56           Записывает в Request.Name значение MipNameBuilder
57           Записывает в Request.Key значение ConvertLegacyCacheKey(PlatformData->GetDerivedDataMipKeyString(MipIndex + LODBias, OwnerMip))
58           Записывает в Request.UserData значение MipIndex
59           Вызывает MipNameBuilder.RemoveSuffix(MipNameBuilder.Len() - TextureNameLen)
63     Иначе
63       Если (PlatformData->DerivedDataKey.IsType<UE::DerivedData::FCacheKeyProxy>())
65         Объявляет — const FCacheKey& Key = *PlatformData->DerivedDataKey.Get<UE::DerivedData::FCacheKeyProxy>().AsCacheKey();
66         Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
68           Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
69           Если (MipMap.IsPagedToDerivedData())
71             Объявляет — FCacheGetChunkRequest& Request = MipKeys.AddDefaulted_GetRef();
72             Вызывает MipNameBuilder.Appendf(TEXT(" [MIP %d]"), MipIndex + LODBias)
73             Записывает в Request.Name значение MipNameBuilder
74             Записывает в Request.Key значение Key
75             Записывает в Request.Id значение FTexturePlatformData::MakeMipId(MipIndex + LODBias)
76             Записывает в Request.UserData значение MipIndex
77             Вызывает MipNameBuilder.RemoveSuffix(MipNameBuilder.Len() - TextureNameLen)
81       Иначе
83         Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data in an unsupported cache format for mips [%d, %d) of %ls.", PendingFirstLODIdx, CurrentFirstLODIdx, *Context.Texture->GetPathName())
87     Если (MipKeys.Num())
89       Объявляет — FRequestBarrier Barrier(DDCRequestOwner);
90       Вызывает GetCache().GetChunks(MipKeys, DDCRequestOwner, [this](FCacheGetChunkResponse&& Response) { if (Response.Status == EStatus::Ok) { const int32 MipIndex = int32(Response.UserData); check(!DDCBuffers[MipIndex]); DDCBuffers[MipIndex] = MoveTemp(Response.RawData); } else if (Response.Status == EStatus::Error) { FTextureCompilingManager::Get().ForceDeferredTextureRebuildAnyThread({Texture}); } })
105   Иначе
107     Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data that has not been generated yet for mips [%d, %d) of %ls.", PendingFirstLODIdx, CurrentFirstLODIdx, *Context.Texture->GetPathName())
111   Записывает в *SyncOptions.bSnooze значение true
113 Иначе
115   Если (!DDCRequestOwner.Poll())
117     Записывает в *SyncOptions.bSnooze значение true
118     Завершает вызов без значения
121   Вызывает AdvanceTo(ETickState::GetMips, ETickThread::Async)
```

<a id="sym-1355321"></a>

## FTexture2DMipDataProvider_DDC::Init::__anon1dc8cead0102

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 91 · function

```
FTexture2DMipDataProvider_DDC::Init::__anon1dc8cead0102(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 91–102

```
90 Захват лямбды — [this]
92 Если (Response.Status == EStatus::Ok)
94   Объявляет — const int32 MipIndex = int32(Response.UserData);
95   Вызывает check(!DDCBuffers[MipIndex])
96   Записывает в DDCBuffers[MipIndex] значение MoveTemp(Response.RawData)
98 Иначе
98   Если (Response.Status == EStatus::Error)
100     Вызывает FTextureCompilingManager::Get().ForceDeferredTextureRebuildAnyThread({Texture})
```

<a id="sym-1355322"></a>

## FTexture2DMipDataProvider_DDC::SerializeMipInfo

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 125 · function

```
bool FTexture2DMipDataProvider_DDC::SerializeMipInfo(const FTextureUpdateContext & Context,FArchive & Ar,int32 MipIndex,int64 MipSize,const FTextureMipInfo & OutMipInfo)
```

AST с фрагментами · строки 125–160

```
127 Объявляет — const uint32 DepthOrArraySize = FMath::Max<uint32>(OutMipInfo.ArraySize, OutMipInfo.SizeZ);
128 Если (MipSize == OutMipInfo.DataSize)
130   Вызывает Ar.Serialize(OutMipInfo.DestData, MipSize)
131   Возвращает true
136 Иначе
136   Если (uint64(MipSize) < OutMipInfo.DataSize && DepthOrArraySize > 0 && OutMipInfo.DataSize % DepthOrArraySize == 0 && MipSize % DepthOrArraySize == 0)
138     Вызывает UE_LOG(LogTexture, Verbose, TEXT("Cached mip size is smaller than streaming buffer size for mip %d of %s: %" UINT64_FMT " KiB / %" INT64_FMT " KiB."), ResourceState.MaxNumLODs - MipIndex, *Context.Resource->GetTextureName().ToString(), OutMipInfo.DataSize / 1024, MipSize / 1024)
141     Объявляет — const uint64 SourceSubSize = MipSize / DepthOrArraySize;
142     Объявляет — const uint64 DestSubSize = OutMipInfo.DataSize / DepthOrArraySize;
143     Объявляет — const uint64 PaddingSubSize = DestSubSize - SourceSubSize;
145     Объявляет — uint8* DestData = (uint8*)OutMipInfo.DestData;
146     Цикл — for (uint32 SubIdx = 0; SubIdx < DepthOrArraySize; ++SubIdx)
148       Вызывает Ar.Serialize(DestData, SourceSubSize)
149       Обновляет DestData операцией += с SourceSubSize
150       Вызывает FMemory::Memzero(DestData, PaddingSubSize)
151       Обновляет DestData операцией += с PaddingSubSize
153     Возвращает true
156 Вызывает UE_LOG(LogTexture, Warning, TEXT("Mismatch between cached mip size and streaming buffer size for mip %d of %s: %" UINT64_FMT " KB / %" INT64_FMT " KB."), ResourceState.MaxNumLODs - MipIndex, *Context.Resource->GetTextureName().ToString(), OutMipInfo.DataSize / 1024, MipSize / 1024)
158 Вызывает FMemory::Memzero(OutMipInfo.DestData, OutMipInfo.DataSize)
159 Возвращает false
```

<a id="sym-1355323"></a>

## FTexture2DMipDataProvider_DDC::GetMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 162 · function

```
int32 FTexture2DMipDataProvider_DDC::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 162–203

```
168 Объявляет — FTexturePlatformData* const* PtrPlatformData = const_cast<UTexture*>(Context.Texture)->GetRunningPlatformData();
169 Если (PtrPlatformData && *PtrPlatformData)
171   Объявляет — const FTexturePlatformData* PlatformData = *PtrPlatformData;
172   Объявляет — const int32 LODBias = static_cast<int32>(Context.MipsView.GetData() - PlatformData->Mips.GetData());
174   Цикл — for (int32 MipIndex = StartingMipIndex; MipIndex < CurrentFirstLODIdx; ++MipIndex)
176     Объявляет — bool bSuccess = false;
177     Если (DDCBuffers[MipIndex])
180       Объявляет — FMemoryReaderView Ar(DDCBuffers[MipIndex], true);
181       Если (SerializeMipInfo(Context, Ar, MipIndex, DDCBuffers[MipIndex].GetSize(), MipInfos[MipIndex]))
183         Записывает в bSuccess значение true
185       Вызывает DDCBuffers[MipIndex].Reset()
188     Если (!bSuccess)
190       Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
191       Возвращает MipIndex
195 Иначе
197   Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data that has not been generated yet for mips [%d, %d) of %ls.", PendingFirstLODIdx, CurrentFirstLODIdx, *Context.Texture->GetPathName())
201 Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
202 Возвращает CurrentFirstLODIdx
```

<a id="sym-1355324"></a>

## FTexture2DMipDataProvider_DDC::PollMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 205 · function

```
bool FTexture2DMipDataProvider_DDC::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 205–209

```
207 Вызывает AdvanceTo(ETickState::CleanUp, ETickThread::Async)
208 Возвращает true
```

<a id="sym-1355325"></a>

## FTexture2DMipDataProvider_DDC::CleanUp

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 211 · function

```
void FTexture2DMipDataProvider_DDC::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 211–215

```
213 Вызывает ReleaseDDCResources()
214 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
```

<a id="sym-1355326"></a>

## FTexture2DMipDataProvider_DDC::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 217 · function

```
void FTexture2DMipDataProvider_DDC::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление ReleaseDDCResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает ReleaseDDCResources()
```

<a id="sym-1355327"></a>

## FTexture2DMipDataProvider_DDC::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 222 · function

```
FTextureMipDataProvider::ETickThread FTexture2DMipDataProvider_DDC::GetCancelThread() const
```

AST · строки 222–225

```
224 Возвращает DDCBuffers.Num() ? ETickThread::Async : ETickThread::None
```

<a id="sym-1355328"></a>

## FTexture2DMipDataProvider_DDC::ReleaseDDCResources

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.cpp, строка 227 · function

```
void FTexture2DMipDataProvider_DDC::ReleaseDDCResources()
```

AST · строки 227–231

```
229 Вызывает DDCRequestOwner.Cancel()
230 Вызывает DDCBuffers.Empty()
```

<a id="sym-1355329"></a>

## FTexture2DMipDataProvider_DDC::FTexture2DMipDataProvider_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 24 · prototype

```
FTexture2DMipDataProvider_DDC::FTexture2DMipDataProvider_DDC(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355318)

<a id="sym-1355330"></a>

## FTexture2DMipDataProvider_DDC::~FTexture2DMipDataProvider_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 25 · prototype

```
FTexture2DMipDataProvider_DDC::~FTexture2DMipDataProvider_DDC()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355319)

<a id="sym-1355331"></a>

## FTexture2DMipDataProvider_DDC::Init

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 32 · prototype

```
void FTexture2DMipDataProvider_DDC::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355320)

<a id="sym-1355332"></a>

## FTexture2DMipDataProvider_DDC::GetMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 33 · prototype

```
int32 FTexture2DMipDataProvider_DDC::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355323)

<a id="sym-1355333"></a>

## FTexture2DMipDataProvider_DDC::PollMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 34 · prototype

```
bool FTexture2DMipDataProvider_DDC::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355324)

<a id="sym-1355334"></a>

## FTexture2DMipDataProvider_DDC::CleanUp

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 35 · prototype

```
void FTexture2DMipDataProvider_DDC::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355325)

<a id="sym-1355335"></a>

## FTexture2DMipDataProvider_DDC::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 36 · prototype

```
void FTexture2DMipDataProvider_DDC::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355326)

<a id="sym-1355336"></a>

## FTexture2DMipDataProvider_DDC::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 37 · prototype

```
ETickThread FTexture2DMipDataProvider_DDC::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355327)

<a id="sym-1355337"></a>

## FTexture2DMipDataProvider_DDC::ReleaseDDCResources

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 41 · prototype

```
void FTexture2DMipDataProvider_DDC::ReleaseDDCResources()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355328)

<a id="sym-1355338"></a>

## FTexture2DMipDataProvider_DDC::SerializeMipInfo

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_DDC.h, строка 43 · prototype

```
bool FTexture2DMipDataProvider_DDC::SerializeMipInfo(const FTextureUpdateContext & Context,FArchive & Ar,int32 MipIndex,int64 MipSize,const FTextureMipInfo & OutMipInfo)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355322)

<a id="sym-1355339"></a>

## FTexture2DMipDataProvider_IO::FTexture2DMipDataProvider_IO

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 15 · function

```
FTexture2DMipDataProvider_IO::FTexture2DMipDataProvider_IO(const UTexture * InTexture,bool InPrioritizedIORequest)
```

AST · строки 15–23

```
16 Инициализирует — : FTextureMipDataProvider(InTexture, ETickState::Init, ETickThread::Async) , bPrioritizedIORequest(InPrioritizedIORequest)
19 Если (InTexture)
21   Записывает в TextureName значение InTexture->GetFName()
```

<a id="sym-1355340"></a>

## FTexture2DMipDataProvider_IO::~FTexture2DMipDataProvider_IO

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 25 · function

```
FTexture2DMipDataProvider_IO::~FTexture2DMipDataProvider_IO()
```

AST · строки 25–28

```
27 Вызывает check(!IORequests.Num())
```

<a id="sym-1355341"></a>

## FTexture2DMipDataProvider_IO::Init

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 30 · function

```
void FTexture2DMipDataProvider_IO::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 30–67

```
32 Вызывает IORequests.AddDefaulted(CurrentFirstLODIdx)
35 Если (ResourceState.NumNonOptionalLODs < ResourceState.MaxNumLODs && PendingFirstLODIdx < ResourceState.LODCountToFirstLODIdx(ResourceState.NumNonOptionalLODs))
39   Цикл — for (int32 MipIdx = 0; MipIdx < PendingFirstLODIdx; ++MipIdx)
41     Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIdx];
42     Записывает в IORequests[MipIdx].FilenameHash значение OwnerMip.BulkData.GetIoFilenameHash()
47 Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
49   Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIdx];
50   Если (OwnerMip.BulkData.IsStoredCompressedOnDisk())
53     Переходит к следующей итерации — continue;
55   Иначе
55     Если (OwnerMip.BulkData.GetBulkDataSize() <= 0)
58       Переходит к следующей итерации — continue;
60     Иначе
62       Записывает в IORequests[MipIdx].FilenameHash значение OwnerMip.BulkData.GetIoFilenameHash()
66 Вызывает AdvanceTo(ETickState::GetMips, ETickThread::Async)
```

<a id="sym-1355342"></a>

## FTexture2DMipDataProvider_IO::GetMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 69 · function

```
int32 FTexture2DMipDataProvider_IO::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 69–139

```
75 Вызывает SetAsyncFileCallback(SyncOptions)
76 Вызывает check(SyncOptions.Counter)
78 Цикл с условием — while (StartingMipIndex < CurrentFirstLODIdx && MipInfos.IsValidIndex(StartingMipIndex))
80   Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[StartingMipIndex];
81   Объявляет — const FTextureMipInfo& MipInfo = MipInfos[StartingMipIndex];
84   Если (IORequests[StartingMipIndex].FilenameHash == INVALID_IO_FILENAME_HASH)
86     Выходит из ближайшего цикла или switch — break;
90   Если (MipInfo.DataSize && (uint64)OwnerMip.BulkData.GetBulkDataSize() > MipInfo.DataSize)
92     Выходит из ближайшего цикла или switch — break;
96   Если (!MipInfo.DestData)
98     Выходит из ближайшего цикла или switch — break;
103   Вызывает SyncOptions.Counter->Increment()
105   Объявляет — EAsyncIOPriorityAndFlags Priority = AIOP_Low;
106   Если (bPrioritizedIORequest)
108     Объявляет — static IConsoleVariable* CVarAsyncLoadingPrecachePriority = IConsoleManager::Get().FindConsoleVariable(TEXT("s.AsyncLoadingPrecachePriority"));
109     Объявляет — const bool bLoadBeforeAsyncPrecache = CVarStreamingLowResHandlingMode.GetValueOnAnyThread() == (int32)FRenderAssetStreamingSettings::LRHM_LoadBeforeAsyncPrecache;
111     Если (CVarAsyncLoadingPrecachePriority && bLoadBeforeAsyncPrecache)
113       Объявляет — const int32 AsyncIOPriority = CVarAsyncLoadingPrecachePriority->GetInt();
115       Записывает в Priority значение (EAsyncIOPriorityAndFlags)FMath::Clamp<int32>(AsyncIOPriority + 1, AIOP_BelowNormal, AIOP_MAX)
117     Иначе
119       Записывает в Priority значение AIOP_BelowNormal
123   Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("Texture2DMip")
124   Вызывает IORequests[StartingMipIndex].BulkDataIORequest.Reset( OwnerMip.BulkData.CreateStreamingRequest( 0, OwnerMip.BulkData.GetBulkDataSize(), Priority | AIOP_FLAG_DONTCACHE, &AsyncFileCallBack, (uint8*)MipInfo.DestData ) )
134   Операция — ++StartingMipIndex
137 Вызывает AdvanceTo(ETickState::PollMips, ETickThread::Async)
138 Возвращает StartingMipIndex
```

<a id="sym-1355343"></a>

## FTexture2DMipDataProvider_IO::PollMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 141 · function

```
bool FTexture2DMipDataProvider_IO::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 141–159

```
144 Если (bIORequestCancelled && !bIORequestAborted)
146   Объявляет — IRenderAssetStreamingManager& StreamingManager = IStreamingManager::Get().GetRenderAssetStreamingManager();
147   Перебор — for (FIORequest& IORequest : IORequests)
149     Вызывает StreamingManager.MarkMountedStateDirty(IORequest.FilenameHash)
152   Вызывает UE_LOGF(LogContentStreaming, Warning, "[%ls] Texture stream in request failed due to IO error (Mip %d-%d).", *TextureName.ToString(), ResourceState.AssetLODBias + PendingFirstLODIdx, ResourceState.AssetLODBias + CurrentFirstLODIdx - 1)
155 Вызывает ClearIORequests()
156 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
158 Возвращает !bIORequestCancelled
```

<a id="sym-1355344"></a>

## FTexture2DMipDataProvider_IO::AbortPollMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 161 · function

```
void FTexture2DMipDataProvider_IO::AbortPollMips()
```

AST · строки 161–172

```
163 Перебор — for (FIORequest& IORequest : IORequests)
165   Если (IORequest.BulkDataIORequest)
168     Вызывает IORequest.BulkDataIORequest->Cancel()
169     Записывает в bIORequestAborted значение true
```

<a id="sym-1355345"></a>

## FTexture2DMipDataProvider_IO::CleanUp

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 175 · function

```
void FTexture2DMipDataProvider_IO::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление AdvanceTo с аргументами ETickState::Done, ETickThread::None. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
```

<a id="sym-1355346"></a>

## FTexture2DMipDataProvider_IO::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 180 · function

```
void FTexture2DMipDataProvider_IO::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление ClearIORequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает ClearIORequests()
```

<a id="sym-1355347"></a>

## FTexture2DMipDataProvider_IO::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 185 · function

```
FTextureMipDataProvider::ETickThread FTexture2DMipDataProvider_IO::GetCancelThread() const
```

AST · строки 185–188

```
187 Возвращает IORequests.Num() ? FTextureMipDataProvider::ETickThread::Async : FTextureMipDataProvider::ETickThread::None
```

<a id="sym-1355348"></a>

## FTexture2DMipDataProvider_IO::SetAsyncFileCallback

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 190 · function

```
void FTexture2DMipDataProvider_IO::SetAsyncFileCallback(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 190–218

```
192 Объявляет — FThreadSafeCounter* Counter = SyncOptions.Counter;
193 Объявляет — FTextureUpdateSyncOptions::FCallback RescheduleCallback = SyncOptions.RescheduleCallback;
194 Вызывает check(Counter && RescheduleCallback)
196 Записывает в AsyncFileCallBack значение [this, Counter, RescheduleCallback](bool bWasCancelled, IBulkDataIORequest* Req) { // At this point task synchronization would hold the number of pending requests. Counter->Decrement(); if (bWasCancelled) { bIORequestCancelled = true; } if (Counter->GetValue() == 0) { #if !UE_BUILD_SHIPPING // On some platforms the IO is too fast to test cancelation requests timing issues. if (FRenderAssetStreamingSettings::ExtraIOLatency > 0) { FPlatformProcess::Sleep(FRenderAssetStreamingSettings::ExtraIOLatency * .001f); // Slow down the streaming. } #endif RescheduleCallback(); } }
```

<a id="sym-1355349"></a>

## FTexture2DMipDataProvider_IO::SetAsyncFileCallback::__anond6ffb27a0102

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 197 · function

```
FTexture2DMipDataProvider_IO::SetAsyncFileCallback::__anond6ffb27a0102(bool bWasCancelled, IBulkDataIORequest* Req)
```

Лямбда AST · строки 197–217

```
196 Захват лямбды — [this, Counter, RescheduleCallback]
199 Вызывает Counter->Decrement()
201 Если (bWasCancelled)
203   Записывает в bIORequestCancelled значение true
206 Если (Counter->GetValue() == 0)
208   Ветка препроцессора — #if !UE_BUILD_SHIPPING
210     Если (FRenderAssetStreamingSettings::ExtraIOLatency > 0)
212       Вызывает FPlatformProcess::Sleep(FRenderAssetStreamingSettings::ExtraIOLatency * .001f)
215   Вызывает RescheduleCallback()
```

<a id="sym-1355350"></a>

## FTexture2DMipDataProvider_IO::ClearIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.cpp, строка 220 · function

```
void FTexture2DMipDataProvider_IO::ClearIORequests()
```

AST · строки 220–232

```
222 Перебор — for (FIORequest& IORequest : IORequests)
225   Если (IORequest.BulkDataIORequest && !IORequest.BulkDataIORequest->PollCompletion())
227     Вызывает IORequest.BulkDataIORequest->Cancel()
228     Вызывает IORequest.BulkDataIORequest->WaitCompletion()
231 Вызывает IORequests.Empty()
```

<a id="sym-1355351"></a>

## FTexture2DMipDataProvider_IO::FTexture2DMipDataProvider_IO

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 22 · prototype

```
FTexture2DMipDataProvider_IO::FTexture2DMipDataProvider_IO(const UTexture * InTexture,bool InPrioritizedIORequest)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355339)

<a id="sym-1355352"></a>

## FTexture2DMipDataProvider_IO::~FTexture2DMipDataProvider_IO

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 23 · prototype

```
FTexture2DMipDataProvider_IO::~FTexture2DMipDataProvider_IO()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355340)

<a id="sym-1355353"></a>

## FTexture2DMipDataProvider_IO::Init

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 29 · prototype

```
void FTexture2DMipDataProvider_IO::Init(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355341)

<a id="sym-1355354"></a>

## FTexture2DMipDataProvider_IO::GetMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 30 · prototype

```
int32 FTexture2DMipDataProvider_IO::GetMips(const FTextureUpdateContext & Context,int32 StartingMipIndex,const FTextureMipInfoArray & MipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355342)

<a id="sym-1355355"></a>

## FTexture2DMipDataProvider_IO::PollMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 31 · prototype

```
bool FTexture2DMipDataProvider_IO::PollMips(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355343)

<a id="sym-1355356"></a>

## FTexture2DMipDataProvider_IO::AbortPollMips

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 32 · prototype

```
void FTexture2DMipDataProvider_IO::AbortPollMips()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355344)

<a id="sym-1355357"></a>

## FTexture2DMipDataProvider_IO::CleanUp

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 33 · prototype

```
void FTexture2DMipDataProvider_IO::CleanUp(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355345)

<a id="sym-1355358"></a>

## FTexture2DMipDataProvider_IO::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 34 · prototype

```
void FTexture2DMipDataProvider_IO::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355346)

<a id="sym-1355359"></a>

## FTexture2DMipDataProvider_IO::GetCancelThread

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 35 · prototype

```
ETickThread FTexture2DMipDataProvider_IO::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355347)

<a id="sym-1355360"></a>

## FTexture2DMipDataProvider_IO::SetAsyncFileCallback

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 62 · prototype

```
void FTexture2DMipDataProvider_IO::SetAsyncFileCallback(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355348)

Комментарий исходника

```
Helper to configure the AsyncFileCallBack.
```

<a id="sym-1355361"></a>

## FTexture2DMipDataProvider_IO::ClearIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DMipDataProvider_IO.h, строка 65 · prototype

```
void FTexture2DMipDataProvider_IO::ClearIORequests()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355350)

Комментарий исходника

```
Release / cancel any pending async file requests.
```

<a id="sym-1355362"></a>

## FTexture2DStreamIn::FTexture2DStreamIn

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 20 · function

```
FTexture2DStreamIn::FTexture2DStreamIn(UTexture2D * InTexture)
```

AST · строки 20–25

```
21 Инициализирует — : FTexture2DUpdate(InTexture)
23 Вызывает ensure(ResourceState.NumRequestedLODs > ResourceState.NumResidentLODs)
24 Вызывает MipData.AddZeroed(ResourceState.MaxNumLODs)
```

<a id="sym-1355363"></a>

## FTexture2DStreamIn::~FTexture2DStreamIn

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 27 · function

```
FTexture2DStreamIn::~FTexture2DStreamIn()
```

AST · строки 27–35

```
29 Ветка препроцессора — #if DO_CHECK
30   Перебор — for (FStreamMipData & ThisMipData : MipData)
32     Вызывает check(ThisMipData.Data == nullptr)
```

<a id="sym-1355364"></a>

## FTexture2DStreamIn::DoAllocateNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 37 · function

```
void FTexture2DStreamIn::DoAllocateNewMips(const FContext & Context)
```

AST · строки 37–52

```
39 Если (!IsCancelled() && Context.Resource)
41   Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
43     Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
44     Объявляет — const SIZE_T MipSize = CalcTextureMipMapSize(MipMap.SizeX, MipMap.SizeY, Context.Resource->GetPixelFormat(), 0);
46     Вызывает check(MipData[MipIndex].Data == nullptr)
47     Записывает в MipData[MipIndex].Data значение FMemory::Malloc(MipSize)
48     Записывает в MipData[MipIndex].Size значение MipSize
49     Записывает в MipData[MipIndex].Pitch значение 0
```

<a id="sym-1355365"></a>

## FTexture2DStreamIn::DoFreeNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 54 · function

```
void FTexture2DStreamIn::DoFreeNewMips(const FContext & Context)
```

AST · строки 54–66

```
56 Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
58   Если (MipData[MipIndex].Data != nullptr)
60     Вызывает FMemory::Free(MipData[MipIndex].Data)
61     Записывает в MipData[MipIndex].Data значение nullptr
62     Записывает в MipData[MipIndex].Size значение 0
63     Записывает в MipData[MipIndex].Pitch значение -1
```

<a id="sym-1355366"></a>

## FTexture2DStreamIn::DoLockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 68 · function

```
void FTexture2DStreamIn::DoLockNewMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 68–89

```
70 Вызывает check(Context.CurrentThread == TT_Render)
72 Если (!IsCancelled() && IntermediateTextureRHI && Context.Resource)
75   Объявляет — const int32 MipOffset = !!(IntermediateTextureRHI->GetFlags() & TexCreate_Virtual) ? 0 : PendingFirstLODIdx;
77   Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
79     Вызывает check(MipData[MipIndex].Data == nullptr)
80     Объявляет — uint32 DestPitch = -1;
81     Объявляет — uint64 Size = ~0ULL;
82     Записывает в MipData[MipIndex].Data значение RHICmdList.LockTexture2D(IntermediateTextureRHI, MipIndex - MipOffset, RLM_WriteOnly, DestPitch, false, CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0, &Size)
83     Записывает в MipData[MipIndex].Size значение Size
84     Записывает в MipData[MipIndex].Pitch значение DestPitch
86     Вызывает UE_LOGF(LogTextureUpload,Verbose,"FTexture2DStreamIn::DoLockNewMips( : Lock Mip %d Pitch=%d",MipIndex,DestPitch)
```

<a id="sym-1355367"></a>

## FTexture2DStreamIn::DoUnlockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 92 · function

```
void FTexture2DStreamIn::DoUnlockNewMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 92–112

```
94 Вызывает check(Context.CurrentThread == TT_Render)
96 Если (IntermediateTextureRHI && (Context.Resource || (IsCancelled() && GStreamingForceUnlockMipsOnIOCancel)))
99   Объявляет — const int32 MipOffset = !!(IntermediateTextureRHI->GetFlags() & TexCreate_Virtual) ? 0 : PendingFirstLODIdx;
101   Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
103     Если (MipData[MipIndex].Data != nullptr)
105       Вызывает RHICmdList.UnlockTexture2D(IntermediateTextureRHI, MipIndex - MipOffset, false, CVarFlushRHIThreadOnSTreamingTextureLocks.GetValueOnAnyThread() > 0 )
106       Записывает в MipData[MipIndex].Data значение nullptr
107       Записывает в MipData[MipIndex].Size значение 0
108       Записывает в MipData[MipIndex].Pitch значение -1
```

<a id="sym-1355368"></a>

## FTexture2DStreamIn::DoCopySharedMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 114 · function

```
void FTexture2DStreamIn::DoCopySharedMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 114–125

```
116 Вызывает check(Context.CurrentThread == TT_Render)
118 Если (!IsCancelled() && IntermediateTextureRHI && Context.Resource)
120   Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState( RHICmdList, Context.Resource->GetTexture2DRHI(), IntermediateTextureRHI)
```

<a id="sym-1355369"></a>

## FTexture2DStreamIn::DoAsyncCreateWithNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 128 · function

```
void FTexture2DStreamIn::DoAsyncCreateWithNewMips(const FContext & Context)
```

AST · строки 128–182

```
130 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTexture2DStreamIn::DoAsyncCreateWithNewMips)
131 Вызывает check(Context.CurrentThread == TT_Async)
133 Если (!IsCancelled() && Context.Resource)
135   Объявляет — const FTexture2DMipMap& RequestedMipMap = *Context.MipsView[PendingFirstLODIdx];
138   Вызывает check( RequestedMipMap.SizeX == FMath::Max(1, (int32)Context.MipsView[0]->SizeX >> PendingFirstLODIdx) )
139   Вызывает check( RequestedMipMap.SizeY == FMath::Max(1, (int32)Context.MipsView[0]->SizeY >> PendingFirstLODIdx) )
141   Вызывает check( PendingFirstLODIdx+ResourceState.NumRequestedLODs <= MipData.Num() )
144   Вызывает memset(InitialMipDataForAsyncCreate,0,sizeof(InitialMipDataForAsyncCreate))
145   Цикл — for(int i=0;i<MipData.Num();i++)
147     Записывает в InitialMipDataForAsyncCreate[i] значение MipData[i].Data
150     Вызывает check( MipData[i].Pitch == 0 )
154   Вызывает FTexture2DResource::WarnRequiresTightPackedMip(RequestedMipMap.SizeX,RequestedMipMap.SizeY,Context.Resource->GetPixelFormat(),MipData[PendingFirstLODIdx].Pitch)
156   Вызывает ensure(IntermediateTextureRHI == nullptr)
157   Объявляет — FGraphEventRef CompletionEvent;
158   Записывает в IntermediateTextureRHI значение RHIAsyncCreateTexture2D( RequestedMipMap.SizeX, RequestedMipMap.SizeY, Context.Resource->GetPixelFormat(), ResourceState.NumRequestedLODs, Context.Resource->GetCreationFlags(), ERHIAccess::Unknown, InitialMipDataForAsyncCreate+PendingFirstLODIdx, ResourceState.NumRequestedLODs - ResourceState.NumResidentLODs, *Context.Resource->GetTextureName().ToString(), CompletionEvent)
170   Если (CompletionEvent)
172     Вызывает TaskSynchronization.Increment()
173     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [this]() { TaskSynchronization.Decrement(); }, TStatId{}, CompletionEvent)
```

<a id="sym-1355370"></a>

## FTexture2DStreamIn::DoAsyncCreateWithNewMips::__anonb4cd571b0102

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 175 · function

```
FTexture2DStreamIn::DoAsyncCreateWithNewMips::__anonb4cd571b0102()
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [this]
176 Вызывает TaskSynchronization.Decrement()
```

<a id="sym-1355371"></a>

## FTexture2DStreamIn::DoAsyncCreateWithNewMips::__anonb4cd571b0202

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 178 · function

```
FTexture2DStreamIn::DoAsyncCreateWithNewMips::__anonb4cd571b0202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1355371)

<a id="sym-1355372"></a>

## FTexture2DStreamIn::ValidateMipBulkDataSize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.cpp, строка 184 · function

```
void FTexture2DStreamIn::ValidateMipBulkDataSize(const UTexture2D & Texture,int32 MipSizeX,int32 MipSizeY,int32 MipIndex,int64 ActualMipSize,int64 & BulkDataSize)
```

AST · строки 184–195

```
186 Если (BulkDataSize != ActualMipSize)
188   Ветка препроцессора — #if !UE_BUILD_SHIPPING
189     Вызывает UE_LOGF(LogTexture, Warning, "Mip (%d) %dx%d has an unexpected size %lld, expected size %lld. %ls, Pixel format %ls", MipIndex, MipSizeX, MipSizeY, BulkDataSize, ActualMipSize, *Texture.GetFullName(), GPixelFormats[Texture.GetPixelFormat()].Name)
193   Записывает в BulkDataSize значение FMath::Min(BulkDataSize, ActualMipSize)
```

<a id="sym-1355373"></a>

## FTexture2DStreamIn::FTexture2DStreamIn

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 17 · prototype

```
FTexture2DStreamIn::FTexture2DStreamIn(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355362)

<a id="sym-1355374"></a>

## FTexture2DStreamIn::~FTexture2DStreamIn

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 18 · prototype

```
FTexture2DStreamIn::~FTexture2DStreamIn()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355363)

<a id="sym-1355375"></a>

## FTexture2DStreamIn::DoAllocateNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 37 · prototype

```
void FTexture2DStreamIn::DoAllocateNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355364)

Комментарий исходника

```
Allocate memory for each mip.
```

<a id="sym-1355376"></a>

## FTexture2DStreamIn::DoFreeNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 39 · prototype

```
void FTexture2DStreamIn::DoFreeNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355365)

Комментарий исходника

```
Free allocated memory for each mip.
```

<a id="sym-1355377"></a>

## FTexture2DStreamIn::DoLockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 42 · prototype

```
void FTexture2DStreamIn::DoLockNewMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355366)

Комментарий исходника

```
Lock each streamed mips into MipData.
```

<a id="sym-1355378"></a>

## FTexture2DStreamIn::DoUnlockNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 44 · prototype

```
void FTexture2DStreamIn::DoUnlockNewMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355367)

Комментарий исходника

```
Unlock each streamed mips from MipData.
```

<a id="sym-1355379"></a>

## FTexture2DStreamIn::DoCopySharedMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 47 · prototype

```
void FTexture2DStreamIn::DoCopySharedMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355368)

Комментарий исходника

```
Copy each shared mip to the intermediate texture.
```

<a id="sym-1355380"></a>

## FTexture2DStreamIn::DoAsyncCreateWithNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 50 · prototype

```
void FTexture2DStreamIn::DoAsyncCreateWithNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355369)

Комментарий исходника

```
Async create the texture to the requested size.
```

<a id="sym-1355381"></a>

## FTexture2DStreamIn::ValidateMipBulkDataSize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn.h, строка 53 · prototype

```
void FTexture2DStreamIn::ValidateMipBulkDataSize(const UTexture2D & Texture,int32 MipSizeX,int32 MipSizeY,int32 MipIndex,int64 ActualMipSize,int64 & BulkDataSize)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355372)

Комментарий исходника

```
Make sure the destination mip buffer is large enough to store the bulk data, warn and adjust if not.
```

<a id="sym-1355382"></a>

## FTexture2DStreamIn_DDC::FTexture2DStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 32 · function

```
FTexture2DStreamIn_DDC::FTexture2DStreamIn_DDC(UTexture2D * InTexture)
```

AST · строки 32–38

```
33 Инициализирует — : FTexture2DStreamIn(InTexture) , DDCRequestOwner(UE::DerivedData::EPriority::Normal) , Texture(InTexture)
37 Вызывает DDCMipRequestStatus.AddZeroed(ResourceState.MaxNumLODs)
```

<a id="sym-1355383"></a>

## FTexture2DStreamIn_DDC::~FTexture2DStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 40 · function

```
FTexture2DStreamIn_DDC::~FTexture2DStreamIn_DDC()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1355384"></a>

## FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 44 · function

```
void FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests(const FContext & Context)
```

AST · строки 44–184

```
46 Если (!Context.Texture || !Context.Resource)
48   Завершает вызов без значения
51 Если (const FTexturePlatformData* PlatformData = Context.Texture->GetPlatformData())
53   Объявляет — const int32 LODBias = static_cast<int32>(Context.MipsView.GetData() - PlatformData->Mips.GetData());
55   Объявляет — using namespace UE::DerivedData;
56   Объявляет — TArray<FCacheGetValueRequest> DDC1MipKeys;
57   Объявляет — TArray<FCacheGetChunkRequest> DDC2MipKeys;
59   Объявляет — TStringBuilder<256> MipNameBuilder;
60   Вызывает Context.Texture->GetPathName(nullptr, MipNameBuilder)
61   Объявляет — const int32 TextureNameLen = MipNameBuilder.Len();
63   Объявляет — const bool bUsingDDC1 = PlatformData->DerivedDataKey.IsType<FString>();
64   Объявляет — const bool bUsingDDC2 = PlatformData->DerivedDataKey.IsType<UE::DerivedData::FCacheKeyProxy>();
65   Если (bUsingDDC1)
67     Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx && !IsCancelled(); ++MipIndex)
69       Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
70       Объявляет — FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex];
71       Если (!MipMap.IsPagedToDerivedData())
73         Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data that is already loaded for mip %d of %ls.", MipIndex, *Context.Texture->GetPathName())
75         Вызывает MarkAsCancelled()
77       Иначе
77         Если (!Status.bRequestIssued && !Status.Buffer)
79           Объявляет — FCacheGetValueRequest& Request = DDC1MipKeys.AddDefaulted_GetRef();
80           Вызывает MipNameBuilder.Appendf(TEXT(" [MIP %d]"), MipIndex + LODBias)
81           Записывает в Request.Name значение MipNameBuilder
82           Записывает в Request.Key значение ConvertLegacyCacheKey(PlatformData->GetDerivedDataMipKeyString(MipIndex + LODBias, MipMap))
83           Записывает в Request.UserData значение MipIndex
84           Вызывает MipNameBuilder.RemoveSuffix(MipNameBuilder.Len() - TextureNameLen)
85           Записывает в Status.bRequestIssued значение true
89   Иначе
89     Если (bUsingDDC2)
91       Объявляет — const FCacheKey& Key = *PlatformData->DerivedDataKey.Get<UE::DerivedData::FCacheKeyProxy>().AsCacheKey();
92       Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx && !IsCancelled(); ++MipIndex)
94         Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
95         Объявляет — FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex];
96         Если (MipMap.IsPagedToDerivedData() && !Status.bRequestIssued && !Status.Buffer)
98           Объявляет — FCacheGetChunkRequest& Request = DDC2MipKeys.AddDefaulted_GetRef();
99           Вызывает MipNameBuilder.Appendf(TEXT(" [MIP %d]"), MipIndex + LODBias)
100           Записывает в Request.Name значение MipNameBuilder
101           Записывает в Request.Key значение Key
102           Записывает в Request.Id значение FTexturePlatformData::MakeMipId(MipIndex + LODBias)
103           Записывает в Request.UserData значение MipIndex
104           Вызывает MipNameBuilder.RemoveSuffix(MipNameBuilder.Len() - TextureNameLen)
105           Записывает в Status.bRequestIssued значение true
109     Иначе
111       Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data in an unsupported cache format for mips [%d, %d) of %ls.", PendingFirstLODIdx, CurrentFirstLODIdx, *Context.Texture->GetPathName())
113       Вызывает MarkAsCancelled()
116   Если (DDC1MipKeys.Num() || DDC2MipKeys.Num())
118     Ветка препроцессора — #if !UE_BUILD_SHIPPING
120       Если (FRenderAssetStreamingSettings::ExtraIOLatency > 0 && TaskSynchronization.GetValue() == 0)
122         Объявляет — const int32 NumMipKeys = FMath::Max(DDC1MipKeys.Num(), DDC2MipKeys.Num());
123         Вызывает FPlatformProcess::Sleep(NumMipKeys * FRenderAssetStreamingSettings::ExtraIOLatency * 0.001f)
127     Объявляет — FRequestBarrier Barrier(DDCRequestOwner);
129     Если (bUsingDDC1)
131       Вызывает GetCache().GetValue(DDC1MipKeys, DDCRequestOwner, [this](FCacheGetValueResponse&& Response) { bool bOk = Response.Status == EStatus::Ok; if (bOk) { if (FSharedBuffer&& MipBuffer = Response.Value.GetData().Decompress()) { const int32 MipIndex = int32(Response.UserData); FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex]; check(!Status.Buffer); Status.Buffer = MipBuffer; check(Status.bRequestIssued); Status.bRequestIssued = false; } else { bOk = false; } } if (!bOk) { FTextureCompilingManager::Get().ForceDeferredTextureRebuildAnyThread({ Texture }); } })
157     Иначе
157       Если (bUsingDDC2)
159         Вызывает GetCache().GetChunks(DDC2MipKeys, DDCRequestOwner, [this](FCacheGetChunkResponse&& Response) { if (Response.Status == EStatus::Ok) { const int32 MipIndex = int32(Response.UserData); FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex]; check(!Status.Buffer); Status.Buffer = MoveTemp(Response.RawData); check(Status.bRequestIssued); Status.bRequestIssued = false; } else if (Response.Status == EStatus::Error) { FTextureCompilingManager::Get().ForceDeferredTextureRebuildAnyThread({ Texture }); } })
178 Иначе
180   Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data that has not been generated yet for mips [%d, %d) of %ls.", PendingFirstLODIdx, CurrentFirstLODIdx, *Context.Texture->GetPathName())
182   Вызывает MarkAsCancelled()
```

<a id="sym-1355385"></a>

## FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests::__anonf81f73650102

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 132 · function

```
FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests::__anonf81f73650102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 132–155

```
131 Захват лямбды — [this]
133 Объявляет — bool bOk = Response.Status == EStatus::Ok;
134 Если (bOk)
136   Если (FSharedBuffer&& MipBuffer = Response.Value.GetData().Decompress())
138     Объявляет — const int32 MipIndex = int32(Response.UserData);
139     Объявляет — FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex];
140     Вызывает check(!Status.Buffer)
141     Записывает в Status.Buffer значение MipBuffer
142     Вызывает check(Status.bRequestIssued)
143     Записывает в Status.bRequestIssued значение false
145   Иначе
147     Записывает в bOk значение false
151 Если (!bOk)
153   Вызывает FTextureCompilingManager::Get().ForceDeferredTextureRebuildAnyThread({ Texture })
```

<a id="sym-1355386"></a>

## FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests::__anonf81f73650202

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 160 · function

```
FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests::__anonf81f73650202(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 160–174

```
159 Захват лямбды — [this]
161 Если (Response.Status == EStatus::Ok)
163   Объявляет — const int32 MipIndex = int32(Response.UserData);
164   Объявляет — FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex];
165   Вызывает check(!Status.Buffer)
166   Записывает в Status.Buffer значение MoveTemp(Response.RawData)
167   Вызывает check(Status.bRequestIssued)
168   Записывает в Status.bRequestIssued значение false
170 Иначе
170   Если (Response.Status == EStatus::Error)
172     Вызывает FTextureCompilingManager::Get().ForceDeferredTextureRebuildAnyThread({ Texture })
```

<a id="sym-1355387"></a>

## FTexture2DStreamIn_DDC::DoPoolDDCRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 186 · function

```
bool FTexture2DStreamIn_DDC::DoPoolDDCRequests(const FContext & Context)
```

Возвращает результат DDCRequestOwner.Poll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает DDCRequestOwner.Poll()
```

<a id="sym-1355388"></a>

## FTexture2DStreamIn_DDC::DoLoadNewMipsFromDDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.cpp, строка 191 · function

```
void FTexture2DStreamIn_DDC::DoLoadNewMipsFromDDC(const FContext & Context)
```

AST с фрагментами · строки 191–243

```
193 Если (!Context.Texture || !Context.Resource)
195   Завершает вызов без значения
198 Объявляет — using namespace UE::DerivedData;
199 Объявляет — const EPriority OriginalPriority = DDCRequestOwner.GetPriority();
200 Операция — ON_SCOPE_EXIT { DDCRequestOwner.SetPriority(OriginalPriority); }
201 Вызывает DDCRequestOwner.SetPriority(EPriority::Blocking)
202 Вызывает DoCreateAsyncDDCRequests(Context)
203 Вызывает DDCRequestOwner.Wait()
205 Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx && !IsCancelled(); ++MipIndex)
207   Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
208   Вызывает check(MipData[MipIndex].Data)
210   Объявляет — FMipRequestStatus& Status = DDCMipRequestStatus[MipIndex];
211   Если (Status.Buffer)
213     Объявляет — const SIZE_T ExpectedMipSize = CalcTextureMipMapSize(MipMap.SizeX, MipMap.SizeY, Context.Resource->GetPixelFormat(), 0);
215     Вызывает UE_LOG(LogTexture, Verbose, TEXT("FTexture2DStreamIn_DDC::DoLoadNewMipsFromDDC Size=%dx%d ExpectedMipSize=%" SIZE_T_FMT " DerivedMipSize=%" SIZE_T_FMT), MipMap.SizeX, MipMap.SizeY, ExpectedMipSize, Status.Buffer.GetSize())
219     Объявляет — const uint32 DestPitch = MipData[MipIndex].Pitch;
220     Вызывает FTexture2DResource::WarnRequiresTightPackedMip(MipMap.SizeX, MipMap.SizeY, Context.Resource->GetPixelFormat(), DestPitch)
222     Если (Status.Buffer.GetSize() == ExpectedMipSize)
226       Вызывает check(MipData[MipIndex].Size >= Status.Buffer.GetSize())
227       Вызывает FMemory::Memcpy(MipData[MipIndex].Data, Status.Buffer.GetData(), Status.Buffer.GetSize())
229     Иначе
231       Вызывает UE_LOG(LogTexture, Error, TEXT("Cached mip size (%" SIZE_T_FMT ") not as expected (%" SIZE_T_FMT ") for mip %d of %s."), static_cast<SIZE_T>(Status.Buffer.GetSize()), ExpectedMipSize, MipIndex, *Context.Texture->GetPathName())
233       Вызывает MarkAsCancelled()
236   Иначе
238     Вызывает MarkAsCancelled()
242 Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1355389"></a>

## FTexture2DStreamIn_DDC::FTexture2DStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.h, строка 23 · prototype

```
FTexture2DStreamIn_DDC::FTexture2DStreamIn_DDC(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355382)

<a id="sym-1355390"></a>

## FTexture2DStreamIn_DDC::~FTexture2DStreamIn_DDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.h, строка 24 · prototype

```
FTexture2DStreamIn_DDC::~FTexture2DStreamIn_DDC()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355383)

<a id="sym-1355391"></a>

## FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.h, строка 43 · prototype

```
void FTexture2DStreamIn_DDC::DoCreateAsyncDDCRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355384)

Комментарий исходника

```
Create DDC load requests
```

<a id="sym-1355392"></a>

## FTexture2DStreamIn_DDC::DoPoolDDCRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.h, строка 46 · prototype

```
bool FTexture2DStreamIn_DDC::DoPoolDDCRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355387)

Комментарий исходника

```
Create DDC load requests
```

<a id="sym-1355393"></a>

## FTexture2DStreamIn_DDC::DoLoadNewMipsFromDDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC.h, строка 49 · prototype

```
void FTexture2DStreamIn_DDC::DoLoadNewMipsFromDDC(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355388)

Комментарий исходника

```
Load from DDC into MipData
```

<a id="sym-1355394"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::FTexture2DStreamIn_DDC_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 13 · function

```
FTexture2DStreamIn_DDC_AsyncCreate::FTexture2DStreamIn_DDC_AsyncCreate(UTexture2D * InTexture)
```

AST · строки 13–24

```
14 Инициализирует — : FTexture2DStreamIn_DDC(InTexture)
16 Если (GStreamingUseAsyncRequestsForDDC)
18   Вызывает PushTask(FContext(InTexture, TT_None), TT_Async, SRA_UPDATE_CALLBACK(AsyncDDC), TT_None, nullptr)
20 Иначе
22   Вызывает PushTask(FContext(InTexture, TT_None), TT_Async, SRA_UPDATE_CALLBACK(AllocateAndLoadMips), TT_None, nullptr)
```

<a id="sym-1355395"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::AsyncDDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 30 · function

```
void FTexture2DStreamIn_DDC_AsyncCreate::AsyncDDC(const FContext & Context)
```

AST · строки 30–39

```
32 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncCreate::AsyncDDC"), STAT_Texture2DStreamInDDCAsyncCreate_AsyncDDC, STATGROUP_StreamingDetails)
33 Вызывает check(Context.CurrentThread == TT_Async)
35 Вызывает DoCreateAsyncDDCRequests(Context)
37 Записывает в bDeferExecution значение !IsCancelled()
38 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(PollDDC), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355396"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::PollDDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 41 · function

```
void FTexture2DStreamIn_DDC_AsyncCreate::PollDDC(const FContext & Context)
```

AST · строки 41–55

```
43 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncCreate::PollDDC"), STAT_Texture2DStreamInDDCAsyncCreate_PollDDC, STATGROUP_StreamingDetails)
44 Вызывает check(Context.CurrentThread == TT_Async)
46 Если (DoPoolDDCRequests(Context))
48   Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(AllocateAndLoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
50 Иначе
52   Записывает в bDeferExecution значение !IsCancelled()
53   Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(PollDDC), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355397"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::AllocateAndLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 57 · function

```
void FTexture2DStreamIn_DDC_AsyncCreate::AllocateAndLoadMips(const FContext & Context)
```

AST · строки 57–66

```
59 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncCreate::AllocateAndLoadMips"), STAT_Texture2DStreamInDDCAsyncCreate_AllocateAndLoadMips, STATGROUP_StreamingDetails)
60 Вызывает check(Context.CurrentThread == TT_Async)
62 Вызывает DoAllocateNewMips(Context)
63 Вызывает DoLoadNewMipsFromDDC(Context)
65 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(AsyncCreate), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355398"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 68 · function

```
void FTexture2DStreamIn_DDC_AsyncCreate::AsyncCreate(const FContext & Context)
```

AST · строки 68–77

```
70 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncCreate::AsyncCreate"), STAT_Texture2DStreamInDDCAsyncCreate_AsyncCreate, STATGROUP_StreamingDetails)
71 Вызывает check(Context.CurrentThread == TT_Async)
73 Вызывает DoAsyncCreateWithNewMips(Context)
74 Вызывает DoFreeNewMips(Context)
76 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355399"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 79 · function

```
void FTexture2DStreamIn_DDC_AsyncCreate::Finalize(const FContext & Context)
```

AST · строки 79–88

```
81 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncCreate::Finalize"), STAT_Texture2DStreamInDDCAsyncCreate_Finalize, STATGROUP_StreamingDetails)
82 Вызывает check(Context.CurrentThread == TT_Render)
84 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
86 Вызывает DoCopySharedMips(RHICmdList, Context)
87 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355400"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.cpp, строка 95 · function

```
void FTexture2DStreamIn_DDC_AsyncCreate::Cancel(const FContext & Context)
```

AST · строки 95–104

```
97 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncCreate::Cancel"), STAT_Texture2DStreamInDDCAsyncCreate_Cancel, STATGROUP_StreamingDetails)
98 Вызывает check(Context.CurrentThread == TT_Render)
100 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
102 Вызывает DoFreeNewMips(Context)
103 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355401"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::FTexture2DStreamIn_DDC_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 18 · prototype

```
FTexture2DStreamIn_DDC_AsyncCreate::FTexture2DStreamIn_DDC_AsyncCreate(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355394)

<a id="sym-1355402"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::AsyncDDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 27 · prototype

```
void FTexture2DStreamIn_DDC_AsyncCreate::AsyncDDC(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355395)

Комментарий исходника

```
Create DDC requests for each mips. (AsyncThread)
```

<a id="sym-1355403"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::PollDDC

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 29 · prototype

```
void FTexture2DStreamIn_DDC_AsyncCreate::PollDDC(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355396)

Комментарий исходника

```
Poll DDC requests completion for each mips. (AsyncThread)
```

<a id="sym-1355404"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::AllocateAndLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 31 · prototype

```
void FTexture2DStreamIn_DDC_AsyncCreate::AllocateAndLoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355397)

Комментарий исходника

```
Allocate the MipData (AsyncThread)
```

<a id="sym-1355405"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 33 · prototype

```
void FTexture2DStreamIn_DDC_AsyncCreate::AsyncCreate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355398)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355406"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 35 · prototype

```
void FTexture2DStreamIn_DDC_AsyncCreate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355399)

Комментарий исходника

```
Apply the intermediate texture and cleanup. (RenderThread)
```

<a id="sym-1355407"></a>

## FTexture2DStreamIn_DDC_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncCreate.h, строка 42 · prototype

```
void FTexture2DStreamIn_DDC_AsyncCreate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355400)

Комментарий исходника

```
Cancel the update. (RenderThread)
```

<a id="sym-1355408"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::FTexture2DStreamIn_DDC_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.cpp, строка 13 · function

```
FTexture2DStreamIn_DDC_AsyncReallocate::FTexture2DStreamIn_DDC_AsyncReallocate(UTexture2D * InTexture)
```

AST · строки 13–17

```
14 Инициализирует — : FTexture2DStreamIn_DDC(InTexture)
16 Вызывает PushTask(FContext(InTexture, TT_None), TT_Render, SRA_UPDATE_CALLBACK(AsyncReallocate), TT_None, nullptr)
```

<a id="sym-1355409"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.cpp, строка 23 · function

```
void FTexture2DStreamIn_DDC_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

AST · строки 23–33

```
25 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncReallocate::AsyncReallocate"), STAT_Texture2DStreamInDDCAsyncReallocate_AsyncReallocate, STATGROUP_StreamingDetails)
26 Вызывает check(Context.CurrentThread == TT_Render)
28 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
30 Вызывает DoAsyncReallocate(RHICmdList, Context)
32 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(LockMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355410"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.cpp, строка 35 · function

```
void FTexture2DStreamIn_DDC_AsyncReallocate::LockMips(const FContext & Context)
```

AST · строки 35–45

```
37 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncReallocate::LockMips"), STAT_Texture2DStreamInDDCAsyncReallocate_LockMips, STATGROUP_StreamingDetails)
38 Вызывает check(Context.CurrentThread == TT_Render)
40 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
42 Вызывает DoLockNewMips(RHICmdList, Context)
44 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(LoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355411"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.cpp, строка 47 · function

```
void FTexture2DStreamIn_DDC_AsyncReallocate::LoadMips(const FContext & Context)
```

AST · строки 47–55

```
49 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncReallocate::LoadMips"), STAT_Texture2DStreamInDDCAsyncReallocate_LoadMips, STATGROUP_StreamingDetails)
50 Вызывает check(Context.CurrentThread == TT_Async)
52 Вызывает DoLoadNewMipsFromDDC(Context)
54 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355412"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.cpp, строка 57 · function

```
void FTexture2DStreamIn_DDC_AsyncReallocate::Finalize(const FContext & Context)
```

AST · строки 57–66

```
59 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncReallocate::Finalize"), STAT_Texture2DStreamInDDCAsyncReallocate_Finalize, STATGROUP_StreamingDetails)
60 Вызывает check(Context.CurrentThread == TT_Render)
62 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
64 Вызывает DoUnlockNewMips(RHICmdList, Context)
65 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355413"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.cpp, строка 72 · function

```
void FTexture2DStreamIn_DDC_AsyncReallocate::Cancel(const FContext & Context)
```

AST · строки 72–81

```
74 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DDC_AsyncReallocate::Cancel"), STAT_Texture2DStreamInDDCAsyncReallocate_Cancel, STATGROUP_StreamingDetails)
75 Вызывает check(Context.CurrentThread == TT_Render)
77 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
79 Вызывает DoUnlockNewMips(RHICmdList, Context)
80 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355414"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::FTexture2DStreamIn_DDC_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.h, строка 18 · prototype

```
FTexture2DStreamIn_DDC_AsyncReallocate::FTexture2DStreamIn_DDC_AsyncReallocate(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355408)

<a id="sym-1355415"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.h, строка 27 · prototype

```
void FTexture2DStreamIn_DDC_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355409)

Комментарий исходника

```
Create an intermediate bigger copy of the texture. (RenderThread)
```

<a id="sym-1355416"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.h, строка 29 · prototype

```
void FTexture2DStreamIn_DDC_AsyncReallocate::LockMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355410)

Комментарий исходника

```
Lock each new mips of the intermediate texture. (RenderThread)
```

<a id="sym-1355417"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.h, строка 31 · prototype

```
void FTexture2DStreamIn_DDC_AsyncReallocate::LoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355411)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355418"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.h, строка 33 · prototype

```
void FTexture2DStreamIn_DDC_AsyncReallocate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355412)

Комментарий исходника

```
Unlock the mips, apply the intermediate texture and clean up. (RenderThread)
```

<a id="sym-1355419"></a>

## FTexture2DStreamIn_DDC_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DDC_AsyncReallocate.h, строка 40 · prototype

```
void FTexture2DStreamIn_DDC_AsyncReallocate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355413)

Комментарий исходника

```
Unlock the mips, cancel load requests and clean up. (RenderThread)
```

<a id="sym-1355420"></a>

## UE::FTexture2DStreamIn_DerivedData::FTexture2DStreamIn_DerivedData

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 16 · function

```
UE::FTexture2DStreamIn_DerivedData::FTexture2DStreamIn_DerivedData(UTexture2D * InTexture,bool bInHighPriority)
```

AST · строки 16–20

```
17 Инициализирует — : FTexture2DStreamIn(InTexture) , bHighPriority(bInHighPriority)
19 Пустое тело функции.
```

<a id="sym-1355421"></a>

## UE::FTexture2DStreamIn_DerivedData::DoBeginIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 22 · function

```
void UE::FTexture2DStreamIn_DerivedData::DoBeginIoRequests(const FContext & Context)
```

AST · строки 22–87

```
24 Вызывает TaskSynchronization.Increment()
26 Объявляет — FDerivedDataIoBatch Batch;
28 Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx && !IsCancelled(); ++MipIndex)
30   Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
31   Вызывает check(MipData[MipIndex].Data)
33   Если (MipMap.DerivedData.HasData())
35     Объявляет — uint32 ExpectedPitch = 0;
36     Объявляет — int64 MipSize = FTexture2DResource::CalculateTightPackedMipSize(MipMap.SizeX, MipMap.SizeY, Context.Resource->GetPixelFormat(), ExpectedPitch);
39     Вызывает ValidateMipBulkDataSize(*Context.Texture, MipMap.SizeX, MipMap.SizeY, MipIndex, MipData[MipIndex].Size, MipSize)
41     Объявляет — FDerivedDataIoOptions Options(MakeMemoryView(MipData[MipIndex].Data, MipSize));
42     Вызывает Batch.Read(MipMap.DerivedData, Options)
46     Вызывает FTexture2DResource::WarnRequiresTightPackedMip(MipMap.SizeX, MipMap.SizeY, Context.Resource->GetPixelFormat(), MipData[MipIndex].Pitch)
48   Иначе
48     Если (MipMap.BulkData.IsBulkDataLoaded())
50       Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data for non-streaming mip %d of %ls.", MipIndex, *Context.Texture->GetPathName())
52       Вызывает MarkAsCancelled()
54     Иначе
56       Вызывает UE_LOGF(LogTexture, Error, "Attempting to stream data that has not yet been generated for mip %d of %ls.", MipIndex, *Context.Texture->GetPathName())
58       Вызывает MarkAsCancelled()
62 Объявляет — FDerivedDataIoPriority Priority = FDerivedDataIoPriority::Low().InterpolateTo(FDerivedDataIoPriority::Normal(), bHighPriority ? 0.5f : 0.0f);
64 Вызывает Batch.Dispatch(Response, Priority, [this] { TaskSynchronization.Decrement(); if (Response.GetOverallStatus() != EDerivedDataIoStatus::Ok) { MarkAsCancelled(); } if constexpr (!UE_BUILD_SHIPPING) { if (const int32 ExtraLatencyMs = FRenderAssetStreamingSettings::ExtraIOLatency; ExtraLatencyMs > 0) { // Simulate extra latency to allow enough time to cancel requests even when I/O is very fast. FPlatformProcess::Sleep((CurrentFirstLODIdx - PendingFirstLODIdx) * ExtraLatencyMs * 0.001f); } } ResponseComplete.Notify(); // Tick to schedule the task or cancellation callback. Use TT_None to avoid a deadlock. Tick(FTexture2DUpdate::TT_None); })
```

<a id="sym-1355422"></a>

## UE::FTexture2DStreamIn_DerivedData::DoBeginIoRequests::__anon463dd5b70102

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 65 · function

```
UE::FTexture2DStreamIn_DerivedData::DoBeginIoRequests::__anon463dd5b70102
```

Лямбда AST · строки 65–86

```
64 Захват лямбды — [this]
66 Вызывает TaskSynchronization.Decrement()
68 Если (Response.GetOverallStatus() != EDerivedDataIoStatus::Ok)
70   Вызывает MarkAsCancelled()
73 Если (!UE_BUILD_SHIPPING)
75   Если (const int32 ExtraLatencyMs = FRenderAssetStreamingSettings::ExtraIOLatency; ExtraLatencyMs > 0)
78     Вызывает FPlatformProcess::Sleep((CurrentFirstLODIdx - PendingFirstLODIdx) * ExtraLatencyMs * 0.001f)
82 Вызывает ResponseComplete.Notify()
85 Вызывает Tick(FTexture2DUpdate::TT_None)
```

<a id="sym-1355423"></a>

## UE::FTexture2DStreamIn_DerivedData::DoPollIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 89 · function

```
bool UE::FTexture2DStreamIn_DerivedData::DoPollIoRequests(const FContext & Context)
```

Возвращает результат Response.Poll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Response.Poll()
```

<a id="sym-1355424"></a>

## UE::FTexture2DStreamIn_DerivedData::DoEndIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 94 · function

```
void UE::FTexture2DStreamIn_DerivedData::DoEndIoRequests(const FContext & Context)
```

Передаёт управление ResponseComplete.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ResponseComplete.Wait()
```

<a id="sym-1355425"></a>

## UE::FTexture2DStreamIn_DerivedData::DoCancelIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 99 · function

```
void UE::FTexture2DStreamIn_DerivedData::DoCancelIoRequests()
```

Передаёт управление Response.Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Response.Cancel()
```

<a id="sym-1355426"></a>

## UE::FTexture2DStreamIn_DerivedData::Abort

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 104 · function

```
void UE::FTexture2DStreamIn_DerivedData::Abort()
```

AST · строки 104–108

```
106 Вызывает FTexture2DStreamIn::Abort()
107 Вызывает DoCancelIoRequests()
```

<a id="sym-1355427"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::FTexture2DStreamIn_DerivedData_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 112 · function

```
UE::FTexture2DStreamIn_DerivedData_AsyncCreate::FTexture2DStreamIn_DerivedData_AsyncCreate(UTexture2D * InTexture,bool bInHighPriority)
```

AST · строки 112–117

```
113 Инициализирует — : FTexture2DStreamIn_DerivedData(InTexture, bInHighPriority)
115 Объявляет — const FContext Context(InTexture, TT_None);
116 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(AllocateMipsAndBeginIoRequests), TT_None, nullptr)
```

<a id="sym-1355428"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AllocateMipsAndBeginIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 119 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AllocateMipsAndBeginIoRequests(const FContext & Context)
```

AST · строки 119–130

```
121 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncCreate::AllocateMipsAndBeginIoRequests"), STAT_Texture2DStreamIn_DerivedData_AsyncCreate_AllocateMipsAndBeginIoRequests, STATGROUP_StreamingDetails)
123 Вызывает check(Context.CurrentThread == TT_Async)
125 Вызывает DoAllocateNewMips(Context)
126 Вызывает DoBeginIoRequests(Context)
128 Записывает в bDeferExecution значение !IsCancelled()
129 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(PollIoRequests), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355429"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::PollIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 132 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::PollIoRequests(const FContext & Context)
```

AST · строки 132–147

```
134 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncCreate::PollIoRequests"), STAT_Texture2DStreamIn_DerivedData_AsyncCreate_PollIoRequests, STATGROUP_StreamingDetails)
136 Вызывает check(Context.CurrentThread == TT_Async)
138 Если (!DoPollIoRequests(Context))
140   Записывает в bDeferExecution значение !IsCancelled()
141   Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(PollIoRequests), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
143 Иначе
145   Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(EndIoRequests), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355430"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::EndIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 149 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::EndIoRequests(const FContext & Context)
```

AST · строки 149–158

```
151 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncCreate::EndIoRequests"), STAT_Texture2DStreamIn_DerivedData_AsyncCreate_EndIoRequests, STATGROUP_StreamingDetails)
153 Вызывает check(Context.CurrentThread == TT_Async)
155 Вызывает DoEndIoRequests(Context)
157 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(AsyncCreate), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355431"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 160 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AsyncCreate(const FContext & Context)
```

AST · строки 160–170

```
162 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncCreate::AsyncCreate"), STAT_Texture2DStreamIn_DerivedData_AsyncCreate_AsyncCreate, STATGROUP_StreamingDetails)
164 Вызывает check(Context.CurrentThread == TT_Async)
166 Вызывает DoAsyncCreateWithNewMips(Context)
167 Вызывает DoFreeNewMips(Context)
169 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355432"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 172 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Finalize(const FContext & Context)
```

AST · строки 172–182

```
174 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncCreate::Finalize"), STAT_Texture2DStreamIn_DerivedData_AsyncCreate_Finalize, STATGROUP_StreamingDetails)
176 Вызывает check(Context.CurrentThread == TT_Render)
178 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
180 Вызывает DoCopySharedMips(RHICmdList, Context)
181 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355433"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 184 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Cancel(const FContext & Context)
```

AST · строки 184–197

```
186 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncCreate::Cancel"), STAT_Texture2DStreamIn_DerivedData_AsyncCreate_Cancel, STATGROUP_StreamingDetails)
188 Вызывает check(Context.CurrentThread == TT_Render)
190 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
192 Вызывает DoCancelIoRequests()
193 Вызывает DoEndIoRequests(Context)
195 Вызывает DoFreeNewMips(Context)
196 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355434"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::FTexture2DStreamIn_DerivedData_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 201 · function

```
UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::FTexture2DStreamIn_DerivedData_AsyncReallocate(UTexture2D * InTexture,bool bInHighPriority)
```

AST · строки 201–206

```
202 Инициализирует — : FTexture2DStreamIn_DerivedData(InTexture, bInHighPriority)
204 Объявляет — const FContext Context(InTexture, TT_None);
205 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(AsyncReallocate), TT_None, nullptr)
```

<a id="sym-1355435"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 208 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

AST · строки 208–219

```
210 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncReallocate::AsyncReallocate"), STAT_Texture2DStreamIn_DerivedData_AsyncReallocate_AsyncReallocate, STATGROUP_StreamingDetails)
212 Вызывает check(Context.CurrentThread == TT_Render)
214 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
216 Вызывает DoAsyncReallocate(RHICmdList, Context)
218 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(LockMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355436"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 221 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LockMips(const FContext & Context)
```

AST · строки 221–232

```
223 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncReallocate::LockMips"), STAT_Texture2DStreamIn_DerivedData_AsyncReallocate_LockMips, STATGROUP_StreamingDetails)
225 Вызывает check(Context.CurrentThread == TT_Render)
227 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
229 Вызывает DoLockNewMips(RHICmdList, Context)
231 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(LoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355437"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 234 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LoadMips(const FContext & Context)
```

AST · строки 234–244

```
236 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncReallocate::LoadMips"), STAT_Texture2DStreamIn_DerivedData_AsyncReallocate_LoadMips, STATGROUP_StreamingDetails)
238 Вызывает check(Context.CurrentThread == TT_Async)
240 Вызывает DoBeginIoRequests(Context)
241 Вызывает DoEndIoRequests(Context)
243 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355438"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 246 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Finalize(const FContext & Context)
```

AST · строки 246–256

```
248 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncReallocate::Finalize"), STAT_Texture2DStreamIn_DerivedData_AsyncReallocate_Finalize, STATGROUP_StreamingDetails)
250 Вызывает check(Context.CurrentThread == TT_Render)
252 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
254 Вызывает DoUnlockNewMips(RHICmdList, Context)
255 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355439"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 258 · function

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Cancel(const FContext & Context)
```

AST · строки 258–271

```
260 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_AsyncReallocate::Cancel"), STAT_Texture2DStreamIn_DerivedData_AsyncReallocate_Cancel, STATGROUP_StreamingDetails)
262 Вызывает check(Context.CurrentThread == TT_Render)
264 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
266 Вызывает DoCancelIoRequests()
267 Вызывает DoEndIoRequests(Context)
269 Вызывает DoUnlockNewMips(RHICmdList, Context)
270 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355440"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::FTexture2DStreamIn_DerivedData_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 275 · function

```
UE::FTexture2DStreamIn_DerivedData_Virtual::FTexture2DStreamIn_DerivedData_Virtual(UTexture2D * InTexture,bool bInHighPriority)
```

AST · строки 275–279

```
276 Инициализирует — : FTexture2DStreamIn_DerivedData(InTexture, bInHighPriority)
278 Вызывает PushTask(FContext(InTexture, TT_None), TT_Render, SRA_UPDATE_CALLBACK(LockMips), TT_None, nullptr)
```

<a id="sym-1355441"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 281 · function

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::LockMips(const FContext & Context)
```

AST · строки 281–292

```
283 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_Virtual::LockMips"), STAT_Texture2DStreamIn_DerivedData_Virtual_LockMips, STATGROUP_StreamingDetails)
284 Вызывает check(Context.CurrentThread == TT_Render)
286 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
288 Вызывает DoConvertToVirtualWithNewMips(RHICmdList, Context)
289 Вызывает DoLockNewMips(RHICmdList, Context)
291 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(LoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355442"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 294 · function

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::LoadMips(const FContext & Context)
```

AST · строки 294–302

```
296 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_Virtual::LoadMips"), STAT_Texture2DStreamIn_DerivedData_Virtual_LoadMips, STATGROUP_StreamingDetails)
297 Вызывает check(Context.CurrentThread == TT_Async)
299 Вызывает DoBeginIoRequests(Context)
301 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(PostLoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355443"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::PostLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 304 · function

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::PostLoadMips(const FContext & Context)
```

AST · строки 304–312

```
306 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_Virtual::PostLoadMips"), STAT_Texture2DStreamIn_DerivedData_Virtual_LoadMips, STATGROUP_StreamingDetails)
307 Вызывает check(Context.CurrentThread == TT_Async)
309 Вызывает DoEndIoRequests(Context)
311 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355444"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 315 · function

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::Finalize(const FContext & Context)
```

AST · строки 315–328

```
317 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_Virtual::Finalize"), STAT_Texture2DStreamIn_DerivedData_Virtual_Finalize, STATGROUP_StreamingDetails)
318 Вызывает check(Context.CurrentThread == TT_Render)
320 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
322 Вызывает DoUnlockNewMips(RHICmdList, Context)
323 Если (IntermediateTextureRHI)
325   Вызывает RHICmdList.VirtualTextureSetFirstMipVisible(IntermediateTextureRHI, PendingFirstLODIdx)
327 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355445"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.cpp, строка 330 · function

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::Cancel(const FContext & Context)
```

AST · строки 330–346

```
332 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_DerivedData_Virtual::Cancel"), STAT_Texture2DStreamIn_DerivedData_Virtual_Cancel, STATGROUP_StreamingDetails)
333 Вызывает check(Context.CurrentThread == TT_Render)
335 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
337 Вызывает DoCancelIoRequests()
338 Вызывает DoEndIoRequests(Context)
340 Вызывает DoUnlockNewMips(RHICmdList, Context)
341 Если (IntermediateTextureRHI)
343   Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, CurrentFirstLODIdx)
345 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355446"></a>

## UE::FTexture2DStreamIn_DerivedData::FTexture2DStreamIn_DerivedData

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 15 · prototype

```
UE::FTexture2DStreamIn_DerivedData::FTexture2DStreamIn_DerivedData(UTexture2D * Texture,bool bHighPriority)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355420)

<a id="sym-1355447"></a>

## UE::FTexture2DStreamIn_DerivedData::DoBeginIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 18 · prototype

```
void UE::FTexture2DStreamIn_DerivedData::DoBeginIoRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355421)

Комментарий исходника

```
Begin the async requests to load the pending mips.
```

<a id="sym-1355448"></a>

## UE::FTexture2DStreamIn_DerivedData::DoPollIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 21 · prototype

```
bool UE::FTexture2DStreamIn_DerivedData::DoPollIoRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355423)

Комментарий исходника

```
Poll the async requests and return true if they are complete.
```

<a id="sym-1355449"></a>

## UE::FTexture2DStreamIn_DerivedData::DoEndIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 24 · prototype

```
void UE::FTexture2DStreamIn_DerivedData::DoEndIoRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355424)

Комментарий исходника

```
Wait until the async requests are complete and clean them up.
```

<a id="sym-1355450"></a>

## UE::FTexture2DStreamIn_DerivedData::DoCancelIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 27 · prototype

```
void UE::FTexture2DStreamIn_DerivedData::DoCancelIoRequests()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355425)

Комментарий исходника

```
Cancel any active async requests. Does not wait!
```

<a id="sym-1355451"></a>

## UE::FTexture2DStreamIn_DerivedData::Abort

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 30 · prototype

```
void UE::FTexture2DStreamIn_DerivedData::Abort()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355426)

Комментарий исходника

```
Cancel any active async requests. Does not wait!
```

<a id="sym-1355452"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::FTexture2DStreamIn_DerivedData_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 41 · prototype

```
UE::FTexture2DStreamIn_DerivedData_AsyncCreate::FTexture2DStreamIn_DerivedData_AsyncCreate(UTexture2D * Texture,bool bHighPriority)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355427)

<a id="sym-1355453"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AllocateMipsAndBeginIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 45 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AllocateMipsAndBeginIoRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355428)

Комментарий исходника

```
Allocate mips and begin the I/O request for each mip. (AsyncThread)
```

<a id="sym-1355454"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::PollIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 47 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::PollIoRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355429)

Комментарий исходника

```
Poll the I/O requests. (AsyncThread)
```

<a id="sym-1355455"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::EndIoRequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 49 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::EndIoRequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355430)

Комментарий исходника

```
Wait for the I/O requests to complete and clean them up. (AsyncThread)
```

<a id="sym-1355456"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 51 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::AsyncCreate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355431)

Комментарий исходника

```
Async create an intermediate texture from the loaded mips. (AsyncThread)
```

<a id="sym-1355457"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 53 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355432)

Комментарий исходника

```
Apply the intermediate texture and clean up. (RenderThread)
```

<a id="sym-1355458"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 55 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncCreate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355433)

Комментарий исходника

```
Cancel the update. (RenderThread)
```

<a id="sym-1355459"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::FTexture2DStreamIn_DerivedData_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 61 · prototype

```
UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::FTexture2DStreamIn_DerivedData_AsyncReallocate(UTexture2D * Texture,bool bHighPriority)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355434)

<a id="sym-1355460"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 65 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355435)

Комментарий исходника

```
Create an intermediate bigger copy of the texture. (RenderThread)
```

<a id="sym-1355461"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 67 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LockMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355436)

Комментарий исходника

```
Lock each new mips of the intermediate texture. (RenderThread)
```

<a id="sym-1355462"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 69 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::LoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355437)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355463"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 71 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355438)

Комментарий исходника

```
Unlock the mips, apply the intermediate texture and clean up. (RenderThread)
```

<a id="sym-1355464"></a>

## UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 73 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_AsyncReallocate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355439)

Комментарий исходника

```
Unlock the mips, cancel load requests and clean up. (RenderThread)
```

<a id="sym-1355465"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::FTexture2DStreamIn_DerivedData_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 79 · prototype

```
UE::FTexture2DStreamIn_DerivedData_Virtual::FTexture2DStreamIn_DerivedData_Virtual(UTexture2D * Texture,bool bHighPriority)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355440)

<a id="sym-1355466"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 83 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::LockMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355441)

Комментарий исходника

```
Validate the filename and bulk data, then lock new mips. (RenderThread)
```

<a id="sym-1355467"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 85 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::LoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355442)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355468"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::PostLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 87 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::PostLoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355443)

Комментарий исходника

```
Clear the IO requests and call Finalize. (AsyncThread)
```

<a id="sym-1355469"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 89 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355444)

Комментарий исходника

```
Apply the intermediate texture and cleanup. (RenderThread)
```

<a id="sym-1355470"></a>

## UE::FTexture2DStreamIn_DerivedData_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_DerivedData.h, строка 91 · prototype

```
void UE::FTexture2DStreamIn_DerivedData_Virtual::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355445)

Комментарий исходника

```
Unlock the mips, cancel load requests and clean up. (RenderThread)
```

<a id="sym-1355471"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 19 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(TextureStreaming)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1355472"></a>

## FTexture2DStreamIn_IO::FTexture2DStreamIn_IO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 30 · function

```
FTexture2DStreamIn_IO::FTexture2DStreamIn_IO(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

AST · строки 30–35

```
31 Инициализирует — : FTexture2DStreamIn(InTexture) , bPrioritizedIORequest(InPrioritizedIORequest)
34 Пустое тело функции.
```

<a id="sym-1355473"></a>

## FTexture2DStreamIn_IO::~FTexture2DStreamIn_IO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 37 · function

```
FTexture2DStreamIn_IO::~FTexture2DStreamIn_IO()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1355474"></a>

## ValidateMipBulkDataSize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 41 · function

```
void ValidateMipBulkDataSize(const UTexture2D & Texture,int32 MipSizeX,int32 MipSizeY,int32 MipIndex,int64 ActualMipSize,int64 & BulkDataSize)
```

AST · строки 41–52

```
43 Если (BulkDataSize != ActualMipSize)
45   Ветка препроцессора — #if !UE_BUILD_SHIPPING
46     Вызывает UE_LOGF(LogTexture, Warning, "Mip (%d) %dx%d has an unexpected size %lld, expected size %lld. %ls, Pixel format %ls", MipIndex, MipSizeX, MipSizeY, BulkDataSize, ActualMipSize, *Texture.GetFullName(), GPixelFormats[Texture.GetPixelFormat()].Name)
50   Записывает в BulkDataSize значение FMath::Min(BulkDataSize, ActualMipSize)
```

<a id="sym-1355475"></a>

## FTexture2DStreamIn_IO::SetIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 54 · function

```
void FTexture2DStreamIn_IO::SetIORequests(const FContext & Context)
```

AST · строки 54–152

```
56 Объявляет — int32 InFlightBulkSize = 0;
57 Объявляет — const int32 BatchCount = FMath::Min(CurrentFirstLODIdx - PendingFirstLODIdx, static_cast<int32>(ResourceState.MaxNumLODs));
58 Объявляет — FBulkDataBatchRequest::FBatchBuilder Batch = FBulkDataBatchRequest::NewBatch(BatchCount);
59 Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx && !IsCancelled(); ++MipIndex)
61   Объявляет — const FTexture2DMipMap& MipMap = *Context.MipsView[MipIndex];
62   Вызывает check(MipData[MipIndex].Data != nullptr)
64   Объявляет — int64 BulkDataSize = MipMap.BulkData.GetBulkDataSize();
65   Если (BulkDataSize > 0)
68     Вызывает ValidateMipBulkDataSize(*Context.Texture, MipMap.SizeX, MipMap.SizeY, MipIndex, MipData[MipIndex].Size, BulkDataSize)
73     Объявляет — uint32 DestPitch = MipData[MipIndex].Pitch;
74     Вызывает FTexture2DResource::WarnRequiresTightPackedMip(MipMap.SizeX, MipMap.SizeY, Context.Resource->GetPixelFormat(), DestPitch)
76     Объявляет — EAsyncIOPriorityAndFlags Priority = AIOP_Low;
77     Если (bPrioritizedIORequest)
79       Объявляет — static IConsoleVariable* CVarAsyncLoadingPrecachePriority = IConsoleManager::Get().FindConsoleVariable(TEXT("s.AsyncLoadingPrecachePriority"));
80       Объявляет — const bool bLoadBeforeAsyncPrecache = CVarStreamingLowResHandlingMode.GetValueOnAnyThread() == (int32)FRenderAssetStreamingSettings::LRHM_LoadBeforeAsyncPrecache;
82       Если (CVarAsyncLoadingPrecachePriority && bLoadBeforeAsyncPrecache)
84         Объявляет — const int32 AsyncIOPriority = CVarAsyncLoadingPrecachePriority->GetInt();
86         Записывает в Priority значение (EAsyncIOPriorityAndFlags)FMath::Clamp<int32>(AsyncIOPriority + 1, AIOP_BelowNormal, AIOP_MAX)
88       Иначе
90         Записывает в Priority значение AIOP_BelowNormal
95     Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(*StreamableAsset->GetName())
96     Объявляет — FIoBuffer Dst(FIoBuffer::Wrap, MipData[MipIndex].Data, BulkDataSize);
97     Вызывает Batch.Read(MipMap.BulkData, 0, BulkDataSize, Priority | AIOP_FLAG_DONTCACHE | AIOP_FLAG_HW_TARGET_MEMORY, Dst)
99     Обновляет InFlightBulkSize операцией += с BulkDataSize
101   Иначе
103     Записывает в bFailedOnIOError значение true
104     Вызывает MarkAsCancelled()
105     Выходит из ближайшего цикла или switch — break;
109 Если (bFailedOnIOError || Batch.IsEmpty())
111   Завершает вызов без значения
114 Вызывает TaskSynchronization.Increment()
116 Вызывает Batch.Issue([this, InFlightBulkSize](FBulkDataBatchRequest::EStatus Status) { #if !UE_BUILD_SHIPPING // This is separate from FRenderAssetStreamingSettings::ExtraIOLatency to make it easier to test abandons. // FRenderAssetStreamingSettings::ExtraIOLatency is applied to many parts of the asset update that can in turn stall GC. // Stalled GCs would not trigger the call to CanAbandon, testing which is the purpose of this CVar. if (GTextureStreamInAbandonCallbackIOLatency > 0) { FPlatformProcess::Sleep(GTextureStreamInAbandonCallbackIOLatency * .001f); // Slow down the streaming. } #endif // !UE_BUILD_SHIPPING TaskSynchronization.Decrement(); if (Status != FBulkDataBatchRequest::EStatus::Ok && !bIsCancelled) { // If IO requests was cancelled but the streaming request wasn't, this is an IO error. bFailedOnIOError = true; MarkAsCancelled(); } #if !UE_BUILD_SHIPPING // On some platforms the IO is too fast to test cancelation requests timing issues. if (FRenderAssetStreamingSettings::ExtraIOLatency > 0 && TaskSynchronization.GetValue() == 0) { FPlatformProcess::Sleep(FRenderAssetStreamingSettings::ExtraIOLatency * .001f); // Slow down the streaming. } #endif if (bIsCancelled) { CSV_CUSTOM_STAT(TextureStreaming, CancelledMipsInMB, float(InFlightBulkSize) / (1024.0f * 1024.0f), ECsvCustomStatOp::Accumulate); } // The tick here is intended to schedule the success or cancel callback. // Using TT_None ensure gets which could create a dead lock. Tick(FTexture2DUpdate::TT_None); }, BatchRequest)
```

<a id="sym-1355476"></a>

## FTexture2DStreamIn_IO::SetIORequests::__anon4a38a0320102

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 117 · function

```
FTexture2DStreamIn_IO::SetIORequests::__anon4a38a0320102(FBulkDataBatchRequest::EStatus Status)
```

Лямбда AST · строки 117–150

```
116 Захват лямбды — [this, InFlightBulkSize]
118 Ветка препроцессора — #if !UE_BUILD_SHIPPING
122   Если (GTextureStreamInAbandonCallbackIOLatency > 0)
124     Вызывает FPlatformProcess::Sleep(GTextureStreamInAbandonCallbackIOLatency * .001f)
128 Вызывает TaskSynchronization.Decrement()
130 Если (Status != FBulkDataBatchRequest::EStatus::Ok && !bIsCancelled)
133   Записывает в bFailedOnIOError значение true
134   Вызывает MarkAsCancelled()
136 Ветка препроцессора — #if !UE_BUILD_SHIPPING
138   Если (FRenderAssetStreamingSettings::ExtraIOLatency > 0 && TaskSynchronization.GetValue() == 0)
140     Вызывает FPlatformProcess::Sleep(FRenderAssetStreamingSettings::ExtraIOLatency * .001f)
143 Если (bIsCancelled)
145   Вызывает CSV_CUSTOM_STAT(TextureStreaming, CancelledMipsInMB, float(InFlightBulkSize) / (1024.0f * 1024.0f), ECsvCustomStatOp::Accumulate)
149 Вызывает Tick(FTexture2DUpdate::TT_None)
```

<a id="sym-1355477"></a>

## FTexture2DStreamIn_IO::CancelIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 154 · function

```
void FTexture2DStreamIn_IO::CancelIORequests()
```

AST · строки 154–160

```
156 Если (BatchRequest.IsPending())
158   Вызывает BatchRequest.Cancel()
```

<a id="sym-1355478"></a>

## FTexture2DStreamIn_IO::ClearIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 162 · function

```
void FTexture2DStreamIn_IO::ClearIORequests(const FContext & Context)
```

Передаёт управление BatchRequest.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает BatchRequest.Reset()
```

<a id="sym-1355479"></a>

## FTexture2DStreamIn_IO::ReportIOError

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 167 · function

```
void FTexture2DStreamIn_IO::ReportIOError(const FContext & Context)
```

AST · строки 167–180

```
170 Если (bFailedOnIOError && Context.Texture)
172   Объявляет — IRenderAssetStreamingManager& StreamingManager = IStreamingManager::Get().GetTextureStreamingManager();
174   Цикл — for (int32 MipIndex = 0; MipIndex < CurrentFirstLODIdx; ++MipIndex)
176     Вызывает StreamingManager.MarkMountedStateDirty(Context.Texture->GetMipIoFilenameHash(ResourceState.AssetLODBias + MipIndex))
178   Вызывает UE_LOGF(LogContentStreaming, Warning, "[%ls] Texture stream in request failed due to IO error (Mip %d-%d).", *Context.Texture->GetName(), ResourceState.AssetLODBias + PendingFirstLODIdx, ResourceState.AssetLODBias + CurrentFirstLODIdx - 1)
```

<a id="sym-1355480"></a>

## FTexture2DStreamIn_IO::Abort

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 182 · function

```
void FTexture2DStreamIn_IO::Abort()
```

AST · строки 182–195

```
184 Если (!IsCancelled() && !IsCompleted())
186   Вызывает FTexture2DStreamIn::Abort()
188   Если (BatchRequest.IsPending())
192     Вызывает (new FAsyncCancelIORequestsTask(this))->StartBackgroundTask()
```

<a id="sym-1355481"></a>

## FTexture2DStreamIn_IO::CanAbandon

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 197 · function

```
bool FTexture2DStreamIn_IO::CanAbandon() const
```

AST · строки 197–203

```
199 Вызывает check(GEnableAssetUpdateAbandons)
201 Возвращает (FTexture2DStreamIn::CanAbandon()) || (!IsCompleted() && IsCancelled() && BatchRequest.IsPending() && TaskSynchronization.GetValue() > 0)
```

<a id="sym-1355482"></a>

## FTexture2DStreamIn_IO::FCancelIORequestsTask::DoWork

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.cpp, строка 205 · function

```
void FTexture2DStreamIn_IO::FCancelIORequestsTask::DoWork()
```

Границы Ctags · строки 205–213

```
207 Вызывает check(PendingUpdate)
210 Объявляет — const ETaskState PreviousTaskState = PendingUpdate->DoLock();
211 Вызывает PendingUpdate->CancelIORequests()
212 Вызывает PendingUpdate->DoUnlock(PreviousTaskState)
```

<a id="sym-1355483"></a>

## FTexture2DStreamIn_IO::FTexture2DStreamIn_IO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 19 · prototype

```
FTexture2DStreamIn_IO::FTexture2DStreamIn_IO(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355472)

<a id="sym-1355484"></a>

## FTexture2DStreamIn_IO::~FTexture2DStreamIn_IO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 20 · prototype

```
FTexture2DStreamIn_IO::~FTexture2DStreamIn_IO()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355473)

<a id="sym-1355485"></a>

## FTexture2DStreamIn_IO::SetIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 29 · prototype

```
void FTexture2DStreamIn_IO::SetIORequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355475)

Комментарий исходника

```
Set the IO requests for streaming the mips.
```

<a id="sym-1355486"></a>

## FTexture2DStreamIn_IO::ClearIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 31 · prototype

```
void FTexture2DStreamIn_IO::ClearIORequests(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355478)

Комментарий исходника

```
Cancel / destroy each requests created in SetIORequests()
```

<a id="sym-1355487"></a>

## FTexture2DStreamIn_IO::ReportIOError

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 33 · prototype

```
void FTexture2DStreamIn_IO::ReportIOError(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355479)

Комментарий исходника

```
Report IO errors if any.
```

<a id="sym-1355488"></a>

## FTexture2DStreamIn_IO::SetAsyncFileCallback

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 35 · function

```
void FTexture2DStreamIn_IO::SetAsyncFileCallback()
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1355489"></a>

## FTexture2DStreamIn_IO::CancelIORequests

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 37 · prototype

```
void FTexture2DStreamIn_IO::CancelIORequests()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355477)

Комментарий исходника

```
Cancel all IO requests.
```

<a id="sym-1355490"></a>

## FTexture2DStreamIn_IO::Abort

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 40 · prototype

```
void FTexture2DStreamIn_IO::Abort()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355480)

Комментарий исходника

```
Start an async task to cancel pending IO requests.
```

<a id="sym-1355491"></a>

## FTexture2DStreamIn_IO::CanAbandon

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 42 · prototype

```
bool FTexture2DStreamIn_IO::CanAbandon() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355481)

<a id="sym-1355492"></a>

## FTexture2DStreamIn_IO::FCancelIORequestsTask::FCancelIORequestsTask

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 49 · function

```
FTexture2DStreamIn_IO::FCancelIORequestsTask::FCancelIORequestsTask(FTexture2DStreamIn_IO * InPendingUpdate)
```

AST · строки 49–49

```
49 Инициализирует — : PendingUpdate(InPendingUpdate)
49 Пустое тело функции.
```

<a id="sym-1355493"></a>

## FTexture2DStreamIn_IO::FCancelIORequestsTask::DoWork

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 50 · prototype

```
void FTexture2DStreamIn_IO::FCancelIORequestsTask::DoWork()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355482)

<a id="sym-1355494"></a>

## FTexture2DStreamIn_IO::FCancelIORequestsTask::GetStatId

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO.h, строка 51 · function

```
TStatId FTexture2DStreamIn_IO::FCancelIORequestsTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCancelIORequestsTask_Texture, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCancelIORequestsTask_Texture, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1355495"></a>

## FTexture2DStreamIn_IO_AsyncCreate::FTexture2DStreamIn_IO_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.cpp, строка 11 · function

```
FTexture2DStreamIn_IO_AsyncCreate::FTexture2DStreamIn_IO_AsyncCreate(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

AST · строки 11–15

```
12 Инициализирует — : FTexture2DStreamIn_IO(InTexture, InPrioritizedIORequest)
14 Вызывает PushTask(FContext(InTexture, TT_None), TT_Async, SRA_UPDATE_CALLBACK(AllocateAndLoadMips), TT_None, nullptr)
```

<a id="sym-1355496"></a>

## FTexture2DStreamIn_IO_AsyncCreate::AllocateAndLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.cpp, строка 21 · function

```
void FTexture2DStreamIn_IO_AsyncCreate::AllocateAndLoadMips(const FContext & Context)
```

AST · строки 21–30

```
23 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncCreate::AllocateAndLoadMips"), STAT_Texture2DStreamInIOAsyncCreate_AllocateAndLoadMips, STATGROUP_StreamingDetails)
24 Вызывает check(Context.CurrentThread == TT_Async)
26 Вызывает DoAllocateNewMips(Context)
27 Вызывает SetIORequests(Context)
29 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(AsyncCreate), TT_Async, SRA_UPDATE_CALLBACK(CancelIO))
```

<a id="sym-1355497"></a>

## FTexture2DStreamIn_IO_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.cpp, строка 33 · function

```
void FTexture2DStreamIn_IO_AsyncCreate::AsyncCreate(const FContext & Context)
```

AST · строки 33–43

```
35 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncCreate::AsyncCreate"), STAT_Texture2DStreamInIOAsyncCreate_AsyncCreate, STATGROUP_StreamingDetails)
36 Вызывает check(Context.CurrentThread == TT_Async)
38 Вызывает DoAsyncCreateWithNewMips(Context)
39 Вызывает DoFreeNewMips(Context)
40 Вызывает ClearIORequests(Context)
42 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355498"></a>

## FTexture2DStreamIn_IO_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.cpp, строка 45 · function

```
void FTexture2DStreamIn_IO_AsyncCreate::Finalize(const FContext & Context)
```

AST · строки 45–54

```
47 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncCreate::Finalize"), STAT_Texture2DStreamInIOAsyncCreate_Finalize, STATGROUP_StreamingDetails)
48 Вызывает check(Context.CurrentThread == TT_Render)
50 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
52 Вызывает DoCopySharedMips(RHICmdList, Context)
53 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355499"></a>

## FTexture2DStreamIn_IO_AsyncCreate::CancelIO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.cpp, строка 60 · function

```
void FTexture2DStreamIn_IO_AsyncCreate::CancelIO(const FContext & Context)
```

AST · строки 60–68

```
62 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncCreate::CancelIO"), STAT_Texture2DStreamInIOAsyncCreate_CancelIO, STATGROUP_StreamingDetails)
63 Вызывает check(Context.CurrentThread == TT_Async)
65 Вызывает ClearIORequests(Context)
67 Вызывает PushTask(Context, TT_None, nullptr, TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355500"></a>

## FTexture2DStreamIn_IO_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.cpp, строка 71 · function

```
void FTexture2DStreamIn_IO_AsyncCreate::Cancel(const FContext & Context)
```

AST · строки 71–81

```
73 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncCreate::Cancel"), STAT_Texture2DStreamInIOAsyncCreate_Cancel, STATGROUP_StreamingDetails)
74 Вызывает check(Context.CurrentThread == TT_Render)
76 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
78 Вызывает DoFreeNewMips(Context)
79 Вызывает DoFinishUpdate(RHICmdList, Context)
80 Вызывает ReportIOError(Context)
```

<a id="sym-1355501"></a>

## FTexture2DStreamIn_IO_AsyncCreate::FTexture2DStreamIn_IO_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.h, строка 16 · prototype

```
FTexture2DStreamIn_IO_AsyncCreate::FTexture2DStreamIn_IO_AsyncCreate(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355495)

<a id="sym-1355502"></a>

## FTexture2DStreamIn_IO_AsyncCreate::AllocateAndLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.h, строка 26 · prototype

```
void FTexture2DStreamIn_IO_AsyncCreate::AllocateAndLoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355496)

Комментарий исходника

```
Allocate the MipData (AsyncThread)
```

<a id="sym-1355503"></a>

## FTexture2DStreamIn_IO_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.h, строка 28 · prototype

```
void FTexture2DStreamIn_IO_AsyncCreate::AsyncCreate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355497)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355504"></a>

## FTexture2DStreamIn_IO_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.h, строка 30 · prototype

```
void FTexture2DStreamIn_IO_AsyncCreate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355498)

Комментарий исходника

```
Apply the intermediate texture and cleanup. (RenderThread)
```

<a id="sym-1355505"></a>

## FTexture2DStreamIn_IO_AsyncCreate::CancelIO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.h, строка 37 · prototype

```
void FTexture2DStreamIn_IO_AsyncCreate::CancelIO(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355499)

Комментарий исходника

```
Cancel pending IO then cancel (Async)
```

<a id="sym-1355506"></a>

## FTexture2DStreamIn_IO_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncCreate.h, строка 39 · prototype

```
void FTexture2DStreamIn_IO_AsyncCreate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355500)

Комментарий исходника

```
Cancel the update. (RenderThread)
```

<a id="sym-1355507"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::FTexture2DStreamIn_IO_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 11 · function

```
FTexture2DStreamIn_IO_AsyncReallocate::FTexture2DStreamIn_IO_AsyncReallocate(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

AST · строки 11–15

```
12 Инициализирует — : FTexture2DStreamIn_IO(InTexture, InPrioritizedIORequest)
14 Вызывает PushTask(FContext(InTexture, TT_None), TT_Render, SRA_UPDATE_CALLBACK(AsyncReallocate), TT_None, nullptr)
```

<a id="sym-1355508"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 21 · function

```
void FTexture2DStreamIn_IO_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

AST · строки 21–31

```
23 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncReallocate::AsyncReallocate"), STAT_Texture2DStreamInIOAsyncReallocate_AsyncReallocate, STATGROUP_StreamingDetails)
24 Вызывает check(Context.CurrentThread == TT_Render)
26 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
28 Вызывает DoAsyncReallocate(RHICmdList, Context)
30 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(LockMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355509"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 33 · function

```
void FTexture2DStreamIn_IO_AsyncReallocate::LockMips(const FContext & Context)
```

AST · строки 33–43

```
35 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncReallocate::LockMips"), STAT_Texture2DStreamInIOAsyncReallocate_LockMips, STATGROUP_StreamingDetails)
36 Вызывает check(Context.CurrentThread == TT_Render)
38 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
40 Вызывает DoLockNewMips(RHICmdList, Context)
42 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(LoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355510"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 45 · function

```
void FTexture2DStreamIn_IO_AsyncReallocate::LoadMips(const FContext & Context)
```

AST · строки 45–53

```
47 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncReallocate::LoadMips"), STAT_Texture2DStreamInIOAsyncReallocate_LoadMips, STATGROUP_StreamingDetails)
48 Вызывает check(Context.CurrentThread == TT_Async)
50 Вызывает SetIORequests(Context)
52 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Async, SRA_UPDATE_CALLBACK(CancelIO))
```

<a id="sym-1355511"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 55 · function

```
void FTexture2DStreamIn_IO_AsyncReallocate::Finalize(const FContext & Context)
```

AST · строки 55–65

```
57 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncReallocate::Finalize"), STAT_Texture2DStreamInIOAsyncReallocate_Finalize, STATGROUP_StreamingDetails)
58 Вызывает check(Context.CurrentThread == TT_Render)
60 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
62 Вызывает ClearIORequests(Context)
63 Вызывает DoUnlockNewMips(RHICmdList, Context)
64 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355512"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::CancelIO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 71 · function

```
void FTexture2DStreamIn_IO_AsyncReallocate::CancelIO(const FContext & Context)
```

AST · строки 71–79

```
73 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncReallocate::CancelIO"), STAT_Texture2DStreamInIOAsyncReallocate_CancelIO, STATGROUP_StreamingDetails)
74 Вызывает check(Context.CurrentThread == TT_Async)
76 Вызывает ClearIORequests(Context)
78 Вызывает PushTask(Context, TT_None, nullptr, TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355513"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.cpp, строка 81 · function

```
void FTexture2DStreamIn_IO_AsyncReallocate::Cancel(const FContext & Context)
```

AST · строки 81–91

```
83 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_AsyncReallocate::Cancel"), STAT_Texture2DStreamInIOAsyncReallocate_Cancel, STATGROUP_StreamingDetails)
84 Вызывает check(Context.CurrentThread == TT_Render)
86 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
88 Вызывает DoUnlockNewMips(RHICmdList, Context)
89 Вызывает DoFinishUpdate(RHICmdList, Context)
90 Вызывает ReportIOError(Context)
```

<a id="sym-1355514"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::FTexture2DStreamIn_IO_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 16 · prototype

```
FTexture2DStreamIn_IO_AsyncReallocate::FTexture2DStreamIn_IO_AsyncReallocate(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355507)

<a id="sym-1355515"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 25 · prototype

```
void FTexture2DStreamIn_IO_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355508)

Комментарий исходника

```
Create an intermediate bigger copy of the texture. (RenderThread)
```

<a id="sym-1355516"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 27 · prototype

```
void FTexture2DStreamIn_IO_AsyncReallocate::LockMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355509)

Комментарий исходника

```
Lock each new mips of the intermediate texture. (RenderThread)
```

<a id="sym-1355517"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 29 · prototype

```
void FTexture2DStreamIn_IO_AsyncReallocate::LoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355510)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355518"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 31 · prototype

```
void FTexture2DStreamIn_IO_AsyncReallocate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355511)

Комментарий исходника

```
Unlock the mips, apply the intermediate texture and cleaup. (RenderThread)
```

<a id="sym-1355519"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::CancelIO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 38 · prototype

```
void FTexture2DStreamIn_IO_AsyncReallocate::CancelIO(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355512)

Комментарий исходника

```
Cancel pending IO then cancel (Async)
```

<a id="sym-1355520"></a>

## FTexture2DStreamIn_IO_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_AsyncReallocate.h, строка 40 · prototype

```
void FTexture2DStreamIn_IO_AsyncReallocate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355513)

Комментарий исходника

```
Unlock the mips, cancel load requests and clean up. (RenderThread)
```

<a id="sym-1355521"></a>

## FTexture2DStreamIn_IO_Virtual::FTexture2DStreamIn_IO_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 11 · function

```
FTexture2DStreamIn_IO_Virtual::FTexture2DStreamIn_IO_Virtual(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

AST · строки 11–15

```
12 Инициализирует — : FTexture2DStreamIn_IO(InTexture, InPrioritizedIORequest)
14 Вызывает PushTask(FContext(InTexture, TT_None), TT_Render, SRA_UPDATE_CALLBACK(LockMips), TT_None, nullptr)
```

<a id="sym-1355522"></a>

## FTexture2DStreamIn_IO_Virtual::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 17 · function

```
void FTexture2DStreamIn_IO_Virtual::LockMips(const FContext & Context)
```

AST · строки 17–28

```
19 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_Virtual::LockMips"), STAT_Texture2DStreamInIOVirtual_LockMips, STATGROUP_StreamingDetails)
20 Вызывает check(Context.CurrentThread == TT_Render)
22 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
24 Вызывает DoConvertToVirtualWithNewMips(RHICmdList, Context)
25 Вызывает DoLockNewMips(RHICmdList, Context)
27 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(LoadMips), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355523"></a>

## FTexture2DStreamIn_IO_Virtual::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 30 · function

```
void FTexture2DStreamIn_IO_Virtual::LoadMips(const FContext & Context)
```

AST · строки 30–38

```
32 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_Virtual::LoadMips"), STAT_Texture2DStreamInIOVirtual_LoadMips, STATGROUP_StreamingDetails)
33 Вызывает check(Context.CurrentThread == TT_Async)
35 Вызывает SetIORequests(Context)
37 Вызывает PushTask(Context, TT_Async, SRA_UPDATE_CALLBACK(PostLoadMips), TT_Async, SRA_UPDATE_CALLBACK(CancelIO))
```

<a id="sym-1355524"></a>

## FTexture2DStreamIn_IO_Virtual::PostLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 40 · function

```
void FTexture2DStreamIn_IO_Virtual::PostLoadMips(const FContext & Context)
```

AST · строки 40–48

```
42 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_Virtual::PostLoadMips"), STAT_Texture2DStreamInIOVirtual_LoadMips, STATGROUP_StreamingDetails)
43 Вызывает check(Context.CurrentThread == TT_Async)
45 Вызывает ClearIORequests(Context)
47 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355525"></a>

## FTexture2DStreamIn_IO_Virtual::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 51 · function

```
void FTexture2DStreamIn_IO_Virtual::Finalize(const FContext & Context)
```

AST · строки 51–64

```
53 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_Virtual::Finalize"), STAT_Texture2DStreamInIOVirtual_Finalize, STATGROUP_StreamingDetails)
54 Вызывает check(Context.CurrentThread == TT_Render)
56 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
58 Вызывает DoUnlockNewMips(RHICmdList, Context)
59 Если (IntermediateTextureRHI)
61   Вызывает RHICmdList.VirtualTextureSetFirstMipVisible(IntermediateTextureRHI, PendingFirstLODIdx)
63 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355526"></a>

## FTexture2DStreamIn_IO_Virtual::CancelIO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 70 · function

```
void FTexture2DStreamIn_IO_Virtual::CancelIO(const FContext & Context)
```

AST · строки 70–78

```
72 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_Virtual::CancelIO"), STAT_Texture2DStreamInIOVirtual_CancelIO, STATGROUP_StreamingDetails)
73 Вызывает check(Context.CurrentThread == TT_Async)
75 Вызывает ClearIORequests(Context)
77 Вызывает PushTask(Context, TT_None, nullptr, TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355527"></a>

## FTexture2DStreamIn_IO_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.cpp, строка 80 · function

```
void FTexture2DStreamIn_IO_Virtual::Cancel(const FContext & Context)
```

AST · строки 80–94

```
82 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamIn_IO_Virtual::Cancel"), STAT_Texture2DStreamInIOVirtual_Cancel, STATGROUP_StreamingDetails)
83 Вызывает check(Context.CurrentThread == TT_Render)
85 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
87 Вызывает DoUnlockNewMips(RHICmdList, Context)
88 Если (IntermediateTextureRHI)
90   Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, CurrentFirstLODIdx)
92 Вызывает DoFinishUpdate(RHICmdList, Context)
93 Вызывает ReportIOError(Context)
```

<a id="sym-1355528"></a>

## FTexture2DStreamIn_IO_Virtual::FTexture2DStreamIn_IO_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 16 · prototype

```
FTexture2DStreamIn_IO_Virtual::FTexture2DStreamIn_IO_Virtual(UTexture2D * InTexture,bool InPrioritizedIORequest)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355521)

<a id="sym-1355529"></a>

## FTexture2DStreamIn_IO_Virtual::LockMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 25 · prototype

```
void FTexture2DStreamIn_IO_Virtual::LockMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355522)

Комментарий исходника

```
Validate the filename and bulk data, then lock new mips. (RenderThread)
```

<a id="sym-1355530"></a>

## FTexture2DStreamIn_IO_Virtual::LoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 27 · prototype

```
void FTexture2DStreamIn_IO_Virtual::LoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355523)

Комментарий исходника

```
Create load requests into each locked mips. (AsyncThread)
```

<a id="sym-1355531"></a>

## FTexture2DStreamIn_IO_Virtual::PostLoadMips

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 29 · prototype

```
void FTexture2DStreamIn_IO_Virtual::PostLoadMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355524)

Комментарий исходника

```
Clear the IO requests and call Finalize. (AsyncThread)
```

<a id="sym-1355532"></a>

## FTexture2DStreamIn_IO_Virtual::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 31 · prototype

```
void FTexture2DStreamIn_IO_Virtual::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355525)

Комментарий исходника

```
Apply the intermediate texture and cleanup. (RenderThread)
```

<a id="sym-1355533"></a>

## FTexture2DStreamIn_IO_Virtual::CancelIO

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 38 · prototype

```
void FTexture2DStreamIn_IO_Virtual::CancelIO(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355526)

Комментарий исходника

```
Cancel pending IO then cancel (Async)
```

<a id="sym-1355534"></a>

## FTexture2DStreamIn_IO_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamIn_IO_Virtual.h, строка 40 · prototype

```
void FTexture2DStreamIn_IO_Virtual::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355527)

Комментарий исходника

```
Unlock the mips, cancel load requests and clean up. (RenderThread)
```

<a id="sym-1355535"></a>

## FTexture2DStreamOut_AsyncCreate::FTexture2DStreamOut_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.cpp, строка 16 · function

```
FTexture2DStreamOut_AsyncCreate::FTexture2DStreamOut_AsyncCreate(UTexture2D * InTexture)
```

AST · строки 16–25

```
17 Инициализирует — : FTexture2DUpdate(InTexture)
19 Если (!ensure(ResourceState.NumRequestedLODs < ResourceState.NumResidentLODs))
21   Записывает в bIsCancelled значение true
24 Вызывает PushTask(FContext(InTexture, TT_None), TT_Async, SRA_UPDATE_CALLBACK(AsyncCreate), TT_None, nullptr)
```

<a id="sym-1355536"></a>

## FTexture2DStreamOut_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.cpp, строка 27 · function

```
void FTexture2DStreamOut_AsyncCreate::AsyncCreate(const FContext & Context)
```

AST · строки 27–64

```
29 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_AsyncReallocate::AsyncReallocate"), STAT_Texture2DStreamOutAsyncCreate_AsyncReallocate, STATGROUP_StreamingDetails)
30 Вызывает check(Context.CurrentThread == TT_Async)
32 Если (!IsCancelled() && Context.Resource && Context.Texture)
34   Объявляет — const FTexture2DMipMap& RequestedMipMap = *Context.MipsView[PendingFirstLODIdx];
36   Вызывает ensure(IntermediateTextureRHI == nullptr)
37   Объявляет — FGraphEventRef CompletionEvent;
38   Записывает в IntermediateTextureRHI значение RHIAsyncCreateTexture2D( RequestedMipMap.SizeX, RequestedMipMap.SizeY, Context.Resource->GetPixelFormat(), ResourceState.NumRequestedLODs, Context.Resource->GetCreationFlags(), ERHIAccess::Unknown, nullptr, 0, *Context.Resource->GetTextureName().ToString(), CompletionEvent)
50   Если (CompletionEvent)
52     Вызывает TaskSynchronization.Increment()
53     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [this]() { TaskSynchronization.Decrement(); }, TStatId{}, CompletionEvent)
63 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355537"></a>

## FTexture2DStreamOut_AsyncCreate::AsyncCreate::__anon4789e1ad0102

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.cpp, строка 55 · function

```
FTexture2DStreamOut_AsyncCreate::AsyncCreate::__anon4789e1ad0102()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает TaskSynchronization.Decrement()
```

<a id="sym-1355538"></a>

## FTexture2DStreamOut_AsyncCreate::AsyncCreate::__anon4789e1ad0202

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.cpp, строка 58 · function

```
FTexture2DStreamOut_AsyncCreate::AsyncCreate::__anon4789e1ad0202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1355538)

<a id="sym-1355539"></a>

## FTexture2DStreamOut_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.cpp, строка 66 · function

```
void FTexture2DStreamOut_AsyncCreate::Finalize(const FContext & Context)
```

AST · строки 66–82

```
68 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_AsyncReallocate::Finalize"), STAT_Texture2DStreamOutAsyncCreate_Finalize, STATGROUP_StreamingDetails)
69 Вызывает check(Context.CurrentThread == TT_Render)
71 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
73 Если (!IsCancelled() && IntermediateTextureRHI && Context.Resource)
75   Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState( RHICmdList, Context.Resource->GetTexture2DRHI(), IntermediateTextureRHI)
81 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355540"></a>

## FTexture2DStreamOut_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.cpp, строка 89 · function

```
void FTexture2DStreamOut_AsyncCreate::Cancel(const FContext & Context)
```

AST · строки 89–97

```
91 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_AsyncCreate::Cancel"), STAT_Texture2DStreamOutAsyncCreate_Cancel, STATGROUP_StreamingDetails)
92 Вызывает check(Context.CurrentThread == TT_Render)
94 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
96 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355541"></a>

## FTexture2DStreamOut_AsyncCreate::FTexture2DStreamOut_AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.h, строка 16 · prototype

```
FTexture2DStreamOut_AsyncCreate::FTexture2DStreamOut_AsyncCreate(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355535)

<a id="sym-1355542"></a>

## FTexture2DStreamOut_AsyncCreate::AsyncCreate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.h, строка 25 · prototype

```
void FTexture2DStreamOut_AsyncCreate::AsyncCreate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355536)

Комментарий исходника

```
Create the new texture on the async thread. (AsyncThread)
```

<a id="sym-1355543"></a>

## FTexture2DStreamOut_AsyncCreate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.h, строка 27 · prototype

```
void FTexture2DStreamOut_AsyncCreate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355539)

Комментарий исходника

```
Apply the intermediate texture and cleanup. (RenderThread)
```

<a id="sym-1355544"></a>

## FTexture2DStreamOut_AsyncCreate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncCreate.h, строка 34 · prototype

```
void FTexture2DStreamOut_AsyncCreate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355540)

Комментарий исходника

```
Cancel the update. (RenderThread)
```

<a id="sym-1355545"></a>

## FTexture2DStreamOut_AsyncReallocate::FTexture2DStreamOut_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.cpp, строка 14 · function

```
FTexture2DStreamOut_AsyncReallocate::FTexture2DStreamOut_AsyncReallocate(UTexture2D * InTexture)
```

AST · строки 14–23

```
15 Инициализирует — : FTexture2DUpdate(InTexture)
17 Если (!ensure(ResourceState.NumRequestedLODs < ResourceState.NumResidentLODs))
19   Записывает в bIsCancelled значение true
22 Вызывает PushTask(FContext(InTexture, TT_None), TT_Render, SRA_UPDATE_CALLBACK(AsyncReallocate), TT_None, nullptr)
```

<a id="sym-1355546"></a>

## FTexture2DStreamOut_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.cpp, строка 25 · function

```
void FTexture2DStreamOut_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

AST · строки 25–35

```
27 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_AsyncReallocate::AsyncReallocate"), STAT_Texture2DStreamOutAsyncReallocate_AsyncReallocate, STATGROUP_StreamingDetails)
28 Вызывает check(Context.CurrentThread == TT_Render)
30 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
32 Вызывает DoAsyncReallocate(RHICmdList, Context)
34 Вызывает PushTask(Context, TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_Render, SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355547"></a>

## FTexture2DStreamOut_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.cpp, строка 37 · function

```
void FTexture2DStreamOut_AsyncReallocate::Finalize(const FContext & Context)
```

AST · строки 37–45

```
39 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_AsyncReallocate::Finalize"), STAT_Texture2DStreamOutAsyncReallocate_Finalize, STATGROUP_StreamingDetails)
40 Вызывает check(Context.CurrentThread == TT_Render)
42 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
44 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355548"></a>

## FTexture2DStreamOut_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.cpp, строка 52 · function

```
void FTexture2DStreamOut_AsyncReallocate::Cancel(const FContext & Context)
```

AST · строки 52–60

```
54 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_AsyncReallocate::Cancel"), STAT_Texture2DStreamOutAsyncReallocate_Cancel, STATGROUP_StreamingDetails)
55 Вызывает check(Context.CurrentThread == TT_Render)
57 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
59 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355549"></a>

## FTexture2DStreamOut_AsyncReallocate::FTexture2DStreamOut_AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.h, строка 16 · prototype

```
FTexture2DStreamOut_AsyncReallocate::FTexture2DStreamOut_AsyncReallocate(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355545)

<a id="sym-1355550"></a>

## FTexture2DStreamOut_AsyncReallocate::AsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.h, строка 25 · prototype

```
void FTexture2DStreamOut_AsyncReallocate::AsyncReallocate(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355546)

Комментарий исходника

```
Create an intermediate smaller copy of the texture. (RenderThread)
```

<a id="sym-1355551"></a>

## FTexture2DStreamOut_AsyncReallocate::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.h, строка 27 · prototype

```
void FTexture2DStreamOut_AsyncReallocate::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355547)

Комментарий исходника

```
Apply the intermediate texture and cleanup. (RenderThread)
```

<a id="sym-1355552"></a>

## FTexture2DStreamOut_AsyncReallocate::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_AsyncReallocate.h, строка 34 · prototype

```
void FTexture2DStreamOut_AsyncReallocate::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355548)

Комментарий исходника

```
Cancel the update. (RenderThread)
```

<a id="sym-1355553"></a>

## FTexture2DStreamOut_Virtual::FTexture2DStreamOut_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_Virtual.cpp, строка 11 · function

```
FTexture2DStreamOut_Virtual::FTexture2DStreamOut_Virtual(UTexture2D * InTexture)
```

AST · строки 11–20

```
12 Инициализирует — : FTexture2DUpdate(InTexture)
14 Если (!ensure(ResourceState.NumRequestedLODs <ResourceState.NumResidentLODs))
16   Записывает в bIsCancelled значение true
19 Вызывает PushTask(FContext(InTexture, TT_None), TT_Render, SRA_UPDATE_CALLBACK(Finalize), TT_None, nullptr)
```

<a id="sym-1355554"></a>

## FTexture2DStreamOut_Virtual::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_Virtual.cpp, строка 26 · function

```
void FTexture2DStreamOut_Virtual::Finalize(const FContext & Context)
```

AST · строки 26–47

```
28 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_Virtual::Finalize"), STAT_Texture2DStreamOutVirtual_Finalize, STATGROUP_StreamingDetails)
29 Вызывает check(Context.CurrentThread == TT_Render)
31 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
33 Объявляет — static TConsoleVariableData<int32>* CVarReducedMode = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.PRT.ReducedMemory"));
34 Вызывает check(CVarReducedMode)
36 Если (!CVarReducedMode->GetValueOnRenderThread() || ResourceState.NumRequestedLODs > ResourceState.NumNonStreamingLODs)
38   Записывает в IntermediateTextureRHI значение Context.Resource->GetTexture2DRHI()
39   Вызывает RHICmdList.VirtualTextureSetFirstMipVisible(IntermediateTextureRHI, PendingFirstLODIdx)
40   Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, PendingFirstLODIdx)
42 Иначе
44   Вызывает DoConvertToNonVirtual(RHICmdList, Context)
46 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355555"></a>

## FTexture2DStreamOut_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_Virtual.cpp, строка 53 · function

```
void FTexture2DStreamOut_Virtual::Cancel(const FContext & Context)
```

AST · строки 53–61

```
55 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTexture2DStreamOut_Virtual::Cancel"), STAT_Texture2DStreamOutVirtual_Cancel, STATGROUP_StreamingDetails)
56 Вызывает check(Context.CurrentThread == TT_Render)
58 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
60 Вызывает DoFinishUpdate(RHICmdList, Context)
```

<a id="sym-1355556"></a>

## FTexture2DStreamOut_Virtual::FTexture2DStreamOut_Virtual

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_Virtual.h, строка 16 · prototype

```
FTexture2DStreamOut_Virtual::FTexture2DStreamOut_Virtual(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355553)

<a id="sym-1355557"></a>

## FTexture2DStreamOut_Virtual::Finalize

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_Virtual.h, строка 25 · prototype

```
void FTexture2DStreamOut_Virtual::Finalize(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355554)

Комментарий исходника

```
Reduce visible and resident mips and cleanup. (RenderThread)
```

<a id="sym-1355558"></a>

## FTexture2DStreamOut_Virtual::Cancel

Source/Runtime/Engine/Private/Streaming/Texture2DStreamOut_Virtual.h, строка 32 · prototype

```
void FTexture2DStreamOut_Virtual::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355555)

Комментарий исходника

```
Cancel the update. (RenderThread)
```

<a id="sym-1355559"></a>

## FTexture2DUpdateContext::FTexture2DUpdateContext

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 20 · function

```
FTexture2DUpdateContext::FTexture2DUpdateContext(const UTexture2D * InTexture,EThreadType InCurrentThread)
```

AST · строки 20–33

```
21 Инициализирует — : Texture(InTexture) , CurrentThread(InCurrentThread)
24 Если (InTexture)
26   Вызывает checkSlow(InCurrentThread != FTexture2DUpdate::TT_Render || IsInRenderingThread())
27   Записывает в Resource значение Texture->GetResource() ? const_cast<UTexture2D*>(Texture)->GetResource()->GetTexture2DResource() : nullptr
28   Если (Resource)
30     Записывает в MipsView значение Resource->GetPlatformMipsView()
```

<a id="sym-1355560"></a>

## FTexture2DUpdateContext::FTexture2DUpdateContext

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 35 · function

```
FTexture2DUpdateContext::FTexture2DUpdateContext(const UStreamableRenderAsset * InTexture,EThreadType InCurrentThread)
```

AST · строки 35–37

```
36 Инициализирует — : FTexture2DUpdateContext(Cast<UTexture2D>(InTexture), InCurrentThread)
37 Пустое тело функции.
```

<a id="sym-1355561"></a>

## FTexture2DUpdate::FTexture2DUpdate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 39 · function

```
FTexture2DUpdate::FTexture2DUpdate(UTexture2D * InTexture)
```

AST · строки 39–48

```
40 Инициализирует — : TRenderAssetUpdate<FTexture2DUpdateContext>(InTexture)
42 Если (!InTexture || !InTexture->GetResource())
44   Записывает в bIsCancelled значение true
47 Вызывает STAT(FPlatformAtomics::InterlockedIncrement(&GPending2DUpdateCount))
```

<a id="sym-1355562"></a>

## FTexture2DUpdate::~FTexture2DUpdate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 50 · function

```
FTexture2DUpdate::~FTexture2DUpdate()
```

AST · строки 50–55

```
52 Вызывает ensure(!IntermediateTextureRHI)
54 Вызывает STAT(FPlatformAtomics::InterlockedDecrement(&GPending2DUpdateCount))
```

<a id="sym-1355563"></a>

## FTexture2DUpdate::DoAsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 62 · function

```
void FTexture2DUpdate::DoAsyncReallocate(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 62–81

```
64 Вызывает check(Context.CurrentThread == TT_Render)
66 Если (!IsCancelled() && Context.Texture && Context.Resource)
68   Объявляет — const FTexture2DMipMap& RequestedMipMap = *Context.MipsView[PendingFirstLODIdx];
70   Вызывает TaskSynchronization.Set(1)
72   Вызывает ensure(!IntermediateTextureRHI)
74   Записывает в IntermediateTextureRHI значение RHICmdList.AsyncReallocateTexture2D( Context.Resource->GetTexture2DRHI(), ResourceState.NumRequestedLODs, RequestedMipMap.SizeX, RequestedMipMap.SizeY, &TaskSynchronization)
```

<a id="sym-1355564"></a>

## FTexture2DUpdate::DoConvertToVirtualWithNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 85 · function

```
void FTexture2DUpdate::DoConvertToVirtualWithNewMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 85–128

```
87 Вызывает check(Context.CurrentThread == TT_Render)
89 Если (!IsCancelled() && Context.Resource)
92   Если (!Context.Resource->IsTextureRHIPartiallyResident())
94     Объявляет — const FTexture2DMipMap& MipMap0 = *Context.MipsView[0];
96     Вызывает ensure(!IntermediateTextureRHI)
99     Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FTexture2DUpdate"), MipMap0.SizeX, MipMap0.SizeY, Context.Resource->GetPixelFormat()) .SetNumMips(ResourceState.MaxNumLODs) .SetFlags(Context.Resource->GetCreationFlags() | ETextureCreateFlags::Virtual);
104     Если (Context.Resource->ResourceMem)
106       Вызывает Desc.SetInitActionBulkData(Context.Resource->ResourceMem)
109     Вызывает Desc.DetermineInititialState()
111     Записывает в IntermediateTextureRHI значение RHICmdList.CreateTexture(Desc)
113     Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, CurrentFirstLODIdx)
114     Вызывает RHICmdList.VirtualTextureSetFirstMipVisible(IntermediateTextureRHI, CurrentFirstLODIdx)
116     Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState( RHICmdList, Context.Resource->GetTexture2DRHI(), IntermediateTextureRHI)
121   Иначе
124     Записывает в IntermediateTextureRHI значение Context.Resource->GetTexture2DRHI()
126   Вызывает RHICmdList.VirtualTextureSetFirstMipInMemory(IntermediateTextureRHI, PendingFirstLODIdx)
```

<a id="sym-1355565"></a>

## FTexture2DUpdate::DoConvertToNonVirtual

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 130 · function

```
bool FTexture2DUpdate::DoConvertToNonVirtual(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 130–166

```
132 Вызывает check(Context.CurrentThread == TT_Render)
135 Если (!IsCancelled() && !IntermediateTextureRHI && Context.Texture && Context.Resource)
137   Если (Context.Resource->IsTextureRHIPartiallyResident())
139     Объявляет — const FTexture2DMipMap& PendingFirstMipMap = *Context.MipsView[PendingFirstLODIdx];
141     Вызывает ensure(!IntermediateTextureRHI)
143     Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FTexture2DUpdate"), PendingFirstMipMap.SizeX, PendingFirstMipMap.SizeY, Context.Resource->GetPixelFormat()) .SetNumMips(ResourceState.NumRequestedLODs) .SetFlags(Context.Resource->GetCreationFlags());
148     Если (Context.Resource->ResourceMem)
150       Вызывает Desc.SetInitActionBulkData(Context.Resource->ResourceMem)
153     Вызывает Desc.DetermineInititialState()
155     Записывает в IntermediateTextureRHI значение RHICmdList.CreateTexture(Desc)
157     Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState( RHICmdList, Context.Resource->GetTexture2DRHI(), IntermediateTextureRHI)
162     Возвращает true
165 Возвращает false
```

<a id="sym-1355566"></a>

## FTexture2DUpdate::DoFinishUpdate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.cpp, строка 168 · function

```
void FTexture2DUpdate::DoFinishUpdate(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

AST · строки 168–182

```
170 Вызывает check(Context.CurrentThread == TT_Render)
172 Если (IntermediateTextureRHI && Context.Resource)
174   Если (!IsCancelled())
176     Вызывает Context.Resource->FinalizeStreaming(RHICmdList, IntermediateTextureRHI)
177     Вызывает MarkAsSuccessfullyFinished()
179   Вызывает IntermediateTextureRHI.SafeRelease()
```

<a id="sym-1355567"></a>

## FTexture2DUpdateContext::FTexture2DUpdateContext

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 26 · prototype

```
FTexture2DUpdateContext::FTexture2DUpdateContext(const UTexture2D * InTexture,EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355559)

<a id="sym-1355568"></a>

## FTexture2DUpdateContext::FTexture2DUpdateContext

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 28 · prototype

```
FTexture2DUpdateContext::FTexture2DUpdateContext(const UStreamableRenderAsset * InTexture,EThreadType InCurrentThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355560)

<a id="sym-1355569"></a>

## FTexture2DUpdateContext::GetCurrentThread

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 30 · function

```
EThreadType FTexture2DUpdateContext::GetCurrentThread() const
```

AST · строки 30–33

```
32 Возвращает CurrentThread
```

<a id="sym-1355570"></a>

## FTexture2DUpdate::FTexture2DUpdate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 56 · prototype

```
FTexture2DUpdate::FTexture2DUpdate(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355561)

<a id="sym-1355571"></a>

## FTexture2DUpdate::~FTexture2DUpdate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 60 · prototype

```
FTexture2DUpdate::~FTexture2DUpdate()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355562)

<a id="sym-1355572"></a>

## FTexture2DUpdate::DoAsyncReallocate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 67 · prototype

```
void FTexture2DUpdate::DoAsyncReallocate(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355563)

Комментарий исходника

```
Async Reallocate the texture to the requested size.
```

<a id="sym-1355573"></a>

## FTexture2DUpdate::DoConvertToVirtualWithNewMips

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 69 · prototype

```
void FTexture2DUpdate::DoConvertToVirtualWithNewMips(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355564)

Комментарий исходника

```
Transform the texture into a virtual texture. The virtual texture.
```

<a id="sym-1355574"></a>

## FTexture2DUpdate::DoConvertToNonVirtual

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 71 · prototype

```
bool FTexture2DUpdate::DoConvertToNonVirtual(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355565)

Комментарий исходника

```
Transform the texture into a non virtual texture. The new texture will have the size of the requested mips to avoid later reallocs.
```

<a id="sym-1355575"></a>

## FTexture2DUpdate::DoFinishUpdate

Source/Runtime/Engine/Private/Streaming/Texture2DUpdate.h, строка 73 · prototype

```
void FTexture2DUpdate::DoFinishUpdate(FRHICommandListImmediate & RHICmdList,const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355566)

Комментарий исходника

```
Apply the new texture (if not cancelled) and finish the update process. When cancelled, the intermediate texture simply gets discarded.
```

<a id="sym-1355576"></a>

## UTextureAllMipDataProviderFactory::UTextureAllMipDataProviderFactory

Source/Runtime/Engine/Private/Streaming/TextureAllMipDataProviderFactory.cpp, строка 11 · function

```
UTextureAllMipDataProviderFactory::UTextureAllMipDataProviderFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1355577"></a>

## FRenderAssetInstanceState::FRenderAssetInstanceState

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 16 · function

```
FRenderAssetInstanceState::FRenderAssetInstanceState(bool bForDynamicInstances)
```

AST · строки 16–19

```
17 Инициализирует — : bIsDynamicInstanceState(bForDynamicInstances)
18 Пустое тело функции.
```

<a id="sym-1355578"></a>

## FRenderAssetInstanceState::AddBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 21 · function

```
int32 FRenderAssetInstanceState::AddBounds(const IPrimitiveComponent * Component)
```

AST · строки 21–27

```
23 Вызывает checkf(bIsDynamicInstanceState, TEXT("This version of AddBounds should only be called by the dynamic instance manager."))
24 Объявляет — FBoxSphereBounds BoundsCopy = Component->GetBounds();
25 Записывает в BoundsCopy.SphereRadius значение Component->GetStreamingScale()
26 Возвращает AddBounds(BoundsCopy, PackedRelativeBox_Identity, Component, Component->GetLastRenderTimeOnScreen(), BoundsCopy.Origin, 0, 0, FLT_MAX)
```

<a id="sym-1355579"></a>

## FRenderAssetInstanceState::AddBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 29 · function

```
int32 FRenderAssetInstanceState::AddBounds(const FBoxSphereBounds & Bounds,uint32 PackedRelativeBox,const IPrimitiveComponent * InComponent,float LastRenderTime,const FVector4 & RangeOrigin,float MinDistanceSq,float MinRangeSq,float MaxRangeSq)
```

AST · строки 29–60

```
31 Вызывает check(InComponent)
33 Объявляет — int BoundsIndex = INDEX_NONE;
35 Цикл с условием — while (!Bounds4Components.IsValidIndex(BoundsIndex) && FreeBoundIndices.Num() > 0)
37   Записывает в BoundsIndex значение FreeBoundIndices.Pop()
40 Если (!Bounds4Components.IsValidIndex(BoundsIndex))
42   Записывает в BoundsIndex значение Bounds4.Num() * 4
43   Вызывает Bounds4.Push(FBounds4())
45   Вызывает Bounds4Components.Push(nullptr)
46   Вызывает Bounds4Components.Push(nullptr)
47   Вызывает Bounds4Components.Push(nullptr)
48   Вызывает Bounds4Components.Push(nullptr)
51   Вызывает FreeBoundIndices.Push(BoundsIndex + 3)
52   Вызывает FreeBoundIndices.Push(BoundsIndex + 2)
53   Вызывает FreeBoundIndices.Push(BoundsIndex + 1)
56 Вызывает Bounds4[BoundsIndex / 4].Set(BoundsIndex % 4, Bounds, PackedRelativeBox, LastRenderTime, RangeOrigin, MinDistanceSq, MinRangeSq, MaxRangeSq)
57 Записывает в Bounds4Components[BoundsIndex] значение InComponent
59 Возвращает BoundsIndex
```

<a id="sym-1355580"></a>

## FRenderAssetInstanceState::RemoveBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 62 · function

```
void FRenderAssetInstanceState::RemoveBounds(int32 BoundsIndex)
```

AST · строки 62–99

```
64 Вызывает checkSlow(!FreeBoundIndices.Contains(BoundsIndex))
67 Если (!ensure(Bounds4Components.IsValidIndex(BoundsIndex)))
69   Завершает вызов без значения
74 Объявляет — int32 BoundsToUnpackIndex = INDEX_NONE;
75 Если (BoundsToUnpack.Find(BoundsIndex, BoundsToUnpackIndex))
77   Записывает в BoundsToUnpack[BoundsToUnpackIndex] значение INDEX_NONE
81 Если (!ensure(Bounds4Components.IsValidIndex(BoundsIndex)))
83   Завершает вызов без значения
87 Если (1 + FreeBoundIndices.Num() != Bounds4.Num() * 4)
89   Вызывает FreeBoundIndices.Push(BoundsIndex)
90   Вызывает Bounds4[BoundsIndex / 4].Clear(BoundsIndex % 4)
91   Записывает в Bounds4Components[BoundsIndex] значение nullptr
93 Иначе
95   Вызывает Bounds4.Empty()
96   Вызывает Bounds4Components.Empty()
97   Вызывает FreeBoundIndices.Empty()
```

<a id="sym-1355581"></a>

## FRenderAssetInstanceState::AddElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 101 · function

```
void FRenderAssetInstanceState::AddElement(const IPrimitiveComponent * InComponent,const UStreamableRenderAsset * InAsset,int InBoundsIndex,float InTexelFactor,bool InForceLoad,int32 * & ComponentLink)
```

AST · строки 101–179

```
103 Вызывает check(InComponent && InAsset)
106 Записывает в MaxTexelFactor значение FMath::Max(InTexelFactor, MaxTexelFactor)
108 Объявляет — int32 ElementIndex = INDEX_NONE;
109 Если (FreeElementIndices.Num())
111   Записывает в ElementIndex значение FreeElementIndices.Pop(EAllowShrinking::No)
112   Вызывает check(ElementIndex < Elements.Num())
114 Иначе
116   Записывает в ElementIndex значение Elements.Num()
117   Вызывает Elements.AddElement(FElement())
120 Объявляет — FElement& Element = Elements[ElementIndex];
122 Записывает в Element.Component значение InComponent
123 Записывает в Element.RenderAsset значение InAsset
124 Записывает в Element.BoundsIndex значение InBoundsIndex
125 Записывает в Element.TexelFactor значение InTexelFactor
126 Записывает в Element.bForceLoad значение InForceLoad
128 Объявляет — FRenderAssetDesc* AssetDesc = RenderAssetMap.Find(InAsset);
129 Если (AssetDesc)
131   Вызывает check(AssetDesc->HeadLink < Elements.Num())
132   Объявляет — FElement& AssetLinkElement = Elements[AssetDesc->HeadLink];
135   Записывает в Element.NextRenderAssetLink значение AssetDesc->HeadLink
136   Записывает в AssetLinkElement.PrevRenderAssetLink значение ElementIndex
137   Записывает в AssetDesc->HeadLink значение ElementIndex
139 Иначе
141   Вызывает RenderAssetMap.Add(InAsset, FRenderAssetDesc(ElementIndex, InAsset->GetLODGroupForStreaming()))
142   Вызывает check(Element.NextRenderAssetLink == INDEX_NONE)
145 Вызывает check(Element.PrevRenderAssetLink == INDEX_NONE)
148 Вызывает checkSlow(ComponentLink == ComponentMap.Find(InComponent))
149 Если (ComponentLink)
152   Записывает в Element.NextComponentLink значение *ComponentLink
153   Записывает в *ComponentLink значение ElementIndex
155 Иначе
157   Записывает в ComponentLink значение &ComponentMap.Add(InComponent, ElementIndex)
162 Если (HasCompiledElements())
164   Вызывает CompiledRenderAssetMap.FindOrAdd(Element.RenderAsset).Add(FCompiledElement(Element))
166   Если (Element.TexelFactor < 0.f && !InAsset->IsA<UTexture>())
168     Объявляет — int32* CountPtr = CompiledNumForcedLODCompMap.Find(Element.RenderAsset);
169     Если (!CountPtr)
171       Вызывает CompiledNumForcedLODCompMap.Add(Element.RenderAsset, 1)
173     Иначе
175       Операция — ++*CountPtr
```

<a id="sym-1355582"></a>

## FRenderAssetInstanceState::RemoveElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 181 · function

```
void FRenderAssetInstanceState::RemoveElement(int32 ElementIndex,int32 & NextComponentLink,int32 & BoundsIndex,const UStreamableRenderAsset * & Asset)
```

AST · строки 181–244

```
183 Вызывает check(ElementIndex < Elements.Num())
184 Объявляет — FElement& Element = Elements[ElementIndex];
185 Записывает в NextComponentLink значение Element.NextComponentLink
186 Записывает в BoundsIndex значение Element.BoundsIndex
189 Если (HasCompiledElements())
191   Вызывает CompiledRenderAssetMap.FindChecked(Element.RenderAsset).RemoveSingleSwap(FCompiledElement(Element), EAllowShrinking::No)
193   Если (Element.TexelFactor < 0.f && Element.RenderAsset && !Element.RenderAsset->IsA<UTexture>() && !--CompiledNumForcedLODCompMap.FindChecked(Element.RenderAsset))
198     Вызывает CompiledNumForcedLODCompMap.Remove(Element.RenderAsset)
203 Если (Element.RenderAsset)
205   Если (Element.PrevRenderAssetLink == INDEX_NONE)
207     Если (Element.NextRenderAssetLink != INDEX_NONE)
210       Записывает в RenderAssetMap.Find(Element.RenderAsset)->HeadLink значение Element.NextRenderAssetLink
211       Записывает в Elements[Element.NextRenderAssetLink].PrevRenderAssetLink значение INDEX_NONE
213     Иначе
215       Вызывает RenderAssetMap.Remove(Element.RenderAsset)
216       Вызывает CompiledRenderAssetMap.Remove(Element.RenderAsset)
217       Вызывает check(!CompiledNumForcedLODCompMap.Find(Element.RenderAsset))
218       Записывает в Asset значение Element.RenderAsset
221   Иначе
223     Записывает в Elements[Element.PrevRenderAssetLink].NextRenderAssetLink значение Element.NextRenderAssetLink
225     Если (Element.NextRenderAssetLink != INDEX_NONE)
227       Записывает в Elements[Element.NextRenderAssetLink].PrevRenderAssetLink значение Element.PrevRenderAssetLink
233 Если (1 + FreeElementIndices.Num() != Elements.Num())
235   Вызывает FreeElementIndices.Push(ElementIndex)
236   Записывает в Element значение FElement()
238 Иначе
240   Вызывает check(RenderAssetMap.IsEmpty())
241   Вызывает Elements.Empty()
242   Вызывает FreeElementIndices.Empty()
```

<a id="sym-1355583"></a>

## operator <

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 246 · function

```
bool operator <(const FBoxSphereBounds & Lhs,const FBoxSphereBounds & Rhs)
```

AST · строки 246–252

```
249 Вызывает check(sizeof(FBoxSphereBounds) == sizeof(FBoxSphereBounds::Origin) + sizeof(FBoxSphereBounds::BoxExtent) + sizeof(FBoxSphereBounds::SphereRadius))
251 Возвращает FMemory::Memcmp(&Lhs, &Rhs, sizeof(FBoxSphereBounds)) < 0
```

<a id="sym-1355584"></a>

## FRenderAssetInstanceState::AddRenderAssetElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 254 · function

```
void FRenderAssetInstanceState::AddRenderAssetElements(const IPrimitiveComponent * Component,const TArray<FPreAddRenderAssetElement> & RenderAssetElements,int32 BoundsIndex,int32 * & ComponentLink)
```

AST · строки 254–260

```
256 Перебор — for (const FPreAddRenderAssetElement& Element : RenderAssetElements)
258   Вызывает AddElement(Component, Element.RenderAsset, BoundsIndex, Element.MergedTexelFactor, Component->IsMipStreamingForced(), ComponentLink)
```

<a id="sym-1355585"></a>

## UE::Private::ForEachRenderAssetTexelFactorGroup

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 264 · function

```
void UE::Private::ForEachRenderAssetTexelFactorGroup(const TArrayView<FStreamingRenderAssetPrimitiveInfo> & InRenderAssetInstanceInfos,TFunctionRef<void (const UStreamableRenderAsset *,float)> Func)
```

AST · строки 264–310

```
267 Цикл — for (int32 InfoIndex = 0; InfoIndex < InRenderAssetInstanceInfos.Num();)
269   Объявляет — const FStreamingRenderAssetPrimitiveInfo& Info = InRenderAssetInstanceInfos[InfoIndex];
270   Объявляет — float MergedTexelFactor = Info.TexelFactor;
271   Объявляет — int32 NumOfMergedElements = 1;
274   Если (Info.TexelFactor >= 0)
276     Цикл — for (int32 NextInfoIndex = InfoIndex + 1; NextInfoIndex < InRenderAssetInstanceInfos.Num(); ++NextInfoIndex)
278       Объявляет — const FStreamingRenderAssetPrimitiveInfo& NextInfo = InRenderAssetInstanceInfos[NextInfoIndex];
279       Если (NextInfo.RenderAsset == Info.RenderAsset && NextInfo.TexelFactor >= 0)
281         Записывает в MergedTexelFactor значение FMath::Max(MergedTexelFactor, NextInfo.TexelFactor)
282         Операция — ++NumOfMergedElements
284       Иначе
286         Выходит из ближайшего цикла или switch — break;
290   Иначе
292     Цикл — for (int32 NextInfoIndex = InfoIndex + 1; NextInfoIndex < InRenderAssetInstanceInfos.Num(); ++NextInfoIndex)
294       Объявляет — const FStreamingRenderAssetPrimitiveInfo& NextInfo = InRenderAssetInstanceInfos[NextInfoIndex];
295       Если (NextInfo.RenderAsset == Info.RenderAsset && NextInfo.TexelFactor < 0)
297         Записывает в MergedTexelFactor значение FMath::Min(MergedTexelFactor, NextInfo.TexelFactor)
298         Операция — ++NumOfMergedElements
300       Иначе
302         Выходит из ближайшего цикла или switch — break;
306   Вызывает Func(Info.RenderAsset, MergedTexelFactor)
308   Обновляет InfoIndex операцией += с NumOfMergedElements
```

<a id="sym-1355586"></a>

## UE::Private::PreAddRenderAssetElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 312 · function

```
void UE::Private::PreAddRenderAssetElements(const TArrayView<FStreamingRenderAssetPrimitiveInfo> & RenderAssetInstanceInfos,TArray<FRenderAssetInstanceState::FPreAddRenderAssetElement> & OutRenderAssets)
```

AST · строки 312–318

```
314 Вызывает ForEachRenderAssetTexelFactorGroup(RenderAssetInstanceInfos, [&OutRenderAssets](const UStreamableRenderAsset* RenderAsset, float TexelFactor) { OutRenderAssets.Emplace(RenderAsset, TexelFactor); })
```

<a id="sym-1355587"></a>

## UE::Private::PreAddRenderAssetElements::__anon594d34980102

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 315 · function

```
UE::Private::PreAddRenderAssetElements::__anon594d34980102(const UStreamableRenderAsset* RenderAsset, float TexelFactor)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [&OutRenderAssets]
316 Вызывает OutRenderAssets.Emplace(RenderAsset, TexelFactor)
```

<a id="sym-1355588"></a>

## FRenderAssetInstanceState::AddRenderAssetElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 321 · function

```
void FRenderAssetInstanceState::AddRenderAssetElements(const IPrimitiveComponent * Component,const TArrayView<FStreamingRenderAssetPrimitiveInfo> & RenderAssetInstanceInfos,int32 BoundsIndex,int32 * & ComponentLink)
```

AST · строки 321–327

```
323 Вызывает UE::Private::ForEachRenderAssetTexelFactorGroup(RenderAssetInstanceInfos, [this, Component, BoundsIndex, &ComponentLink](const UStreamableRenderAsset* RenderAsset, float TexelFactor) { AddElement(Component, RenderAsset, BoundsIndex, TexelFactor, Component->IsMipStreamingForced(), ComponentLink); })
```

<a id="sym-1355589"></a>

## FRenderAssetInstanceState::AddRenderAssetElements::__anon594d34980202

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 324 · function

```
FRenderAssetInstanceState::AddRenderAssetElements::__anon594d34980202(const UStreamableRenderAsset* RenderAsset, float TexelFactor)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [this, Component, BoundsIndex, &ComponentLink]
325 Вызывает AddElement(Component, RenderAsset, BoundsIndex, TexelFactor, Component->IsMipStreamingForced(), ComponentLink)
```

<a id="sym-1355590"></a>

## FRenderAssetInstanceState::AddComponents

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 329 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponents(const TArray<FRenderAssetInstanceState::FPreAddComponentPayload> & Payloads,TFunctionRef<void (const FRenderAssetInstanceState::FPreAddComponentPayload &,EAddComponentResult)> OnAddFailedFunc)
```

AST · строки 329–350

```
331 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRenderAssetInstanceState::AddComponents)
332 Вызывает checkf(!bIsDynamicInstanceState, TEXT("Error: trying to add component to dynamic instance manager as static"))
333 Объявляет — const int32 PayloadCount = Payloads.Num();
334 Объявляет — int32 TotalBoundsCount = 0;
335 Цикл — for (int i = 0; i < PayloadCount; ++i)
337   Обновляет TotalBoundsCount операцией += с Payloads[i].Bounds.Num()
340 Вызывает Bounds4.Reserve(Bounds4.Num() + TotalBoundsCount)
341 Цикл — for (int i = 0; i < PayloadCount; ++i)
343   Объявляет — EAddComponentResult Result = AddComponentInternal(Payloads[i]);
344   Если (Result != EAddComponentResult::Success)
346     Вызывает OnAddFailedFunc(Payloads[i], Result)
349 Возвращает EAddComponentResult::Success
```

<a id="sym-1355591"></a>

## FRenderAssetInstanceState::AddComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 352 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponent(const FPreAddComponentPayload & Payload)
```

AST · строки 352–359

```
354 Если (Payload.Result == EAddComponentResult::Success)
356   Вызывает Bounds4.Reserve(Bounds4.Num() + Payload.Bounds.Num())
358 Возвращает AddComponentInternal(Payload)
```

<a id="sym-1355592"></a>

## FRenderAssetInstanceState::AddComponentInternal

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 361 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponentInternal(const FPreAddComponentPayload & Payload)
```

AST · строки 361–379

```
363 Вызывает checkf(!bIsDynamicInstanceState, TEXT("Error: trying to add component to dynamic instance manager as static"))
364 Если (Payload.Result == EAddComponentResult::Success)
366   Объявляет — int32* ComponentLink = ComponentMap.Find(Payload.Component);
367   Объявляет — const float LastRenderTime = Payload.Component->GetLastRenderTimeOnScreen();
368   Перебор — for (const FPreAddBounds& Bounds : Payload.Bounds)
370     Объявляет — const int32 BoundsIndex = AddBounds(Bounds.InfoBounds, Bounds.PackedRelativeBox, Payload.Component, LastRenderTime, Bounds.RangeOrigin, Bounds.MinDistanceSq, Bounds.MinRangeSq, Bounds.MaxRangeSq);
371     Вызывает AddRenderAssetElements(Payload.Component, Bounds.RenderAssets, BoundsIndex, ComponentLink)
372     Если (Bounds.bIsPacked)
374       Вызывает BoundsToUnpack.Push(BoundsIndex)
378 Возвращает Payload.Result
```

<a id="sym-1355593"></a>

## FRenderAssetInstanceState::PreAddComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 381 · function

```
void FRenderAssetInstanceState::PreAddComponent(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity,FPreAddComponentPayload & OutPreAddPayload)
```

AST · строки 381–385

```
383 Записывает в OutPreAddPayload.Result значение AddComponentInternal(Component, LevelContext, MaxAllowedUIDensity, nullptr, &OutPreAddPayload)
384 Вызывает check(OutPreAddPayload.Component == Component)
```

<a id="sym-1355594"></a>

## FRenderAssetInstanceState::AddComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 387 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponent(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity)
```

Возвращает результат AddComponentInternal с аргументами Component, LevelContext, MaxAllowedUIDensity, this, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает AddComponentInternal(Component, LevelContext, MaxAllowedUIDensity, this, nullptr)
```

<a id="sym-1355595"></a>

## FRenderAssetInstanceState::AddComponentInternal

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 392 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponentInternal(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity,FRenderAssetInstanceState * State,FPreAddComponentPayload * OutPreAddPayload)
```

AST · строки 392–549

```
394 Вызывает check(State || OutPreAddPayload)
395 Вызывает checkf(!State || !State->bIsDynamicInstanceState, TEXT("Error: trying to add component to dynamic instance manager as static"))
397 Если (OutPreAddPayload)
399   Записывает в OutPreAddPayload->Component значение Component
402 Вызывает check(Component)
403 Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> RenderAssetInstanceInfos = LevelContext.GetStreamingRenderAssetInfoWithNULLRemoval(Component);
405 Объявляет — const float ComponentScale = Component->GetStreamingScale();
406 Если (ComponentScale != 1.f)
408   Перебор — for (FStreamingRenderAssetPrimitiveInfo& Info : RenderAssetInstanceInfos)
410     Обновляет Info.TexelFactor операцией *= с Info.bAffectedByComponentScale ? ComponentScale : 1.f
415 Если (!RenderAssetInstanceInfos.Num())
417   Возвращает EAddComponentResult::Fail
421 Если (MaxAllowedUIDensity > 0)
423   Перебор — for (const FStreamingRenderAssetPrimitiveInfo& Info : RenderAssetInstanceInfos)
425     Если (Info.TexelFactor > MaxAllowedUIDensity)
427       Возвращает EAddComponentResult::Fail_UIDensityConstraint
432 Если (!Component->IsRegistered())
437   Перебор — for (const FStreamingRenderAssetPrimitiveInfo& Info : RenderAssetInstanceInfos)
439     Если (!Info.PackedRelativeBox)
441       Возвращает EAddComponentResult::Fail
448   Вызывает RenderAssetInstanceInfos.Sort([](const FStreamingRenderAssetPrimitiveInfo& Lhs, const FStreamingRenderAssetPrimitiveInfo& Rhs) { if (Lhs.PackedRelativeBox == Rhs.PackedRelativeBox) { if (Lhs.RenderAsset == Rhs.RenderAsset) { return Lhs.TexelFactor < Rhs.TexelFactor; } return Lhs.RenderAsset < Rhs.RenderAsset; } return Lhs.PackedRelativeBox < Rhs.PackedRelativeBox; })
461   Объявляет — int32* ComponentLink = State ? State->ComponentMap.Find(Component) : nullptr;
463   Если (State)
465     Вызывает State->Bounds4.Reserve(State->Bounds4.Num() + RenderAssetInstanceInfos.Num())
469   Цикл — for (int32 InfoIndex = 0; InfoIndex < RenderAssetInstanceInfos.Num();)
471     Объявляет — const FStreamingRenderAssetPrimitiveInfo& Info = RenderAssetInstanceInfos[InfoIndex];
473     Объявляет — int32 NumOfBoundReferences = 1;
474     Цикл — for (int32 NextInfoIndex = InfoIndex + 1; NextInfoIndex < RenderAssetInstanceInfos.Num() && RenderAssetInstanceInfos[NextInfoIndex].PackedRelativeBox == Info.PackedRelativeBox; ++NextInfoIndex)
476       Операция — ++NumOfBoundReferences
479     Если (State)
481       Объявляет — const int32 BoundsIndex = State->AddBounds(FBoxSphereBounds(ForceInit), Info.PackedRelativeBox, Component, Component->GetLastRenderTimeOnScreen(), FVector(ForceInit), 0, 0, FLT_MAX);
482       Вызывает State->AddRenderAssetElements(Component, TArrayView<FStreamingRenderAssetPrimitiveInfo>(RenderAssetInstanceInfos.GetData() + InfoIndex, NumOfBoundReferences), BoundsIndex, ComponentLink)
483       Вызывает State->BoundsToUnpack.Push(BoundsIndex)
485     Иначе
487       Вызывает check(OutPreAddPayload)
488       Объявляет — FPreAddBounds& OutBounds = OutPreAddPayload->Bounds.Emplace_GetRef(FBoxSphereBounds(ForceInit), Info.PackedRelativeBox, true, FVector(ForceInit), 0, 0, FLT_MAX);
489       Вызывает UE::Private::PreAddRenderAssetElements(TArrayView<FStreamingRenderAssetPrimitiveInfo>(RenderAssetInstanceInfos.GetData() + InfoIndex, NumOfBoundReferences), OutBounds.RenderAssets)
492     Обновляет InfoIndex операцией += с NumOfBoundReferences
495 Иначе
500   Вызывает RenderAssetInstanceInfos.Sort([](const FStreamingRenderAssetPrimitiveInfo& Lhs, const FStreamingRenderAssetPrimitiveInfo& Rhs) { if (Lhs.Bounds == Rhs.Bounds) { if (Lhs.RenderAsset == Rhs.RenderAsset) { return Lhs.TexelFactor < Rhs.TexelFactor; } return Lhs.RenderAsset < Rhs.RenderAsset; } return Lhs.Bounds < Rhs.Bounds; })
513   Объявляет — int32* ComponentLink = State ? State->ComponentMap.Find(Component) : nullptr;
514   Объявляет — float MinDistanceSq = 0, MinRangeSq = 0, MaxRangeSq = FLT_MAX;
516   Если (State)
518     Вызывает State->Bounds4.Reserve(State->Bounds4.Num() + RenderAssetInstanceInfos.Num())
522   Цикл — for (int32 InfoIndex = 0; InfoIndex < RenderAssetInstanceInfos.Num();)
524     Объявляет — const FStreamingRenderAssetPrimitiveInfo& Info = RenderAssetInstanceInfos[InfoIndex];
526     Объявляет — int32 NumOfBoundReferences = 1;
527     Цикл — for (int32 NextInfoIndex = InfoIndex + 1; NextInfoIndex < RenderAssetInstanceInfos.Num() && RenderAssetInstanceInfos[NextInfoIndex].Bounds == Info.Bounds; ++NextInfoIndex)
529       Операция — ++NumOfBoundReferences
532     Вызывает GetDistanceAndRange(Component, Info.Bounds, MinDistanceSq, MinRangeSq, MaxRangeSq)
533     Если (State)
535       Объявляет — const int32 BoundsIndex = State->AddBounds(Info.Bounds, PackedRelativeBox_Identity, Component, Component->GetLastRenderTimeOnScreen(), Component->GetBounds().Origin, MinDistanceSq, MinRangeSq, MaxRangeSq);
536       Вызывает State->AddRenderAssetElements(Component, TArrayView<FStreamingRenderAssetPrimitiveInfo>(RenderAssetInstanceInfos.GetData() + InfoIndex, NumOfBoundReferences), BoundsIndex, ComponentLink)
538     Иначе
540       Вызывает check(OutPreAddPayload)
541       Объявляет — FPreAddBounds& OutBounds = OutPreAddPayload->Bounds.Emplace_GetRef(Info.Bounds, PackedRelativeBox_Identity, false, Component->GetBounds().Origin, MinDistanceSq, MinRangeSq, MaxRangeSq);
542       Вызывает UE::Private::PreAddRenderAssetElements(TArrayView<FStreamingRenderAssetPrimitiveInfo>(RenderAssetInstanceInfos.GetData() + InfoIndex, NumOfBoundReferences), OutBounds.RenderAssets)
545     Обновляет InfoIndex операцией += с NumOfBoundReferences
548 Возвращает EAddComponentResult::Success
```

<a id="sym-1355596"></a>

## FRenderAssetInstanceState::AddComponentInternal::__anon594d34980302

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 449 · function

```
FRenderAssetInstanceState::AddComponentInternal::__anon594d34980302(const FStreamingRenderAssetPrimitiveInfo& Lhs, const FStreamingRenderAssetPrimitiveInfo& Rhs)
```

Лямбда AST · строки 449–459

```
448 Захват лямбды — []
450 Если (Lhs.PackedRelativeBox == Rhs.PackedRelativeBox)
452   Если (Lhs.RenderAsset == Rhs.RenderAsset)
454     Возвращает Lhs.TexelFactor < Rhs.TexelFactor
456   Возвращает Lhs.RenderAsset < Rhs.RenderAsset
458 Возвращает Lhs.PackedRelativeBox < Rhs.PackedRelativeBox
```

<a id="sym-1355597"></a>

## FRenderAssetInstanceState::AddComponentInternal::__anon594d34980402

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 501 · function

```
FRenderAssetInstanceState::AddComponentInternal::__anon594d34980402(const FStreamingRenderAssetPrimitiveInfo& Lhs, const FStreamingRenderAssetPrimitiveInfo& Rhs)
```

Лямбда AST · строки 501–511

```
500 Захват лямбды — []
502 Если (Lhs.Bounds == Rhs.Bounds)
504   Если (Lhs.RenderAsset == Rhs.RenderAsset)
506     Возвращает Lhs.TexelFactor < Rhs.TexelFactor
508   Возвращает Lhs.RenderAsset < Rhs.RenderAsset
510 Возвращает Lhs.Bounds < Rhs.Bounds
```

<a id="sym-1355598"></a>

## FRenderAssetInstanceState::PreAddComponentIgnoreBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 551 · function

```
void FRenderAssetInstanceState::PreAddComponentIgnoreBounds(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,FPreAddComponentIgnoreBoundsPayload & OutPayload)
```

AST · строки 551–555

```
553 Записывает в OutPayload.Result значение AddComponentIgnoreBoundsInternal(Component, LevelContext, nullptr, &OutPayload)
554 Вызывает check(OutPayload.Component == Component)
```

<a id="sym-1355599"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 557 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponentIgnoreBounds(const FPreAddComponentIgnoreBoundsPayload & Payload)
```

AST · строки 557–566

```
559 Вызывает checkf(bIsDynamicInstanceState, TEXT("Error: trying to add component to static instance manager as dynamic"))
560 Если (Payload.Result == EAddComponentResult::Success)
562   Объявляет — int32* ComponentLink = ComponentMap.Find(Payload.Component);
563   Вызывает AddRenderAssetElements(Payload.Component, Payload.RenderAssets, AddBounds(Payload.Component), ComponentLink)
565 Возвращает Payload.Result
```

<a id="sym-1355600"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 568 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponentIgnoreBounds(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext)
```

Возвращает результат AddComponentIgnoreBoundsInternal с аргументами Component, LevelContext, this, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает AddComponentIgnoreBoundsInternal(Component, LevelContext, this, nullptr)
```

<a id="sym-1355601"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBoundsInternal

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 573 · function

```
EAddComponentResult FRenderAssetInstanceState::AddComponentIgnoreBoundsInternal(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,FRenderAssetInstanceState * State,FPreAddComponentIgnoreBoundsPayload * OutPreAddPayload)
```

AST · строки 573–613

```
575 Вызывает check(Component->IsRegistered())
576 Вызывает check(State || OutPreAddPayload)
577 Вызывает checkf(!State || State->bIsDynamicInstanceState, TEXT("Error: trying to add component to static instance manager as dynamic"))
579 Если (OutPreAddPayload)
581   Записывает в OutPreAddPayload->Component значение Component
584 Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> RenderAssetInstanceInfos = LevelContext.GetStreamingRenderAssetInfoWithNULLRemoval(Component);
586 Если (!RenderAssetInstanceInfos.Num())
588   Возвращает EAddComponentResult::Fail
593 Вызывает RenderAssetInstanceInfos.Sort([](const FStreamingRenderAssetPrimitiveInfo& Lhs, const FStreamingRenderAssetPrimitiveInfo& Rhs) { if (Lhs.RenderAsset == Rhs.RenderAsset) { return Lhs.TexelFactor < Rhs.TexelFactor; } return Lhs.RenderAsset < Rhs.RenderAsset; })
602 Объявляет — int32* ComponentLink = State ? State->ComponentMap.Find(Component) : nullptr;
603 Если (State)
605   Вызывает State->AddRenderAssetElements(Component, RenderAssetInstanceInfos, State->AddBounds(Component), ComponentLink)
607 Иначе
609   Вызывает check(OutPreAddPayload)
610   Вызывает UE::Private::PreAddRenderAssetElements(RenderAssetInstanceInfos, OutPreAddPayload->RenderAssets)
612 Возвращает EAddComponentResult::Success
```

<a id="sym-1355602"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBoundsInternal::__anon594d34980502

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 594 · function

```
FRenderAssetInstanceState::AddComponentIgnoreBoundsInternal::__anon594d34980502(const FStreamingRenderAssetPrimitiveInfo& Lhs, const FStreamingRenderAssetPrimitiveInfo& Rhs)
```

Лямбда AST · строки 594–600

```
593 Захват лямбды — []
595 Если (Lhs.RenderAsset == Rhs.RenderAsset)
597   Возвращает Lhs.TexelFactor < Rhs.TexelFactor
599 Возвращает Lhs.RenderAsset < Rhs.RenderAsset
```

<a id="sym-1355603"></a>

## FRenderAssetInstanceState::RemoveComponentByHandle

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 616 · function

```
void FRenderAssetInstanceState::RemoveComponentByHandle(FRemovedComponentHandle ElementIndex,FRemovedRenderAssetArray * RemovedRenderAssets)
```

AST · строки 616–642

```
618 Объявляет — TArray<int32, TInlineAllocator<12>> RemovedBoundsIndices;
620 Цикл с условием — while (ElementIndex != INDEX_NONE)
622   Объявляет — int32 BoundsIndex = INDEX_NONE;
623   Объявляет — const UStreamableRenderAsset* Asset = nullptr;
625   Вызывает RemoveElement(ElementIndex, ElementIndex, BoundsIndex, Asset)
627   Если (BoundsIndex != INDEX_NONE)
629     Вызывает RemovedBoundsIndices.AddUnique(BoundsIndex)
632   Если (Asset && RemovedRenderAssets)
634     Вызывает RemovedRenderAssets->AddUnique(Asset)
636 Операция — ;
638 Цикл — for (int32 Index = 0; Index < RemovedBoundsIndices.Num(); ++Index)
640   Вызывает RemoveBounds(RemovedBoundsIndices[Index])
```

<a id="sym-1355604"></a>

## FRenderAssetInstanceState::RemoveComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 644 · function

```
void FRenderAssetInstanceState::RemoveComponent(const IPrimitiveComponent * Component,FRemovedRenderAssetArray * RemovedRenderAssets)
```

AST · строки 644–650

```
646 Объявляет — int32 ElementIndex = INDEX_NONE;
647 Вызывает ComponentMap.RemoveAndCopyValue(Component, ElementIndex)
649 Вызывает RemoveComponentByHandle(ElementIndex, RemovedRenderAssets)
```

<a id="sym-1355605"></a>

## FRenderAssetInstanceState::RemoveComponentReferences

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 652 · function

```
bool FRenderAssetInstanceState::RemoveComponentReferences(const IPrimitiveComponent * Component)
```

AST · строки 652–685

```
657 Объявляет — int32* ComponentLink = ComponentMap.Find(Component);
658 Если (ComponentLink)
660   Объявляет — int32 ElementIndex = *ComponentLink;
661   Если (bIsDynamicInstanceState)
663     Вызывает PendingRemoveComponents.Add(ElementIndex)
666   Цикл с условием — while (ElementIndex != INDEX_NONE)
668     Объявляет — FElement& Element = Elements[ElementIndex];
669     Если (Element.BoundsIndex != INDEX_NONE)
671       Записывает в Bounds4Components[Element.BoundsIndex] значение nullptr
673     Записывает в Element.Component значение nullptr
675     Записывает в ElementIndex значение Element.NextComponentLink
678   Вызывает ComponentMap.Remove(Component)
679   Возвращает true
681 Иначе
683   Возвращает false
```

<a id="sym-1355606"></a>

## FRenderAssetInstanceState::FlushPendingRemoveComponents

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 687 · function

```
void FRenderAssetInstanceState::FlushPendingRemoveComponents(FRemovedRenderAssetArray & RemovedRenderAssets)
```

AST · строки 687–695

```
689 Цикл — for (int32 Index = 0; Index < PendingRemoveComponents.Num(); ++Index)
691   Объявляет — const FRemovedComponentHandle HeadElementIndex = PendingRemoveComponents[Index];
692   Вызывает RemoveComponentByHandle(HeadElementIndex, &RemovedRenderAssets)
694 Вызывает PendingRemoveComponents.Reset()
```

<a id="sym-1355607"></a>

## FRenderAssetInstanceState::UpdateBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 697 · function

```
void FRenderAssetInstanceState::UpdateBounds(const IPrimitiveComponent * Component)
```

AST · строки 697–715

```
699 Вызывает checkf(bIsDynamicInstanceState, TEXT("Bounds shouldn't be updated after creation unless the instances are dynamic"))
701 Если (int32* ComponentLink = ComponentMap.Find(Component))
703   Объявляет — int32 ElementIndex = *ComponentLink;
704   Цикл с условием — while (ElementIndex != INDEX_NONE)
706     Объявляет — const FElement& Element = Elements[ElementIndex];
707     Если (Element.BoundsIndex != INDEX_NONE)
709       Объявляет — const FBoxSphereBounds& Bounds = Component->GetBounds();
710       Вызывает Bounds4[Element.BoundsIndex / 4].FullUpdate(Element.BoundsIndex % 4, Bounds.Origin, Bounds.BoxExtent, Component->GetStreamingScale(), Component->GetLastRenderTimeOnScreen())
712     Записывает в ElementIndex значение Element.NextComponentLink
```

<a id="sym-1355608"></a>

## FRenderAssetInstanceState::UpdateBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 717 · function

```
bool FRenderAssetInstanceState::UpdateBounds(int32 BoundIndex)
```

AST · строки 717–732

```
719 Вызывает checkf(bIsDynamicInstanceState, TEXT("Bounds shouldn't be updated after creation unless the instances are dynamic"))
721 Объявляет — const IPrimitiveComponent* Component = ensure(Bounds4Components.IsValidIndex(BoundIndex)) ? Bounds4Components[BoundIndex] : nullptr;
722 Если (Component)
724   Объявляет — const FBoxSphereBounds& Bounds = Component->GetBounds();
725   Вызывает Bounds4[BoundIndex / 4].FullUpdate(BoundIndex % 4, Bounds.Origin, Bounds.BoxExtent, Component->GetStreamingScale(), Component->GetLastRenderTimeOnScreen())
726   Возвращает true
728 Иначе
730   Возвращает false
```

<a id="sym-1355609"></a>

## FRenderAssetInstanceState::ConditionalUpdateBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 734 · function

```
bool FRenderAssetInstanceState::ConditionalUpdateBounds(int32 BoundIndex)
```

AST · строки 734–773

```
736 Вызывает checkf(bIsDynamicInstanceState, TEXT("Bounds shouldn't be updated after creation unless the instances are dynamic"))
738 Объявляет — const IPrimitiveComponent* Component = ensure(Bounds4Components.IsValidIndex(BoundIndex)) ? Bounds4Components[BoundIndex] : nullptr;
739 Если (Component)
741   Объявляет — const FBoxSphereBounds& Bounds = Component->GetBounds();
743   Если (!Component->IsStaticMobility())
747     Операция — static_assert((offsetof(FBoxSphereBounds, BoxExtent) + sizeof(Bounds.BoxExtent)) == (offsetof(FBoxSphereBounds, SphereRadius)), "Memory layout for FBoxSphereBounds has changed");
748     Операция — enum { X = 0, Y, Z, R }
756     Объявляет — VectorRegister4Float XYZRData = MakeVectorRegisterFloatFromDouble(VectorLoad(&Bounds.BoxExtent.X));
757     Записывает в XYZRData значение VectorMultiply(XYZRData, XYZRData)
758     Объявляет — AlignedFloat4 XYZRSquared(XYZRData);
760     Если (0.5f * FMath::Min3<float>(XYZRSquared[X], XYZRSquared[Y], XYZRSquared[Z]) <= XYZRSquared[R] && XYZRSquared[R] <= 2.f * (XYZRSquared[X] + XYZRSquared[Y] + XYZRSquared[Z]))
762       Вызывает Bounds4[BoundIndex / 4].FullUpdate(BoundIndex % 4, Bounds.Origin, Bounds.BoxExtent, Component->GetStreamingScale(), Component->GetLastRenderTimeOnScreen())
763       Возвращает true
766   Иначе
768     Вызывает Bounds4[BoundIndex / 4].FullUpdate(BoundIndex % 4, Bounds.Origin, Bounds.BoxExtent, Component->GetStreamingScale(), Component->GetLastRenderTimeOnScreen())
769     Возвращает true
772 Возвращает false
```

<a id="sym-1355610"></a>

## FRenderAssetInstanceState::UpdateLastRenderTimeAndMaxDrawDistance

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 776 · function

```
void FRenderAssetInstanceState::UpdateLastRenderTimeAndMaxDrawDistance(int32 BoundIndex)
```

AST · строки 776–797

```
778 Объявляет — const IPrimitiveComponent* Component = ensure(Bounds4Components.IsValidIndex(BoundIndex)) ? Bounds4Components[BoundIndex] : nullptr;
779 Если (Component)
781   Объявляет — const int32 Bounds4Idx = BoundIndex / 4;
782   Объявляет — const int32 SubIdx = BoundIndex & 3;
783   Вызывает Bounds4[Bounds4Idx].UpdateLastRenderTime(SubIdx, Component->GetLastRenderTimeOnScreen())
786   Объявляет — const IPrimitiveComponent* LODParent = Component->GetLODParentPrimitive();
787   Если (LODParent)
789     Объявляет — const float MaxRangeSq = FRenderAssetInstanceView::GetMaxDrawDistSqWithLODParent( Component->GetBounds().Origin, LODParent->GetBounds().Origin, LODParent->GetMinDrawDistance(), LODParent->GetBounds().SphereRadius);
794     Вызывает Bounds4[Bounds4Idx].UpdateMaxDrawDistanceSquared(SubIdx, MaxRangeSq)
```

<a id="sym-1355611"></a>

## FRenderAssetInstanceState::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 799 · function

```
uint32 FRenderAssetInstanceState::GetAllocatedSize() const
```

AST · строки 799–816

```
801 Объявляет — int32 CompiledElementsSize = 0;
802 Цикл — for (TMap<const UStreamableRenderAsset*, TArray<FCompiledElement> >::TConstIterator It(CompiledRenderAssetMap); It; ++It)
804   Обновляет CompiledElementsSize операцией += с It.Value().GetAllocatedSize()
807 Возвращает Bounds4.GetAllocatedSize() + Bounds4Components.GetAllocatedSize() + Elements.GetAllocatedSize() + FreeBoundIndices.GetAllocatedSize() + FreeElementIndices.GetAllocatedSize() + RenderAssetMap.GetAllocatedSize() + CompiledRenderAssetMap.GetAllocatedSize() + CompiledElementsSize + CompiledNumForcedLODCompMap.GetAllocatedSize() + ComponentMap.GetAllocatedSize()
```

<a id="sym-1355612"></a>

## FRenderAssetInstanceState::CompileElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 818 · function

```
int32 FRenderAssetInstanceState::CompileElements()
```

AST · строки 818–894

```
820 Вызывает CompiledRenderAssetMap.Empty()
821 Вызывает CompiledNumForcedLODCompMap.Empty()
822 Записывает в MaxTexelFactor значение 0
824 Объявляет — TArray<const UStreamableRenderAsset*> RenderAssets;
825 Вызывает RenderAssets.Reserve(RenderAssetMap.Num())
828 Цикл — for (TMap<const UStreamableRenderAsset*, FRenderAssetDesc>::TConstIterator AssetIt(RenderAssetMap); AssetIt; ++AssetIt)
830   Объявляет — const UStreamableRenderAsset* Asset = AssetIt.Key();
831   Вызывает CompiledRenderAssetMap.Add(Asset)
832   Вызывает RenderAssets.Add(Asset)
835 Операция — struct FCompileElementsContext { float MaxTexelFactor = 0.0f; TArray<TPair<const UStreamableRenderAsset*, int32>> CompiledNumForcedLODCompArray; }
840 Объявляет — TArray<FCompileElementsContext> Contexts;
843 Объявляет — int32 MinBatchSize = 1;
844 Объявляет — bool bIsParallelForAllowed = FRenderAssetStreamingManager::IsParallelForAllowedDuringIncrementalUpdate(RenderAssets.Num(), MinBatchSize);
845 Вызывает ParallelForWithTaskContext(TEXT("CompileElements"), Contexts, RenderAssets.Num(), MinBatchSize, [this, &RenderAssets](FCompileElementsContext& Context, int32 Index) { const UStreamableRenderAsset* Asset = RenderAssets[Index]; const bool bIsNonTexture = Asset && !Asset->IsA<UTexture>(); TArray<FCompiledElement>& CompiledElemements = CompiledRenderAssetMap.FindChecked(Asset); int32 CompiledElementCount = 0; for (auto ElementIt = GetElementIterator(Asset); ElementIt; ++ElementIt) { ++CompiledElementCount; } CompiledElemements.AddUninitialized(CompiledElementCount); int32 CompiledNumForcedLODCompMapCount = 0; CompiledElementCount = 0; for (auto ElementIt = GetElementIterator(Asset); ElementIt; ++ElementIt) { const float TexelFactor = ElementIt.GetTexelFactor(); if (bIsNonTexture && TexelFactor < 0.f) { ++CompiledNumForcedLODCompMapCount; } // No need to care about force load as MaxTexelFactor is used to ignore far away levels. Context.MaxTexelFactor = FMath::Max(TexelFactor, Context.MaxTexelFactor); CompiledElemements[CompiledElementCount].BoundsIndex = ElementIt.GetBoundsIndex(); CompiledElemements[CompiledElementCount].TexelFactor = TexelFactor; CompiledElemements[CompiledElementCount].bForceLoad = ElementIt.GetForceLoad(); ++CompiledElementCount; } if (CompiledNumForcedLODCompMapCount > 0) { Context.CompiledNumForcedLODCompArray.Emplace(Asset, CompiledNumForcedLODCompMapCount); } }, bIsParallelForAllowed ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
885 Перебор — for (const FCompileElementsContext& Context : Contexts)
887   Записывает в MaxTexelFactor значение FMath::Max(MaxTexelFactor, Context.MaxTexelFactor)
888   Перебор — for (const TPair<const UStreamableRenderAsset*, int32>& Pair : Context.CompiledNumForcedLODCompArray)
890     Вызывает CompiledNumForcedLODCompMap.Add(Pair.Key, Pair.Value)
893 Возвращает CompiledRenderAssetMap.Num()
```

<a id="sym-1355613"></a>

## FRenderAssetInstanceState::CompileElements::__anon594d34980702

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 846 · function

```
FRenderAssetInstanceState::CompileElements::__anon594d34980702(FCompileElementsContext& Context, int32 Index)
```

Лямбда AST · строки 846–883

```
845 Захват лямбды — [this, &RenderAssets]
847 Объявляет — const UStreamableRenderAsset* Asset = RenderAssets[Index];
848 Объявляет — const bool bIsNonTexture = Asset && !Asset->IsA<UTexture>();
849 Объявляет — TArray<FCompiledElement>& CompiledElemements = CompiledRenderAssetMap.FindChecked(Asset);
851 Объявляет — int32 CompiledElementCount = 0;
852 Цикл — for (auto ElementIt = GetElementIterator(Asset); ElementIt; ++ElementIt)
854   Операция — ++CompiledElementCount
856 Вызывает CompiledElemements.AddUninitialized(CompiledElementCount)
858 Объявляет — int32 CompiledNumForcedLODCompMapCount = 0;
859 Записывает в CompiledElementCount значение 0
860 Цикл — for (auto ElementIt = GetElementIterator(Asset); ElementIt; ++ElementIt)
862   Объявляет — const float TexelFactor = ElementIt.GetTexelFactor();
864   Если (bIsNonTexture && TexelFactor < 0.f)
866     Операция — ++CompiledNumForcedLODCompMapCount
870   Записывает в Context.MaxTexelFactor значение FMath::Max(TexelFactor, Context.MaxTexelFactor)
872   Записывает в CompiledElemements[CompiledElementCount].BoundsIndex значение ElementIt.GetBoundsIndex()
873   Записывает в CompiledElemements[CompiledElementCount].TexelFactor значение TexelFactor
874   Записывает в CompiledElemements[CompiledElementCount].bForceLoad значение ElementIt.GetForceLoad()
876   Операция — ++CompiledElementCount
879 Если (CompiledNumForcedLODCompMapCount > 0)
881   Вызывает Context.CompiledNumForcedLODCompArray.Emplace(Asset, CompiledNumForcedLODCompMapCount)
```

<a id="sym-1355614"></a>

## FRenderAssetInstanceState::CheckRegistrationAndUnpackBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 896 · function

```
int32 FRenderAssetInstanceState::CheckRegistrationAndUnpackBounds(TArray<const IPrimitiveComponent * > & RemovedComponents)
```

AST · строки 896–922

```
898 Перебор — for (int32 BoundIndex : BoundsToUnpack)
900   Если (Bounds4Components.IsValidIndex(BoundIndex))
902     Если (const IPrimitiveComponent* Component = Bounds4Components[BoundIndex])
906       Если (Component->IsRegistered() && (!Component->IsRenderStateCreated() || Component->GetSceneProxy()))
908         Вызывает Bounds4[BoundIndex / 4].UnpackBounds(BoundIndex % 4, Component)
910       Иначе
912         Вызывает RemoveComponent(Component, nullptr)
913         Вызывает RemovedComponents.Add(Component)
919 Объявляет — const int32 NumSteps = BoundsToUnpack.Num();
920 Вызывает BoundsToUnpack.Empty()
921 Возвращает NumSteps
```

<a id="sym-1355615"></a>

## FRenderAssetInstanceState::MoveBound

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 924 · function

```
bool FRenderAssetInstanceState::MoveBound(int32 SrcBoundIndex,int32 DstBoundIndex)
```

AST · строки 924–972

```
926 Вызывает check(!HasCompiledElements() && !BoundsToUnpack.Num())
928 Если (Bounds4Components.IsValidIndex(DstBoundIndex) && Bounds4Components.IsValidIndex(SrcBoundIndex) && !Bounds4Components[DstBoundIndex] && Bounds4Components[SrcBoundIndex])
930   Объявляет — int32 FreeListIndex = FreeBoundIndices.Find(DstBoundIndex);
931   Если (FreeListIndex == INDEX_NONE)
933     Возвращает false
936   Записывает в FreeBoundIndices[FreeListIndex] значение SrcBoundIndex
938   Объявляет — const IPrimitiveComponent* Component = Bounds4Components[SrcBoundIndex];
941   Если (int32* ComponentLink = ComponentMap.Find(Component))
943     Объявляет — int32 ElementIndex = *ComponentLink;
944     Цикл с условием — while (ElementIndex != INDEX_NONE)
946       Объявляет — FElement& Element = Elements[ElementIndex];
949       Вызывает check(Element.Component == Component)
951       Если (Element.BoundsIndex == SrcBoundIndex)
953         Записывает в Element.BoundsIndex значение DstBoundIndex
955       Записывает в ElementIndex значение Element.NextComponentLink
960   Записывает в Bounds4Components[DstBoundIndex] значение Component
961   Записывает в Bounds4Components[SrcBoundIndex] значение nullptr
963   Вызывает UpdateBounds(DstBoundIndex)
964   Вызывает Bounds4[SrcBoundIndex / 4].Clear(SrcBoundIndex % 4)
966   Возвращает true
968 Иначе
970   Возвращает false
```

<a id="sym-1355616"></a>

## FRenderAssetInstanceState::TrimBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 974 · function

```
void FRenderAssetInstanceState::TrimBounds()
```

AST · строки 974–1035

```
977 Если (PendingRemoveComponents.Num() > 0)
979   Завершает вызов без значения
982 Объявляет — const int32 DefragThreshold = 8;
983 Вызывает check(NumBounds4() * 4 == NumBounds())
985 Объявляет — bool bUpdateFreeBoundIndices = false;
990 Объявляет — bool bDefragRangeIsFree = true;
991 Цикл с условием — while (bDefragRangeIsFree)
993   Объявляет — const int32 LowerBoundThreshold = NumBounds() - DefragThreshold;
994   Если (Bounds4Components.IsValidIndex(LowerBoundThreshold))
996     Цикл — for (int BoundIndex = LowerBoundThreshold; BoundIndex < NumBounds(); ++BoundIndex)
998       Если (Bounds4Components[BoundIndex])
1000         Записывает в bDefragRangeIsFree значение false
1001         Выходит из ближайшего цикла или switch — break;
1003       Иначе
1005         Вызывает checkSlow(FreeBoundIndices.Contains(BoundIndex))
1009     Если (bDefragRangeIsFree)
1011       Вызывает Bounds4.RemoveAt(Bounds4.Num() - DefragThreshold / 4, DefragThreshold / 4, EAllowShrinking::No)
1012       Вызывает Bounds4Components.RemoveAt(Bounds4Components.Num() - DefragThreshold, DefragThreshold, EAllowShrinking::No)
1013       Записывает в bUpdateFreeBoundIndices значение true
1016   Иначе
1018     Записывает в bDefragRangeIsFree значение false
1022 Если (bUpdateFreeBoundIndices)
1025   Цикл — for (int Index = 0; Index < FreeBoundIndices.Num(); ++Index)
1027     Если (FreeBoundIndices[Index] >= NumBounds())
1029       Вызывает FreeBoundIndices.RemoveAtSwap(Index)
1030       Операция — --Index
1033   Вызывает check(NumBounds4() * 4 == NumBounds())
```

<a id="sym-1355617"></a>

## FRenderAssetInstanceState::OffsetBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.cpp, строка 1037 · function

```
void FRenderAssetInstanceState::OffsetBounds(const FVector & Offset)
```

AST · строки 1037–1046

```
1039 Цикл — for (int32 BoundIndex = 0; BoundIndex < Bounds4Components.Num(); ++BoundIndex)
1041   Если (Bounds4Components[BoundIndex])
1043     Вызывает Bounds4[BoundIndex / 4].OffsetBounds(BoundIndex % 4, Offset)
```

<a id="sym-1355618"></a>

## FRenderAssetInstanceState::FPreAddRenderAssetElement::FPreAddRenderAssetElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 32 · function

```
FRenderAssetInstanceState::FPreAddRenderAssetElement::FPreAddRenderAssetElement(const UStreamableRenderAsset * InRenderAsset,float InMergedTexelFactor)
```

AST · строки 32–35

```
33 Инициализирует — : RenderAsset(InRenderAsset) , MergedTexelFactor(InMergedTexelFactor)
35 Пустое тело функции.
```

<a id="sym-1355619"></a>

## FRenderAssetInstanceState::FPreAddBounds::FPreAddBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 43 · function

```
FRenderAssetInstanceState::FPreAddBounds::FPreAddBounds(FBoxSphereBounds InInfoBounds,uint32 InPackedRelativeBox,bool bInIsPacked,const FVector & InRangeOrigin,float InMinDistanceSq,float InMinRangeSq,float InMaxRangeSq)
```

AST · строки 43–51

```
44 Инициализирует — : InfoBounds(InInfoBounds) , PackedRelativeBox(InPackedRelativeBox) , RangeOrigin(InRangeOrigin) , MinDistanceSq(InMinDistanceSq) , MinRangeSq(InMinRangeSq) , MaxRangeSq(InMaxRangeSq) , bIsPacked(bInIsPacked)
51 Пустое тело функции.
```

<a id="sym-1355620"></a>

## FRenderAssetInstanceState::FRenderAssetInstanceState

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 77 · prototype

```
FRenderAssetInstanceState::FRenderAssetInstanceState(bool bForDynamicInstances)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355577)

<a id="sym-1355621"></a>

## FRenderAssetInstanceState::PreAddComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 79 · prototype

```
void FRenderAssetInstanceState::PreAddComponent(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity,FPreAddComponentPayload & OutPayload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355593)

<a id="sym-1355622"></a>

## FRenderAssetInstanceState::PreAddComponentIgnoreBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 80 · prototype

```
void FRenderAssetInstanceState::PreAddComponentIgnoreBounds(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,FPreAddComponentIgnoreBoundsPayload & OutPayload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355598)

<a id="sym-1355623"></a>

## FRenderAssetInstanceState::AddComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 83 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponent(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355594)

Комментарий исходника

```
Will also remove bounds
```

<a id="sym-1355624"></a>

## FRenderAssetInstanceState::AddComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 84 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponent(const FPreAddComponentPayload & Payload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355591)

<a id="sym-1355625"></a>

## FRenderAssetInstanceState::AddComponents

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 85 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponents(const TArray<FRenderAssetInstanceState::FPreAddComponentPayload> & Payloads,TFunctionRef<void (const FRenderAssetInstanceState::FPreAddComponentPayload &,EAddComponentResult)> OnAddFailedFunc)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355590)

<a id="sym-1355626"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 88 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponentIgnoreBounds(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355600)

Комментарий исходника

```
Similar to AddComponent, but ignore the streaming data bounds. Used for dynamic components. A faster implementation that does less processing.
```

<a id="sym-1355627"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 89 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponentIgnoreBounds(const FPreAddComponentIgnoreBoundsPayload & Payload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355599)

<a id="sym-1355628"></a>

## FRenderAssetInstanceState::HasComponentReferences

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 91 · function

```
bool FRenderAssetInstanceState::HasComponentReferences(const IPrimitiveComponent * Component) const
```

Возвращает результат ComponentMap.Contains с аргументами Component. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает ComponentMap.Contains(Component)
```

<a id="sym-1355629"></a>

## FRenderAssetInstanceState::RemoveComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 95 · prototype

```
void FRenderAssetInstanceState::RemoveComponent(const IPrimitiveComponent * Component,FRemovedRenderAssetArray * RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355604)

Комментарий исходника

```
Clears all internal references to the component and remove any associated record (e.g. FElements, Bounds). If RemovedRenderAssets is not null,
render assets with all components removed will be added to the array.
```

<a id="sym-1355630"></a>

## FRenderAssetInstanceState::RemoveComponentReferences

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 99 · prototype

```
bool FRenderAssetInstanceState::RemoveComponentReferences(const IPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355605)

Комментарий исходника

```
Clears all internal references to the component. Dynamic instance state will also add an entry to the pending remove list which will be used
to remove the associated records (e.g. FElements, Bounds) when FlushPendingRemoveComponents is called.
```

<a id="sym-1355631"></a>

## FRenderAssetInstanceState::FlushPendingRemoveComponents

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 102 · prototype

```
void FRenderAssetInstanceState::FlushPendingRemoveComponents(FRemovedRenderAssetArray & RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355606)

Комментарий исходника

```
Remove any record associated with pending remove components. Returns an array of render assets with all components removed.
```

<a id="sym-1355632"></a>

## FRenderAssetInstanceState::ForEachReferencedComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 105 · function

```
void FRenderAssetInstanceState::ForEachReferencedComponent(CallableT && Callable) const
```

AST · строки 105–111

```
107 Перебор — for (const TPair<const IPrimitiveComponent*, int32>& Component : ComponentMap)
109   Вызывает Callable(Component.Key)
```

<a id="sym-1355633"></a>

## FRenderAssetInstanceState::UpdateBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 113 · prototype

```
void FRenderAssetInstanceState::UpdateBounds(const IPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355607)

<a id="sym-1355634"></a>

## FRenderAssetInstanceState::UpdateBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 114 · prototype

```
bool FRenderAssetInstanceState::UpdateBounds(int32 BoundIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355608)

<a id="sym-1355635"></a>

## FRenderAssetInstanceState::ConditionalUpdateBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 115 · prototype

```
bool FRenderAssetInstanceState::ConditionalUpdateBounds(int32 BoundIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355609)

<a id="sym-1355636"></a>

## FRenderAssetInstanceState::UpdateLastRenderTimeAndMaxDrawDistance

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 116 · prototype

```
void FRenderAssetInstanceState::UpdateLastRenderTimeAndMaxDrawDistance(int32 BoundIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355610)

<a id="sym-1355637"></a>

## FRenderAssetInstanceState::GetAllocatedSize

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 118 · prototype

```
uint32 FRenderAssetInstanceState::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355611)

<a id="sym-1355638"></a>

## FRenderAssetInstanceState::CompileElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 121 · prototype

```
int32 FRenderAssetInstanceState::CompileElements()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355612)

Комментарий исходника

```
Generate the compiled elements.
```

<a id="sym-1355639"></a>

## FRenderAssetInstanceState::CheckRegistrationAndUnpackBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 122 · prototype

```
int32 FRenderAssetInstanceState::CheckRegistrationAndUnpackBounds(TArray<const IPrimitiveComponent * > & RemovedComponents)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355614)

<a id="sym-1355640"></a>

## FRenderAssetInstanceState::MoveBound

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 125 · prototype

```
bool FRenderAssetInstanceState::MoveBound(int32 SrcBoundIndex,int32 DstBoundIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355615)

Комментарий исходника

```
Move around one bound to free the last bound indices. This allows to keep the number of dynamic bounds low.
```

<a id="sym-1355641"></a>

## FRenderAssetInstanceState::TrimBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 126 · prototype

```
void FRenderAssetInstanceState::TrimBounds()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355616)

<a id="sym-1355642"></a>

## FRenderAssetInstanceState::OffsetBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 127 · prototype

```
void FRenderAssetInstanceState::OffsetBounds(const FVector & Offset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355617)

<a id="sym-1355643"></a>

## FRenderAssetInstanceState::NumBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 129 · function

```
int32 FRenderAssetInstanceState::NumBounds() const
```

Возвращает результат Bounds4Components.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает Bounds4Components.Num()
```

<a id="sym-1355644"></a>

## FRenderAssetInstanceState::HasComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 130 · function

```
bool FRenderAssetInstanceState::HasComponent(int32 BoundIndex) const
```

AST · строки 130–130

```
130 Возвращает Bounds4Components[BoundIndex] != nullptr
```

<a id="sym-1355645"></a>

## FRenderAssetInstanceState::RemoveComponentByHandle

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 135 · prototype

```
void FRenderAssetInstanceState::RemoveComponentByHandle(FRemovedComponentHandle ElementIndex,FRemovedRenderAssetArray * RemovedRenderAssets)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355603)

<a id="sym-1355646"></a>

## FRenderAssetInstanceState::AddElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 137 · prototype

```
void FRenderAssetInstanceState::AddElement(const IPrimitiveComponent * Component,const UStreamableRenderAsset * Asset,int BoundsIndex,float TexelFactor,bool bForceLoad,int32 * & ComponentLink)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355581)

<a id="sym-1355647"></a>

## FRenderAssetInstanceState::RemoveElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 139 · prototype

```
void FRenderAssetInstanceState::RemoveElement(int32 ElementIndex,int32 & NextComponentLink,int32 & BoundsIndex,const UStreamableRenderAsset * & Asset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355582)

Комментарий исходника

```
Returns the next elements using the same component.
```

<a id="sym-1355648"></a>

## FRenderAssetInstanceState::AddBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 141 · prototype

```
int32 FRenderAssetInstanceState::AddBounds(const FBoxSphereBounds & Bounds,uint32 PackedRelativeBox,const IPrimitiveComponent * Component,float LastRenderTime,const FVector4 & RangeOrigin,float MinDistanceSq,float MinRangeSq,float MaxRangeSq)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355579)

<a id="sym-1355649"></a>

## FRenderAssetInstanceState::AddBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 142 · prototype

```
int32 FRenderAssetInstanceState::AddBounds(const IPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355578)

<a id="sym-1355650"></a>

## FRenderAssetInstanceState::RemoveBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 143 · prototype

```
void FRenderAssetInstanceState::RemoveBounds(int32 Index)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355580)

<a id="sym-1355651"></a>

## FRenderAssetInstanceState::AddComponentInternal

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 145 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponentInternal(const FPreAddComponentPayload & Payload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355592)

<a id="sym-1355652"></a>

## FRenderAssetInstanceState::AddComponentInternal

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 146 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponentInternal(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,float MaxAllowedUIDensity,FRenderAssetInstanceState * State,FPreAddComponentPayload * OutPreAddPayload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355595)

<a id="sym-1355653"></a>

## FRenderAssetInstanceState::AddComponentIgnoreBoundsInternal

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 147 · prototype

```
EAddComponentResult FRenderAssetInstanceState::AddComponentIgnoreBoundsInternal(const IPrimitiveComponent * Component,FStreamingTextureLevelContext & LevelContext,FRenderAssetInstanceState * State,FPreAddComponentIgnoreBoundsPayload * OutPreAddPayload)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355601)

<a id="sym-1355654"></a>

## FRenderAssetInstanceState::AddRenderAssetElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 149 · prototype

```
void FRenderAssetInstanceState::AddRenderAssetElements(const IPrimitiveComponent * Component,const TArray<FPreAddRenderAssetElement> & RenderAssetElements,int32 BoundsIndex,int32 * & ComponentLink)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355584)

<a id="sym-1355655"></a>

## FRenderAssetInstanceState::AddRenderAssetElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 150 · prototype

```
void FRenderAssetInstanceState::AddRenderAssetElements(const IPrimitiveComponent * Component,const TArrayView<FStreamingRenderAssetPrimitiveInfo> & RenderAssetInstanceInfos,int32 BoundsIndex,int32 * & ComponentLink)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355588)

<a id="sym-1355656"></a>

## FRenderAssetInstanceStateTaskSync::FRenderAssetInstanceStateTaskSync

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 186 · function

```
FRenderAssetInstanceStateTaskSync::FRenderAssetInstanceStateTaskSync()
```

AST · строки 186–188

```
187 Инициализирует — : FRenderAssetInstanceStateTaskSync(false)
188 Пустое тело функции.
```

<a id="sym-1355657"></a>

## FRenderAssetInstanceStateTaskSync::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 190 · function

```
void FRenderAssetInstanceStateTaskSync::Sync()
```

Передаёт управление Tasks.SyncResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает Tasks.SyncResults()
```

<a id="sym-1355658"></a>

## FRenderAssetInstanceStateTaskSync::SyncAndGetState

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 195 · function

```
FRenderAssetInstanceState * FRenderAssetInstanceStateTaskSync::SyncAndGetState()
```

Границы Ctags · строки 195–199

```
197 Вызывает Tasks.SyncResults()
198 Возвращает State.GetReference()
```

<a id="sym-1355659"></a>

## FRenderAssetInstanceStateTaskSync::GetState

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 202 · function

```
const FRenderAssetInstanceState * FRenderAssetInstanceStateTaskSync::GetState() const
```

Возвращает результат State.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает State.GetReference()
```

<a id="sym-1355660"></a>

## FRenderAssetInstanceStateTaskSync::GetStateUnsafe

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 208 · function

```
FRenderAssetInstanceState * FRenderAssetInstanceStateTaskSync::GetStateUnsafe()
```

Возвращает результат State.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–211

```
210 Возвращает State.GetReference()
```

<a id="sym-1355661"></a>

## FRenderAssetInstanceStateTaskSync::GetTasks

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 213 · function

```
TTasks & FRenderAssetInstanceStateTaskSync::GetTasks()
```

Границы Ctags · строки 213–213

```
213 Возвращает Tasks
```

<a id="sym-1355662"></a>

## FRenderAssetInstanceStateTaskSync::GetTasks

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 214 · function

```
const TTasks & FRenderAssetInstanceStateTaskSync::GetTasks() const
```

Границы Ctags · строки 214–214

```
214 Возвращает Tasks
```

<a id="sym-1355663"></a>

## FRenderAssetInstanceStateTaskSync::FRenderAssetInstanceStateTaskSync

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 217 · function

```
FRenderAssetInstanceStateTaskSync::FRenderAssetInstanceStateTaskSync(bool bForDynamicInstances)
```

AST · строки 217–219

```
218 Инициализирует — : State(new FRenderAssetInstanceState(bForDynamicInstances))
219 Пустое тело функции.
```

<a id="sym-1355664"></a>

## FRenderAssetDynamicInstanceStateTaskSync::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 231 · prototype

```
FRenderAssetDynamicInstanceStateTaskSync::DECLARE_DELEGATE_OneParam(FOnSyncDone,const FRemovedRenderAssetArray &)
```

Явное объявление · строки 231–231

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSyncDone,const FRemovedRenderAssetArray &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1355665"></a>

## FRenderAssetDynamicInstanceStateTaskSync::FRenderAssetDynamicInstanceStateTaskSync

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 233 · function

```
FRenderAssetDynamicInstanceStateTaskSync::FRenderAssetDynamicInstanceStateTaskSync(FOnSyncDone && InOnSyncDoneDelegate)
```

AST · строки 233–236

```
234 Инициализирует — : Super(true) , OnSyncDoneDelegate(InOnSyncDoneDelegate)
236 Пустое тело функции.
```

<a id="sym-1355666"></a>

## FRenderAssetDynamicInstanceStateTaskSync::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 238 · function

```
void FRenderAssetDynamicInstanceStateTaskSync::Sync()
```

AST · строки 238–246

```
240 Вызывает check(IsInGameThread())
242 Вызывает Super::Tasks.SyncResults()
243 Объявляет — FRemovedRenderAssetArray RemovedRenderAssets;
244 Вызывает Super::State->FlushPendingRemoveComponents(RemovedRenderAssets)
245 Вызывает OnSyncDoneDelegate.Execute(RemovedRenderAssets)
```

<a id="sym-1355667"></a>

## FRenderAssetDynamicInstanceStateTaskSync::SyncAndGetState

Source/Runtime/Engine/Private/Streaming/TextureInstanceState.h, строка 248 · function

```
FRenderAssetInstanceState * FRenderAssetDynamicInstanceStateTaskSync::SyncAndGetState()
```

AST · строки 248–252

```
250 Вызывает Sync()
251 Возвращает Super::State.GetReference()
```

<a id="sym-1355668"></a>

## RenderAssetInstanceTask::FRefreshVisibility::FRefreshVisibility

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 13 · function

```
RenderAssetInstanceTask::FRefreshVisibility::FRefreshVisibility(const FOnWorkDone & InOnWorkDoneDelegate)
```

AST · строки 13–18

```
14 Инициализирует — : OnWorkDoneDelegate(InOnWorkDoneDelegate) , BeginIndex(INDEX_NONE) , EndIndex(INDEX_NONE)
17 Пустое тело функции.
```

<a id="sym-1355669"></a>

## RenderAssetInstanceTask::FRefreshVisibility::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 20 · function

```
void RenderAssetInstanceTask::FRefreshVisibility::Init(FRenderAssetInstanceState * InState,int32 InBeginIndex,int32 InEndIndex)
```

AST · строки 20–25

```
22 Записывает в State значение InState
23 Записывает в BeginIndex значение InBeginIndex
24 Записывает в EndIndex значение InEndIndex
```

<a id="sym-1355670"></a>

## RenderAssetInstanceTask::FRefreshVisibility::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 27 · function

```
void RenderAssetInstanceTask::FRefreshVisibility::operator ()(bool bAsync)
```

AST · строки 27–33

```
29 Цикл — for (int32 Index = BeginIndex; Index < EndIndex; ++Index)
31   Вызывает State->UpdateLastRenderTimeAndMaxDrawDistance(Index)
```

<a id="sym-1355671"></a>

## RenderAssetInstanceTask::FRefreshVisibility::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 35 · function

```
void RenderAssetInstanceTask::FRefreshVisibility::Sync()
```

AST · строки 35–39

```
37 Вызывает OnWorkDoneDelegate.Execute(BeginIndex, EndIndex)
38 Вызывает State.SafeRelease()
```

<a id="sym-1355672"></a>

## RenderAssetInstanceTask::FRefreshFull::FRefreshFull

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 41 · function

```
RenderAssetInstanceTask::FRefreshFull::FRefreshFull(const FOnWorkDone & InOnWorkDoneDelegate)
```

AST · строки 41–48

```
42 Инициализирует — : OnWorkDoneDelegate(InOnWorkDoneDelegate) , FirstFreeBound(INDEX_NONE) , LastUsedBound(INDEX_NONE) , BeginIndex(INDEX_NONE) , EndIndex(INDEX_NONE)
47 Пустое тело функции.
```

<a id="sym-1355673"></a>

## RenderAssetInstanceTask::FRefreshFull::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 50 · function

```
void RenderAssetInstanceTask::FRefreshFull::Init(FRenderAssetInstanceState * InState,int32 InBeginIndex,int32 InEndIndex)
```

AST · строки 50–59

```
52 Вызывает check(!SkippedIndices.Num())
54 Записывает в State значение InState
55 Записывает в FirstFreeBound значение INDEX_NONE
56 Записывает в LastUsedBound значение INDEX_NONE
57 Записывает в BeginIndex значение InBeginIndex
58 Записывает в EndIndex значение InEndIndex
```

<a id="sym-1355674"></a>

## RenderAssetInstanceTask::FRefreshFull::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 61 · function

```
void RenderAssetInstanceTask::FRefreshFull::operator ()(bool bAsync)
```

AST · строки 61–105

```
63 Если (BeginIndex > 0 && !State->HasComponent(BeginIndex - 1))
66   Записывает в FirstFreeBound значение BeginIndex - 1
69 Если (bAsync)
71   Цикл — for (int32 Index = BeginIndex; Index < EndIndex; ++Index)
73     Если (State->ConditionalUpdateBounds(Index))
75       Записывает в LastUsedBound значение Index
77     Иначе
79       Если (State->HasComponent(Index))
81         Вызывает SkippedIndices.Add(Index)
82         Записывает в LastUsedBound значение Index
84       Иначе
84         Если (FirstFreeBound == INDEX_NONE)
86           Записывает в FirstFreeBound значение Index
91 Иначе
93   Цикл — for (int32 Index = BeginIndex; Index < EndIndex; ++Index)
95     Если (State->UpdateBounds(Index))
97       Записывает в LastUsedBound значение Index
99     Иначе
99       Если (FirstFreeBound == INDEX_NONE)
101         Записывает в FirstFreeBound значение Index
```

<a id="sym-1355675"></a>

## RenderAssetInstanceTask::FRefreshFull::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 107 · function

```
void RenderAssetInstanceTask::FRefreshFull::Sync()
```

AST · строки 107–112

```
109 Вызывает OnWorkDoneDelegate.Execute(BeginIndex, EndIndex, SkippedIndices, FirstFreeBound, LastUsedBound)
110 Вызывает State.SafeRelease()
111 Вызывает SkippedIndices.Reset()
```

<a id="sym-1355676"></a>

## RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 114 · function

```
void RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::operator ()(bool bAsync)
```

AST · строки 114–139

```
116 Объявляет — TArray<float> TexelFactors;
117 Цикл — for (auto TextureIt = State->GetRenderAssetIterator(); TextureIt; ++TextureIt)
119   Объявляет — const UStreamableRenderAsset* Texture = *TextureIt;
120   Объявляет — const int32 TextureLODGroup = TextureIt.GetLODGroup();
121   Если (TextureLODGroup == TEXTUREGROUP_Lightmap || TextureLODGroup == TEXTUREGROUP_Shadowmap)
123     Вызывает TexelFactors.Reset()
124     Цикл — for (auto ElementIt = State->GetElementIterator(Texture); ElementIt ; ++ElementIt)
126       Вызывает TexelFactors.Push(ElementIt.GetTexelFactor())
128     Вызывает TexelFactors.Sort()
130     Объявляет — const float MinTexelFactor = TexelFactors[FMath::FloorToInt(TexelFactors.Num() * 0.2f)];
131     Объявляет — const float MaxTexelFactor = TexelFactors[FMath::FloorToInt(TexelFactors.Num() * 0.8f)];
133     Цикл — for (auto ElementIt = State->GetElementIterator(Texture); ElementIt ; ++ElementIt)
135       Вызывает ElementIt.ClampTexelFactor(MinTexelFactor, MaxTexelFactor)
```

<a id="sym-1355677"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 141 · function

```
void RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::operator ()(bool bAsync)
```

AST · строки 141–149

```
145 Записывает в View значение FRenderAssetInstanceView::CreateViewWithUninitializedBounds(State.GetReference())
148 Вызывает ViewToRelease.SafeRelease()
```

<a id="sym-1355678"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 151 · function

```
void RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::Sync()
```

AST · строки 151–157

```
153 Вызывает OnWorkDoneDelegate.Execute(View.GetReference())
154 Вызывает View.SafeRelease()
155 Вызывает State.SafeRelease()
156 Вызывает ViewToRelease.SafeRelease()
```

<a id="sym-1355679"></a>

## RenderAssetInstanceTask::FDoWorkTask::ProcessTasks

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 160 · function

```
void RenderAssetInstanceTask::FDoWorkTask::ProcessTasks(TArray<TRefCountPtr<TTask>> & Tasks)
```

AST · строки 160–176

```
162 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
164   Объявляет — TTask* Task = Tasks[Index].GetReference();
166   Если (Task->GetRefCount() == 1)
168     Вызывает Tasks.RemoveAtSwap(Index)
169     Операция — --Index
171   Иначе
173     Вызывает Task->TryWork(true)
```

<a id="sym-1355680"></a>

## RenderAssetInstanceTask::FDoWorkTask::DoWork

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.cpp, строка 178 · function

```
void RenderAssetInstanceTask::FDoWorkTask::DoWork()
```

AST · строки 178–205

```
180 Вызывает LLM_SCOPE(ELLMTag::Textures)
181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RenderAssetInstanceTask)
184 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSimpleStreamableAssetManager)
185 Вызывает FSimpleStreamableAssetManager::Process()
190 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RefreshFull)
191 Вызывает ProcessTasks(RefreshFullTasks)
194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateViewWithUninitializedBounds)
195 Вызывает ProcessTasks(CreateViewWithUninitializedBoundsTasks)
198 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RefreshVisibility)
199 Вызывает ProcessTasks(RefreshVisibilityTasks)
202 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NormalizeLightmapTexelFactor)
203 Вызывает ProcessTasks(NormalizeLightmapTexelFactorTasks)
```

<a id="sym-1355681"></a>

## RenderAssetInstanceTask::TDoWorkTask::TDoWorkTask

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 30 · function

```
RenderAssetInstanceTask::TDoWorkTask::TDoWorkTask(T &&...Args)
```

AST · строки 30–30

```
30 Инициализирует — : Work(Forward<T>(Args)...), TaskState(TS_Done)
30 Пустое тело функции.
```

<a id="sym-1355682"></a>

## RenderAssetInstanceTask::TDoWorkTask::~TDoWorkTask

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 32 · prototype

```
RenderAssetInstanceTask::TDoWorkTask::~TDoWorkTask()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355683"></a>

## RenderAssetInstanceTask::TDoWorkTask::TryWork

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 35 · function

```
void RenderAssetInstanceTask::TDoWorkTask::TryWork(bool bAsync)
```

AST · строки 35–43

```
38 Если (FPlatformAtomics::InterlockedCompareExchange(&TaskState, TS_WorkInProgress, TS_WorkPending) == TS_WorkPending)
40   Вызывает Work(bAsync)
41   Записывает в TaskState значение TS_SyncPending
```

<a id="sym-1355684"></a>

## RenderAssetInstanceTask::TDoWorkTask::TrySync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 46 · function

```
void RenderAssetInstanceTask::TDoWorkTask::TrySync()
```

AST · строки 46–57

```
48 Если (TaskState != TS_Done)
50   Цикл с условием — while (TaskState != TS_SyncPending)
52     Вызывает FPlatformProcess::Sleep(0)
54   Вызывает Work.Sync()
56 Записывает в TaskState значение TS_Done
```

<a id="sym-1355685"></a>

## RenderAssetInstanceTask::TDoWorkTask::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 61 · function

```
void RenderAssetInstanceTask::TDoWorkTask::Init(T &&...Args)
```

AST · строки 61–66

```
63 Вызывает check(TaskState == TS_Done)
64 Вызывает Work.Init(Forward<T>(Args)...)
65 Записывает в TaskState значение TS_WorkPending
```

<a id="sym-1355686"></a>

## RenderAssetInstanceTask::FRefreshVisibility::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 79 · prototype

```
RenderAssetInstanceTask::FRefreshVisibility::DECLARE_DELEGATE_TwoParams(FOnWorkDone,int32,int32)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWorkDone,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1355687"></a>

## RenderAssetInstanceTask::FRefreshVisibility::FRefreshVisibility

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 81 · prototype

```
RenderAssetInstanceTask::FRefreshVisibility::FRefreshVisibility(const FOnWorkDone & InOnWorkDoneDelegate)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355668)

<a id="sym-1355688"></a>

## RenderAssetInstanceTask::FRefreshVisibility::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 82 · prototype

```
void RenderAssetInstanceTask::FRefreshVisibility::Init(FRenderAssetInstanceState * InState,int32 InBeginIndex,int32 InEndIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355669)

<a id="sym-1355689"></a>

## RenderAssetInstanceTask::FRefreshVisibility::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 83 · prototype

```
void RenderAssetInstanceTask::FRefreshVisibility::operator ()(bool bAsync)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355670)

<a id="sym-1355690"></a>

## RenderAssetInstanceTask::FRefreshVisibility::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 84 · prototype

```
void RenderAssetInstanceTask::FRefreshVisibility::Sync()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355671)

<a id="sym-1355691"></a>

## RenderAssetInstanceTask::FRefreshFull::DECLARE_DELEGATE_FiveParams

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 103 · prototype

```
RenderAssetInstanceTask::FRefreshFull::DECLARE_DELEGATE_FiveParams(FOnWorkDone,int32,int32,const TArray<int32> &,int32,int32)
```

Явное объявление · строки 103–103

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWorkDone,int32,int32,const TArray<int32> &,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1355692"></a>

## RenderAssetInstanceTask::FRefreshFull::FRefreshFull

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 105 · prototype

```
RenderAssetInstanceTask::FRefreshFull::FRefreshFull(const FOnWorkDone & InOnWorkDoneDelegate)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355672)

<a id="sym-1355693"></a>

## RenderAssetInstanceTask::FRefreshFull::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 106 · prototype

```
void RenderAssetInstanceTask::FRefreshFull::Init(FRenderAssetInstanceState * InState,int32 InBeginIndex,int32 InEndIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355673)

<a id="sym-1355694"></a>

## RenderAssetInstanceTask::FRefreshFull::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 107 · prototype

```
void RenderAssetInstanceTask::FRefreshFull::operator ()(bool bAsync)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355674)

<a id="sym-1355695"></a>

## RenderAssetInstanceTask::FRefreshFull::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 108 · prototype

```
void RenderAssetInstanceTask::FRefreshFull::Sync()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355675)

<a id="sym-1355696"></a>

## RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 133 · function

```
void RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::Init(FRenderAssetInstanceState * InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в State значение InState
```

<a id="sym-1355697"></a>

## RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 134 · prototype

```
void RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::operator ()(bool bAsync)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355676)

<a id="sym-1355698"></a>

## RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 135 · function

```
void RenderAssetInstanceTask::FNormalizeLightmapTexelFactor::Sync()
```

Передаёт управление State.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–135

```
135 Вызывает State.SafeRelease()
```

<a id="sym-1355699"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 147 · prototype

```
RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::DECLARE_DELEGATE_OneParam(FOnWorkDone,FRenderAssetInstanceView *)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWorkDone,FRenderAssetInstanceView *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1355700"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::FCreateViewWithUninitializedBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 149 · function

```
RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::FCreateViewWithUninitializedBounds(const FOnWorkDone & InOnWorkDoneDelegate)
```

AST · строки 149–149

```
149 Инициализирует — : OnWorkDoneDelegate(InOnWorkDoneDelegate)
149 Пустое тело функции.
```

<a id="sym-1355701"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::Init

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 150 · function

```
void RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::Init(const FRenderAssetInstanceState * InState,const FRenderAssetInstanceView * InViewToRelease)
```

AST · строки 150–154

```
152 Записывает в State значение InState
153 Записывает в ViewToRelease значение InViewToRelease
```

<a id="sym-1355702"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::operator ()

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 156 · prototype

```
void RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::operator ()(bool bAsync)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355677)

<a id="sym-1355703"></a>

## RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::Sync

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 157 · prototype

```
void RenderAssetInstanceTask::FCreateViewWithUninitializedBounds::Sync()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355678)

<a id="sym-1355704"></a>

## RenderAssetInstanceTask::FDoWorkTask::DoWork

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 180 · prototype

```
void RenderAssetInstanceTask::FDoWorkTask::DoWork()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355680)

<a id="sym-1355705"></a>

## RenderAssetInstanceTask::FDoWorkTask::Add

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 182 · function

```
void RenderAssetInstanceTask::FDoWorkTask::Add(FRefreshFullTask * RefreshFullTask)
```

Передаёт управление RefreshFullTasks.Add с аргументами RefreshFullTask. Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает RefreshFullTasks.Add(RefreshFullTask)
```

<a id="sym-1355706"></a>

## RenderAssetInstanceTask::FDoWorkTask::Add

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 183 · function

```
void RenderAssetInstanceTask::FDoWorkTask::Add(FRefreshVisibilityTask * RefreshVisibilityTask)
```

Передаёт управление RefreshVisibilityTasks.Add с аргументами RefreshVisibilityTask. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает RefreshVisibilityTasks.Add(RefreshVisibilityTask)
```

<a id="sym-1355707"></a>

## RenderAssetInstanceTask::FDoWorkTask::Add

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 184 · function

```
void RenderAssetInstanceTask::FDoWorkTask::Add(FNormalizeLightmapTexelFactorTask * NormalizeLightmapTexelFactorTask)
```

Передаёт управление NormalizeLightmapTexelFactorTasks.Add с аргументами NormalizeLightmapTexelFactorTask. Сам вызов записан как отдельная инструкция.

AST · строки 184–184

```
184 Вызывает NormalizeLightmapTexelFactorTasks.Add(NormalizeLightmapTexelFactorTask)
```

<a id="sym-1355708"></a>

## RenderAssetInstanceTask::FDoWorkTask::Add

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 185 · function

```
void RenderAssetInstanceTask::FDoWorkTask::Add(FCreateViewWithUninitializedBoundsTask * CreateViewWithUninitializedBoundsTask)
```

Передаёт управление CreateViewWithUninitializedBoundsTasks.Add с аргументами CreateViewWithUninitializedBoundsTask. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает CreateViewWithUninitializedBoundsTasks.Add(CreateViewWithUninitializedBoundsTask)
```

<a id="sym-1355709"></a>

## RenderAssetInstanceTask::FDoWorkTask::GetStatId

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 187 · function

```
TStatId RenderAssetInstanceTask::FDoWorkTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCreateViewWithUninitializedBounds, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 187–187

```
187 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCreateViewWithUninitializedBounds, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1355710"></a>

## RenderAssetInstanceTask::FDoWorkTask::ProcessTasks

Source/Runtime/Engine/Private/Streaming/TextureInstanceTask.h, строка 192 · prototype

```
void RenderAssetInstanceTask::FDoWorkTask::ProcessTasks(TArray<TRefCountPtr<TTask>> & Tasks)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355679)

<a id="sym-1355711"></a>

## FBounds4::Set

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 14 · function

```
void FBounds4::Set(int32 Index,const FBoxSphereBounds & InBounds,uint32 InPackedRelativeBox,float InLastRenderTime,const FVector & InRangeOrigin,float InMinDistanceSq,float InMinRangeSq,float InMaxRangeSq)
```

Передаёт управление Set с аргументами Index, InBounds, InPackedRelativeBox, InBounds.SphereRadius, InLastRenderTime, InRangeOrigin, InMinDistanceSq, InMinRangeSq, InMaxRangeSq. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Set(Index, InBounds, InPackedRelativeBox, InBounds.SphereRadius, InLastRenderTime, InRangeOrigin, InMinDistanceSq, InMinRangeSq, InMaxRangeSq)
```

<a id="sym-1355712"></a>

## FBounds4::Set

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 18 · function

```
void FBounds4::Set(int32 Index,const FBoxSphereBounds & InBounds,uint32 InPackedRelativeBox,float InRadiusOrComponentScale,float InLastRenderTime,const FVector & InRangeOrigin,float InMinDistanceSq,float InMinRangeSq,float InMaxRangeSq)
```

AST · строки 18–37

```
20 Вызывает check(Index >= 0 && Index < 4)
22 Записывает в OriginX.Component(Index) значение InBounds.Origin.X
23 Записывает в OriginY.Component(Index) значение InBounds.Origin.Y
24 Записывает в OriginZ.Component(Index) значение InBounds.Origin.Z
25 Записывает в RangeOriginX.Component(Index) значение InRangeOrigin.X
26 Записывает в RangeOriginY.Component(Index) значение InRangeOrigin.Y
27 Записывает в RangeOriginZ.Component(Index) значение InRangeOrigin.Z
28 Записывает в ExtentX.Component(Index) значение InBounds.BoxExtent.X
29 Записывает в ExtentY.Component(Index) значение InBounds.BoxExtent.Y
30 Записывает в ExtentZ.Component(Index) значение InBounds.BoxExtent.Z
31 Записывает в RadiusOrComponentScale.Component(Index) значение InRadiusOrComponentScale
32 Записывает в PackedRelativeBox[Index] значение InPackedRelativeBox
33 Записывает в MinDistanceSq.Component(Index) значение InMinDistanceSq
34 Записывает в MinRangeSq.Component(Index) значение InMinRangeSq
35 Записывает в MaxRangeSq.Component(Index) значение InMaxRangeSq
36 Записывает в LastRenderTime.Component(Index) значение InLastRenderTime
```

<a id="sym-1355713"></a>

## FBounds4::UnpackBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 39 · function

```
void FBounds4::UnpackBounds(int32 Index,const IPrimitiveComponent * Component)
```

AST · строки 39–70

```
41 Вызывает check(Component)
42 Вызывает check(Index >= 0 && Index < 4)
44 Если (PackedRelativeBox[Index])
46   Объявляет — const FBoxSphereBounds& ComponentBounds = Component->GetBounds();
48   Объявляет — FBoxSphereBounds SubBounds;
49   Вызывает UnpackRelativeBox(ComponentBounds, PackedRelativeBox[Index], SubBounds)
52   Объявляет — float MinDistance2 = 0, MinRange2 = 0, MaxRange2 = FLT_MAX;
53   Вызывает FRenderAssetInstanceView::GetDistanceAndRange(Component, SubBounds, MinDistance2, MinRange2, MaxRange2)
55   Записывает в OriginX.Component(Index) значение SubBounds.Origin.X
56   Записывает в OriginY.Component(Index) значение SubBounds.Origin.Y
57   Записывает в OriginZ.Component(Index) значение SubBounds.Origin.Z
58   Записывает в RangeOriginX.Component(Index) значение ComponentBounds.Origin.X
59   Записывает в RangeOriginY.Component(Index) значение ComponentBounds.Origin.Y
60   Записывает в RangeOriginZ.Component(Index) значение ComponentBounds.Origin.Z
61   Записывает в ExtentX.Component(Index) значение SubBounds.BoxExtent.X
62   Записывает в ExtentY.Component(Index) значение SubBounds.BoxExtent.Y
63   Записывает в ExtentZ.Component(Index) значение SubBounds.BoxExtent.Z
64   Записывает в RadiusOrComponentScale.Component(Index) значение SubBounds.SphereRadius
65   Записывает в PackedRelativeBox[Index] значение PackedRelativeBox_Identity
66   Записывает в MinDistanceSq.Component(Index) значение MinDistance2
67   Записывает в MinRangeSq.Component(Index) значение MinRange2
68   Записывает в MaxRangeSq.Component(Index) значение MaxRange2
```

<a id="sym-1355714"></a>

## FBounds4::FullUpdate

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 73 · function

```
void FBounds4::FullUpdate(int32 Index,const FVector & NewOrigin,const FVector & NewBoxExtent,float NewSphereRadius,float InLastRenderTime)
```

AST · строки 73–92

```
75 Вызывает check(Index >= 0 && Index < 4)
77 Записывает в OriginX.Component(Index) значение NewOrigin.X
78 Записывает в OriginY.Component(Index) значение NewOrigin.Y
79 Записывает в OriginZ.Component(Index) значение NewOrigin.Z
80 Записывает в RangeOriginX.Component(Index) значение NewOrigin.X
81 Записывает в RangeOriginY.Component(Index) значение NewOrigin.Y
82 Записывает в RangeOriginZ.Component(Index) значение NewOrigin.Z
83 Записывает в ExtentX.Component(Index) значение NewBoxExtent.X
84 Записывает в ExtentY.Component(Index) значение NewBoxExtent.Y
85 Записывает в ExtentZ.Component(Index) значение NewBoxExtent.Z
86 Записывает в RadiusOrComponentScale.Component(Index) значение NewSphereRadius
87 Записывает в PackedRelativeBox[Index] значение PackedRelativeBox_Identity
88 Записывает в MinDistanceSq.Component(Index) значение 0
89 Записывает в MinRangeSq.Component(Index) значение 0
90 Записывает в MaxRangeSq.Component(Index) значение FLT_MAX
91 Записывает в LastRenderTime.Component(Index) значение InLastRenderTime
```

<a id="sym-1355715"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::FRenderAssetLinkConstIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 94 · function

```
FRenderAssetInstanceView::FRenderAssetLinkConstIterator::FRenderAssetLinkConstIterator(const FRenderAssetInstanceView & InState,const UStreamableRenderAsset * InAsset)
```

Границы Ctags · строки 94–103

```
98 Объявляет — const FRenderAssetDesc* AssetDesc = State.RenderAssetMap.Find(InAsset);
99 Если (AssetDesc)
101   Записывает в CurrElementIndex значение AssetDesc->HeadLink
```

<a id="sym-1355716"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 105 · function

```
FBoxSphereBounds FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetBounds() const
```

Границы Ctags · строки 105–126

```
107 Объявляет — FBoxSphereBounds Bounds(ForceInitToZero);
109 Объявляет — int32 BoundsIndex = State.Elements[CurrElementIndex].BoundsIndex;
110 Если (State.Bounds4.IsValidIndex(BoundsIndex / 4))
112   Объявляет — const FBounds4& TheBounds4 = State.Bounds4[BoundsIndex / 4];
113   Объявляет — int32 Index = BoundsIndex % 4;
115   Записывает в Bounds.Origin.X значение TheBounds4.OriginX[Index]
116   Записывает в Bounds.Origin.Y значение TheBounds4.OriginY[Index]
117   Записывает в Bounds.Origin.Z значение TheBounds4.OriginZ[Index]
119   Записывает в Bounds.BoxExtent.X значение TheBounds4.ExtentX[Index]
120   Записывает в Bounds.BoxExtent.Y значение TheBounds4.ExtentY[Index]
121   Записывает в Bounds.BoxExtent.Z значение TheBounds4.ExtentZ[Index]
123   Записывает в Bounds.SphereRadius значение Bounds.BoxExtent.Length()
125 Возвращает Bounds
```

<a id="sym-1355717"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::OutputToLog

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 128 · function

```
void FRenderAssetInstanceView::FRenderAssetLinkConstIterator::OutputToLog(float MaxNormalizedSize,float MaxNormalizedSize_VisibleOnly,const TCHAR * Prefix) const
```

Границы Ctags · строки 128–134

```
130 Ветка препроцессора — #if !UE_BUILD_SHIPPING
131   Объявляет — FBoxSphereBounds Bounds = GetBounds();
132   Вызывает FRenderAssetInstanceView::OutputToLog(Bounds, GetBoundsIndex(), State.Bounds4, GetTexelFactor(), GetForceLoad(), MaxNormalizedSize, MaxNormalizedSize_VisibleOnly, Prefix, GetComponent())
```

<a id="sym-1355718"></a>

## FRenderAssetInstanceView::OutputToLog

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 136 · function

```
void FRenderAssetInstanceView::OutputToLog(const FBoxSphereBounds & Bounds,int32 BoundsIndex,const TArray<FBounds4> & Bounds4,float TexelFactor,bool bForceLoad,float MaxNormalizedSize,float MaxNormalizedSize_VisibleOnly,const TCHAR * Prefix,const IPrimitiveComponent * Component)
```

AST · строки 136–206

```
138 Ветка препроцессора — #if !UE_BUILD_SHIPPING
140   Если (Component)
142     Вызывает UE_LOGF(LogContentStreaming, Log, "  %lsReference= %ls", Prefix, *Component->GetFullName())
144   Иначе
146     Вызывает UE_LOGF(LogContentStreaming, Log, "  %lsReference", Prefix)
150   Если (TexelFactor == FLT_MAX || bForceLoad)
152     Вызывает UE_LOGF(LogContentStreaming, Log, "    Forced FullyLoad")
154   Иначе
154     Если (TexelFactor >= 0)
156       Если (GIsEditor)
158         Вызывает UE_LOGF(LogContentStreaming, Log, "    Size=%f, BoundIndex=%d", TexelFactor * FMath::Max(MaxNormalizedSize, MaxNormalizedSize_VisibleOnly), BoundsIndex)
160       Иначе
160         Если (MaxNormalizedSize_VisibleOnly > 0)
162           Вызывает UE_LOGF(LogContentStreaming, Log, "    OnScreenSize=%f, BoundIndex=%d", TexelFactor * MaxNormalizedSize_VisibleOnly, BoundsIndex)
164         Иначе
166           Если (Bounds4.IsValidIndex(BoundsIndex / 4))
168             Объявляет — float LastRenderTime = Bounds4[BoundsIndex / 4].LastRenderTime[BoundsIndex % 4];
169             Вызывает UE_LOGF(LogContentStreaming, Log, "    OffScreenSize=%f, LastRenderTime= %.3f, BoundIndex=%d", TexelFactor * MaxNormalizedSize, LastRenderTime, BoundsIndex)
171           Иначе
173             Вызывает UE_LOGF(LogContentStreaming, Log, "    OffScreenSize=%f, BoundIndex=Invalid", TexelFactor * MaxNormalizedSize)
177     Иначе
179       Вызывает UE_LOGF(LogContentStreaming, Log, "    ForcedSize=%f", -TexelFactor)
183   Если (CVarStreamingUseNewMetrics.GetValueOnGameThread() != 0)
185     Если (TexelFactor >= 0 && TexelFactor < FLT_MAX)
187       Вызывает UE_LOGF(LogContentStreaming, Log, "    Origin=(%ls), BoxExtent=(%ls), TexelSize=%f", *Bounds.Origin.ToString(), *Bounds.BoxExtent.ToString(), TexelFactor)
189     Иначе
191       Вызывает UE_LOGF(LogContentStreaming, Log, "    Origin=(%ls), BoxExtent=(%ls)", *Bounds.Origin.ToString(), *Bounds.BoxExtent.ToString())
194   Иначе
196     Если (TexelFactor >= 0 && TexelFactor < FLT_MAX)
198       Вызывает UE_LOGF(LogContentStreaming, Log, "    Origin=(%ls), SphereRadius=%f, TexelSize=%f", *Bounds.Origin.ToString(), Bounds.SphereRadius, TexelFactor)
200     Иначе
202       Вызывает UE_LOGF(LogContentStreaming, Log, "    Origin=(%ls), SphereRadius=%f", *Bounds.Origin.ToString(), Bounds.SphereRadius)
```

<a id="sym-1355719"></a>

## FRenderAssetInstanceView::CreateView

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 208 · function

```
TRefCountPtr<const FRenderAssetInstanceView> FRenderAssetInstanceView::CreateView(const FRenderAssetInstanceView * RefView)
```

AST · строки 208–219

```
210 Объявляет — TRefCountPtr<FRenderAssetInstanceView> NewView(new FRenderAssetInstanceView());
212 Записывает в NewView->Bounds4 значение RefView->Bounds4
213 Записывает в NewView->Elements значение RefView->Elements
214 Записывает в NewView->RenderAssetMap значение RefView->RenderAssetMap
215 Записывает в NewView->MaxTexelFactor значение RefView->MaxTexelFactor
218 Возвращает TRefCountPtr<const FRenderAssetInstanceView>(NewView.GetReference())
```

<a id="sym-1355720"></a>

## FRenderAssetInstanceView::CreateViewWithUninitializedBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 221 · function

```
TRefCountPtr<FRenderAssetInstanceView> FRenderAssetInstanceView::CreateViewWithUninitializedBounds(const FRenderAssetInstanceView * RefView)
```

AST · строки 221–232

```
223 Объявляет — TRefCountPtr<FRenderAssetInstanceView> NewView(new FRenderAssetInstanceView());
225 Вызывает NewView->Bounds4.AddUninitialized(RefView->Bounds4.Num())
226 Записывает в NewView->Elements значение RefView->Elements
227 Записывает в NewView->RenderAssetMap значение RefView->RenderAssetMap
228 Записывает в NewView->MaxTexelFactor значение RefView->MaxTexelFactor
231 Возвращает NewView
```

<a id="sym-1355721"></a>

## FRenderAssetInstanceView::GetMaxDrawDistSqWithLODParent

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 234 · function

```
float FRenderAssetInstanceView::GetMaxDrawDistSqWithLODParent(const FVector & Origin,const FVector & ParentOrigin,float ParentMinDrawDist,float ParentBoundingSphereRadius)
```

AST · строки 234–238

```
236 Объявляет — const float Result = ParentMinDrawDist + ParentBoundingSphereRadius + (Origin - ParentOrigin).Size();
237 Возвращает Result * Result
```

<a id="sym-1355722"></a>

## FRenderAssetInstanceView::GetDistanceAndRange

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 240 · function

```
void FRenderAssetInstanceView::GetDistanceAndRange(const IPrimitiveComponent * Component,const FBoxSphereBounds & RenderAssetInstanceBounds,float & MinDistanceSq,float & MinRangeSq,float & MaxRangeSq)
```

AST · строки 240–258

```
242 Вызывает check(Component && Component->IsRegistered())
250 Объявляет — const IPrimitiveComponent* LODParent = Component->GetLODParentPrimitive();
252 Записывает в MinDistanceSq значение FMath::Max<float>(0, Component->GetMinDrawDistance() - (RenderAssetInstanceBounds.Origin - Component->GetBounds().Origin).Size() - RenderAssetInstanceBounds.SphereRadius)
253 Обновляет MinDistanceSq операцией *= с MinDistanceSq
254 Записывает в MinRangeSq значение FMath::Max<float>(0, Component->GetMinDrawDistance())
255 Обновляет MinRangeSq операцией *= с MinRangeSq
257 Записывает в MaxRangeSq значение LODParent ? GetMaxDrawDistSqWithLODParent(Component->GetBounds().Origin, LODParent->GetBounds().Origin, LODParent->GetMinDrawDistance(), LODParent->GetBounds().SphereRadius) : FLT_MAX
```

<a id="sym-1355723"></a>

## FRenderAssetInstanceView::SwapData

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 260 · function

```
void FRenderAssetInstanceView::SwapData(FRenderAssetInstanceView * Lfs,FRenderAssetInstanceView * Rhs)
```

AST · строки 260–273

```
263 Вызывает check(Lfs->Bounds4.Num() == Rhs->Bounds4.Num())
264 Вызывает check(Lfs->Elements.Num() == Rhs->Elements.Num())
265 Вызывает check(Lfs->RenderAssetMap.Num() == Rhs->RenderAssetMap.Num())
266 Вызывает check(Lfs->CompiledRenderAssetMap.Num() == 0 && Rhs->CompiledRenderAssetMap.Num() == 0)
267 Вызывает check(!Lfs->CompiledNumForcedLODCompMap.Num() && !Rhs->CompiledNumForcedLODCompMap.Num())
269 Вызывает Swap(Lfs->Bounds4 , Rhs->Bounds4)
270 Вызывает Swap(Lfs->Elements , Rhs->Elements)
271 Вызывает Swap(Lfs->RenderAssetMap, Rhs->RenderAssetMap)
272 Вызывает Swap(Lfs->MaxTexelFactor , Rhs->MaxTexelFactor)
```

<a id="sym-1355724"></a>

## FRenderAssetInstanceAsyncView::UpdateBoundSizes_Async

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 275 · function

```
void FRenderAssetInstanceAsyncView::UpdateBoundSizes_Async(const TArray<FStreamingViewInfo> & ViewInfos,const FStreamingViewInfoExtraArray & ViewInfoExtras,float LastUpdateTime,const FRenderAssetStreamingSettings & Settings)
```

AST · строки 275–293

```
281 Если (!View.IsValid())
283   Завершает вызов без значения
286 Вызывает UpdateBoundSizes(ViewInfos,ViewInfoExtras, LastUpdateTime, View->GetMaxTexelFactor(), Settings, View->GetBoundsView(), BoundsViewInfo, MaxLevelRenderAssetScreenSize)
```

<a id="sym-1355725"></a>

## FRenderAssetInstanceAsyncView::UpdateBoundSizes

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 295 · function

```
void FRenderAssetInstanceAsyncView::UpdateBoundSizes(const TArray<FStreamingViewInfo> & ViewInfos,const FStreamingViewInfoExtraArray & ViewInfoExtras,float LastUpdateTime,float MaxTexelFactor,const FRenderAssetStreamingSettings & Settings,const TConstArrayView<FBounds4> & Bounds4,TArray<FBoundsViewInfo> & OutBoundsViewInfos,float & OutMaxLevelRenderAssetScreenSize)
```

AST с фрагментами · строки 295–463

```
305 Вызывает check(ViewInfos.Num() == ViewInfoExtras.Num())
307 Объявляет — const int32 NumViews = ViewInfos.Num();
308 Объявляет — const int32 NumBounds4 = Bounds4.Num();
310 Объявляет — const bool bConsiderVisibility = !FSimpleStreamableAssetManager::IsEnabled() || FSimpleStreamableAssetManager::ShouldConsiderVisibility();
311 Объявляет — const VectorRegister LastUpdateTime4 = VectorSet(LastUpdateTime, LastUpdateTime, LastUpdateTime, LastUpdateTime);
313 Вызывает OutBoundsViewInfos.Empty(NumBounds4 * 4)
314 Вызывает OutBoundsViewInfos.AddUninitialized(NumBounds4 * 4)
317 Объявляет — VectorRegister ViewMaxNormalizedSize = VectorZero();
319 Цикл — for (int32 Bounds4Index = 0; Bounds4Index < NumBounds4; ++Bounds4Index)
321   Объявляет — const FBounds4& CurrentBounds4 = Bounds4[Bounds4Index];
329   Объявляет — const VectorRegister OriginX = VectorLoadAligned( &CurrentBounds4.OriginX );
330   Объявляет — const VectorRegister OriginY = VectorLoadAligned( &CurrentBounds4.OriginY );
331   Объявляет — const VectorRegister OriginZ = VectorLoadAligned( &CurrentBounds4.OriginZ );
332   Объявляет — const VectorRegister RangeOriginX = VectorLoadAligned( &CurrentBounds4.RangeOriginX );
333   Объявляет — const VectorRegister RangeOriginY = VectorLoadAligned( &CurrentBounds4.RangeOriginY );
334   Объявляет — const VectorRegister RangeOriginZ = VectorLoadAligned( &CurrentBounds4.RangeOriginZ );
335   Объявляет — const VectorRegister ExtentX = VectorLoadAligned( &CurrentBounds4.ExtentX );
336   Объявляет — const VectorRegister ExtentY = VectorLoadAligned( &CurrentBounds4.ExtentY );
337   Объявляет — const VectorRegister ExtentZ = VectorLoadAligned( &CurrentBounds4.ExtentZ );
338   Объявляет — const VectorRegister ComponentScale = VectorLoadAligned( &CurrentBounds4.RadiusOrComponentScale );
339   Объявляет — const VectorRegister PackedRelativeBox = VectorLoadAligned( reinterpret_cast<const FVector4f*>(&CurrentBounds4.PackedRelativeBox) );
340   Объявляет — const VectorRegister MinDistanceSq = VectorLoadAligned( &CurrentBounds4.MinDistanceSq );
341   Объявляет — const VectorRegister MinRangeSq = VectorLoadAligned( &CurrentBounds4.MinRangeSq );
342   Объявляет — const VectorRegister MaxRangeSq = VectorLoadAligned(&CurrentBounds4.MaxRangeSq);
343   Объявляет — const VectorRegister LastRenderTime = VectorLoadAligned(&CurrentBounds4.LastRenderTime);
345   Объявляет — VectorRegister MaxNormalizedSize = VectorZero();
346   Объявляет — VectorRegister MaxNormalizedSize_VisibleOnly = VectorZero();
348   Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
350     Объявляет — const FStreamingViewInfo& ViewInfo = ViewInfos[ViewIndex];
351     Объявляет — const FStreamingViewInfoExtra& ViewInfoExtra = ViewInfoExtras[ViewIndex];
353     Объявляет — const VectorRegister ScreenSize = VectorLoadFloat1( &ViewInfoExtra.ScreenSizeFloat );
354     Объявляет — const VectorRegister ExtraBoostForVisiblePrimitive = VectorLoadFloat1( &ViewInfoExtra.ExtraBoostForVisiblePrimitiveFloat );
355     Объявляет — const VectorRegister ViewOriginX = VectorLoadFloat1( &ViewInfo.ViewOrigin.X );
356     Объявляет — const VectorRegister ViewOriginY = VectorLoadFloat1( &ViewInfo.ViewOrigin.Y );
357     Объявляет — const VectorRegister ViewOriginZ = VectorLoadFloat1( &ViewInfo.ViewOrigin.Z );
359     Объявляет — VectorRegister DistSqMinusRadiusSq = VectorZero();
360     Если (Settings.bUseNewMetrics)
363       Объявляет — VectorRegister Temp = VectorSubtract( ViewOriginX, OriginX );
364       Записывает в Temp значение VectorAbs( Temp )
365       Объявляет — VectorRegister BoxRef = VectorMin( Temp, ExtentX );
366       Записывает в Temp значение VectorSubtract( Temp, BoxRef )
367       Записывает в DistSqMinusRadiusSq значение VectorMultiply( Temp, Temp )
369       Записывает в Temp значение VectorSubtract( ViewOriginY, OriginY )
370       Записывает в Temp значение VectorAbs( Temp )
371       Записывает в BoxRef значение VectorMin( Temp, ExtentY )
372       Записывает в Temp значение VectorSubtract( Temp, BoxRef )
373       Записывает в DistSqMinusRadiusSq значение VectorMultiplyAdd( Temp, Temp, DistSqMinusRadiusSq )
375       Записывает в Temp значение VectorSubtract( ViewOriginZ, OriginZ )
376       Записывает в Temp значение VectorAbs( Temp )
377       Записывает в BoxRef значение VectorMin( Temp, ExtentZ )
378       Записывает в Temp значение VectorSubtract( Temp, BoxRef )
379       Записывает в DistSqMinusRadiusSq значение VectorMultiplyAdd( Temp, Temp, DistSqMinusRadiusSq )
381     Иначе
383       Объявляет — VectorRegister Temp = VectorSubtract( ViewOriginX, OriginX );
384       Объявляет — VectorRegister DistSq = VectorMultiply( Temp, Temp );
385       Записывает в Temp значение VectorSubtract( ViewOriginY, OriginY )
386       Записывает в DistSq значение VectorMultiplyAdd( Temp, Temp, DistSq )
387       Записывает в Temp значение VectorSubtract( ViewOriginZ, OriginZ )
388       Записывает в DistSq значение VectorMultiplyAdd( Temp, Temp, DistSq )
390       Записывает в DistSqMinusRadiusSq значение VectorNegateMultiplyAdd( ExtentX, ExtentX, DistSq )
391       Записывает в DistSqMinusRadiusSq значение VectorNegateMultiplyAdd( ExtentY, ExtentY, DistSq )
392       Записывает в DistSqMinusRadiusSq значение VectorNegateMultiplyAdd( ExtentZ, ExtentZ, DistSq )
397     Объявляет — VectorRegister ClampedDistSq = VectorMax( MinDistanceSq, DistSqMinusRadiusSq );
400     Объявляет — VectorRegister InRangeMask;
402     Объявляет — VectorRegister Temp = VectorSubtract( ViewOriginX, RangeOriginX );
403     Объявляет — VectorRegister RangeDistSq = VectorMultiply( Temp, Temp );
404     Записывает в Temp значение VectorSubtract( ViewOriginY, RangeOriginY )
405     Записывает в RangeDistSq значение VectorMultiplyAdd( Temp, Temp, RangeDistSq )
406     Записывает в Temp значение VectorSubtract( ViewOriginZ, RangeOriginZ )
407     Записывает в RangeDistSq значение VectorMultiplyAdd( Temp, Temp, RangeDistSq )
409     Объявляет — VectorRegister ClampedRangeDistSq = VectorMax( MinRangeSq, RangeDistSq );
410     Записывает в ClampedRangeDistSq значение VectorMin( MaxRangeSq, ClampedRangeDistSq )
411     Записывает в InRangeMask значение VectorCompareEQ( RangeDistSq, ClampedRangeDistSq)
414     Записывает в ClampedDistSq значение VectorMax(ClampedDistSq, VectorOne())
415     Объявляет — VectorRegister ScreenSizeOverDistance = VectorReciprocalSqrt(ClampedDistSq);
416     Записывает в ScreenSizeOverDistance значение VectorMultiply(ScreenSizeOverDistance, ScreenSize)
418     Записывает в MaxNormalizedSize значение VectorMax(ScreenSizeOverDistance, MaxNormalizedSize)
421     Объявляет — const VectorRegister CulledMaxNormalizedSize = VectorSelect(VectorCompareNE(PackedRelativeBox, VectorZero()), MaxNormalizedSize, VectorZero());
422     Записывает в ViewMaxNormalizedSize значение VectorMax(ViewMaxNormalizedSize, CulledMaxNormalizedSize)
425     Записывает в ScreenSizeOverDistance значение VectorMultiply(ScreenSizeOverDistance, ExtraBoostForVisiblePrimitive)
426     Записывает в ScreenSizeOverDistance значение VectorSelect(InRangeMask, ScreenSizeOverDistance, VectorZero())
428     Если (bConsiderVisibility)
430       Записывает в ScreenSizeOverDistance значение VectorSelect(VectorCompareGT(LastRenderTime, LastUpdateTime4), ScreenSizeOverDistance, VectorZero())
433     Записывает в MaxNormalizedSize_VisibleOnly значение VectorMax(ScreenSizeOverDistance, MaxNormalizedSize_VisibleOnly)
437   Объявляет — FBoundsViewInfo* BoundsVieWInfo = &OutBoundsViewInfos[Bounds4Index * 4];
438   Вызывает MS_ALIGN(16)
438   Объявляет — float MaxNormalizedSizeScalar[4]
438   Вызывает GCC_ALIGN(16)
439   Вызывает VectorStoreAligned(MaxNormalizedSize, MaxNormalizedSizeScalar)
440   Вызывает MS_ALIGN(16)
440   Объявляет — float MaxNormalizedSize_VisibleOnlyScalar[4]
440   Вызывает GCC_ALIGN(16)
441   Вызывает VectorStoreAligned(MaxNormalizedSize_VisibleOnly, MaxNormalizedSize_VisibleOnlyScalar)
442   Вызывает MS_ALIGN(16)
442   Объявляет — float ComponentScaleScalar[4]
442   Вызывает GCC_ALIGN(16)
443   Вызывает VectorStoreAligned(ComponentScale, ComponentScaleScalar)
444   Цикл — for (int32 SubIndex = 0; SubIndex < 4; ++SubIndex)
446     Записывает в BoundsVieWInfo[SubIndex].MaxNormalizedSize значение MaxNormalizedSizeScalar[SubIndex]
447     Записывает в BoundsVieWInfo[SubIndex].MaxNormalizedSize_VisibleOnly значение MaxNormalizedSize_VisibleOnlyScalar[SubIndex]
448     Записывает в BoundsVieWInfo[SubIndex].ComponentScale значение ComponentScaleScalar[SubIndex]
452 Если (Settings.MinLevelRenderAssetScreenSize > 0)
454   Объявляет — float ViewMaxNormalizedSizeResult = VectorGetComponent(ViewMaxNormalizedSize, 0);
455   Вызывает MS_ALIGN(16)
455   Объявляет — float ViewMaxNormalizedSizeScalar[4]
455   Вызывает GCC_ALIGN(16)
456   Вызывает VectorStoreAligned(ViewMaxNormalizedSize, ViewMaxNormalizedSizeScalar)
457   Цикл — for (int32 SubIndex = 1; SubIndex < 4; ++SubIndex)
459     Записывает в ViewMaxNormalizedSizeResult значение FMath::Max(ViewMaxNormalizedSizeResult, ViewMaxNormalizedSizeScalar[SubIndex])
461   Записывает в OutMaxLevelRenderAssetScreenSize значение MaxTexelFactor * ViewMaxNormalizedSizeResult
```

<a id="sym-1355726"></a>

## FRenderAssetInstanceAsyncView::ProcessElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 465 · function

```
void FRenderAssetInstanceAsyncView::ProcessElement(EStreamableRenderAssetType AssetType,const FBoundsViewInfo & BoundsVieWInfo,float TexelFactor,bool bForceLoad,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs)
```

AST · строки 465–511

```
474 Если (TexelFactor == FLT_MAX)
476   Записывает в MaxSize значение BoundsVieWInfo.MaxNormalizedSize > 0 ? FLT_MAX : MaxSize
477   Записывает в MaxSize_VisibleOnly значение BoundsVieWInfo.MaxNormalizedSize_VisibleOnly > 0 ? FLT_MAX : MaxSize_VisibleOnly
479 Иначе
479   Если (TexelFactor >= 0)
481     Записывает в MaxSize значение FMath::Max(MaxSize, TexelFactor * BoundsVieWInfo.MaxNormalizedSize)
482     Записывает в MaxSize_VisibleOnly значение FMath::Max(MaxSize_VisibleOnly, TexelFactor * BoundsVieWInfo.MaxNormalizedSize_VisibleOnly)
485     Если (bForceLoad && (BoundsVieWInfo.MaxNormalizedSize > 0 || BoundsVieWInfo.MaxNormalizedSize_VisibleOnly > 0))
487       Записывает в MaxSize значение FLT_MAX
490   Иначе
492     Если (AssetType == EStreamableRenderAssetType::Texture)
494       Записывает в MaxSize значение FMath::Max(MaxSize, -TexelFactor)
495       Записывает в MaxSize_VisibleOnly значение FMath::Max(MaxSize_VisibleOnly, -TexelFactor)
497     Иначе
499       Вызывает check(AssetType == EStreamableRenderAssetType::StaticMesh || AssetType == EStreamableRenderAssetType::SkeletalMesh)
500       Вызывает check(-TexelFactor <= (float)MAX_MESH_LOD_COUNT)
501       Записывает в MaxNumForcedLODs значение FMath::Max(MaxNumForcedLODs, static_cast<int32>(-TexelFactor))
505     Если (bForceLoad && (BoundsVieWInfo.MaxNormalizedSize > 0 || BoundsVieWInfo.MaxNormalizedSize_VisibleOnly > 0))
507       Записывает в MaxSize значение FLT_MAX
508       Записывает в MaxSize_VisibleOnly значение FLT_MAX
```

<a id="sym-1355727"></a>

## FRenderAssetInstanceAsyncView::GetRenderAssetScreenSize

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.cpp, строка 513 · function

```
void FRenderAssetInstanceAsyncView::GetRenderAssetScreenSize(EStreamableRenderAssetType AssetType,const UStreamableRenderAsset * InAsset,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs,const float MaxAssetSize,const TCHAR * LogPrefix) const
```

AST · строки 513–592

```
527 Объявляет — int32 CurrCount = 0;
529 Если (View.IsValid())
532   Если (View->HasCompiledElements() && !LogPrefix)
534     Объявляет — const TArray<FRenderAssetInstanceView::FCompiledElement>* CompiledElements = View->GetCompiledElements(InAsset);
535     Если (CompiledElements)
537       Объявляет — const int32 NumCompiledElements = CompiledElements->Num();
538       Объявляет — const FRenderAssetInstanceView::FCompiledElement* CompiledElementData = CompiledElements->GetData();
540       Объявляет — int32 CompiledElementIndex = 0;
541       Цикл с условием — while (CompiledElementIndex < NumCompiledElements && MaxSize_VisibleOnly < MaxAssetSize)
543         Объявляет — const FRenderAssetInstanceView::FCompiledElement& CompiledElement = CompiledElementData[CompiledElementIndex];
544         Если (ensure(BoundsViewInfo.IsValidIndex(CompiledElement.BoundsIndex)))
547           Если (AssetType != EStreamableRenderAssetType::Texture && CompiledElement.TexelFactor == 0.f && ensure(CompiledElement.BoundsIndex < View->NumBounds4() * 4))
551             Объявляет — FRenderAssetInstanceView::FCompiledElement* MutableCompiledElement = const_cast<FRenderAssetInstanceView::FCompiledElement*>(&CompiledElement);
552             Записывает в MutableCompiledElement->TexelFactor значение View->GetBounds4(CompiledElement.BoundsIndex / 4).RadiusOrComponentScale.Component(CompiledElement.BoundsIndex % 4) * 2.f
555           Вызывает ProcessElement( AssetType, BoundsViewInfo[CompiledElement.BoundsIndex], CompiledElement.TexelFactor, CompiledElement.bForceLoad, MaxSize, MaxSize_VisibleOnly, MaxNumForcedLODs)
564         Операция — ++CompiledElementIndex
567       Если (MaxSize_VisibleOnly >= MaxAssetSize && CompiledElementIndex > 1)
570         Объявляет — FRenderAssetInstanceView::FCompiledElement* SwapElementData = const_cast<FRenderAssetInstanceView::FCompiledElement*>(CompiledElementData);
571         Вызывает Swap<FRenderAssetInstanceView::FCompiledElement>(SwapElementData[0], SwapElementData[CompiledElementIndex - 1])
575   Иначе
577     Цикл — for (auto It = View->GetElementIterator(InAsset); It && (AssetType != EStreamableRenderAssetType::Texture || MaxSize_VisibleOnly < MaxAssetSize || LogPrefix); ++It)
580       Если (ensure(BoundsViewInfo.IsValidIndex(It.GetBoundsIndex())))
582         Объявляет — const FBoundsViewInfo& BoundsVieWInfo = BoundsViewInfo[It.GetBoundsIndex()];
583         Вызывает ProcessElement(AssetType, BoundsVieWInfo, AssetType != EStreamableRenderAssetType::Texture ? It.GetTexelFactor() : It.GetTexelFactor() * BoundsVieWInfo.ComponentScale, It.GetForceLoad(), MaxSize, MaxSize_VisibleOnly, MaxNumForcedLODs)
584         Если (LogPrefix)
586           Вызывает It.OutputToLog(BoundsVieWInfo.MaxNormalizedSize, BoundsVieWInfo.MaxNormalizedSize_VisibleOnly, LogPrefix)
```

<a id="sym-1355728"></a>

## FBounds4::FBounds4

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 25 · prototype

```
FBounds4::FBounds4()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355787)

<a id="sym-1355729"></a>

## FBounds4::Set

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 69 · prototype

```
void FBounds4::Set(int32 Index,const FBoxSphereBounds & InBounds,uint32 InPackedRelativeBox,float InLastRenderTime,const FVector & InRangeOrigin,float InMinDistanceSq,float InMinRangeSq,float InMaxRangeSq)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355711)

<a id="sym-1355730"></a>

## FBounds4::Set

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 70 · prototype

```
void FBounds4::Set(int32 Index,const FBoxSphereBounds & InBounds,uint32 InPackedRelativeBox,float InRadiusOrComponentScale,float InLastRenderTime,const FVector & InRangeOrigin,float InMinDistanceSq,float InMinRangeSq,float InMaxRangeSq)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355712)

<a id="sym-1355731"></a>

## FBounds4::UnpackBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 71 · prototype

```
void FBounds4::UnpackBounds(int32 Index,const IPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355713)

<a id="sym-1355732"></a>

## FBounds4::FullUpdate

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 72 · prototype

```
void FBounds4::FullUpdate(int32 Index,const FVector & NewOrigin,const FVector & NewBoxExtent,float NewSphereRadius,float LastRenderTime)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355714)

<a id="sym-1355733"></a>

## FBounds4::UpdateLastRenderTime

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 73 · prototype

```
void FBounds4::UpdateLastRenderTime(int32 Index,float LastRenderTime)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355790)

<a id="sym-1355734"></a>

## FBounds4::UpdateMaxDrawDistanceSquared

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 74 · prototype

```
void FBounds4::UpdateMaxDrawDistanceSquared(int32 Index,float InMaxRangeSq)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355791)

<a id="sym-1355735"></a>

## FBounds4::Clear

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 77 · prototype

```
void FBounds4::Clear(int32 Index)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355788)

Комментарий исходника

```
Clears entry between 0 and 4
```

<a id="sym-1355736"></a>

## FBounds4::OffsetBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 79 · prototype

```
void FBounds4::OffsetBounds(int32 Index,const FVector & Offset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355789)

<a id="sym-1355737"></a>

## FRenderAssetInstanceView::FElement::FElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 118 · function

```
FRenderAssetInstanceView::FElement::FElement()
```

Границы Ctags · строки 118–128

```
127 Пустое тело функции.
```

<a id="sym-1355738"></a>

## FRenderAssetInstanceView::FCompiledElement::FCompiledElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 150 · function

```
FRenderAssetInstanceView::FCompiledElement::FCompiledElement()
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-1355739"></a>

## FRenderAssetInstanceView::FCompiledElement::FCompiledElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 151 · function

```
FRenderAssetInstanceView::FCompiledElement::FCompiledElement(const FElement & InElement)
```

AST · строки 151–151

```
151 Инициализирует — : BoundsIndex(InElement.BoundsIndex), TexelFactor(InElement.TexelFactor), bForceLoad(InElement.bForceLoad)
151 Пустое тело функции.
```

<a id="sym-1355740"></a>

## FRenderAssetInstanceView::FCompiledElement::operator ==

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 157 · function

```
bool FRenderAssetInstanceView::FCompiledElement::operator ==(const FCompiledElement & Rhs) const
```

AST · строки 157–157

```
157 Возвращает BoundsIndex == Rhs.BoundsIndex && TexelFactor == Rhs.TexelFactor && bForceLoad == Rhs.bForceLoad
```

<a id="sym-1355741"></a>

## FRenderAssetInstanceView::FRenderAssetDesc::FRenderAssetDesc

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 162 · function

```
FRenderAssetInstanceView::FRenderAssetDesc::FRenderAssetDesc(int32 InHeadLink,int32 InLODGroup)
```

AST · строки 162–162

```
162 Инициализирует — : HeadLink(InHeadLink), LODGroup(InLODGroup)
162 Пустое тело функции.
```

<a id="sym-1355742"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::FRenderAssetLinkConstIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 175 · prototype

```
FRenderAssetInstanceView::FRenderAssetLinkConstIterator::FRenderAssetLinkConstIterator(const FRenderAssetInstanceView & InState,const UStreamableRenderAsset * InAsset)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355715)

<a id="sym-1355743"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::operator bool

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 177 · function

```
FRenderAssetInstanceView::FRenderAssetLinkConstIterator::operator bool() const
```

Результат определяет оператор != для левого операнда CurrElementIndex и правого операнда INDEX_NONE.

Границы Ctags · строки 177–177

```
177 Возвращает CurrElementIndex != INDEX_NONE
```

<a id="sym-1355744"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::operator ++

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 178 · function

```
void FRenderAssetInstanceView::FRenderAssetLinkConstIterator::operator ++()
```

AST · строки 178–178

```
178 Записывает в CurrElementIndex значение State.Elements[CurrElementIndex].NextRenderAssetLink
```

<a id="sym-1355745"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::OutputToLog

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 180 · prototype

```
void FRenderAssetInstanceView::FRenderAssetLinkConstIterator::OutputToLog(float MaxNormalizedSize,float MaxNormalizedSize_VisibleOnly,const TCHAR * Prefix) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355717)

<a id="sym-1355746"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetBoundsIndex

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 182 · function

```
int32 FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetBoundsIndex() const
```

AST · строки 182–182

```
182 Возвращает State.Elements[CurrElementIndex].BoundsIndex
```

<a id="sym-1355747"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetTexelFactor

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 183 · function

```
float FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetTexelFactor() const
```

AST · строки 183–183

```
183 Возвращает State.Elements[CurrElementIndex].TexelFactor
```

<a id="sym-1355748"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetForceLoad

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 184 · function

```
bool FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetForceLoad() const
```

AST · строки 184–184

```
184 Возвращает State.Elements[CurrElementIndex].bForceLoad
```

<a id="sym-1355749"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 186 · prototype

```
FBoxSphereBounds FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetBounds() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355716)

<a id="sym-1355750"></a>

## FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetComponent

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 188 · function

```
const IPrimitiveComponent * FRenderAssetInstanceView::FRenderAssetLinkConstIterator::GetComponent() const
```

AST · строки 188–188

```
188 Возвращает State.Elements[CurrElementIndex].Component
```

<a id="sym-1355751"></a>

## FRenderAssetInstanceView::FRenderAssetLinkIterator::FRenderAssetLinkIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 197 · function

```
FRenderAssetInstanceView::FRenderAssetLinkIterator::FRenderAssetLinkIterator(FRenderAssetInstanceView & InState,const UStreamableRenderAsset * InAsset)
```

AST · строки 197–197

```
197 Инициализирует — : FRenderAssetLinkConstIterator(InState, InAsset)
197 Пустое тело функции.
```

<a id="sym-1355752"></a>

## FRenderAssetInstanceView::FRenderAssetLinkIterator::ClampTexelFactor

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 199 · function

```
void FRenderAssetInstanceView::FRenderAssetLinkIterator::ClampTexelFactor(float CMin,float CMax)
```

AST · строки 199–203

```
201 Объявляет — float& TexelFactor = const_cast<FRenderAssetInstanceView&>(State).Elements[CurrElementIndex].TexelFactor;
202 Записывает в TexelFactor значение FMath::Clamp<float>(TexelFactor, CMin, CMax)
```

<a id="sym-1355753"></a>

## FRenderAssetInstanceView::FRenderAssetIterator::FRenderAssetIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 209 · function

```
FRenderAssetInstanceView::FRenderAssetIterator::FRenderAssetIterator(const FRenderAssetInstanceView & InState)
```

AST · строки 209–209

```
209 Инициализирует — : MapIt(InState.RenderAssetMap)
209 Пустое тело функции.
```

<a id="sym-1355754"></a>

## FRenderAssetInstanceView::FRenderAssetIterator::operator bool

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 211 · function

```
FRenderAssetInstanceView::FRenderAssetIterator::operator bool() const
```

Границы Ctags · строки 211–211

```
211 Возвращает (bool)MapIt
```

<a id="sym-1355755"></a>

## FRenderAssetInstanceView::FRenderAssetIterator::operator ++

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 212 · function

```
void FRenderAssetInstanceView::FRenderAssetIterator::operator ++()
```

AST · строки 212–212

```
212 Операция — ++MapIt
```

<a id="sym-1355756"></a>

## FRenderAssetInstanceView::FRenderAssetIterator::operator *

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 214 · function

```
const UStreamableRenderAsset * FRenderAssetInstanceView::FRenderAssetIterator::operator *() const
```

Возвращает результат MapIt.Key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает MapIt.Key()
```

<a id="sym-1355757"></a>

## FRenderAssetInstanceView::FRenderAssetIterator::GetLODGroup

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 215 · function

```
int32 FRenderAssetInstanceView::FRenderAssetIterator::GetLODGroup() const
```

AST · строки 215–215

```
215 Возвращает MapIt.Value().LODGroup
```

<a id="sym-1355758"></a>

## FRenderAssetInstanceView::FRenderAssetInstanceView

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 222 · function

```
FRenderAssetInstanceView::FRenderAssetInstanceView()
```

AST · строки 222–222

```
222 Инициализирует — : MaxTexelFactor(FLT_MAX)
222 Пустое тело функции.
```

<a id="sym-1355759"></a>

## FRenderAssetInstanceView::NumBounds4

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 224 · function

```
int32 FRenderAssetInstanceView::NumBounds4() const
```

Возвращает результат Bounds4.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает Bounds4.Num()
```

<a id="sym-1355760"></a>

## FRenderAssetInstanceView::GetBounds4

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 225 · function

```
const FBounds4 & FRenderAssetInstanceView::GetBounds4(int32 Bounds4Index) const
```

Возвращает результат индексирования Bounds4 значением Bounds4Index. Проверка допустимости индекса внутри оператора [] зависит от типа Bounds4.

Границы Ctags · строки 225–225

```
225 Возвращает Bounds4[Bounds4Index]
```

<a id="sym-1355761"></a>

## FRenderAssetInstanceView::GetBoundsView

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 226 · function

```
TConstArrayView<FBounds4> FRenderAssetInstanceView::GetBoundsView() const
```

AST · строки 226–226

```
226 Возвращает Bounds4
```

<a id="sym-1355762"></a>

## FRenderAssetInstanceView::GetElementIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 228 · function

```
FRenderAssetLinkIterator FRenderAssetInstanceView::GetElementIterator(const UStreamableRenderAsset * InTexture)
```

Возвращает результат FRenderAssetLinkIterator с аргументами *this, InTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает FRenderAssetLinkIterator(*this, InTexture)
```

<a id="sym-1355763"></a>

## FRenderAssetInstanceView::GetElementIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 229 · function

```
FRenderAssetLinkConstIterator FRenderAssetInstanceView::GetElementIterator(const UStreamableRenderAsset * InTexture) const
```

Возвращает результат FRenderAssetLinkConstIterator с аргументами *this, InTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает FRenderAssetLinkConstIterator(*this, InTexture)
```

<a id="sym-1355764"></a>

## FRenderAssetInstanceView::GetRenderAssetIterator

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 230 · function

```
FRenderAssetIterator FRenderAssetInstanceView::GetRenderAssetIterator() const
```

Возвращает результат FRenderAssetIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает FRenderAssetIterator(*this)
```

<a id="sym-1355765"></a>

## FRenderAssetInstanceView::HasCompiledElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 233 · function

```
bool FRenderAssetInstanceView::HasCompiledElements() const
```

AST · строки 233–233

```
233 Возвращает CompiledRenderAssetMap.Num() != 0
```

<a id="sym-1355766"></a>

## FRenderAssetInstanceView::GetCompiledElements

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 235 · function

```
const TArray<FCompiledElement> * FRenderAssetInstanceView::GetCompiledElements(const UStreamableRenderAsset * Asset) const
```

Возвращает результат CompiledRenderAssetMap.Find с аргументами Asset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает CompiledRenderAssetMap.Find(Asset)
```

<a id="sym-1355767"></a>

## FRenderAssetInstanceView::HasComponentWithForcedLOD

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 237 · function

```
bool FRenderAssetInstanceView::HasComponentWithForcedLOD(const UStreamableRenderAsset * Asset) const
```

AST · строки 237–237

```
237 Возвращает !!CompiledNumForcedLODCompMap.Find(Asset)
```

<a id="sym-1355768"></a>

## FRenderAssetInstanceView::HasAnyComponentWithForcedLOD

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 238 · function

```
bool FRenderAssetInstanceView::HasAnyComponentWithForcedLOD() const
```

AST · строки 238–238

```
238 Возвращает !!CompiledNumForcedLODCompMap.Num()
```

<a id="sym-1355769"></a>

## FRenderAssetInstanceView::CreateView

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 240 · prototype

```
TRefCountPtr<const FRenderAssetInstanceView> FRenderAssetInstanceView::CreateView(const FRenderAssetInstanceView * RefView)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355719)

<a id="sym-1355770"></a>

## FRenderAssetInstanceView::CreateViewWithUninitializedBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 241 · prototype

```
TRefCountPtr<FRenderAssetInstanceView> FRenderAssetInstanceView::CreateViewWithUninitializedBounds(const FRenderAssetInstanceView * RefView)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355720)

<a id="sym-1355771"></a>

## FRenderAssetInstanceView::SwapData

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 242 · prototype

```
void FRenderAssetInstanceView::SwapData(FRenderAssetInstanceView * Lfs,FRenderAssetInstanceView * Rhs)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355723)

<a id="sym-1355772"></a>

## FRenderAssetInstanceView::GetMaxTexelFactor

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 244 · function

```
float FRenderAssetInstanceView::GetMaxTexelFactor() const
```

AST · строки 244–244

```
244 Возвращает MaxTexelFactor
```

<a id="sym-1355773"></a>

## FRenderAssetInstanceView::GetMaxDrawDistSqWithLODParent

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 246 · prototype

```
float FRenderAssetInstanceView::GetMaxDrawDistSqWithLODParent(const FVector & Origin,const FVector & ParentOrigin,float ParentMinDrawDist,float ParentBoundingSphereRadius)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355721)

<a id="sym-1355774"></a>

## FRenderAssetInstanceView::GetDistanceAndRange

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 248 · prototype

```
void FRenderAssetInstanceView::GetDistanceAndRange(const IPrimitiveComponent * Component,const FBoxSphereBounds & RenderAssetInstanceBounds,float & MinDistanceSq,float & MinRangeSq,float & MaxRangeSq)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355722)

<a id="sym-1355775"></a>

## FRenderAssetInstanceView::OutputToLog

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 250 · prototype

```
void FRenderAssetInstanceView::OutputToLog(const FBoxSphereBounds & Bounds,int32 BoundsIndex,const TArray<FBounds4> & Bounds4,float TexelFactor,bool bForceLoad,float MaxNormalizedSize,float MaxNormalizedSize_VisibleOnly,const TCHAR * Prefix,const IPrimitiveComponent * Component=nullptr)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355718)

<a id="sym-1355776"></a>

## FRenderAssetInstanceAsyncView::FRenderAssetInstanceAsyncView

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 275 · function

```
FRenderAssetInstanceAsyncView::FRenderAssetInstanceAsyncView()
```

AST · строки 275–275

```
275 Инициализирует — : MaxLevelRenderAssetScreenSize(UE_MAX_FLT)
275 Пустое тело функции.
```

<a id="sym-1355777"></a>

## FRenderAssetInstanceAsyncView::FRenderAssetInstanceAsyncView

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 277 · function

```
FRenderAssetInstanceAsyncView::FRenderAssetInstanceAsyncView(const FRenderAssetInstanceView * InView)
```

AST · строки 277–277

```
277 Инициализирует — : View(InView), MaxLevelRenderAssetScreenSize(UE_MAX_FLT)
277 Пустое тело функции.
```

<a id="sym-1355778"></a>

## FRenderAssetInstanceAsyncView::UpdateBoundSizes_Async

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 279 · prototype

```
void FRenderAssetInstanceAsyncView::UpdateBoundSizes_Async(const TArray<FStreamingViewInfo> & ViewInfos,const FStreamingViewInfoExtraArray & ViewInfoExtras,float LastUpdateTime,const FRenderAssetStreamingSettings & Settings)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355724)

<a id="sym-1355779"></a>

## FRenderAssetInstanceAsyncView::GetRenderAssetScreenSize

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 289 · prototype

```
void FRenderAssetInstanceAsyncView::GetRenderAssetScreenSize(EStreamableRenderAssetType AssetType,const UStreamableRenderAsset * InAsset,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs,const float MaxAssetSize,const TCHAR * LogPrefix) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355727)

Комментарий исходника

```
Screen size is the number of screen pixels overlap with this asset
MaxSize : Biggest screen size for all instances.
MaxSize_VisibleOnly : Biggest screen size for visble instances only.
MaxForcedNumLODs: max number of LODs forced resident. Used for meshes only
```

<a id="sym-1355780"></a>

## FRenderAssetInstanceAsyncView::HasRenderAssetReferences

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 298 · function

```
bool FRenderAssetInstanceAsyncView::HasRenderAssetReferences(const UStreamableRenderAsset * InAsset) const
```

AST · строки 298–301

```
300 Возвращает View.IsValid() && (bool)View->GetElementIterator(InAsset)
```

<a id="sym-1355781"></a>

## FRenderAssetInstanceAsyncView::HasComponentWithForcedLOD

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 303 · function

```
bool FRenderAssetInstanceAsyncView::HasComponentWithForcedLOD(const UStreamableRenderAsset * InAsset) const
```

AST · строки 303–306

```
305 Возвращает View.IsValid() && View->HasComponentWithForcedLOD(InAsset)
```

<a id="sym-1355782"></a>

## FRenderAssetInstanceAsyncView::HasAnyComponentWithForcedLOD

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 308 · function

```
bool FRenderAssetInstanceAsyncView::HasAnyComponentWithForcedLOD() const
```

AST · строки 308–311

```
310 Возвращает View.IsValid() && View->HasAnyComponentWithForcedLOD()
```

<a id="sym-1355783"></a>

## FRenderAssetInstanceAsyncView::OnTaskDone

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 314 · function

```
void FRenderAssetInstanceAsyncView::OnTaskDone()
```

Передаёт управление BoundsViewInfo.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–314

```
314 Вызывает BoundsViewInfo.Empty()
```

<a id="sym-1355784"></a>

## FRenderAssetInstanceAsyncView::GetMaxLevelRenderAssetScreenSize

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 316 · function

```
float FRenderAssetInstanceAsyncView::GetMaxLevelRenderAssetScreenSize() const
```

AST · строки 316–316

```
316 Возвращает MaxLevelRenderAssetScreenSize
```

<a id="sym-1355785"></a>

## FRenderAssetInstanceAsyncView::UpdateBoundSizes

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 330 · prototype

```
void FRenderAssetInstanceAsyncView::UpdateBoundSizes(const TArray<FStreamingViewInfo> & ViewInfos,const FStreamingViewInfoExtraArray & ViewInfoExtras,float LastUpdateTime,float MaxTexelFactor,const FRenderAssetStreamingSettings & Settings,const TConstArrayView<FBounds4> & Bounds,TArray<FBoundsViewInfo> & OutBoundsViewInfos,float & OutMaxLevelRenderAssetScreenSize)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355725)

<a id="sym-1355786"></a>

## FRenderAssetInstanceAsyncView::ProcessElement

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.h, строка 341 · prototype

```
void FRenderAssetInstanceAsyncView::ProcessElement(EStreamableRenderAssetType AssetType,const FBoundsViewInfo & BoundsVieWInfo,float TexelFactor,bool bForceLoad,float & MaxSize,float & MaxSize_VisibleOnly,int32 & MaxNumForcedLODs)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355726)

<a id="sym-1355787"></a>

## FBounds4::FBounds4

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.inl, строка 9 · function

```
FBounds4::FBounds4()
```

AST · строки 9–26

```
10 Инициализирует — : OriginX( 0, 0, 0, 0 ) , OriginY( 0, 0, 0, 0 ) , OriginZ( 0, 0, 0, 0 ) , RangeOriginX( 0, 0, 0, 0 ) , RangeOriginY( 0, 0, 0, 0 ) , RangeOriginZ( 0, 0, 0, 0 ) , ExtentX( 0, 0, 0, 0 ) , ExtentY( 0, 0, 0, 0 ) , ExtentZ( 0, 0, 0, 0 ) , RadiusOrComponentScale( 0, 0, 0, 0 ) , PackedRelativeBox(0, 0, 0, 0) , MinDistanceSq( 0, 0, 0, 0 ) , MinRangeSq( 0, 0, 0, 0 ) , MaxRangeSq( FLT_MAX, FLT_MAX, FLT_MAX, FLT_MAX ) , LastRenderTime( -FLT_MAX, -FLT_MAX, -FLT_MAX, -FLT_MAX)
25 Пустое тело функции.
```

<a id="sym-1355788"></a>

## FBounds4::Clear

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.inl, строка 28 · function

```
void FBounds4::Clear(int32 Index)
```

AST · строки 28–47

```
30 Вызывает check(Index >= 0 && Index < 4)
32 Записывает в OriginX.Component(Index) значение 0
33 Записывает в OriginY.Component(Index) значение 0
34 Записывает в OriginZ.Component(Index) значение 0
35 Записывает в RangeOriginX.Component(Index) значение 0
36 Записывает в RangeOriginY.Component(Index) значение 0
37 Записывает в RangeOriginZ.Component(Index) значение 0
38 Записывает в ExtentX.Component(Index) значение 0
39 Записывает в ExtentY.Component(Index) значение 0
40 Записывает в ExtentZ.Component(Index) значение 0
41 Записывает в RadiusOrComponentScale.Component(Index) значение 0
42 Записывает в PackedRelativeBox[Index] значение 0
43 Записывает в MinDistanceSq.Component(Index) значение 0
44 Записывает в MinRangeSq.Component(Index) значение 0
45 Записывает в MaxRangeSq.Component(Index) значение FLT_MAX
46 Записывает в LastRenderTime.Component(Index) значение -FLT_MAX
```

<a id="sym-1355789"></a>

## FBounds4::OffsetBounds

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.inl, строка 49 · function

```
void FBounds4::OffsetBounds(int32 Index,const FVector & Offset)
```

AST · строки 49–56

```
51 Вызывает check(Index >= 0 && Index < 4)
53 Обновляет OriginX.Component(Index) операцией += с Offset.X
54 Обновляет OriginY.Component(Index) операцией += с Offset.Y
55 Обновляет OriginZ.Component(Index) операцией += с Offset.Z
```

<a id="sym-1355790"></a>

## FBounds4::UpdateLastRenderTime

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.inl, строка 58 · function

```
void FBounds4::UpdateLastRenderTime(int32 Index,float InLastRenderTime)
```

AST · строки 58–63

```
60 Вызывает check(Index >= 0 && Index < 4)
62 Записывает в LastRenderTime.Component(Index) значение InLastRenderTime
```

<a id="sym-1355791"></a>

## FBounds4::UpdateMaxDrawDistanceSquared

Source/Runtime/Engine/Private/Streaming/TextureInstanceView.inl, строка 65 · function

```
void FBounds4::UpdateMaxDrawDistanceSquared(int32 Index,float InMaxRangeSq)
```

AST · строки 65–69

```
67 Вызывает check(Index >= 0 && Index < 4)
68 Записывает в MaxRangeSq.Component(Index) значение InMaxRangeSq
```

<a id="sym-1355792"></a>

## FTextureMipAllocator::FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 12 · function

```
FTextureMipAllocator::FTextureMipAllocator(UTexture * Texture,ETickState InTickState,ETickThread InTickThread)
```

AST · строки 12–19

```
13 Инициализирует — : ResourceState(Texture->GetStreamableResourceState()) , CurrentFirstLODIdx(Texture->GetStreamableResourceState().ResidentFirstLODIdx()) , PendingFirstLODIdx(Texture->GetStreamableResourceState().RequestedFirstLODIdx()) , NextTickState(InTickState) , NextTickThread(InTickThread)
18 Пустое тело функции.
```

<a id="sym-1355793"></a>

## FTextureMipAllocator::FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 21 · prototype

```
FTextureMipAllocator::FTextureMipAllocator(const FTextureMipAllocator &)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355794"></a>

## FTextureMipAllocator::FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 22 · prototype

```
FTextureMipAllocator::FTextureMipAllocator(FTextureMipAllocator &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355795"></a>

## FTextureMipAllocator::~FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 23 · prototype

```
FTextureMipAllocator::~FTextureMipAllocator()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1355796"></a>

## FTextureMipAllocator::FinalizeMips

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 25 · function

```
bool FTextureMipAllocator::FinalizeMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 25–38

```
27 Если (!ensureMsgf(IntermediateTextureRHI.IsValid(), TEXT("FTextureMipAllocator::FinalizeMips - Finalized called but a IntermediateTextureRHI is empty. This must be a valid texture reference before finalization")))
29   Возвращает false
33 Вызывает Context.Resource->FinalizeStreaming(FRHICommandListImmediate::Get(), IntermediateTextureRHI)
36 Вызывает IntermediateTextureRHI.SafeRelease()
37 Возвращает true
```

<a id="sym-1355797"></a>

## FTextureMipAllocator::ExecuteGetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 40 · function

```
FTextureMipAllocator::ETickThread FTextureMipAllocator::ExecuteGetCancelThread() const
```

AST · строки 40–48

```
42 Если (IntermediateTextureRHI.IsValid())
44   Возвращает ETickThread::Render
47 Возвращает GetCancelThread()
```

<a id="sym-1355798"></a>

## FTextureMipAllocator::ExecuteCancel

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.cpp, строка 50 · function

```
void FTextureMipAllocator::ExecuteCancel(const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 50–54

```
52 Вызывает Cancel(SyncOptions)
53 Вызывает IntermediateTextureRHI.SafeRelease()
```

<a id="sym-1355799"></a>

## FTextureMipAllocator::FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 37 · prototype

```
FTextureMipAllocator::FTextureMipAllocator(UTexture * Texture,ETickState InTickState,ETickThread InTickThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355792)

Комментарий исходника

```
Constructor, defining the first tick step and thread.
```

<a id="sym-1355800"></a>

## FTextureMipAllocator::FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 38 · prototype

```
FTextureMipAllocator::FTextureMipAllocator(const FTextureMipAllocator &)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355793)

<a id="sym-1355801"></a>

## FTextureMipAllocator::FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 39 · prototype

```
FTextureMipAllocator::FTextureMipAllocator(FTextureMipAllocator &&)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355794)

<a id="sym-1355802"></a>

## FTextureMipAllocator::~FTextureMipAllocator

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 40 · prototype

```
FTextureMipAllocator::~FTextureMipAllocator()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355795)

<a id="sym-1355803"></a>

## FTextureMipAllocator::GetNextTickState

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 43 · function

```
ETickState FTextureMipAllocator::GetNextTickState() const
```

AST · строки 43–43

```
43 Возвращает NextTickState
```

<a id="sym-1355804"></a>

## FTextureMipAllocator::GetNextTickThread

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 44 · function

```
ETickThread FTextureMipAllocator::GetNextTickThread() const
```

AST · строки 44–44

```
44 Возвращает NextTickThread
```

<a id="sym-1355805"></a>

## FTextureMipAllocator::AllocateMips

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 56 · prototype

```
bool FTextureMipAllocator::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1355806"></a>

## FTextureMipAllocator::UploadMips

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 66 · prototype

```
bool FTextureMipAllocator::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1355807"></a>

## FTextureMipAllocator::FinalizeMips

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 76 · prototype

```
bool FTextureMipAllocator::FinalizeMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355796)

Комментарий исходника

```
Update the texture resource with the new RHI texture. Update is completed after this step and can not be canceled afterward..

@param Context - An update context constant throughout the FTextureStreamIn update. Gives things like which texture asset is updated and what mips are streamed in.
@param SyncOptions - Different sync options to control when the next tick of FTextureStreamIn can be scheduled.

Return true unless the texture update needs to be aborted because of invalid data or setup.
```

<a id="sym-1355808"></a>

## FTextureMipAllocator::ExecuteCancel

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 79 · prototype

```
void FTextureMipAllocator::ExecuteCancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355798)

Комментарий исходника

```
Wrapper around virtual Cancel.
```

<a id="sym-1355809"></a>

## FTextureMipAllocator::ExecuteGetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 82 · prototype

```
ETickThread FTextureMipAllocator::ExecuteGetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355797)

Комментарий исходника

```
Wrapper around virtual GetCancelThread.
```

<a id="sym-1355810"></a>

## FTextureMipAllocator::GetIntermediateTextureRHI

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 84 · function

```
const FTextureRHIRef & FTextureMipAllocator::GetIntermediateTextureRHI() const
```

Границы Ctags · строки 84–84

```
84 Возвращает IntermediateTextureRHI
```

<a id="sym-1355811"></a>

## FTextureMipAllocator::Cancel

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 95 · prototype

```
void FTextureMipAllocator::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1355812"></a>

## FTextureMipAllocator::GetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 98 · prototype

```
ETickThread FTextureMipAllocator::GetCancelThread() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1355813"></a>

## FTextureMipAllocator::AdvanceTo

Source/Runtime/Engine/Private/Streaming/TextureMipAllocator.h, строка 101 · function

```
void FTextureMipAllocator::AdvanceTo(ETickState InState,ETickThread InThread)
```

AST · строки 101–110

```
104 Вызывает check((uint32)NextTickState <= (uint32)InState)
106 Вызывает check((InState == ETickState::Done) == (InThread == ETickThread::None))
108 Записывает в NextTickState значение InState
109 Записывает в NextTickThread значение InThread
```

<a id="sym-1355814"></a>

## FTextureUpdateContext::FTextureUpdateContext

Source/Runtime/Engine/Private/Streaming/TextureMipDataProvider.cpp, строка 11 · function

```
FTextureUpdateContext::FTextureUpdateContext(const UTexture * InTexture,EThreadType InCurrentThread)
```

AST · строки 11–21

```
12 Инициализирует — : Texture(InTexture) , CurrentThread(InCurrentThread)
15 Вызывает check(InTexture)
16 Записывает в Resource значение Texture && Texture->GetResource() ? const_cast<UTexture*>(Texture)->GetResource()->GetStreamableTextureResource() : nullptr
17 Если (Resource)
19   Записывает в MipsView значение Resource->GetPlatformMipsView()
```

<a id="sym-1355815"></a>

## FTextureUpdateContext::FTextureUpdateContext

Source/Runtime/Engine/Private/Streaming/TextureMipDataProvider.cpp, строка 23 · function

```
FTextureUpdateContext::FTextureUpdateContext(const UStreamableRenderAsset * InTexture,EThreadType InCurrentThread)
```

AST · строки 23–26

```
24 Инициализирует — : FTextureUpdateContext(CastChecked<UTexture>(InTexture), InCurrentThread)
25 Пустое тело функции.
```

<a id="sym-1355816"></a>

## FTextureMipDataProvider::FTextureMipDataProvider

Source/Runtime/Engine/Private/Streaming/TextureMipDataProvider.cpp, строка 28 · function

```
FTextureMipDataProvider::FTextureMipDataProvider(const UTexture * Texture,ETickState InTickState,ETickThread InTickThread)
```

AST · строки 28–35

```
29 Инициализирует — : ResourceState(Texture->GetStreamableResourceState()) , CurrentFirstLODIdx(Texture->GetStreamableResourceState().ResidentFirstLODIdx()) , PendingFirstLODIdx(Texture->GetStreamableResourceState().RequestedFirstLODIdx()) , NextTickState(InTickState) , NextTickThread(InTickThread)
34 Пустое тело функции.
```

<a id="sym-1355817"></a>

## FTextureMipDataProvider::PostprocessGPUMipData

Source/Runtime/Engine/Private/Streaming/TextureMipDataProvider.cpp, строка 37 · function

```
bool FTextureMipDataProvider::PostprocessGPUMipData(const FTextureUpdateContext & Context,const FTextureRHIRef & TextureRHI,int32 FirstMip,int32 NumMips,const FTextureUpdateSyncOptions & SyncOptions)
```

AST с фрагментами · строки 37–42

```
39 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PostprocessGPUMipData(Context, TextureRHI, SyncOptions);
41 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1355818"></a>

## UTextureMipDataProviderFactory::UTextureMipDataProviderFactory

Source/Runtime/Engine/Private/Streaming/TextureMipDataProviderFactory.cpp, строка 11 · function

```
UTextureMipDataProviderFactory::UTextureMipDataProviderFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1355819"></a>

## FTextureStreamIn::IsSameThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 14 · function

```
bool FTextureStreamIn::IsSameThread(FTextureMipAllocator::ETickThread TickThread,int32 TaskThread)
```

AST · строки 14–25

```
16 Если (TaskThread == TT_Async)
18   Возвращает TickThread == FTextureMipAllocator::ETickThread::Async
20 Иначе
22   Вызывает check(TaskThread == TT_Render)
23   Возвращает TickThread == FTextureMipAllocator::ETickThread::Render
```

<a id="sym-1355820"></a>

## FTextureStreamIn::IsSameThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 27 · function

```
bool FTextureStreamIn::IsSameThread(FTextureMipDataProvider::ETickThread TickThread,int32 TaskThread)
```

AST · строки 27–38

```
29 Если (TaskThread == TT_Async)
31   Возвращает TickThread == FTextureMipDataProvider::ETickThread::Async
33 Иначе
35   Вызывает check(TaskThread == TT_Render)
36   Возвращает TickThread == FTextureMipDataProvider::ETickThread::Render
```

<a id="sym-1355821"></a>

## FTextureStreamIn::FTextureStreamIn

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 40 · function

```
FTextureStreamIn::FTextureStreamIn(const UTexture * InTexture,FTextureMipAllocator * InMipAllocator,FTextureMipDataProvider * InCustomMipDataProvider,FTextureMipDataProvider * InDefaultMipDataProvider)
```

AST · строки 40–82

```
46 Инициализирует — : TRenderAssetUpdate<FTextureUpdateContext>(InTexture)
48 Вызывает check(InMipAllocator)
49 Записывает в StartingMipIndex значение PendingFirstLODIdx
52 Вызывает MipAllocator.Reset(InMipAllocator)
53 Если (InCustomMipDataProvider)
55   Вызывает MipDataProviders.Emplace(InCustomMipDataProvider)
57 Вызывает check(InDefaultMipDataProvider)
58 Вызывает MipDataProviders.Emplace(InDefaultMipDataProvider)
61 Записывает в SyncOptions.bSnooze значение &bDeferExecution
62 Записывает в SyncOptions.Counter значение &TaskSynchronization
63 Записывает в SyncOptions.RescheduleCallback значение [this]() { if (!IsLocked()) { Tick(TT_None); } }
72 Объявляет — FContext Context(InTexture, TT_None);
73 Объявляет — const EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::Init);
74 Если (NextThread != TT_None)
76   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(InitMipDataProviders), TT_None, nullptr)
78 Иначе
80   Вызывает InitMipDataProviders(Context)
```

<a id="sym-1355822"></a>

## FTextureStreamIn::FTextureStreamIn::__anon19100f250102

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 64 · function

```
FTextureStreamIn::FTextureStreamIn::__anon19100f250102()
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [this]
65 Если (!IsLocked())
67   Вызывает Tick(TT_None)
```

<a id="sym-1355823"></a>

## FTextureStreamIn::~FTextureStreamIn

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 84 · function

```
FTextureStreamIn::~FTextureStreamIn()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-1355824"></a>

## FTextureStreamIn::GetMipDataProviderThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 88 · function

```
FRenderAssetUpdate::EThreadType FTextureStreamIn::GetMipDataProviderThread(FTextureMipDataProvider::ETickState TickState) const
```

AST · строки 88–110

```
90 Если (!IsCancelled())
92   Перебор — for (const TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
94     Вызывает check(MipDataProvider)
95     Если (MipDataProvider->GetNextTickState() == TickState)
97       Выбор ветви — switch (MipDataProvider->GetNextTickThread())
99         Ветка FTextureMipDataProvider::ETickThread::Async
100           Возвращает TT_Async
101         Ветка FTextureMipDataProvider::ETickThread::Render
102           Возвращает TT_Render
103         Ветка default
104           Вызывает check(false)
109 Возвращает TT_None
```

<a id="sym-1355825"></a>

## FTextureStreamIn::GetMipAllocatorThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 112 · function

```
FRenderAssetUpdate::EThreadType FTextureStreamIn::GetMipAllocatorThread(FTextureMipAllocator::ETickState TickState) const
```

AST · строки 112–128

```
114 Вызывает check(MipAllocator)
115 Если (!IsCancelled() && MipAllocator->GetNextTickState() == TickState)
117   Выбор ветви — switch (MipAllocator->GetNextTickThread())
119     Ветка FTextureMipAllocator::ETickThread::Async
120       Возвращает TT_Async
121     Ветка FTextureMipAllocator::ETickThread::Render
122       Возвращает TT_Render
123     Ветка default
124       Вызывает check(false)
127 Возвращает TT_None
```

<a id="sym-1355826"></a>

## FTextureStreamIn::GetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 130 · function

```
FRenderAssetUpdate::EThreadType FTextureStreamIn::GetCancelThread() const
```

AST · строки 130–160

```
133 Перебор — for (const TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
135   Вызывает check(MipDataProvider)
136   Выбор ветви — switch (MipDataProvider->GetCancelThread())
138     Ветка FTextureMipDataProvider::ETickThread::Async
139       Возвращает TT_Async
140     Ветка FTextureMipDataProvider::ETickThread::Render
141       Возвращает TT_Render
146 Если (MipAllocator)
148   Выбор ветви — switch (MipAllocator->ExecuteGetCancelThread())
150     Ветка FTextureMipAllocator::ETickThread::Async
151       Возвращает TT_Async
152     Ветка FTextureMipAllocator::ETickThread::Render
153       Возвращает TT_Render
159 Возвращает TT_Async
```

<a id="sym-1355827"></a>

## FTextureStreamIn::DoInitMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 166 · function

```
void FTextureStreamIn::DoInitMipDataProviders(const FContext & Context)
```

AST · строки 166–177

```
168 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
170   Вызывает check(MipDataProvider)
171   Если (MipDataProvider->GetNextTickState() == FTextureMipDataProvider::ETickState::Init && IsSameThread(MipDataProvider->GetNextTickThread(), Context.CurrentThread))
174     Вызывает MipDataProvider->Init(Context, SyncOptions)
```

<a id="sym-1355828"></a>

## FTextureStreamIn::DoAllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 179 · function

```
bool FTextureStreamIn::DoAllocateNewMips(const FContext & Context)
```

AST · строки 179–183

```
181 Вызывает check(MipAllocator && IsSameThread(MipAllocator->GetNextTickThread(), Context.CurrentThread))
182 Возвращает MipAllocator->AllocateMips(Context, MipInfos, SyncOptions)
```

<a id="sym-1355829"></a>

## FTextureStreamIn::DoGetMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 185 · function

```
void FTextureStreamIn::DoGetMipData(const FContext & Context)
```

AST · строки 185–196

```
187 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
189   Вызывает check(MipDataProvider)
190   Если (MipDataProvider->GetNextTickState() == FTextureMipDataProvider::ETickState::GetMips && IsSameThread(MipDataProvider->GetNextTickThread(), Context.CurrentThread))
193     Записывает в StartingMipIndex значение MipDataProvider->GetMips(Context, StartingMipIndex, MipInfos, SyncOptions)
```

<a id="sym-1355830"></a>

## FTextureStreamIn::DoPollMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 198 · function

```
bool FTextureStreamIn::DoPollMipData(const FContext & Context)
```

AST · строки 198–213

```
200 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
202   Вызывает check(MipDataProvider)
203   Если (MipDataProvider->GetNextTickState() == FTextureMipDataProvider::ETickState::PollMips && IsSameThread(MipDataProvider->GetNextTickThread(), Context.CurrentThread))
206     Если (!MipDataProvider->PollMips(SyncOptions))
208       Возвращает false
212 Возвращает true
```

<a id="sym-1355831"></a>

## FTextureStreamIn::DoUploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 215 · function

```
bool FTextureStreamIn::DoUploadNewMips(const FContext & Context)
```

AST · строки 215–219

```
217 Вызывает check(MipAllocator && IsSameThread(MipAllocator->GetNextTickThread(), Context.CurrentThread))
218 Возвращает MipAllocator->UploadMips(Context, SyncOptions)
```

<a id="sym-1355832"></a>

## FTextureStreamIn::DoPostprocessGPUMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 221 · function

```
bool FTextureStreamIn::DoPostprocessGPUMipData(const FContext & Context)
```

AST · строки 221–239

```
223 Объявляет — const int32 MipOffset = !!(MipAllocator->GetIntermediateTextureRHI()->GetFlags() & TexCreate_Virtual) ? 0 : PendingFirstLODIdx;
224 Объявляет — const int32 NumMips = CurrentFirstLODIdx - PendingFirstLODIdx;
226 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
228   Вызывает check(MipDataProvider)
229   Если (MipDataProvider->GetNextTickState() == FTextureMipDataProvider::ETickState::PostprocessGPUMipData && IsSameThread(MipDataProvider->GetNextTickThread(), Context.CurrentThread))
232     Если (!MipDataProvider->PostprocessGPUMipData(Context, MipAllocator->GetIntermediateTextureRHI(), PendingFirstLODIdx - MipOffset, NumMips, SyncOptions))
234       Возвращает false
238 Возвращает true
```

<a id="sym-1355833"></a>

## FTextureStreamIn::DoFinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 241 · function

```
bool FTextureStreamIn::DoFinalizeNewMips(const FContext & Context)
```

AST · строки 241–245

```
243 Вызывает check(MipAllocator && IsSameThread(FTextureMipAllocator::ETickThread::Render, Context.CurrentThread))
244 Возвращает MipAllocator->FinalizeMips(Context, SyncOptions)
```

<a id="sym-1355834"></a>

## FTextureStreamIn::DoCleanUpMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 247 · function

```
void FTextureStreamIn::DoCleanUpMipDataProviders(const FContext & Context)
```

AST · строки 247–258

```
249 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
251   Вызывает check(MipDataProvider)
252   Если (MipDataProvider->GetNextTickState() == FTextureMipDataProvider::ETickState::CleanUp && IsSameThread(MipDataProvider->GetNextTickThread(), Context.CurrentThread))
255     Вызывает MipDataProvider->CleanUp(SyncOptions)
```

<a id="sym-1355835"></a>

## FTextureStreamIn::InitMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 264 · function

```
void FTextureStreamIn::InitMipDataProviders(const FContext & Context)
```

AST · строки 264–290

```
266 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::InitMipDataProviders"), STAT_TextureStreamIn_InitMipDataProviders, STATGROUP_StreamingDetails)
269 Вызывает DoInitMipDataProviders(Context)
272 Объявляет — EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::Init);
273 Если (NextThread != TT_None)
275   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(InitMipDataProviders), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
277 Иначе
279   Записывает в NextThread значение GetMipAllocatorThread(FTextureMipAllocator::ETickState::AllocateMips)
280   Если (NextThread != TT_None)
282     Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(AllocateNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
284   Иначе
286     Вызывает MarkAsCancelled()
287     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355836"></a>

## FTextureStreamIn::AllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 292 · function

```
void FTextureStreamIn::AllocateNewMips(const FContext & Context)
```

AST · строки 292–330

```
294 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::AllocateNewMips"), STAT_TextureStreamIn_AllocateNewMips, STATGROUP_StreamingDetails)
297 Если (!DoAllocateNewMips(Context))
299   Вызывает MarkAsCancelled()
303 Объявляет — EThreadType NextThread = GetMipAllocatorThread(FTextureMipAllocator::ETickState::AllocateMips);
304 Если (NextThread != TT_None)
306   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(AllocateNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
308 Иначе
311   Цикл — for (int32 MipIndex = PendingFirstLODIdx; MipIndex < CurrentFirstLODIdx; ++MipIndex)
313     Если (!MipInfos.IsValidIndex(MipIndex) || !MipInfos[MipIndex].DestData)
315       Вызывает MarkAsCancelled()
319   Записывает в NextThread значение GetMipDataProviderThread(FTextureMipDataProvider::ETickState::GetMips)
320   Если (NextThread != TT_None)
322     Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(GetMipData), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
324   Иначе
326     Вызывает MarkAsCancelled()
327     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355837"></a>

## FTextureStreamIn::GetMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 332 · function

```
void FTextureStreamIn::GetMipData(const FContext & Context)
```

AST · строки 332–372

```
334 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::GetMipData"), STAT_TextureStreamIn_GetMipData, STATGROUP_StreamingDetails)
337 Вызывает DoGetMipData(Context)
340 Объявляет — EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::GetMips);
341 Если (NextThread != TT_None)
343   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(GetMipData), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
345 Иначе
348   Если (StartingMipIndex != CurrentFirstLODIdx)
350     Вызывает MarkAsCancelled()
353   Если (!IsCancelled())
355     Записывает в NextThread значение GetMipDataProviderThread(FTextureMipDataProvider::ETickState::PollMips)
357     Если (NextThread != TT_None)
359       Записывает в bIsPollingMipData значение true
360       Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(PollMipData), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
362     Иначе
364       Вызывает PollMipData(Context)
367   Иначе
369     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355838"></a>

## FTextureStreamIn::PollMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 374 · function

```
void FTextureStreamIn::PollMipData(const FContext & Context)
```

AST · строки 374–414

```
376 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::PollMipData"), STAT_TextureStreamIn_PollMipData, STATGROUP_StreamingDetails)
379 Если (!DoPollMipData(Context))
381   Вызывает MarkAsCancelled()
385 Объявляет — EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::PollMips);
386 Если (NextThread != TT_None)
388   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(PollMipData), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
390 Иначе
392   Записывает в bIsPollingMipData значение false
393   Объявляет — bool bCancelled = IsCancelled();
394   Если (!bCancelled)
396     Записывает в NextThread значение GetMipAllocatorThread(FTextureMipAllocator::ETickState::UploadMips)
398     Если (NextThread != TT_None)
400       Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(UploadNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
402     Иначе
404       Вызывает MarkAsCancelled()
405       Записывает в bCancelled значение true
409   Если (bCancelled)
411     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355839"></a>

## FTextureStreamIn::UploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 416 · function

```
void FTextureStreamIn::UploadNewMips(const FContext & Context)
```

AST · строки 416–452

```
418 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::UploadNewMips"), STAT_TextureStreamIn_UploadNewMips, STATGROUP_StreamingDetails)
421 Если (!DoUploadNewMips(Context))
423   Вызывает MarkAsCancelled()
427 Объявляет — EThreadType NextThread = GetMipAllocatorThread(FTextureMipAllocator::ETickState::UploadMips);
429 Если (NextThread != TT_None)
431   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(UploadNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
433 Иначе
433   Если (!IsCancelled())
436     Записывает в NextThread значение GetMipDataProviderThread(FTextureMipDataProvider::ETickState::PostprocessGPUMipData)
438     Если (NextThread != TT_None)
440       Записывает в bIsPostprocessingGPUMipData значение true
441       Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(PostprocessGPUMipData), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
443     Иначе
445       Вызывает PostprocessGPUMipData(Context)
448   Иначе
450     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355840"></a>

## FTextureStreamIn::PostprocessGPUMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 454 · function

```
void FTextureStreamIn::PostprocessGPUMipData(const FContext & Context)
```

AST · строки 454–481

```
456 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::PostprocessGPUMipData"), STAT_TextureStreamIn_PostprocessGPUMipData, STATGROUP_StreamingDetails)
459 Если (!DoPostprocessGPUMipData(Context))
461   Вызывает MarkAsCancelled()
465 Объявляет — EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::PostprocessGPUMipData);
467 Если (NextThread != TT_None)
469   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(PostprocessGPUMipData), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
471 Иначе
471   Если (!IsCancelled())
473     Записывает в bIsPostprocessingGPUMipData значение false
475     Вызывает PushTask(Context, EThreadType::TT_Render, SRA_UPDATE_CALLBACK(FinalizeNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
477   Иначе
479     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355841"></a>

## FTextureStreamIn::FinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 483 · function

```
void FTextureStreamIn::FinalizeNewMips(const FContext & Context)
```

AST · строки 483–524

```
485 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::FinalizeNewMips"), STAT_TextureStreamIn_FinalizeNewMips, STATGROUP_StreamingDetails)
488 Если (!DoFinalizeNewMips(Context))
490   Вызывает MarkAsCancelled()
494 Если (!IsCancelled())
497   Вызывает MarkAsSuccessfullyFinished()
500   Вызывает MipAllocator.Reset()
501   Вызывает MipInfos.Empty()
503   Объявляет — EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::CleanUp);
505   Если (NextThread != TT_None)
507     Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(CleanUpMipDataProviders), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
509   Иначе
511     Вызывает CleanUpMipDataProviders(Context)
514 Иначе
517   Если (MipAllocator->GetNextTickState() == FTextureMipAllocator::ETickState::Done)
519     Вызывает MarkAsSuccessfullyFinished()
522   Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355842"></a>

## FTextureStreamIn::CleanUpMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 526 · function

```
void FTextureStreamIn::CleanUpMipDataProviders(const FContext & Context)
```

AST · строки 526–544

```
528 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::CleanUpMipDataProviders"), STAT_TextureStreamIn_CleanUpMipDataProviders, STATGROUP_StreamingDetails)
531 Вызывает DoCleanUpMipDataProviders(Context)
534 Объявляет — EThreadType NextThread = GetMipDataProviderThread(FTextureMipDataProvider::ETickState::CleanUp);
535 Если (NextThread != TT_None)
537   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(CleanUpMipDataProviders), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
539 Иначе
542   Вызывает MipDataProviders.Empty()
```

<a id="sym-1355843"></a>

## FTextureStreamIn::Cancel

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 546 · function

```
void FTextureStreamIn::Cancel(const FContext & Context)
```

AST · строки 546–601

```
548 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamIn::Cancel"), STAT_TextureStreamIn_Cancel, STATGROUP_StreamingDetails)
550 Объявляет — EThreadType NextThread = TT_None;
553 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : MipDataProviders)
555   Вызывает check(MipDataProvider)
556   Если (IsSameThread(MipDataProvider->GetCancelThread(), Context.CurrentThread))
558     Вызывает MipDataProvider->Cancel(SyncOptions)
560   Выбор ветви — switch (MipDataProvider->GetCancelThread())
562     Ветка FTextureMipDataProvider::ETickThread::Async
563       Записывает в NextThread значение TT_Async
564       Выходит из ближайшего цикла или switch — break;
565     Ветка FTextureMipDataProvider::ETickThread::Render
566       Записывает в NextThread значение TT_Render
567       Выходит из ближайшего цикла или switch — break;
570 Если (NextThread != TT_None)
572   Вызывает PushTask(Context, TT_None, nullptr, NextThread, SRA_UPDATE_CALLBACK(Cancel))
573   Завершает вызов без значения
575 Вызывает MipDataProviders.Empty()
578 Если (MipAllocator)
580   Если (IsSameThread(MipAllocator->ExecuteGetCancelThread(), Context.CurrentThread))
582     Вызывает MipAllocator->ExecuteCancel(SyncOptions)
584   Выбор ветви — switch (MipAllocator->ExecuteGetCancelThread())
586     Ветка FTextureMipAllocator::ETickThread::Async
587       Записывает в NextThread значение TT_Async
588       Выходит из ближайшего цикла или switch — break;
589     Ветка FTextureMipAllocator::ETickThread::Render
590       Записывает в NextThread значение TT_Render
591       Выходит из ближайшего цикла или switch — break;
593   Если (NextThread != TT_None)
595     Вызывает PushTask(Context, TT_None, nullptr, NextThread, SRA_UPDATE_CALLBACK(Cancel))
596     Завершает вызов без значения
598   Вызывает MipAllocator.Reset()
599   Вызывает MipInfos.Empty()
```

<a id="sym-1355844"></a>

## FTextureStreamIn::Abort

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 603 · function

```
void FTextureStreamIn::Abort()
```

AST · строки 603–613

```
605 Вызывает MarkAsCancelled()
607 Если (bIsPollingMipData || bIsPostprocessingGPUMipData)
611   Вызывает (new FAsyncAbortPollMipsTask(this, bIsPollingMipData, bIsPostprocessingGPUMipData))->StartBackgroundTask()
```

<a id="sym-1355845"></a>

## FTextureStreamIn::FAbortPollMipsTask::DoWork

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.cpp, строка 615 · function

```
void FTextureStreamIn::FAbortPollMipsTask::DoWork()
```

Границы Ctags · строки 615–635

```
617 Вызывает check(PendingUpdate)
621 Объявляет — const ETaskState PreviousTaskState = PendingUpdate->DoLock();
622 Перебор — for (TUniquePtr<FTextureMipDataProvider>& MipDataProvider : PendingUpdate->MipDataProviders)
624   Вызывает check(MipDataProvider)
625   Если (bIsPollingMipData)
627     Вызывает MipDataProvider->AbortPollMips()
629   Иначе
629     Если (bIsPostprocessingGPUMipData)
631       Вызывает MipDataProvider->AbortPostprocessGPUMipData()
634 Вызывает PendingUpdate->DoUnlock(PreviousTaskState)
```

<a id="sym-1355846"></a>

## FTextureStreamIn::FTextureStreamIn

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 29 · prototype

```
FTextureStreamIn::FTextureStreamIn(const UTexture * InTexture,FTextureMipAllocator * InMipAllocator,FTextureMipDataProvider * InCustomMipDataProvider,FTextureMipDataProvider * InDefaultMipDataProvider)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355821)

<a id="sym-1355847"></a>

## FTextureStreamIn::~FTextureStreamIn

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 30 · prototype

```
FTextureStreamIn::~FTextureStreamIn()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355823)

<a id="sym-1355848"></a>

## FTextureStreamIn::InitMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 33 · prototype

```
void FTextureStreamIn::InitMipDataProviders(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355835)

Комментарий исходника

```
Route FTextureMipDataProvider::Init()
```

<a id="sym-1355849"></a>

## FTextureStreamIn::AllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 36 · prototype

```
void FTextureStreamIn::AllocateNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355836)

Комментарий исходника

```
Route FTextureMipAllocator::AllocateMips()
```

<a id="sym-1355850"></a>

## FTextureStreamIn::GetMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 39 · prototype

```
void FTextureStreamIn::GetMipData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355837)

Комментарий исходника

```
Route FTextureMipDataProvider::GetMips()
```

<a id="sym-1355851"></a>

## FTextureStreamIn::PollMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 42 · prototype

```
void FTextureStreamIn::PollMipData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355838)

Комментарий исходника

```
Route FTextureMipDataProvider::PollMips()
```

<a id="sym-1355852"></a>

## FTextureStreamIn::UploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 45 · prototype

```
void FTextureStreamIn::UploadNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355839)

Комментарий исходника

```
Route FTextureMipAllocator::UploadMips()
```

<a id="sym-1355853"></a>

## FTextureStreamIn::PostprocessGPUMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 48 · prototype

```
void FTextureStreamIn::PostprocessGPUMipData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355840)

Комментарий исходника

```
Route FTextureMipDataProvider::PostprocessGPUMipData
```

<a id="sym-1355854"></a>

## FTextureStreamIn::FinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 51 · prototype

```
void FTextureStreamIn::FinalizeNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355841)

Комментарий исходника

```
Update the texture resource with the new RHI texture. Update is completed after this step and can not be canceled afterward.
```

<a id="sym-1355855"></a>

## FTextureStreamIn::CleanUpMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 54 · prototype

```
void FTextureStreamIn::CleanUpMipDataProviders(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355842)

Комментарий исходника

```
Route FTextureMipDataProvider::CleanUp()
```

<a id="sym-1355856"></a>

## FTextureStreamIn::Cancel

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 57 · prototype

```
void FTextureStreamIn::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355843)

Комментарий исходника

```
Execute the cancellation for both MipAllocator and MipDataProviders.
```

<a id="sym-1355857"></a>

## FTextureStreamIn::Abort

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 60 · prototype

```
void FTextureStreamIn::Abort()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355844)

Комментарий исходника

```
Start an async task to cancel pending IO requests.
```

<a id="sym-1355858"></a>

## FTextureStreamIn::DoInitMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 74 · prototype

```
void FTextureStreamIn::DoInitMipDataProviders(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355827)

Комментарий исходника

```
The actual implementation of the update steps which redirect to FTextureMipAllocator and FTextureMipDataProvider.
```

<a id="sym-1355859"></a>

## FTextureStreamIn::DoAllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 75 · prototype

```
bool FTextureStreamIn::DoAllocateNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355828)

<a id="sym-1355860"></a>

## FTextureStreamIn::DoGetMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 76 · prototype

```
void FTextureStreamIn::DoGetMipData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355829)

<a id="sym-1355861"></a>

## FTextureStreamIn::DoPollMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 77 · prototype

```
bool FTextureStreamIn::DoPollMipData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355830)

<a id="sym-1355862"></a>

## FTextureStreamIn::DoUploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 78 · prototype

```
bool FTextureStreamIn::DoUploadNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355831)

<a id="sym-1355863"></a>

## FTextureStreamIn::DoPostprocessGPUMipData

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 79 · prototype

```
bool FTextureStreamIn::DoPostprocessGPUMipData(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355832)

<a id="sym-1355864"></a>

## FTextureStreamIn::DoFinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 80 · prototype

```
bool FTextureStreamIn::DoFinalizeNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355833)

<a id="sym-1355865"></a>

## FTextureStreamIn::DoCleanUpMipDataProviders

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 81 · prototype

```
void FTextureStreamIn::DoCleanUpMipDataProviders(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355834)

<a id="sym-1355866"></a>

## FTextureStreamIn::GetMipDataProviderThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 83 · prototype

```
EThreadType FTextureStreamIn::GetMipDataProviderThread(FTextureMipDataProvider::ETickState TickState) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355824)

<a id="sym-1355867"></a>

## FTextureStreamIn::GetMipAllocatorThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 84 · prototype

```
EThreadType FTextureStreamIn::GetMipAllocatorThread(FTextureMipAllocator::ETickState TickState) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355825)

<a id="sym-1355868"></a>

## FTextureStreamIn::GetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 86 · prototype

```
EThreadType FTextureStreamIn::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355826)

<a id="sym-1355869"></a>

## FTextureStreamIn::FAbortPollMipsTask::FAbortPollMipsTask

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 94 · function

```
FTextureStreamIn::FAbortPollMipsTask::FAbortPollMipsTask(FTextureStreamIn * InPendingUpdate,bool bInIsPollingMipData,bool bInIsPostprocessingGPUMipData)
```

AST · строки 94–99

```
95 Инициализирует — : PendingUpdate(InPendingUpdate) , bIsPollingMipData(bInIsPollingMipData) , bIsPostprocessingGPUMipData(bInIsPostprocessingGPUMipData)
98 Пустое тело функции.
```

<a id="sym-1355870"></a>

## FTextureStreamIn::FAbortPollMipsTask::DoWork

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 100 · prototype

```
void FTextureStreamIn::FAbortPollMipsTask::DoWork()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355845)

<a id="sym-1355871"></a>

## FTextureStreamIn::FAbortPollMipsTask::GetStatId

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 101 · function

```
TStatId FTextureStreamIn::FAbortPollMipsTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAbortPollMipsTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAbortPollMipsTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1355872"></a>

## FTextureStreamIn::IsSameThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 117 · prototype

```
bool FTextureStreamIn::IsSameThread(FTextureMipAllocator::ETickThread TickThread,int32 TaskThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355819)

Комментарий исходника

```
Whether FTextureMipAllocator::ETickThread is the same thread as EThreadType (as int32).
```

<a id="sym-1355873"></a>

## FTextureStreamIn::IsSameThread

Source/Runtime/Engine/Private/Streaming/TextureStreamIn.h, строка 120 · prototype

```
bool FTextureStreamIn::IsSameThread(FTextureMipDataProvider::ETickThread TickThread,int32 TaskThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355820)

Комментарий исходника

```
Whether FTextureMipDataProvider::ETickThread is the same thread as EThreadType (as int32).
```

<a id="sym-1355874"></a>

## FTextureStreamOut::IsSameThread

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 12 · function

```
bool FTextureStreamOut::IsSameThread(FTextureMipAllocator::ETickThread TickThread,int32 TaskThread)
```

AST · строки 12–23

```
14 Если (TaskThread == TT_Async)
16   Возвращает TickThread == FTextureMipAllocator::ETickThread::Async
18 Иначе
20   Вызывает check(TaskThread == TT_Render)
21   Возвращает TickThread == FTextureMipAllocator::ETickThread::Render
```

<a id="sym-1355875"></a>

## FTextureStreamOut::FTextureStreamOut

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 25 · function

```
FTextureStreamOut::FTextureStreamOut(const UTexture * InTexture,FTextureMipAllocator * InMipAllocator)
```

AST · строки 25–56

```
26 Инициализирует — : TRenderAssetUpdate<FTextureUpdateContext>(InTexture)
28 Вызывает check(InMipAllocator)
31 Вызывает MipAllocator.Reset(InMipAllocator)
34 Записывает в SyncOptions.bSnooze значение &bDeferExecution
35 Записывает в SyncOptions.Counter значение &TaskSynchronization
36 Записывает в SyncOptions.RescheduleCallback значение [this]() { if (!IsLocked()) { Tick(TT_None); } }
45 Объявляет — FContext Context(InTexture, TT_None);
46 Объявляет — const EThreadType NextThread = GetMipAllocatorThread(FTextureMipAllocator::ETickState::AllocateMips);
47 Если (NextThread != TT_None)
49   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(AllocateNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
51 Иначе
53   Вызывает MarkAsCancelled()
54   Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355876"></a>

## FTextureStreamOut::FTextureStreamOut::__anon1e18e9060102

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 37 · function

```
FTextureStreamOut::FTextureStreamOut::__anon1e18e9060102()
```

Лямбда AST · строки 37–42

```
36 Захват лямбды — [this]
38 Если (!IsLocked())
40   Вызывает Tick(TT_None)
```

<a id="sym-1355877"></a>

## FTextureStreamOut::~FTextureStreamOut

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 58 · function

```
FTextureStreamOut::~FTextureStreamOut()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1355878"></a>

## FTextureStreamOut::GetMipAllocatorThread

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 62 · function

```
FRenderAssetUpdate::EThreadType FTextureStreamOut::GetMipAllocatorThread(FTextureMipAllocator::ETickState TickState) const
```

AST · строки 62–78

```
64 Вызывает check(MipAllocator)
65 Если (!IsCancelled() && MipAllocator->GetNextTickState() == TickState)
67   Выбор ветви — switch (MipAllocator->GetNextTickThread())
69     Ветка FTextureMipAllocator::ETickThread::Async
70       Возвращает TT_Async
71     Ветка FTextureMipAllocator::ETickThread::Render
72       Возвращает TT_Render
73     Ветка default
74       Вызывает check(false)
77 Возвращает TT_None
```

<a id="sym-1355879"></a>

## FTextureStreamOut::GetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 80 · function

```
FRenderAssetUpdate::EThreadType FTextureStreamOut::GetCancelThread() const
```

AST · строки 80–96

```
83 Если (MipAllocator)
85   Выбор ветви — switch (MipAllocator->ExecuteGetCancelThread())
87     Ветка FTextureMipAllocator::ETickThread::Async
88       Возвращает TT_Async
89     Ветка FTextureMipAllocator::ETickThread::Render
90       Возвращает TT_Render
95 Возвращает TT_Async
```

<a id="sym-1355880"></a>

## FTextureStreamOut::DoAllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 102 · function

```
bool FTextureStreamOut::DoAllocateNewMips(const FContext & Context)
```

AST · строки 102–107

```
104 Вызывает check(MipAllocator && IsSameThread(MipAllocator->GetNextTickThread(), Context.CurrentThread))
105 Объявляет — FTextureMipInfoArray MipInfos;
106 Возвращает MipAllocator->AllocateMips(Context, MipInfos, SyncOptions)
```

<a id="sym-1355881"></a>

## FTextureStreamOut::DoUploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 109 · function

```
bool FTextureStreamOut::DoUploadNewMips(const FContext & Context)
```

AST · строки 109–113

```
111 Вызывает check(MipAllocator && IsSameThread(MipAllocator->GetNextTickThread(), Context.CurrentThread))
112 Возвращает MipAllocator->UploadMips(Context, SyncOptions)
```

<a id="sym-1355882"></a>

## FTextureStreamOut::DoFinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 115 · function

```
bool FTextureStreamOut::DoFinalizeNewMips(const FContext & Context)
```

AST · строки 115–119

```
117 Вызывает check(MipAllocator && IsSameThread(FTextureMipAllocator::ETickThread::Render, Context.CurrentThread))
118 Возвращает MipAllocator->FinalizeMips(Context, SyncOptions)
```

<a id="sym-1355883"></a>

## FTextureStreamOut::AllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 125 · function

```
void FTextureStreamOut::AllocateNewMips(const FContext & Context)
```

AST · строки 125–158

```
127 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamOut::AllocateNewMips"), STAT_TextureStreamOut_AllocateNewMips, STATGROUP_StreamingDetails)
130 Если (!DoAllocateNewMips(Context))
132   Вызывает MarkAsCancelled()
136 Объявляет — EThreadType NextThread = GetMipAllocatorThread(FTextureMipAllocator::ETickState::AllocateMips);
137 Если (NextThread != TT_None)
139   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(AllocateNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
141 Иначе
141   Если (!IsCancelled())
143     Записывает в NextThread значение GetMipAllocatorThread(FTextureMipAllocator::ETickState::UploadMips)
145     Если (NextThread != TT_None)
147       Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(UploadNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
149     Иначе
151       Вызывает PushTask(Context, EThreadType::TT_Render, SRA_UPDATE_CALLBACK(FinalizeNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
154   Иначе
156     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355884"></a>

## FTextureStreamOut::UploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 160 · function

```
void FTextureStreamOut::UploadNewMips(const FContext & Context)
```

AST · строки 160–187

```
162 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamOut::UploadNewMips"), STAT_TextureStreamOut_UploadNewMips, STATGROUP_StreamingDetails)
165 Если (!DoUploadNewMips(Context))
167   Вызывает MarkAsCancelled()
171 Объявляет — EThreadType NextThread = GetMipAllocatorThread(FTextureMipAllocator::ETickState::UploadMips);
172 Если (NextThread != TT_None)
174   Вызывает PushTask(Context, NextThread, SRA_UPDATE_CALLBACK(UploadNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
176 Иначе
178   Если (!IsCancelled())
180     Вызывает PushTask(Context, EThreadType::TT_Render, SRA_UPDATE_CALLBACK(FinalizeNewMips), GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
182   Иначе
184     Вызывает PushTask(Context, TT_None, nullptr, GetCancelThread(), SRA_UPDATE_CALLBACK(Cancel))
```

<a id="sym-1355885"></a>

## FTextureStreamOut::FinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 189 · function

```
void FTextureStreamOut::FinalizeNewMips(const FContext & Context)
```

AST · строки 189–205

```
191 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamOut::FinalizeNewMips"), STAT_TextureStreamOut_FinalizeNewMips, STATGROUP_StreamingDetails)
194 Если (DoFinalizeNewMips(Context))
196   Вызывает MarkAsSuccessfullyFinished()
198 Иначе
200   Вызывает MarkAsCancelled()
204 Вызывает MipAllocator.Reset()
```

<a id="sym-1355886"></a>

## FTextureStreamOut::Cancel

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.cpp, строка 207 · function

```
void FTextureStreamOut::Cancel(const FContext & Context)
```

AST · строки 207–236

```
209 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextureStreamOut::Cancel"), STAT_TextureStreamOut_Cancel, STATGROUP_StreamingDetails)
211 Объявляет — EThreadType NextThread = TT_None;
214 Если (MipAllocator)
216   Если (IsSameThread(MipAllocator->ExecuteGetCancelThread(), Context.CurrentThread))
218     Вызывает MipAllocator->ExecuteCancel(SyncOptions)
220   Выбор ветви — switch (MipAllocator->ExecuteGetCancelThread())
222     Ветка FTextureMipAllocator::ETickThread::Async
223       Записывает в NextThread значение TT_Async
224       Выходит из ближайшего цикла или switch — break;
225     Ветка FTextureMipAllocator::ETickThread::Render
226       Записывает в NextThread значение TT_Render
227       Выходит из ближайшего цикла или switch — break;
229   Если (NextThread != TT_None)
231     Вызывает PushTask(Context, TT_None, nullptr, NextThread, SRA_UPDATE_CALLBACK(Cancel))
232     Завершает вызов без значения
234   Вызывает MipAllocator.Reset()
```

<a id="sym-1355887"></a>

## FTextureStreamOut::FTextureStreamOut

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 22 · prototype

```
FTextureStreamOut::FTextureStreamOut(const UTexture * InTexture,FTextureMipAllocator * InMipAllocator)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355875)

<a id="sym-1355888"></a>

## FTextureStreamOut::~FTextureStreamOut

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 23 · prototype

```
FTextureStreamOut::~FTextureStreamOut()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355877)

<a id="sym-1355889"></a>

## FTextureStreamOut::AllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 26 · prototype

```
void FTextureStreamOut::AllocateNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355883)

Комментарий исходника

```
Route FTextureMipAllocator::AllocateMips()
```

<a id="sym-1355890"></a>

## FTextureStreamOut::UploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 29 · prototype

```
void FTextureStreamOut::UploadNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355884)

Комментарий исходника

```
Route FTextureMipAllocator::UploadMips()
```

<a id="sym-1355891"></a>

## FTextureStreamOut::FinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 32 · prototype

```
void FTextureStreamOut::FinalizeNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355885)

Комментарий исходника

```
Route FTextureMipAllocator::FinalizeMips()
```

<a id="sym-1355892"></a>

## FTextureStreamOut::Cancel

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 35 · prototype

```
void FTextureStreamOut::Cancel(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355886)

Комментарий исходника

```
Execute the cancellation for both MipAllocator.
```

<a id="sym-1355893"></a>

## FTextureStreamOut::DoAllocateNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 44 · prototype

```
bool FTextureStreamOut::DoAllocateNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355880)

Комментарий исходника

```
The actual implementation of the update steps which redirect to FTextureMipAllocator and FTextureMipDataProvider.
```

<a id="sym-1355894"></a>

## FTextureStreamOut::DoUploadNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 45 · prototype

```
bool FTextureStreamOut::DoUploadNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355881)

<a id="sym-1355895"></a>

## FTextureStreamOut::DoFinalizeNewMips

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 46 · prototype

```
bool FTextureStreamOut::DoFinalizeNewMips(const FContext & Context)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355882)

<a id="sym-1355896"></a>

## FTextureStreamOut::GetMipAllocatorThread

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 48 · prototype

```
EThreadType FTextureStreamOut::GetMipAllocatorThread(FTextureMipAllocator::ETickState TickState) const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355878)

<a id="sym-1355897"></a>

## FTextureStreamOut::GetCancelThread

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 50 · prototype

```
EThreadType FTextureStreamOut::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355879)

<a id="sym-1355898"></a>

## FTextureStreamOut::IsSameThread

Source/Runtime/Engine/Private/Streaming/TextureStreamOut.h, строка 55 · prototype

```
bool FTextureStreamOut::IsSameThread(FTextureMipAllocator::ETickThread TickThread,int32 TaskThread)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355874)

Комментарий исходника

```
Whether FTextureMipAllocator::ETickThread is the same thread as EThreadType (as int32).
```

<a id="sym-1355899"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(TextureStreamingBuild)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1355900"></a>

## GetPackedTextureStreamingQualityLevelFeatureLevel

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 43 · function

```
uint32 GetPackedTextureStreamingQualityLevelFeatureLevel(EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 43–46

```
45 Возвращает ((uint32)InQualityLevel << 16) | ((uint32)InFeatureLevel & 0xFFFF)
```

<a id="sym-1355901"></a>

## ComputeHashTextureStreamingDataForActor

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 48 · function

```
uint32 ComputeHashTextureStreamingDataForActor(AActor * InActor)
```

AST · строки 48–73

```
50 Объявляет — uint32 Hash = 0;
51 Если (UActorTextureStreamingBuildDataComponent* BuiltDataComponent = InActor->FindComponentByClass<UActorTextureStreamingBuildDataComponent>())
53   Записывает в Hash значение FCrc::TypeCrc32(BuiltDataComponent->ComputeHash(), Hash)
56 Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
57 Вызывает InActor->GetComponents(Primitives)
59 Объявляет — TArray<uint32> PrimitiveHashes;
60 Перебор — for (UPrimitiveComponent* Primitive : Primitives)
62   Если (Primitive)
64     Вызывает PrimitiveHashes.Add(FCrc::TypeCrc32(Primitive->ComputeHashTextureStreamingBuiltData()))
67 Вызывает PrimitiveHashes.Sort()
68 Перебор — for (uint32 PrimitiveHash : PrimitiveHashes)
70   Записывает в Hash значение FCrc::TypeCrc32(PrimitiveHash, Hash)
72 Возвращает Hash
```

<a id="sym-1355902"></a>

## BuildActorTextureStreamingData

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 75 · function

```
void BuildActorTextureStreamingData(AActor * InActor,EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 75–108

```
77 Если (!InActor || InActor->IsTemplate())
79   Завершает вызов без значения
81 Объявляет — uint32 OldHash = ComputeHashTextureStreamingDataForActor(InActor);
83 Объявляет — TSet<FGuid> DummyResourceGuids;
84 Объявляет — UActorTextureStreamingBuildDataComponent* BuiltDataComponent = InActor->FindComponentByClass<UActorTextureStreamingBuildDataComponent>();
85 Если (!BuiltDataComponent)
87   Записывает в BuiltDataComponent значение NewObject<UActorTextureStreamingBuildDataComponent>(InActor, NAME_None, RF_Transactional)
88   Вызывает InActor->AddInstanceComponent(BuiltDataComponent)
90 Вызывает BuiltDataComponent->InitializeTextureStreamingContainer(GetPackedTextureStreamingQualityLevelFeatureLevel(InQualityLevel, InFeatureLevel))
92 Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
93 Вызывает InActor->GetComponents(Primitives)
94 Перебор — for (UPrimitiveComponent* Primitive : Primitives)
96   Если (Primitive)
98     Вызывает Primitive->BuildTextureStreamingData(TSB_ActorBuild, InQualityLevel, InFeatureLevel, DummyResourceGuids)
103 Объявляет — uint32 NewHash = ComputeHashTextureStreamingDataForActor(InActor);
104 Если (NewHash != OldHash)
106   Вызывает InActor->GetPackage()->MarkPackageDirty()
```

<a id="sym-1355903"></a>

## BuildLevelTextureStreamingComponentDataFromActors

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 110 · function

```
bool BuildLevelTextureStreamingComponentDataFromActors(ULevel * InLevel)
```

AST · строки 110–155

```
113 Если (!InLevel->StreamingTextureGuids.IsEmpty())
115   Возвращает true
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildLevelTextureStreamingComponentDataFromActors)
121 Объявляет — bool bIsLevelInitialized = false;
122 Перебор — for (AActor* Actor : InLevel->Actors)
124   Объявляет — UActorTextureStreamingBuildDataComponent* BuiltDataComponent = Actor ? Actor->FindComponentByClass<UActorTextureStreamingBuildDataComponent>() : nullptr;
125   Если (!BuiltDataComponent)
127     Переходит к следующей итерации — continue;
130   Объявляет — uint32 ComponentPackedInfo = BuiltDataComponent->GetPackedTextureStreamingQualityLevelFeatureLevel();
131   Если (!bIsLevelInitialized)
133     Вызывает InLevel->InitializeTextureStreamingContainer(ComponentPackedInfo)
134     Записывает в bIsLevelInitialized значение true
136   Иначе
136     Если (InLevel->PackedTextureStreamingQualityLevelFeatureLevel != ComponentPackedInfo)
139       Записывает в InLevel->PackedTextureStreamingQualityLevelFeatureLevel значение GInvalidPackedTextureStreamingQualityLevelFeatureLevel
140       Возвращает false
143   Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
144   Вызывает Actor->GetComponents(Primitives)
145   Перебор — for (UPrimitiveComponent* Primitive : Primitives)
147     Если (Primitive && Primitive->bIsActorTextureStreamingBuiltData)
150       Записывает в Primitive->bIsValidTextureStreamingBuiltData значение Primitive->RemapActorTextureStreamingBuiltDataToLevel(BuiltDataComponent)
154 Возвращает true
```

<a id="sym-1355904"></a>

## GetTextureIsStreamable

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 157 · function

```
bool GetTextureIsStreamable(const UTexture & Texture)
```

AST · строки 157–163

```
159 Объявляет — const ITargetPlatform& CurrentPlatform = *GetTargetPlatformManagerRef().GetRunningTargetPlatform();
161 Объявляет — bool bStreamable = GetTextureIsStreamableOnPlatform(Texture, CurrentPlatform);
162 Возвращает bStreamable
```

<a id="sym-1355905"></a>

## GetTextureIsStreamableOnPlatform

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 165 · function

```
bool GetTextureIsStreamableOnPlatform(const UTexture & Texture,const ITargetPlatform & TargetPlatform)
```

AST · строки 165–190

```
167 Объявляет — const bool bPlatformSupportsTextureStreaming = TargetPlatform.SupportsFeature(ETargetPlatformFeatures::TextureStreaming);
168 Если ( ! bPlatformSupportsTextureStreaming )
171   Возвращает false
174 Объявляет — bool bStreamable = false;
175 Если (Texture.IsA(UTexture2DArray::StaticClass()))
177   Записывает в bStreamable значение GSupportsTexture2DArrayStreaming
179 Иначе
179   Если (Texture.IsA(UVolumeTexture::StaticClass()))
181     Записывает в bStreamable значение GSupportsVolumeTextureStreaming
183   Иначе
183     Если (Texture.IsA(UTexture2D::StaticClass()))
185       Записывает в bStreamable значение true
188 Обновляет bStreamable операцией &= с Texture.IsCandidateForTextureStreamingOnPlatformDuringCook(&TargetPlatform)
189 Возвращает bStreamable
```

<a id="sym-1355906"></a>

## GetUnpackedTextureStreamingQualityLevelFeatureLevel

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 194 · function

```
bool GetUnpackedTextureStreamingQualityLevelFeatureLevel(uint32 InPackedValue,EMaterialQualityLevel::Type & OutQualityLevel,ERHIFeatureLevel::Type & OutFeatureLevel)
```

AST · строки 194–215

```
196 Объявляет — uint32 QualityLevel = InPackedValue >> 16;
197 Объявляет — uint32 FeatureLevel = InPackedValue & 0xFFFF;
198 Объявляет — bool bIsValidQualityLevel = QualityLevel <= (uint32)EMaterialQualityLevel::Num;
199 Объявляет — bool bIsValidFeatureLevel = FeatureLevel <= (uint32)ERHIFeatureLevel::Num;
200 Если (bIsValidQualityLevel && bIsValidFeatureLevel)
202   Записывает в OutQualityLevel значение (EMaterialQualityLevel::Type)QualityLevel
203   Записывает в OutFeatureLevel значение (ERHIFeatureLevel::Type)FeatureLevel
204   Если (OutQualityLevel == EMaterialQualityLevel::Num)
206     Записывает в OutQualityLevel значение GetCachedScalabilityCVars().MaterialQualityLevel
208   Если (OutFeatureLevel == ERHIFeatureLevel::Num)
210     Записывает в OutFeatureLevel значение GMaxRHIFeatureLevel
212   Возвращает true
214 Возвращает false
```

<a id="sym-1355907"></a>

## BuildTextureStreamingComponentData

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 219 · function

```
bool BuildTextureStreamingComponentData(UWorld * InWorld,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,bool bFullRebuild,FSlowTask & BuildTextureStreamingTask)
```

AST · строки 219–345

```
221 Ветка препроцессора — #if WITH_EDITORONLY_DATA
222   Если (!InWorld)
224     Возвращает false
227   Объявляет — const int32 NumActorsInWorld = GetNumActorsInWorld(InWorld);
228   Если (!NumActorsInWorld)
230     Вызывает BuildTextureStreamingTask.EnterProgressFrame()
235   Объявляет — const double StartTime = FPlatformTime::Seconds();
236   Объявляет — const float OneOverNumActorsInWorld = 1.f / (float)FMath::Max<int32>(NumActorsInWorld, 1);
239   Объявляет — TArray<UTexture*> AllTextures;
240   Цикл — for (FThreadSafeObjectIterator Iter(UTexture::StaticClass()); Iter && bFullRebuild; ++Iter)
242     Объявляет — UTexture* Texture = Cast<UTexture>(*Iter);
243     Если (Texture)
245       Вызывает AllTextures.Add(Texture)
249   Объявляет — FScopedSlowTask SlowTask(1.f, (LOCTEXT("TextureStreamingBuild_ComponentDataUpdate", "Updating Component Data")));
251   Цикл — for (int32 LevelIndex = 0; LevelIndex < InWorld->GetNumLevels(); LevelIndex++)
253     Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
254     Если (!Level)
256       Переходит к следующей итерации — continue;
259     Объявляет — const bool bHadBuildData = Level->StreamingTextureGuids.Num() > 0 || Level->TextureStreamingResourceGuids.Num() > 0;
261     Записывает в Level->NumTextureStreamingUnbuiltComponents значение 0
267     Если (bFullRebuild)
269       Вызывает Level->InitializeTextureStreamingContainer(GetPackedTextureStreamingQualityLevelFeatureLevel(QualityLevel, FeatureLevel))
272     Объявляет — TSet<FGuid> ResourceGuids;
273     Объявляет — TSet<FGuid> DummyResourceGuids;
275     Перебор — for (AActor* Actor : Level->Actors)
277       Вызывает BuildTextureStreamingTask.EnterProgressFrame(OneOverNumActorsInWorld)
278       Вызывает SlowTask.EnterProgressFrame(OneOverNumActorsInWorld)
279       Если (GWarn->ReceivedUserCancel())
281         Возвращает false
285       Если (!Actor)
287         Переходит к следующей итерации — continue;
290       Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
291       Вызывает Actor->GetComponents(Primitives)
293       Перебор — for (UPrimitiveComponent* Primitive : Primitives)
295         Если (!Primitive)
297           Переходит к следующей итерации — continue;
299         Иначе
299           Если (!Primitive->HasAnyFlags(RF_Transactional))
302             Вызывает Primitive->BuildTextureStreamingData(bFullRebuild ? TSB_MapBuild : TSB_ViewMode, QualityLevel, FeatureLevel, DummyResourceGuids)
304           Иначе
304             Если (!Primitive->BuildTextureStreamingData(bFullRebuild ? TSB_MapBuild : TSB_ViewMode, QualityLevel, FeatureLevel, ResourceGuids))
306               Операция — ++Level->NumTextureStreamingUnbuiltComponents
311     Если (bFullRebuild)
314       Перебор — for (UTexture* Texture : AllTextures)
316         Вызывает checkSlow(Texture)
317         Записывает в Texture->LevelIndex значение INDEX_NONE
321       Вызывает ResourceGuids.Remove(FGuid())
322       Перебор — for (const FGuid& ResourceGuid : ResourceGuids)
324         Вызывает Level->TextureStreamingResourceGuids.Add(ResourceGuid)
328       Объявляет — const bool bHasBuildData = Level->StreamingTextureGuids.Num() > 0 || Level->TextureStreamingResourceGuids.Num() > 0;
329       Если (bHadBuildData || bHasBuildData)
331         Вызывает Level->MarkPackageDirty()
337   Вызывает ULevel::BuildStreamingData(InWorld)
339   Вызывает UE_LOGF(TextureStreamingBuild, Display, "Build Texture Streaming took %.3f seconds.", FPlatformTime::Seconds() - StartTime)
340   Возвращает true
341   Ветка препроцессора — #else
342     Вызывает UE_LOGF(TextureStreamingBuild, Fatal,"Build Texture Streaming should not be called on a console")
343     Возвращает false
```

<a id="sym-1355908"></a>

## PackRelativeBox

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 349 · function

```
uint32 PackRelativeBox(const FVector & RefOrigin,const FVector & RefExtent,const FVector & Origin,const FVector & Extent)
```

AST · строки 349–370

```
351 Объявляет — const FVector RefMin = RefOrigin - RefExtent;
353 Объявляет — const FVector PackScale = FVector(15.5f, 15.5f, 31.5f) / RefExtent.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER));
355 Объявляет — const FVector Min = Origin - Extent;
356 Объявляет — const FVector Max = Origin + Extent;
358 Объявляет — const FVector RelMin = (Min - RefMin) * PackScale;
359 Объявляет — const FVector RelMax = (Max - RefMin) * PackScale;
361 Объявляет — const uint32 PackedMinX = (uint32)FMath::Clamp<int32>(FMath::FloorToInt(RelMin.X), 0, 31);
362 Объявляет — const uint32 PackedMinY = (uint32)FMath::Clamp<int32>(FMath::FloorToInt(RelMin.Y), 0, 31);
363 Объявляет — const uint32 PackedMinZ = (uint32)FMath::Clamp<int32>(FMath::FloorToInt(RelMin.Z), 0, 63);
365 Объявляет — const uint32 PackedMaxX = (uint32)FMath::Clamp<int32>(FMath::CeilToInt(RelMax.X), 0, 31);
366 Объявляет — const uint32 PackedMaxY = (uint32)FMath::Clamp<int32>(FMath::CeilToInt(RelMax.Y), 0, 31);
367 Объявляет — const uint32 PackedMaxZ = (uint32)FMath::Clamp<int32>(FMath::CeilToInt(RelMax.Z), 0, 63);
369 Возвращает PackedMinX | (PackedMinY << 5) | (PackedMinZ << 10) | (PackedMaxX << 16) | (PackedMaxY << 21) | (PackedMaxZ << 26)
```

<a id="sym-1355909"></a>

## PackRelativeBox

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 372 · function

```
uint32 PackRelativeBox(const FBox & RefBox,const FBox & Box)
```

AST · строки 372–389

```
375 Объявляет — const FVector PackScale = FVector(15.5f, 15.5f, 31.5f) / RefBox.GetExtent().ComponentMax(FVector(UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER));
377 Объявляет — const FVector RelMin = (Box.Min - RefBox.Min) * PackScale;
378 Объявляет — const FVector RelMax = (Box.Max - RefBox.Min) * PackScale;
380 Объявляет — const uint32 PackedMinX = (uint32)FMath::Clamp<int32>(FMath::FloorToInt(RelMin.X), 0, 31);
381 Объявляет — const uint32 PackedMinY = (uint32)FMath::Clamp<int32>(FMath::FloorToInt(RelMin.Y), 0, 31);
382 Объявляет — const uint32 PackedMinZ = (uint32)FMath::Clamp<int32>(FMath::FloorToInt(RelMin.Z), 0, 63);
384 Объявляет — const uint32 PackedMaxX = (uint32)FMath::Clamp<int32>(FMath::CeilToInt(RelMax.X), 0, 31);
385 Объявляет — const uint32 PackedMaxY = (uint32)FMath::Clamp<int32>(FMath::CeilToInt(RelMax.Y), 0, 31);
386 Объявляет — const uint32 PackedMaxZ = (uint32)FMath::Clamp<int32>(FMath::CeilToInt(RelMax.Z), 0, 63);
388 Возвращает PackedMinX | (PackedMinY << 5) | (PackedMinZ << 10) | (PackedMaxX << 16) | (PackedMaxY << 21) | (PackedMaxZ << 26)
```

<a id="sym-1355910"></a>

## UnpackRelativeBox

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 391 · function

```
void UnpackRelativeBox(const FBoxSphereBounds & InRefBounds,uint32 InPackedRelBox,FBoxSphereBounds & OutBounds)
```

AST · строки 391–424

```
393 Если (InPackedRelBox == PackedRelativeBox_Identity)
395   Записывает в OutBounds значение InRefBounds
397 Иначе
397   Если (InRefBounds.SphereRadius > 0)
399     Объявляет — const uint32 PackedMinX = InPackedRelBox & 31;
400     Объявляет — const uint32 PackedMinY = (InPackedRelBox >> 5) & 31;
401     Объявляет — const uint32 PackedMinZ = (InPackedRelBox >> 10) & 63;
403     Объявляет — const uint32 PackedMaxX = (InPackedRelBox >> 16) & 31;
404     Объявляет — const uint32 PackedMaxY = (InPackedRelBox >> 21) & 31;
405     Объявляет — const uint32 PackedMaxZ = (InPackedRelBox >> 26) & 63;
407     Объявляет — const FVector RefMin = InRefBounds.Origin - InRefBounds.BoxExtent;
409     Объявляет — const FVector UnpackScale = InRefBounds.BoxExtent.ComponentMax(FVector(UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER)) / FVector(15.5f, 15.5f, 31.5f);
411     Объявляет — const FVector Min = FVector((float)PackedMinX, (float)PackedMinY, (float)PackedMinZ) * UnpackScale + RefMin;
412     Объявляет — const FVector Max = FVector((float)PackedMaxX, (float)PackedMaxY, (float)PackedMaxZ) * UnpackScale + RefMin;
414     Записывает в OutBounds.Origin значение .5 * (Min + Max)
415     Записывает в OutBounds.BoxExtent значение .5 * (Max - Min)
416     Записывает в OutBounds.SphereRadius значение OutBounds.BoxExtent.Size()
418   Иначе
420     Записывает в OutBounds.Origin значение FVector::ZeroVector
421     Записывает в OutBounds.BoxExtent значение FVector::ZeroVector
422     Записывает в OutBounds.SphereRadius значение 0
```

<a id="sym-1355911"></a>

## FStreamingTextureBuildInfo::PackFrom

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 427 · function

```
void FStreamingTextureBuildInfo::PackFrom(ITextureStreamingContainer * TextureStreamingContainer,const FBoxSphereBounds & RefBounds,const FStreamingRenderAssetPrimitiveInfo & Info)
```

AST · строки 427–437

```
429 Вызывает check(TextureStreamingContainer)
431 Записывает в PackedRelativeBox значение PackRelativeBox(RefBounds.Origin, RefBounds.BoxExtent, Info.Bounds.Origin, Info.Bounds.BoxExtent)
433 Объявляет — UTexture* Texture = Cast<UTexture>(Info.RenderAsset);
434 Вызывает check(Texture)
435 Записывает в TextureLevelIndex значение TextureStreamingContainer->RegisterStreamableTexture(Texture)
436 Записывает в TexelFactor значение Info.TexelFactor
```

<a id="sym-1355912"></a>

## FStreamingTextureBuildInfo::ComputeHash

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 439 · function

```
uint32 FStreamingTextureBuildInfo::ComputeHash() const
```

AST · строки 439–442

```
441 Возвращает FCrc::TypeCrc32(PackedRelativeBox, FCrc::TypeCrc32(TextureLevelIndex, FCrc::TypeCrc32(TexelFactor, 0)))
```

<a id="sym-1355913"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 451 · function

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,const UPrimitiveComponent * Primitive)
```

AST · строки 451–460

```
452 Инициализирует — : TextureGuidToLevelIndex(nullptr) , bUseRelativeBoxes(false) , BuildDataTimestamp(0) , ComponentBuildData(nullptr) , bForceNoUseBuiltData(false)
458 Объявляет — ULevel* Level = Primitive && Primitive->GetOwner() ? Primitive->GetOwner()->GetLevel() : nullptr;
459 Вызывает UpdateQualityAndFeatureLevel(InQualityLevel, GMaxRHIFeatureLevel, Level)
```

<a id="sym-1355914"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 462 · function

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,const IPrimitiveComponent * Primitive)
```

AST · строки 462–478

```
463 Инициализирует — : TextureGuidToLevelIndex(nullptr) , bUseRelativeBoxes(false) , BuildDataTimestamp(0) , ComponentBuildData(nullptr) , bForceNoUseBuiltData(false)
469 Объявляет — ULevel* Level = nullptr;
470 Если (UObject* Owner = Primitive ? Primitive->GetOwner() : nullptr)
472   Если (AActor* OwnerActor = Cast<AActor>(Owner))
474     Записывает в Level значение OwnerActor->GetLevel()
477 Вызывает UpdateQualityAndFeatureLevel(InQualityLevel, GMaxRHIFeatureLevel, Level)
```

<a id="sym-1355915"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 480 · function

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel,bool InUseRelativeBoxes)
```

AST · строки 480–488

```
481 Инициализирует — : TextureGuidToLevelIndex(nullptr) , bUseRelativeBoxes(InUseRelativeBoxes) , BuildDataTimestamp(0) , ComponentBuildData(nullptr) , bForceNoUseBuiltData(false)
487 Вызывает UpdateQualityAndFeatureLevel(InQualityLevel, InFeatureLevel)
```

<a id="sym-1355916"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 490 · function

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,const ULevel * InLevel,const TMap<FGuid,int32> * InTextureGuidToLevelIndex)
```

AST · строки 490–498

```
491 Инициализирует — : TextureGuidToLevelIndex(nullptr) , bUseRelativeBoxes(false) , BuildDataTimestamp(0) , ComponentBuildData(nullptr) , bForceNoUseBuiltData(false)
497 Вызывает UpdateContext(InQualityLevel, InLevel, InTextureGuidToLevelIndex)
```

<a id="sym-1355917"></a>

## FStreamingTextureLevelContext::UpdateContext

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 500 · function

```
void FStreamingTextureLevelContext::UpdateContext(EMaterialQualityLevel::Type InQualityLevel,const ULevel * InLevel,const TMap<FGuid,int32> * InTextureGuidToLevelIndex)
```

AST · строки 500–543

```
502 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamingTextureLevelContext::UpdateContext)
503 Записывает в TextureGuidToLevelIndex значение nullptr
504 Записывает в bUseRelativeBoxes значение false
505 Записывает в BuildDataTimestamp значение 0
506 Записывает в ComponentBuildData значение nullptr
507 Вызывает LevelStreamingTextures.Reset()
508 Перебор — for (const FTextureBoundState& BoundState : BoundStates)
510   Если (BoundState.Texture)
512     Записывает в BoundState.Texture->LevelIndex значение INDEX_NONE
515 Вызывает BoundStates.Reset()
517 Вызывает UpdateQualityAndFeatureLevel(InQualityLevel, GMaxRHIFeatureLevel, InLevel)
519 Если (InLevel)
521   Если (CanUseTextureStreamingBuiltData() && InTextureGuidToLevelIndex && InLevel->StreamingTextureGuids.Num() > 0 && InLevel->StreamingTextureGuids.Num() == InTextureGuidToLevelIndex->Num())
523     Записывает в bUseRelativeBoxes значение !InLevel->bTextureStreamingRotationChanged
524     Записывает в TextureGuidToLevelIndex значение InTextureGuidToLevelIndex
527     Вызывает BoundStates.AddZeroed(InLevel->StreamingTextureGuids.Num())
529     Если (InLevel->StreamingTextures.Num() == InLevel->StreamingTextureGuids.Num())
531       Вызывает LevelStreamingTextures.SetNumZeroed(InLevel->StreamingTextures.Num())
532       Цикл — for (int TextureLevelIndex = 0; TextureLevelIndex < InLevel->StreamingTextures.Num(); ++TextureLevelIndex)
534         Если (UTexture* Texture = FindObject<UTexture>(nullptr, *InLevel->StreamingTextures[TextureLevelIndex].ToString()))
536           Записывает в LevelStreamingTextures[TextureLevelIndex] значение Texture
537           Вызывает GetBuildDataIndexRef(Texture, /*ForceUpdate*/ true)
```

<a id="sym-1355918"></a>

## FStreamingTextureLevelContext::UpdateQualityAndFeatureLevel

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 545 · function

```
void FStreamingTextureLevelContext::UpdateQualityAndFeatureLevel(EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel,const ULevel * InLevel)
```

AST · строки 545–570

```
547 Записывает в QualityLevel значение InQualityLevel
548 Записывает в FeatureLevel значение InFeatureLevel
549 Записывает в bIsBuiltDataValid значение false
551 Если (InLevel)
553   Если (const UWorld* World = InLevel->GetWorld())
555     Записывает в FeatureLevel значение World->GetFeatureLevel()
557   Ветка препроцессора — #if !WITH_EDITOR
559     Объявляет — EMaterialQualityLevel::Type BuiltDataQualityLevel;
560     Объявляет — ERHIFeatureLevel::Type BuiltDataFeatureLevel;
561     Если (GetUnpackedTextureStreamingQualityLevelFeatureLevel(InLevel->PackedTextureStreamingQualityLevelFeatureLevel, BuiltDataQualityLevel, BuiltDataFeatureLevel))
563       Объявляет — EMaterialQualityLevel::Type ContextQualityLevel = (QualityLevel == EMaterialQualityLevel::Num) ? GetCachedScalabilityCVars().MaterialQualityLevel : QualityLevel;
564       Объявляет — ERHIFeatureLevel::Type ContextFeatureLevel = (FeatureLevel == ERHIFeatureLevel::Num) ? GMaxRHIFeatureLevel : FeatureLevel;
566       Записывает в bIsBuiltDataValid значение (ContextQualityLevel == BuiltDataQualityLevel) && (ContextFeatureLevel == BuiltDataFeatureLevel)
```

<a id="sym-1355919"></a>

## FStreamingTextureLevelContext::GetStreamingRenderAssetInfoWithNULLRemoval

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 572 · function

```
TArray<FStreamingRenderAssetPrimitiveInfo> FStreamingTextureLevelContext::GetStreamingRenderAssetInfoWithNULLRemoval(const IPrimitiveComponent * Component)
```

AST · строки 572–614

```
574 Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> StreamingRenderAssets;
576 Объявляет — const bool bRegistered = Component->IsRegistered();
579 Если (!bRegistered || !Component->IsRenderStateCreated() || Component->GetSceneProxy())
581   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamingTextureLevelContext::GetStreamingRenderAssetInfoWithNULLRemoval)
583   Объявляет — const bool bForceMipStreaming = Component->IsMipStreamingForced();
585   Вызывает Component->GetStreamingRenderAssetInfo(*this, StreamingRenderAssets)
586   Цикл — for (int32 Index = 0; Index < StreamingRenderAssets.Num(); Index++)
588     Объявляет — const FStreamingRenderAssetPrimitiveInfo& Info = StreamingRenderAssets[Index];
589     Если (!Info.RenderAsset || !Info.RenderAsset->IsStreamable())
591       Вызывает StreamingRenderAssets.RemoveAtSwap(Index--, EAllowShrinking::No)
593     Иначе
595       Ветка препроцессора — #if DO_CHECK
596         Вызывает ensure(Info.TexelFactor >= 0.f || Info.RenderAsset->IsA<UStaticMesh>() || Info.RenderAsset->IsA<USkeletalMesh>() || (Info.RenderAsset->IsA<UTexture>() && Info.RenderAsset->GetLODGroupForStreaming() == TEXTUREGROUP_Terrain_Heightmap))
603       Объявляет — const bool bCanBeStreamedByDistance = Info.CanBeStreamedByDistance(bRegistered);
605       Если (!bForceMipStreaming && !bCanBeStreamedByDistance && Info.TexelFactor >= 0.f)
607         Вызывает StreamingRenderAssets.RemoveAtSwap(Index--, EAllowShrinking::No)
613 Возвращает StreamingRenderAssets
```

<a id="sym-1355920"></a>

## FStreamingTextureLevelContext::CanUseTextureStreamingBuiltData

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 617 · function

```
bool FStreamingTextureLevelContext::CanUseTextureStreamingBuiltData() const
```

AST · строки 617–620

```
619 Возвращает !bForceNoUseBuiltData && bIsBuiltDataValid && GUseTextureStreamingBuiltData != 0
```

<a id="sym-1355921"></a>

## FStreamingTextureLevelContext::~FStreamingTextureLevelContext

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 622 · function

```
FStreamingTextureLevelContext::~FStreamingTextureLevelContext()
```

AST · строки 622–632

```
625 Перебор — for (const FTextureBoundState& BoundState : BoundStates)
627   Если (BoundState.Texture)
629     Записывает в BoundState.Texture->LevelIndex значение INDEX_NONE
```

<a id="sym-1355922"></a>

## FStreamingTextureLevelContext::BindBuildData

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 634 · function

```
void FStreamingTextureLevelContext::BindBuildData(const TArray<FStreamingTextureBuildInfo> * BuildData)
```

AST · строки 634–662

```
638 Операция — ++BuildDataTimestamp
640 Если (TextureGuidToLevelIndex && CVarStreamingUseNewMetrics.GetValueOnGameThread() != 0)
643   Записывает в ComponentBuildData значение CanUseTextureStreamingBuiltData() ? BuildData : nullptr
644   Если (BuildData && BoundStates.Num() > 0)
646     Цикл — for (int32 Index = 0; Index < BuildData->Num(); ++Index)
648       Объявляет — int32 TextureLevelIndex = (*BuildData)[Index].TextureLevelIndex;
649       Если (BoundStates.IsValidIndex(TextureLevelIndex))
651         Объявляет — FTextureBoundState& BoundState = BoundStates[TextureLevelIndex];
652         Записывает в BoundState.BuildDataIndex значение Index
653         Записывает в BoundState.BuildDataTimestamp значение BuildDataTimestamp
658 Иначе
660   Записывает в ComponentBuildData значение nullptr
```

<a id="sym-1355923"></a>

## FStreamingTextureLevelContext::GetBuildDataIndexRef

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 664 · function

```
int32 * FStreamingTextureLevelContext::GetBuildDataIndexRef(UTexture * Texture,bool bForceUpdate)
```

AST · строки 664–708

```
666 Если (ComponentBuildData || bForceUpdate)
668   Если (Texture->LevelIndex == INDEX_NONE)
670     Вызывает check(TextureGuidToLevelIndex)
671     Объявляет — const int32* LevelIndex = TextureGuidToLevelIndex->Find(Texture->GetLightingGuid());
672     Если (LevelIndex)
676       Объявляет — FTextureBoundState& BoundState = BoundStates[*LevelIndex];
677       Если (!BoundState.Texture)
679         Записывает в Texture->LevelIndex значение *LevelIndex
680         Записывает в BoundState.Texture значение Texture
682       Иначе
684         Вызывает FMessageLog("AssetCheck").Error() ->AddToken(FUObjectToken::Create(BoundState.Texture)) ->AddToken(FUObjectToken::Create(Texture)) ->AddToken(FTextToken::Create( NSLOCTEXT("AssetCheck", "TextureError_NonUniqueLightingGuid", "Same lighting guid, modify or touch any property in the texture editor to generate a new guid and fix the issue.") ) )
690         Возвращает nullptr
693     Иначе
695       Записывает в Texture->LevelIndex значение BoundStates.Add(FTextureBoundState(Texture))
699   Объявляет — FTextureBoundState& BoundState = BoundStates[Texture->LevelIndex];
700   Вызывает check(BoundState.Texture == Texture)
702   Если (BoundState.BuildDataTimestamp == BuildDataTimestamp)
704     Возвращает &BoundState.BuildDataIndex
707 Возвращает nullptr
```

<a id="sym-1355924"></a>

## FStreamingTextureLevelContext::ProcessMaterial

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 710 · function

```
void FStreamingTextureLevelContext::ProcessMaterial(const FBoxSphereBounds & ComponentBounds,const FPrimitiveMaterialInfo & MaterialData,float ComponentScaling,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures,bool bIsComponentBuildDataValid)
```

AST с фрагментами · строки 710–811

```
712 Вызывает ensure(MaterialData.IsValid())
714 Объявляет — auto ProcessTexture = [this, &ComponentBounds, &MaterialData, ComponentScaling, &OutStreamingTextures](UTexture* Texture) { #if WITH_EDITOR if (GetTextureIsStreamable(*Texture)) #else if (Texture->IsStreamable()) #endif { float TextureDensity = MaterialData.Material->GetTextureDensity(Texture->GetFName(), *MaterialData.UVChannelData); if (!TextureDensity) { // Fallback assuming a sampling scale of 1 using the UV channel 0; TextureDensity = MaterialData.UVChannelData->LocalUVDensities[0]; } if (TextureDensity) { FStreamingRenderAssetPrimitiveInfo& Info = OutStreamingTextures.AddDefaulted_GetRef(); Info.RenderAsset = Texture; Info.TexelFactor = TextureDensity * ComponentScaling; Info.PackedRelativeBox = bUseRelativeBoxes ? MaterialData.PackedRelativeBox : PackedRelativeBox_Identity; UnpackRelativeBox(ComponentBounds, Info.PackedRelativeBox, Info.Bounds); } } };
741 Ветка препроцессора — #if !WITH_EDITOR
743   Если (CanUseTextureStreamingBuiltData() && (ComponentBuildData || bIsComponentBuildDataValid))
745     Объявляет — TArray<UTexture*, TInlineAllocator<64>> StreamableTextures;
747     Если (ComponentBuildData)
749       Перебор — for (const FStreamingTextureBuildInfo& BuildInfo : *ComponentBuildData)
751         Если (ensure(LevelStreamingTextures.IsValidIndex(BuildInfo.TextureLevelIndex)))
753           Если (UTexture* Texture = LevelStreamingTextures[BuildInfo.TextureLevelIndex])
755             Вызывает check(Texture->LevelIndex != INDEX_NONE)
756             Если (Texture->IsStreamable())
758               Вызывает StreamableTextures.Add(Texture)
765     Перебор — for (UTexture* Texture : StreamableTextures)
767       Если (int32* BuildDataIndex = GetBuildDataIndexRef(Texture))
769         Если (*BuildDataIndex != INDEX_NONE)
771           Объявляет — FStreamingRenderAssetPrimitiveInfo& Info = OutStreamingTextures.AddDefaulted_GetRef();
772           Объявляет — const FStreamingTextureBuildInfo& BuildInfo = (*ComponentBuildData)[*BuildDataIndex];
774           Записывает в Info.RenderAsset значение Texture
775           Записывает в Info.TexelFactor значение BuildInfo.TexelFactor * ComponentScaling
776           Записывает в Info.PackedRelativeBox значение bUseRelativeBoxes ? BuildInfo.PackedRelativeBox : PackedRelativeBox_Identity
777           Вызывает UnpackRelativeBox(ComponentBounds, Info.PackedRelativeBox, Info.Bounds)
781           Записывает в *BuildDataIndex значение INDEX_NONE
784       Иначе
787         Вызывает ProcessTexture(Texture)
791   Иначе
793     Операция — #endif
794     Если (TSharedPtr<const FMaterialCachedTexturesSamplingInfo> CachedSamplingInfo = MaterialData.Material->GetCachedTexturesSamplingInfo())
796       Вызывает CachedSamplingInfo->GetStreamingRenderAssetPrimitiveInfo(ComponentBounds, ComponentScaling, *MaterialData.UVChannelData, QualityLevel, OutStreamingTextures)
799     Иначе
799       Если (IsInGameThread() || IsInParallelGameThread())
801         Объявляет — TArray<UTexture*> Textures;
802         Вызывает MaterialData.Material->GetUsedTextures(Textures, QualityLevel, GetFeatureLevelShaderPlatform_Checked(FeatureLevel))
803         Перебор — for (UTexture* Texture : Textures)
805           Вызывает ProcessTexture(Texture)
808     Ветка препроцессора — #if !WITH_EDITOR
```

<a id="sym-1355925"></a>

## FStreamingTextureLevelContext::ProcessMaterial::__anonf510a51c0102

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 715 · function

```
FStreamingTextureLevelContext::ProcessMaterial::__anonf510a51c0102(UTexture* Texture)
```

Лямбда AST с фрагментами · строки 715–739

```
714 Захват лямбды — [this, &ComponentBounds, &MaterialData, ComponentScaling, &OutStreamingTextures]
716 Ветка препроцессора — #if WITH_EDITOR
717   Если (GetTextureIsStreamable(*Texture))
719     Если (Texture->IsStreamable())
719       Операция — 
722 Объявляет — float TextureDensity = MaterialData.Material->GetTextureDensity(Texture->GetFName(), *MaterialData.UVChannelData);
724 Если (!TextureDensity)
727   Записывает в TextureDensity значение MaterialData.UVChannelData->LocalUVDensities[0]
730 Если (TextureDensity)
732   Объявляет — FStreamingRenderAssetPrimitiveInfo& Info = OutStreamingTextures.AddDefaulted_GetRef();
733   Записывает в Info.RenderAsset значение Texture
734   Записывает в Info.TexelFactor значение TextureDensity * ComponentScaling
735   Записывает в Info.PackedRelativeBox значение bUseRelativeBoxes ? MaterialData.PackedRelativeBox : PackedRelativeBox_Identity
736   Вызывает UnpackRelativeBox(ComponentBounds, Info.PackedRelativeBox, Info.Bounds)
```

<a id="sym-1355926"></a>

## CheckTextureStreamingBuildValidity

Source/Runtime/Engine/Private/Streaming/TextureStreamingBuild.cpp, строка 813 · function

```
void CheckTextureStreamingBuildValidity(UWorld * InWorld)
```

AST · строки 813–885

```
815 Ветка препроцессора — #if !UE_BUILD_SHIPPING
816   Если (!InWorld)
818     Завершает вызов без значения
821   Записывает в InWorld->NumTextureStreamingUnbuiltComponents значение 0
822   Записывает в InWorld->NumTextureStreamingDirtyResources значение 0
824   Если (CVarStreamingCheckBuildStatus.GetValueOnAnyThread() > 0)
826     Цикл — for (int32 LevelIndex = 0; LevelIndex < InWorld->GetNumLevels(); LevelIndex++)
828       Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
829       Если (!Level)
831         Переходит к следующей итерации — continue;
834       Ветка препроцессора — #if WITH_EDITORONLY_DATA // Only rebuild the data in editor
835         Если (FPlatformProperties::HasEditorOnlyData())
837           Объявляет — TSet<FGuid> ResourceGuids;
838           Записывает в Level->NumTextureStreamingUnbuiltComponents значение 0
840           Перебор — for (AActor* Actor : Level->Actors)
843             Если (!Actor)
845               Переходит к следующей итерации — continue;
848             Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
849             Вызывает Actor->GetComponents(Primitives)
851             Перебор — for (UPrimitiveComponent* Primitive : Primitives)
854               Если (!Primitive || !Primitive->HasAnyFlags(RF_Transactional))
856                 Переходит к следующей итерации — continue;
860               Если (!Primitive->BuildTextureStreamingData(TSB_ValidationOnly, EMaterialQualityLevel::Num, ERHIFeatureLevel::Num, ResourceGuids))
862                 Операция — ++Level->NumTextureStreamingUnbuiltComponents
867           Перебор — for (const FGuid& Guid : Level->TextureStreamingResourceGuids)
870             Если (!ResourceGuids.Contains(Guid))
872               Обновляет Level->NumTextureStreamingDirtyResources операцией += с 1
874             Вызывает ResourceGuids.Add(Guid)
880       Обновляет InWorld->NumTextureStreamingUnbuiltComponents операцией += с Level->NumTextureStreamingUnbuiltComponents
881       Обновляет InWorld->NumTextureStreamingDirtyResources операцией += с Level->NumTextureStreamingDirtyResources
```

<a id="sym-1355927"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 66 · prototype

```
DEFINE_STAT(STAT_RenderAssetStreaming_GameThreadUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1355928"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 68 · prototype

```
DEFINE_LOG_CATEGORY(LogContentStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1355929"></a>

## FRenderAssetStreamingSettings::Update

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 332 · function

```
void FRenderAssetStreamingSettings::Update()
```

AST с фрагментами · строки 332–393

```
334 Записывает в MaxEffectiveScreenSize значение CVarStreamingScreenSizeEffectiveMax.GetValueOnAnyThread()
335 Записывает в MaxTempMemoryAllowed значение CVarStreamingMaxTempMemoryAllowed.GetValueOnAnyThread()
336 Записывает в HLODStrategy значение CVarStreamingHLODStrategy.GetValueOnAnyThread()
337 Записывает в GlobalMipBias значение !GIsEditor ? FMath::FloorToInt(FMath::Max<float>(0.f, CVarStreamingMipBias.GetValueOnAnyThread())) : 0
338 Записывает в PoolSize значение CVarStreamingPoolSize.GetValueOnAnyThread()
339 Записывает в MeshPoolSize значение CVarStreamingPoolSizeForMeshes.GetValueOnAnyThread()
340 Записывает в VirtualTexturePoolSize значение CVarStreamingPoolSizeForVirtualTextures.GetValueOnAnyThread()
341 Записывает в bUsePerTextureBias значение CVarStreamingUsePerTextureBias.GetValueOnAnyThread() != 0
342 Записывает в bUseNewMetrics значение CVarStreamingUseNewMetrics.GetValueOnAnyThread() != 0
343 Записывает в bLimitPoolSizeToVRAM значение !GIsEditor && CVarStreamingLimitPoolSizeToVRAM.GetValueOnAnyThread() != 0
344 Записывает в bFullyLoadUsedTextures значение CVarStreamingFullyLoadUsedTextures.GetValueOnAnyThread() != 0
345 Записывает в bFullyLoadMeshes значение CVarStreamingFullyLoadMeshes.GetValueOnAnyThread() != 0
346 Записывает в bUseAllMips значение CVarStreamingUseAllMips.GetValueOnAnyThread() != 0
347 Записывает в MinMipForSplitRequest значение CVarStreamingMinMipForSplitRequest.GetValueOnAnyThread()
348 Записывает в PerTextureBiasViewBoostThreshold значение CVarStreamingPerTextureBiasViewBoostThreshold.GetValueOnAnyThread()
349 Записывает в MaxHiddenPrimitiveViewBoost значение FMath::Max<float>(1.f, CVarStreamingMaxHiddenPrimitiveViewBoost.GetValueOnAnyThread())
350 Записывает в MinLevelRenderAssetScreenSize значение CVarStreamingMinLevelRenderAssetScreenSize.GetValueOnAnyThread()
351 Записывает в MaxTextureUVDensity значение CVarStreamingMaxTextureUVDensity.GetValueOnAnyThread()
352 Записывает в bUseMaterialData значение bUseNewMetrics && CVarStreamingUseMaterialData.GetValueOnAnyThread() != 0
353 Записывает в HiddenPrimitiveScale значение bUseNewMetrics ? CVarStreamingHiddenPrimitiveScale.GetValueOnAnyThread() : 1.f
354 Записывает в LowResHandlingMode значение (ELowResHandlingMode)CVarStreamingLowResHandlingMode.GetValueOnAnyThread()
355 Записывает в bMipCalculationEnablePerLevelList значение CVarStreamingMipCalculationEnablePerLevelList.GetValueOnAnyThread() != 0
356 Записывает в bPrioritizeMeshLODRetention значение CVarPrioritizeMeshLODRetention.GetValueOnAnyThread() != 0
357 Записывает в VRAMPercentageClamp значение CVarStreamingVRAMPercentageClamp.GetValueOnAnyThread()
359 Записывает в MaterialQualityLevel значение (int32)GetCachedScalabilityCVars().MaterialQualityLevel
361 Если (MinMipForSplitRequest <= 0)
363   Записывает в MinMipForSplitRequest значение MAX_TEXTURE_MIP_COUNT + 1
366 Если (bUseAllMips)
368   Записывает в bUsePerTextureBias значение false
369   Записывает в GlobalMipBias значение 0
372 Ветка препроцессора — #if !UE_BUILD_SHIPPING
373   Если (CVarStreamingStressTest.GetValueOnAnyThread() != 0)
375     Записывает в bStressTest значение true
377     Записывает в FramesForFullUpdate значение FMath::Max<int32>(CVarStreamingStressTestFramesForFullUpdate.GetValueOnAnyThread(), 0)
379     Записывает в DropMips значение 2
381     Записывает в ExtraIOLatency значение CVarStreamingStressTestExtraIOLatency.GetValueOnAnyThread()
382     Записывает в ExtraIOLatencyRayTracing значение CVarStreamingStressTestRayTracingExtraIOLatency.GetValueOnAnyThread()
384   Фрагмент с неоднозначным синтаксисом — else
387 Записывает в bStressTest значение false
388 Записывает в FramesForFullUpdate значение FMath::Max<int32>(CVarFramesForFullUpdate.GetValueOnAnyThread(), 0)
389 Записывает в DropMips значение CVarStreamingDropMips.GetValueOnAnyThread()
390 Записывает в ExtraIOLatency значение 0
391 Записывает в ExtraIOLatencyRayTracing значение 0
```

<a id="sym-1355930"></a>

## FRenderAssetStreamingStats::Apply

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 420 · function

```
void FRenderAssetStreamingStats::Apply()
```

AST · строки 420–485

```
422 Объявляет — const bool bHasBudgetLimit = FMath::IsWithin<int64>(RenderAssetPool, 0ll, 1ll << 40);
425 Вызывает SET_MEMORY_STAT(MCR_TexturePool, bHasBudgetLimit ? RenderAssetPool : 0ll)
426 Вызывает SET_MEMORY_STAT(MCR_StreamingPool, bHasBudgetLimit ? StreamingPool : 0ll)
427 Вызывает SET_MEMORY_STAT(MCR_UsedStreamingPool, UsedStreamingPool)
429 Вызывает SET_MEMORY_STAT(STAT_Streaming01_SafetyPool, SafetyPool)
430 Вызывает SET_MEMORY_STAT(STAT_Streaming02_TemporaryPool, bHasBudgetLimit ? TemporaryPool : 0ll)
431 Вызывает SET_MEMORY_STAT(STAT_Streaming03_StreamingPool, bHasBudgetLimit ? StreamingPool : 0ll)
432 Вызывает SET_MEMORY_STAT(STAT_Streaming04_NonStreamingMips, NonStreamingMips)
434 Вызывает SET_MEMORY_STAT(STAT_Streaming05_RequiredPool, RequiredPool)
435 Вызывает SET_MEMORY_STAT(STAT_Streaming06_VisibleMips, VisibleMips)
436 Вызывает SET_MEMORY_STAT(STAT_Streaming07_HiddenMips, HiddenMips)
437 Вызывает SET_MEMORY_STAT(STAT_Streaming08_ForcedMips, ForcedMips)
438 Вызывает SET_MEMORY_STAT(STAT_Streaming09_UnkownRefMips, UnkownRefMips)
439 Вызывает SET_MEMORY_STAT(STAT_Streaming11_CachedMips, CachedMips)
441 Вызывает SET_MEMORY_STAT(STAT_Streaming12_WantedMips, WantedMips)
442 Вызывает SET_MEMORY_STAT(STAT_Streaming13_InflightRequests, PendingRequests)
443 Вызывает SET_MEMORY_STAT(STAT_Streaming14_MipIOBandwidth, MipIOBandwidth)
444 Ветка препроцессора — #if WITH_EDITOR
445   Вызывает SET_MEMORY_STAT(STAT_Streaming15_EditorRequiredPool, RequiredPool_Editor)
448 Вызывает SET_MEMORY_STAT(STAT_Streaming16_DesiredDataLoadedPct, (bHasBudgetLimit && StreamingPool != 0) ? 100.0f * float(WantedMips) / float(StreamingPool) : 0.0f)
450 Вызывает SET_MEMORY_STAT(STAT_Streaming17_VirtualTexturePool, VirtualTexturePool)
451 Вызывает SET_MEMORY_STAT(STAT_Streaming18_VirtualTextureRequired, RequiredVirtualTexturePool)
452 Вызывает SET_MEMORY_STAT(STAT_Streaming19_VirtualTextureUsed, UsedVirtualTexturePool)
454 Вызывает SET_CYCLE_COUNTER(STAT_Streaming01_SetupAsyncTask, SetupAsyncTaskCycles)
455 Вызывает SET_CYCLE_COUNTER(STAT_Streaming02_UpdateStreamingData, UpdateStreamingDataCycles)
456 Вызывает SET_CYCLE_COUNTER(STAT_Streaming03_StreamRenderAssets, StreamRenderAssetsCycles)
457 Вызывает SET_CYCLE_COUNTER(STAT_Streaming04_Notifications, CallbacksCycles)
458 Вызывает INC_DWORD_STAT_BY(STAT_Streaming05_Pending2DUpdate, GPending2DUpdateCount)
459 Вызывает INC_DWORD_STAT_BY(STAT_Streaming06_VirtualTextureCount, NumVirtualTextures)
463 Ветка препроцессора — #if STATS
464   Обновляет GRequiredPoolSizeSum операцией += с RequiredPool + (GPoolSizeVRAMPercentage > 0 ? 0 : NonStreamingMips)
465   Обновляет GRequiredPoolSizeCount операцией += с 1
466   Записывает в GAverageRequiredPool значение (int64)((double)GRequiredPoolSizeSum / (double)FMath::Max<int64>(1, GRequiredPoolSizeCount))
469 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview01_StreamableRenderAssets, RequiredPool + CachedMips)
470 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview02_Required, RequiredPool)
471 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview03_Cached, CachedMips)
472 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview04_StreamingOverbudget, FMath::Max<int64>(RequiredPool - StreamingPool, 0))
473 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview05_UnstreamableRenderAssets, NonStreamingMips)
474 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview06_NeverStream, GNeverStreamTextureMemory.Load(EMemoryOrder::Relaxed))
475 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview07_UIGroup, GUITextureMemory.Load(EMemoryOrder::Relaxed))
476 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview08_AverageRequiredPool, GAverageRequiredPool)
478 Вызывает SET_DWORD_STAT(STAT_StreamingOverview09_NumStreamedMeshes, NumStreamedMeshes)
479 Вызывает SET_FLOAT_STAT(STAT_StreamingOverview10_AvgNumStreamedLODs, AvgNumStreamedLODs)
480 Вызывает SET_FLOAT_STAT(STAT_StreamingOverview11_AvgNumResidentLODs, AvgNumResidentLODs)
481 Вызывает SET_FLOAT_STAT(STAT_StreamingOverview12_AvgNumEvictedLODs, AvgNumEvictedLODs)
482 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview13_StreamedMeshMem, StreamedMeshMem)
483 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview14_ResidentMeshMem, ResidentMeshMem)
484 Вызывает SET_MEMORY_STAT(STAT_StreamingOverview15_EvictedMeshMem, EvictedMeshMem)
```

<a id="sym-1355931"></a>

## ResetAverageRequiredTexturePoolSize

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 487 · function

```
void ResetAverageRequiredTexturePoolSize()
```

AST · строки 487–494

```
489 Ветка препроцессора — #if STATS
490   Записывает в GRequiredPoolSizeSum значение 0
491   Записывает в GRequiredPoolSizeCount значение 0
492   Записывает в GAverageRequiredPool значение 0
```

<a id="sym-1355932"></a>

## GetAverageRequiredTexturePoolSize

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 496 · function

```
int64 GetAverageRequiredTexturePoolSize()
```

AST · строки 496–503

```
498 Ветка препроцессора — #if STATS
499   Возвращает GAverageRequiredPool
500   Ветка препроцессора — #else
501     Возвращает 0
```

<a id="sym-1355933"></a>

## OwnerLevelHasRegisteredStaticComponentsInStreamingManager

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.cpp, строка 505 · function

```
bool OwnerLevelHasRegisteredStaticComponentsInStreamingManager(const AActor * Owner)
```

AST · строки 505–516

```
507 Если (Owner)
509   Объявляет — const ULevel* Level = Owner->GetLevel();
510   Если (Level)
512     Возвращает Level->bStaticComponentsRegisteredInStreamingManager
515 Возвращает false
```

<a id="sym-1355934"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 40 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContentStreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1355935"></a>

## FRenderAssetStreamingSettings::FRenderAssetStreamingSettings

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 81 · function

```
FRenderAssetStreamingSettings::FRenderAssetStreamingSettings()
```

AST · строки 81–86

```
84 Вызывает FMemory::Memset(this, 0, sizeof(FRenderAssetStreamingSettings))
85 Вызывает Update()
```

<a id="sym-1355936"></a>

## FRenderAssetStreamingSettings::Update

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 88 · prototype

```
void FRenderAssetStreamingSettings::Update()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355929)

<a id="sym-1355937"></a>

## FRenderAssetStreamingSettings::operator ==

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 90 · function

```
bool FRenderAssetStreamingSettings::operator ==(const FRenderAssetStreamingSettings & Rhs) const
```

AST · строки 90–90

```
90 Возвращает FMemory::Memcmp(this, &Rhs, sizeof(FRenderAssetStreamingSettings)) == 0
```

<a id="sym-1355938"></a>

## FRenderAssetStreamingSettings::operator !=

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 91 · function

```
bool FRenderAssetStreamingSettings::operator !=(const FRenderAssetStreamingSettings & Rhs) const
```

AST · строки 91–91

```
91 Возвращает FMemory::Memcmp(this, &Rhs, sizeof(FRenderAssetStreamingSettings)) != 0
```

<a id="sym-1355939"></a>

## FRenderAssetStreamingStats::FRenderAssetStreamingStats

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 162 · function

```
FRenderAssetStreamingStats::FRenderAssetStreamingStats()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–162

```
162 Вызывает Reset()
```

<a id="sym-1355940"></a>

## FRenderAssetStreamingStats::Reset

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 164 · function

```
void FRenderAssetStreamingStats::Reset()
```

AST · строки 164–164

```
164 Вызывает FMemory::Memzero(this, sizeof(FRenderAssetStreamingStats))
```

<a id="sym-1355941"></a>

## FRenderAssetStreamingStats::Apply

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 166 · prototype

```
void FRenderAssetStreamingStats::Apply()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355930)

<a id="sym-1355942"></a>

## OwnerLevelHasRegisteredStaticComponentsInStreamingManager

Source/Runtime/Engine/Private/Streaming/TextureStreamingHelpers.h, строка 217 · prototype

```
bool OwnerLevelHasRegisteredStaticComponentsInStreamingManager(const class AActor * Owner)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355933)

Комментарий исходника

```
Helper to access the level bStaticComponentsRegisteredInStreamingManager flag.
```

<a id="sym-1355943"></a>

## FUVDensityAccumulatorSourceMesh::AccumulatePolygonGroup

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.cpp, строка 10 · function

```
void FUVDensityAccumulatorSourceMesh::AccumulatePolygonGroup(const FStaticMeshAttributes & MeshAttributes,FPolygonGroupID PolygonGroupID,int32 NumUVChannels,float * OutLocalWeightedUVDensities,float * OutLocalWeights)
```

AST · строки 10–68

```
17 Если (PolygonGroupID == INDEX_NONE)
19   Завершает вызов без значения
22 Объявляет — const int32 NumPolygonGroupTris = MeshDescription->GetNumPolygonGroupTriangles(PolygonGroupID);
23 Если (NumPolygonGroupTris == 0)
25   Завершает вызов без значения
28 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshAttributes.GetVertexPositions();
29 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = MeshAttributes.GetVertexInstanceUVs();
30 Объявляет — TTriangleAttributesConstRef<TArrayView<FVertexID>> TriangleVertexIndices = MeshAttributes.GetTriangleVertexIndices();
31 Объявляет — TTriangleAttributesConstRef<TArrayView<FVertexInstanceID>> TriangleVertexInstanceIndices = MeshAttributes.GetTriangleVertexInstanceIndices();
33 Объявляет — FUVDensityAccumulator UVDensityAccs[MaxUVChannels];
34 Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
36   Вызывает UVDensityAccs[UVChannelIndex].Reserve(NumPolygonGroupTris)
39 Перебор — for (FTriangleID TriangleID : MeshDescription->GetPolygonGroupTriangles(PolygonGroupID))
41   Объявляет — TArrayView<const FVertexID> TriangleVerts = TriangleVertexIndices[TriangleID];
42   Вызывает check(TriangleVerts.Num() >= 3)
44   Объявляет — const float Area = FUVDensityAccumulator::GetTriangleArea( VertexPositions[TriangleVerts[0]], VertexPositions[TriangleVerts[1]], VertexPositions[TriangleVerts[2]]);
48   Если (Area > UE_SMALL_NUMBER)
50     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstances = TriangleVertexInstanceIndices[TriangleID];
51     Вызывает check(TriangleVertexInstances.Num() >= 3)
53     Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
55       Объявляет — const float UVArea = FUVDensityAccumulator::GetUVChannelArea( VertexInstanceUVs.Get(TriangleVertexInstances[0], UVChannelIndex), VertexInstanceUVs.Get(TriangleVertexInstances[1], UVChannelIndex), VertexInstanceUVs.Get(TriangleVertexInstances[2], UVChannelIndex));
59       Вызывает UVDensityAccs[UVChannelIndex].PushTriangle(Area, UVArea)
64 Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
66   Вызывает UVDensityAccs[UVChannelIndex].AccumulateDensity(OutLocalWeightedUVDensities[UVChannelIndex], OutLocalWeights[UVChannelIndex])
```

<a id="sym-1355944"></a>

## FUVDensityAccumulatorSourceMesh::FinalAccumulate

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.cpp, строка 70 · function

```
void FUVDensityAccumulatorSourceMesh::FinalAccumulate(int32 NumUVChannels,const float * LocalWeightedUVDensities,const float * LocalWeights,TArrayView<float> OutWeightedUVDensities,TArrayView<float> OutWeights)
```

AST · строки 70–97

```
77 Если (InstanceScales.Num() == 0)
79   Цикл — for (int32 i = 0; i < NumUVChannels; ++i)
81     Обновляет OutWeightedUVDensities[i] операцией += с LocalWeightedUVDensities[i]
82     Обновляет OutWeights[i] операцией += с LocalWeights[i]
85 Иначе
88   Перебор — for (float InstanceScale : InstanceScales)
90     Цикл — for (int32 i = 0; i < NumUVChannels; ++i)
92       Обновляет OutWeightedUVDensities[i] операцией += с LocalWeightedUVDensities[i] * InstanceScale * InstanceScale
93       Обновляет OutWeights[i] операцией += с LocalWeights[i] * InstanceScale
```

<a id="sym-1355945"></a>

## FUVDensityAccumulatorSourceMesh::AccumulateDensitiesForMaterial

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.cpp, строка 99 · function

```
bool FUVDensityAccumulatorSourceMesh::AccumulateDensitiesForMaterial(FName MaterialSlotName,TArrayView<float> OutWeightedUVDensities,TArrayView<float> OutWeights)
```

AST · строки 99–139

```
104 Вызывает check(MeshDescription != nullptr)
105 Вызывает check(OutWeightedUVDensities.Num() == OutWeights.Num())
106 Вызывает check(OutWeightedUVDensities.Num() <= MaxUVChannels)
108 Объявляет — const FStaticMeshAttributes MeshAttributes(*MeshDescription);
109 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = MeshAttributes.GetVertexInstanceUVs();
110 Если (!VertexInstanceUVs.IsValid())
112   Возвращает false
118 Объявляет — const int32 NumUVChannels = FMath::Min3(VertexInstanceUVs.GetNumChannels(), OutWeightedUVDensities.Num(), MaxUVChannels);
119 Объявляет — float LocalWeightedUVDensities[MaxUVChannels] {};
120 Объявляет — float LocalWeights[MaxUVChannels] {};
122 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupMaterialSlotNames = MeshAttributes.GetPolygonGroupMaterialSlotNames();
123 Объявляет — bool bAnyPolygonGroups = false;
124 Перебор — for (FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
126   Если (MaterialSlotName == PolygonGroupMaterialSlotNames[PolygonGroupID])
128     Вызывает AccumulatePolygonGroup(MeshAttributes, PolygonGroupID, NumUVChannels, LocalWeightedUVDensities, LocalWeights)
129     Записывает в bAnyPolygonGroups значение true
133 Если (bAnyPolygonGroups)
135   Вызывает FinalAccumulate(NumUVChannels, LocalWeightedUVDensities, LocalWeights, OutWeightedUVDensities, OutWeights)
138 Возвращает bAnyPolygonGroups
```

<a id="sym-1355946"></a>

## FUVDensityAccumulator::FElementInfo::FElementInfo

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 26 · function

```
FUVDensityAccumulator::FElementInfo::FElementInfo(float InWeight,float InUVDensity)
```

AST · строки 26–26

```
26 Инициализирует — : Weight(InWeight), UVDensity(InUVDensity)
26 Пустое тело функции.
```

<a id="sym-1355947"></a>

## FUVDensityAccumulator::Reserve

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 33 · function

```
void FUVDensityAccumulator::Reserve(int32 Size)
```

Передаёт управление Elements.Reserve с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает Elements.Reserve(Size)
```

<a id="sym-1355948"></a>

## FUVDensityAccumulator::PushTriangle

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 35 · function

```
void FUVDensityAccumulator::PushTriangle(float InArea,float InUVArea)
```

AST · строки 35–41

```
37 Если (InArea > UE_SMALL_NUMBER && InUVArea > UE_SMALL_NUMBER)
39   Вызывает Elements.Add(FElementInfo(FMath::Sqrt(InArea), FMath::Sqrt(InArea / InUVArea)))
```

<a id="sym-1355949"></a>

## FUVDensityAccumulator::AccumulateDensity

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 43 · function

```
void FUVDensityAccumulator::AccumulateDensity(float & WeightedUVDensity,float & Weight,float DiscardPercentage=.10f)
```

AST с фрагментами · строки 43–60

```
45 Операция — struct FCompareUVDensity { FORCEINLINE bool operator()(FElementInfo const& A, FElementInfo const& B) const { return A.UVDensity < B.UVDensity; } }
50 Вызывает Elements.Sort(FCompareUVDensity())
53 Объявляет — const int32 Threshold = FMath::FloorToInt(DiscardPercentage * (float)Elements.Num());
54 Цикл — for (int32 Index = Threshold; Index < Elements.Num() - Threshold; ++Index)
56   Объявляет — const FElementInfo& Element = Elements[Index];
57   Обновляет WeightedUVDensity операцией += с Element.UVDensity * Element.Weight
58   Обновляет Weight операцией += с Element.Weight
```

<a id="sym-1355950"></a>

## FUVDensityAccumulator::AccumulateDensity::FCompareUVDensity::operator ()

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 47 · function

```
bool FUVDensityAccumulator::AccumulateDensity::FCompareUVDensity::operator ()(FElementInfo const & A,FElementInfo const & B) const
```

Результат определяет оператор < для левого операнда A.UVDensity и правого операнда B.UVDensity.

AST · строки 47–47

```
47 Возвращает A.UVDensity < B.UVDensity
```

<a id="sym-1355951"></a>

## FUVDensityAccumulator::GetDensity

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 62 · function

```
float FUVDensityAccumulator::GetDensity(float DiscardPercentage=.10f)
```

AST · строки 62–70

```
64 Объявляет — float WeightedUVDensity = 0;
65 Объявляет — float Weight = 0;
67 Вызывает AccumulateDensity(WeightedUVDensity, Weight, DiscardPercentage)
69 Возвращает (Weight > UE_SMALL_NUMBER) ? (WeightedUVDensity / Weight) : 0
```

<a id="sym-1355952"></a>

## FUVDensityAccumulator::GetTriangleArea

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 73 · function

```
float FUVDensityAccumulator::GetTriangleArea(const FVector3f & Pos0,const FVector3f & Pos1,const FVector3f & Pos2)
```

AST · строки 73–78

```
75 Объявляет — FVector3f P01 = Pos1 - Pos0;
76 Объявляет — FVector3f P02 = Pos2 - Pos0;
77 Возвращает FVector3f::CrossProduct(P01, P02).Size()
```

<a id="sym-1355953"></a>

## FUVDensityAccumulator::GetUVChannelArea

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 81 · function

```
float FUVDensityAccumulator::GetUVChannelArea(const FVector2f & UV0,const FVector2f & UV1,const FVector2f & UV2)
```

AST · строки 81–86

```
83 Объявляет — FVector2f UV01 = UV1 - UV0;
84 Объявляет — FVector2f UV02 = UV2 - UV0;
85 Возвращает FMath::Abs<float>(UV01.X * UV02.Y - UV01.Y * UV02.X)
```

<a id="sym-1355954"></a>

## FUVDensityAccumulatorSourceMesh::FUVDensityAccumulatorSourceMesh

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 94 · function

```
FUVDensityAccumulatorSourceMesh::FUVDensityAccumulatorSourceMesh(FMeshDescription & InMeshDescription,TArray<float> && InInstanceScales=TArray<float> ())
```

AST · строки 94–100

```
97 Инициализирует — : MeshDescription(&InMeshDescription) , InstanceScales(InInstanceScales)
99 Пустое тело функции.
```

<a id="sym-1355955"></a>

## FUVDensityAccumulatorSourceMesh::AccumulateDensitiesForMaterial

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 102 · prototype

```
bool FUVDensityAccumulatorSourceMesh::AccumulateDensitiesForMaterial(FName MaterialSlotName,TArrayView<float> OutWeightedUVDensities,TArrayView<float> OutWeights)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355945)

<a id="sym-1355956"></a>

## FUVDensityAccumulatorSourceMesh::AccumulatePolygonGroup

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 108 · prototype

```
void FUVDensityAccumulatorSourceMesh::AccumulatePolygonGroup(const FStaticMeshAttributes & MeshAttributes,FPolygonGroupID PolygonGroupID,int32 NumUVChannels,float * OutLocalWeightedUVDensities,float * OutLocalWeights)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355943)

<a id="sym-1355957"></a>

## FUVDensityAccumulatorSourceMesh::FinalAccumulate

Source/Runtime/Engine/Private/Streaming/UVChannelDensity.h, строка 115 · prototype

```
void FUVDensityAccumulatorSourceMesh::FinalAccumulate(int32 NumUVChannels,const float * LocalWeightedUVDensities,const float * LocalWeights,TArrayView<float> OutWeightedUVDensities,TArrayView<float> OutWeights)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355944)

<a id="sym-1355958"></a>

## FVolumeTextureMipAllocator_Reallocate::FVolumeTextureMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.cpp, строка 15 · function

```
FVolumeTextureMipAllocator_Reallocate::FVolumeTextureMipAllocator_Reallocate(UTexture * Texture)
```

AST · строки 15–19

```
16 Инициализирует — : FTextureMipAllocator(Texture, ETickState::AllocateMips, ETickThread::Async) , StreamedInMipData(PendingFirstLODIdx)
18 Пустое тело функции.
```

<a id="sym-1355959"></a>

## FVolumeTextureMipAllocator_Reallocate::~FVolumeTextureMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.cpp, строка 21 · function

```
FVolumeTextureMipAllocator_Reallocate::~FVolumeTextureMipAllocator_Reallocate()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1355960"></a>

## FVolumeTextureMipAllocator_Reallocate::AllocateMips

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.cpp, строка 25 · function

```
bool FVolumeTextureMipAllocator_Reallocate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 25–73

```
27 Вызывает OutMipInfos.AddDefaulted(CurrentFirstLODIdx)
30 Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
32   Объявляет — const FTexture2DMipMap& OwnerMip = *Context.MipsView[MipIdx];
33   Объявляет — FTextureMipInfo& MipInfo = OutMipInfos[MipIdx];
36   Записывает в MipInfo.Format значение Context.Resource->GetPixelFormat()
37   Записывает в MipInfo.SizeX значение OwnerMip.SizeX
38   Записывает в MipInfo.SizeY значение OwnerMip.SizeY
39   Записывает в MipInfo.SizeZ значение OwnerMip.SizeZ
41   Объявляет — const FRHITextureDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("Temp"), MipInfo.SizeX, MipInfo.SizeY, MipInfo.SizeZ, MipInfo.Format) .SetFlags(Context.Resource->GetCreationFlags()) .SetExtData(Context.Resource->GetExtData());
46   Записывает в MipInfo.DataSize значение RHICalcTexturePlatformSize(Desc).Size
48   Записывает в StreamedInMipData.GetMipSize()[MipIdx] значение MipInfo.DataSize
51   Если (!GUseTexture3DBulkDataRHI)
53     Записывает в MipInfo.DestData значение FMemory::Malloc(MipInfo.DataSize, FVolumeTextureBulkData::MALLOC_ALIGNMENT)
54     Записывает в StreamedInMipData.GetMipData()[MipIdx] значение MipInfo.DestData
58 Если (GUseTexture3DBulkDataRHI)
60   Вызывает StreamedInMipData.MergeMips(ResourceState.MaxNumLODs)
62   Объявляет — uint8* MergedMipData = (uint8*)StreamedInMipData.GetResourceBulkData();
63   Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
65     Объявляет — FTextureMipInfo& MipInfo = OutMipInfos[MipIdx];
66     Записывает в MipInfo.DestData значение MergedMipData
67     Обновляет MergedMipData операцией += с MipInfo.DataSize
71 Вызывает AdvanceTo(ETickState::UploadMips, ETickThread::Render)
72 Возвращает true
```

<a id="sym-1355961"></a>

## FVolumeTextureMipAllocator_Reallocate::UploadMips

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.cpp, строка 75 · function

```
bool FVolumeTextureMipAllocator_Reallocate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

AST · строки 75–134

```
77 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
79 Объявляет — EPixelFormat PixelFormat = Context.Resource->GetPixelFormat();
83 Объявляет — const FTexture2DMipMap& FirstMip = *Context.MipsView[PendingFirstLODIdx];
85 Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("FinalizeMips"), FirstMip.SizeX, FirstMip.SizeY, FirstMip.SizeZ, PixelFormat) .SetNumMips(ResourceState.NumRequestedLODs) .SetFlags(Context.Resource->GetCreationFlags()) .SetExtData(Context.Resource->GetExtData());
91 Если (GUseTexture3DBulkDataRHI)
93   Вызывает Desc.SetInitActionBulkData(&StreamedInMipData)
96 Вызывает Desc.DetermineInititialState()
98 Записывает в IntermediateTextureRHI значение RHICmdList.CreateTexture(Desc)
103 Объявляет — FRHITexture* SrcTexture = Context.Resource->GetTexture3DRHI();
104 Объявляет — FRHITexture* DstTexture = IntermediateTextureRHI.GetReference();
106 Вызывает UE::RHI::CopySharedMips_AssumeSRVMaskState(RHICmdList, SrcTexture, DstTexture)
110 Если (!GUseTexture3DBulkDataRHI)
112   Объявляет — const int32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
113   Объявляет — const int32 BlockSizeY = GPixelFormats[PixelFormat].BlockSizeY;
114   Объявляет — const int32 BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
115   Вызывает ensure(GPixelFormats[PixelFormat].BlockSizeZ == 1)
117   Цикл — for (int32 MipIdx = PendingFirstLODIdx; MipIdx < CurrentFirstLODIdx; ++MipIdx)
119     Объявляет — const FTexture2DMipMap& Mip = *Context.MipsView[MipIdx];
120     Объявляет — const uint8* MipData = (uint8*)StreamedInMipData.GetMipData()[MipIdx];
121     Если (MipData)
123       Объявляет — FUpdateTextureRegion3D UpdateRegion(0, 0, 0, 0, 0, 0, Mip.SizeX, Mip.SizeY, Mip.SizeZ);
124       Объявляет — const uint32 NumBlockX = (uint32)FMath::DivideAndRoundUp<int32>(Mip.SizeX, BlockSizeX);
125       Объявляет — const uint32 NumBlockY = (uint32)FMath::DivideAndRoundUp<int32>(Mip.SizeY, BlockSizeY);
126       Вызывает RHICmdList.UpdateTexture3D(IntermediateTextureRHI, MipIdx - PendingFirstLODIdx, UpdateRegion, NumBlockX * BlockBytes, NumBlockX * NumBlockY * BlockBytes, MipData)
130 Вызывает StreamedInMipData.Discard()
132 Вызывает AdvanceTo(ETickState::Done, ETickThread::None)
133 Возвращает true
```

<a id="sym-1355962"></a>

## FVolumeTextureMipAllocator_Reallocate::Cancel

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.cpp, строка 136 · function

```
void FVolumeTextureMipAllocator_Reallocate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

Передаёт управление StreamedInMipData.Discard без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–140

```
139 Вызывает StreamedInMipData.Discard()
```

<a id="sym-1355963"></a>

## FVolumeTextureMipAllocator_Reallocate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.cpp, строка 142 · function

```
FTextureMipAllocator::ETickThread FVolumeTextureMipAllocator_Reallocate::GetCancelThread() const
```

AST · строки 142–154

```
145 Если (StreamedInMipData.GetResourceBulkData())
147   Возвращает ETickThread::Async
150 Иначе
152   Возвращает ETickThread::None
```

<a id="sym-1355964"></a>

## FVolumeTextureMipAllocator_Reallocate::FVolumeTextureMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.h, строка 30 · prototype

```
FVolumeTextureMipAllocator_Reallocate::FVolumeTextureMipAllocator_Reallocate(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355958)

<a id="sym-1355965"></a>

## FVolumeTextureMipAllocator_Reallocate::~FVolumeTextureMipAllocator_Reallocate

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.h, строка 31 · prototype

```
FVolumeTextureMipAllocator_Reallocate::~FVolumeTextureMipAllocator_Reallocate()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355959)

<a id="sym-1355966"></a>

## FVolumeTextureMipAllocator_Reallocate::AllocateMips

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.h, строка 37 · prototype

```
bool FVolumeTextureMipAllocator_Reallocate::AllocateMips(const FTextureUpdateContext & Context,FTextureMipInfoArray & OutMipInfos,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355960)

<a id="sym-1355967"></a>

## FVolumeTextureMipAllocator_Reallocate::UploadMips

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.h, строка 38 · prototype

```
bool FVolumeTextureMipAllocator_Reallocate::UploadMips(const FTextureUpdateContext & Context,const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355961)

<a id="sym-1355968"></a>

## FVolumeTextureMipAllocator_Reallocate::Cancel

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.h, строка 39 · prototype

```
void FVolumeTextureMipAllocator_Reallocate::Cancel(const FTextureUpdateSyncOptions & SyncOptions)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355962)

<a id="sym-1355969"></a>

## FVolumeTextureMipAllocator_Reallocate::GetCancelThread

Source/Runtime/Engine/Private/Streaming/VolumeTextureStreaming.h, строка 40 · prototype

```
ETickThread FVolumeTextureMipAllocator_Reallocate::GetCancelThread() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355963)

<a id="sym-1355970"></a>

## ConfigureConsoleCommand

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 13 · function

```
FString ConfigureConsoleCommand(FSubstrateVisualizationData::TModeMap & ModeMap,IConsoleVariable * & OutCVar)
```

AST · строки 13–39

```
15 Объявляет — FString AvailableVisualizationModes;
16 Цикл — for (FSubstrateVisualizationData::TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
18   Объявляет — const FSubstrateVisualizationData::FModeRecord& Record = It.Value();
19   Обновляет AvailableVisualizationModes операцией += с FString("\n  Value=")
20   Обновляет AvailableVisualizationModes операцией += с FString::Printf(TEXT("%d: "), uint8(Record.ViewMode))
21   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
22   Если (!Record.bAvailableCommand)
24     Обновляет AvailableVisualizationModes операцией += с FString::Printf(TEXT(" --- Unavailable, reason: %s"), *Record.UnavailableReason.ToString())
28 Объявляет — FString Out;
29 Записывает в Out значение TEXT("When the viewport view-mode is set to 'Substrate Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
30 Обновляет Out операцией += с AvailableVisualizationModes
32 Записывает в OutCVar значение IConsoleManager::Get().RegisterConsoleVariable( FSubstrateVisualizationData::GetVisualizeConsoleCommandName(), 0, *Out, ECVF_Cheat)
38 Возвращает Out
```

<a id="sym-1355971"></a>

## AddVisualizationMode

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 41 · function

```
void AddVisualizationMode(FSubstrateVisualizationData::TModeMap & ModeMap,const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,const FSubstrateViewMode ViewMode,bool bDefaultComposited,bool bAvailableCommand,const FText & UnavailableReason)
```

AST · строки 41–63

```
52 Объявляет — const FName ModeName = FName(ModeString);
54 Объявляет — FSubstrateVisualizationData::FModeRecord& Record = ModeMap.Emplace(ModeName);
55 Записывает в Record.ModeString значение FString(ModeString)
56 Записывает в Record.ModeName значение ModeName
57 Записывает в Record.ModeText значение ModeText
58 Записывает в Record.ModeDesc значение ModeDesc
59 Записывает в Record.ViewMode значение ViewMode
60 Записывает в Record.bDefaultComposited значение bDefaultComposited
61 Записывает в Record.bAvailableCommand значение bAvailableCommand
62 Записывает в Record.UnavailableReason значение UnavailableReason
```

<a id="sym-1355972"></a>

## FSubstrateVisualizationData::Initialize

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 65 · function

```
void FSubstrateVisualizationData::Initialize()
```

AST · строки 65–164

```
67 Если (!bIsInitialized && Substrate::IsSubstrateEnabled())
69   Объявляет — TModeMap AllModeMap;
71   Вызывает AddVisualizationMode( AllModeMap, TEXT("MaterialProperties"), LOCTEXT("MaterialProperties", "Material Properties"), LOCTEXT("MaterialPropertiesDesc", "Visualizes Substrate material properties under mouse cursor"), FSubstrateViewMode::MaterialProperties, true, true, LOCTEXT("None", "None"))
81   Вызывает AddVisualizationMode( AllModeMap, TEXT("MaterialCount"), LOCTEXT("MaterialCount", "Material Count"), LOCTEXT("MaterialCountDesc", "Visualizes Substrate material count per pixel"), FSubstrateViewMode::MaterialCount, true, true, LOCTEXT("None", "None"))
91   Вызывает AddVisualizationMode( AllModeMap, TEXT("AdvancedMaterialProperties"), LOCTEXT("AdvancedMaterialProperties", "Advanced Material Properties"), LOCTEXT("AdvancedMaterialPropertiesDesc", "Visualizes Substrate advanced material properties"), FSubstrateViewMode::AdvancedMaterialProperties, true, Substrate::IsAdvancedVisualizationEnabled(GMaxRHIShaderPlatform), LOCTEXT("IsSubstrateAdvancedDebugShaderEnabled", "Substrate advanced debugging r.Substrate.Debug.AdvancedVisualizationShaders is disabled"))
101   Вызывает AddVisualizationMode( AllModeMap, TEXT("MaterialClassification"), LOCTEXT("MaterialClassification", "Material Classification"), LOCTEXT("MaterialClassificationDesc", "Visualizes Substrate material classification"), FSubstrateViewMode::MaterialClassification, true, true, LOCTEXT("None", "None"))
111   Вызывает AddVisualizationMode( AllModeMap, TEXT("DecalClassification"), LOCTEXT("DecalClassification", "Decal classification"), LOCTEXT("DecalClassificationDesc", "Visualizes Substrate decal classification"), FSubstrateViewMode::DecalClassification, true, false, // Disable for now, as it is not important, and is mainly used for debugging LOCTEXT("IsSubstrateBufferPassEnabled", "Substrate tiled DBuffer pass (r.Substrate.DBufferPass and r.Substrate.DBufferPass.DedicatedTiles) is disabled"))
121   Вызывает AddVisualizationMode( AllModeMap, TEXT("OpaqueRoughRefractionClassification"), LOCTEXT("OpaqueRoughRefractionClassification", "Opaque Rough Refraction Classification"), LOCTEXT("OpaqueRoughRefractionClassificationDesc", "Visualizes Substrate Opaque Rough Refraction Classification"), FSubstrateViewMode::RoughRefractionClassification, true, Substrate::IsOpaqueRoughRefractionEnabled(GMaxRHIShaderPlatform), LOCTEXT("IsSubstrateRoughRefractionEnabled", "Substrate rough refraction r.Substrate.OpaqueMaterialRoughRefraction is disabled"))
131   Вызывает AddVisualizationMode( AllModeMap, TEXT("SubstrateInfo"), LOCTEXT("SubstrateInfo", "Substrate Info"), LOCTEXT("SubstrateInfoDesc", "Visualizes Substrate info"), FSubstrateViewMode::SubstrateInfo, true, true, LOCTEXT("None", "None"))
141   Вызывает AddVisualizationMode( AllModeMap, TEXT("MaterialByteCount"), LOCTEXT("MaterialByteCount", "Material Bytes Count"), LOCTEXT("MaterialByteCountDesc", "Visualizes Substrate material footprint per pixel"), FSubstrateViewMode::MaterialByteCount, true, true, LOCTEXT("None", "None"))
152   Записывает в ConsoleDocumentationVisualizationMode значение ConfigureConsoleCommand(AllModeMap, CVarViewModes)
155   Перебор — for (auto& Mode : AllModeMap)
157     Если (Mode.Value.bAvailableCommand)
159       Записывает в ModeMap.Emplace(Mode.Key) значение Mode.Value
163 Записывает в bIsInitialized значение true
```

<a id="sym-1355973"></a>

## FSubstrateVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 166 · function

```
FText FSubstrateVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 166–176

```
168 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
170   Возвращает Record->ModeText
172 Иначе
174   Возвращает FText::GetEmpty()
```

<a id="sym-1355974"></a>

## FSubstrateVisualizationData::GetViewMode

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 178 · function

```
FSubstrateViewMode FSubstrateVisualizationData::GetViewMode(const FName & InModeName) const
```

AST · строки 178–188

```
180 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
182   Возвращает Record->ViewMode
184 Иначе
186   Возвращает FSubstrateViewMode::None
```

<a id="sym-1355975"></a>

## FSubstrateVisualizationData::GetViewMode

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 190 · function

```
uint32 FSubstrateVisualizationData::GetViewMode()
```

AST · строки 190–198

```
192 Объявляет — uint32 OutViewMode = 0;
193 Если (GSubstrateVisualizationData.IsInitialized() && GSubstrateVisualizationData.CVarViewModes && GSubstrateVisualizationData.CVarViewModes->AsVariableInt())
195   Записывает в OutViewMode значение GSubstrateVisualizationData.CVarViewModes->AsVariableInt()->GetValueOnRenderThread()
197 Возвращает OutViewMode
```

<a id="sym-1355976"></a>

## FSubstrateVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 200 · function

```
bool FSubstrateVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

AST · строки 200–210

```
202 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
204   Возвращает Record->bDefaultComposited
206 Иначе
208   Возвращает false
```

<a id="sym-1355977"></a>

## GetSubstrateVisualizationData

Source/Runtime/Engine/Private/SubstrateVisualizationData.cpp, строка 212 · function

```
FSubstrateVisualizationData & GetSubstrateVisualizationData()
```

Границы Ctags · строки 212–220

```
214 Если (!GSubstrateVisualizationData.IsInitialized())
216   Вызывает GSubstrateVisualizationData.Initialize()
219 Возвращает GSubstrateVisualizationData
```

<a id="sym-1355978"></a>

## UAudioEngineSubsystem::UAudioEngineSubsystem

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 10 · function

```
UAudioEngineSubsystem::UAudioEngineSubsystem()
```

AST · строки 10–13

```
11 Инициализирует — : UDynamicSubsystem()
12 Пустое тело функции.
```

<a id="sym-1355979"></a>

## UAudioEngineSubsystem::GetAudioDeviceId

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 15 · function

```
Audio::FDeviceId UAudioEngineSubsystem::GetAudioDeviceId() const
```

AST · строки 15–21

```
17 Объявляет — const UAudioSubsystemCollectionRoot* SubsystemRoot = Cast<UAudioSubsystemCollectionRoot>(GetOuter());
18 Вызывает check(SubsystemRoot)
20 Возвращает SubsystemRoot->GetAudioDeviceID()
```

<a id="sym-1355980"></a>

## UAudioEngineSubsystem::GetAudioDeviceHandle

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 23 · function

```
FAudioDeviceHandle UAudioEngineSubsystem::GetAudioDeviceHandle() const
```

AST · строки 23–33

```
25 Объявляет — Audio::FDeviceId DeviceId = GetAudioDeviceId();
27 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
29   Возвращает AudioDeviceManager->GetAudioDevice(DeviceId)
32 Возвращает FAudioDeviceHandle()
```

<a id="sym-1355981"></a>

## UAudioEngineSubsystem::GetMutableSourceManager

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 35 · function

```
Audio::FMixerSourceManager * UAudioEngineSubsystem::GetMutableSourceManager()
```

AST · строки 35–43

```
37 Объявляет — Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice();
38 Если (MixerDevice)
40   Возвращает MixerDevice->GetSourceManager()
42 Возвращает nullptr
```

<a id="sym-1355982"></a>

## UAudioEngineSubsystem::GetSourceManager

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 45 · function

```
const Audio::FMixerSourceManager * UAudioEngineSubsystem::GetSourceManager() const
```

AST · строки 45–53

```
47 Объявляет — const Audio::FMixerDevice* MixerDevice = GetMixerDevice();
48 Если (MixerDevice)
50   Возвращает MixerDevice->GetSourceManager()
52 Возвращает nullptr
```

<a id="sym-1355983"></a>

## UAudioEngineSubsystem::GetMutableMixerDevice

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 55 · function

```
Audio::FMixerDevice * UAudioEngineSubsystem::GetMutableMixerDevice()
```

AST · строки 55–59

```
57 Объявляет — Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(GetAudioDeviceHandle().GetAudioDevice());
58 Возвращает MixerDevice
```

<a id="sym-1355984"></a>

## UAudioEngineSubsystem::GetMixerDevice

Source/Runtime/Engine/Private/Subsystems/AudioEngineSubsystem.cpp, строка 61 · function

```
const Audio::FMixerDevice * UAudioEngineSubsystem::GetMixerDevice() const
```

AST · строки 61–65

```
63 Объявляет — const Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(GetAudioDeviceHandle().GetAudioDevice());
64 Возвращает MixerDevice
```

<a id="sym-1355985"></a>

## UGameInstanceSubsystem::GetGameInstance

Source/Runtime/Engine/Private/Subsystems/GameInstanceSubsystem.cpp, строка 8 · function

```
UGameInstance * UGameInstanceSubsystem::GetGameInstance() const
```

AST · строки 8–11

```
10 Возвращает Cast<UGameInstance>(GetOuter())
```

<a id="sym-1355986"></a>

## USubsystem::GetFunctionCallspace

Source/Runtime/Engine/Private/Subsystems/Subsystem.cpp, строка 8 · function

```
int32 USubsystem::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

Возвращает результат GEngine->GetGlobalFunctionCallspace с аргументами Function, this, Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
```

<a id="sym-1355987"></a>

## USubsystemBlueprintLibrary::GetEngineSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 16 · function

```
UEngineSubsystem * USubsystemBlueprintLibrary::GetEngineSubsystem(TSubclassOf<UEngineSubsystem> Class)
```

Возвращает результат GEngine->GetEngineSubsystemBase с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает GEngine->GetEngineSubsystemBase(Class)
```

<a id="sym-1355988"></a>

## USubsystemBlueprintLibrary::GetGameInstanceSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 21 · function

```
UGameInstanceSubsystem * USubsystemBlueprintLibrary::GetGameInstanceSubsystem(UObject * ContextObject,TSubclassOf<UGameInstanceSubsystem> Class)
```

AST · строки 21–31

```
23 Если (const UWorld* World = ThisClass::GetWorldFrom(ContextObject))
25   Если (const UGameInstance* GameInstance = World->GetGameInstance())
27     Возвращает GameInstance->GetSubsystemBase(Class)
30 Возвращает nullptr
```

<a id="sym-1355989"></a>

## USubsystemBlueprintLibrary::GetLocalPlayerSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 33 · function

```
ULocalPlayerSubsystem * USubsystemBlueprintLibrary::GetLocalPlayerSubsystem(UObject * ContextObject,TSubclassOf<ULocalPlayerSubsystem> Class)
```

AST · строки 33–75

```
35 Объявляет — const ULocalPlayer* LocalPlayer = nullptr;
37 Если (const UUserWidget* UserWidget = Cast<UUserWidget>(ContextObject))
39   Записывает в LocalPlayer значение UserWidget->GetOwningLocalPlayer()
41 Иначе
41   Если (const APlayerController* PlayerController = Cast<APlayerController>(ContextObject))
43     Записывает в LocalPlayer значение Cast<ULocalPlayer>(PlayerController->Player)
45   Иначе
45     Если (const APawn* Pawn = Cast<APawn>(ContextObject))
47       Объявляет — const APlayerController* PC = Cast<APlayerController>(Pawn->GetController());
49       Записывает в LocalPlayer значение PC ? PC->GetLocalPlayer() : nullptr
51     Иначе
51       Если (const AActor* Actor = Cast<AActor>(ContextObject))
53         Объявляет — const APlayerController* PC = Cast<APlayerController>(Actor->GetInstigatorController());
55         Записывает в LocalPlayer значение PC ? PC->GetLocalPlayer() : nullptr
57       Иначе
57         Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(ContextObject))
59           Объявляет — const AActor* OwningActor = ActorComponent->GetOwner<AActor>();
60           Объявляет — const APlayerController* PC = Cast<APlayerController>(OwningActor->GetInstigatorController());
62           Записывает в LocalPlayer значение PC ? PC->GetLocalPlayer() : nullptr
64         Иначе
66           Записывает в LocalPlayer значение Cast<ULocalPlayer>(ContextObject)
69 Если (LocalPlayer != nullptr)
71   Возвращает LocalPlayer->GetSubsystemBase(Class)
74 Возвращает nullptr
```

<a id="sym-1355990"></a>

## USubsystemBlueprintLibrary::GetWorldSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 77 · function

```
UWorldSubsystem * USubsystemBlueprintLibrary::GetWorldSubsystem(UObject * ContextObject,TSubclassOf<UWorldSubsystem> Class)
```

AST · строки 77–84

```
79 Если (const UWorld* World = ThisClass::GetWorldFrom(ContextObject))
81   Возвращает World->GetSubsystemBase(Class)
83 Возвращает nullptr
```

<a id="sym-1355991"></a>

## USubsystemBlueprintLibrary::GetAudioEngineSubsystem

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 86 · function

```
UAudioEngineSubsystem * USubsystemBlueprintLibrary::GetAudioEngineSubsystem(UObject * ContextObject,TSubclassOf<UAudioEngineSubsystem> Class)
```

AST · строки 86–97

```
88 Если (UWorld* World = ThisClass::GetWorldFrom(ContextObject))
90   Объявляет — FAudioDeviceHandle AudioDeviceHandle = World->GetAudioDevice();
91   Если (AudioDeviceHandle.IsValid())
93     Возвращает AudioDeviceHandle->GetSubsystemBase(Class)
96 Возвращает nullptr
```

<a id="sym-1355992"></a>

## USubsystemBlueprintLibrary::GetLocalPlayerSubSystemFromPlayerController

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 99 · function

```
ULocalPlayerSubsystem * USubsystemBlueprintLibrary::GetLocalPlayerSubSystemFromPlayerController(APlayerController * PlayerController,TSubclassOf<ULocalPlayerSubsystem> Class)
```

AST · строки 99–109

```
101 Если (PlayerController)
103   Если (const ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player))
105     Возвращает LocalPlayer->GetSubsystemBase(Class)
108 Возвращает nullptr
```

<a id="sym-1355993"></a>

## USubsystemBlueprintLibrary::GetWorldFrom

Source/Runtime/Engine/Private/Subsystems/SubsystemBlueprintLibrary.cpp, строка 111 · function

```
UWorld * USubsystemBlueprintLibrary::GetWorldFrom(UObject * ContextObject)
```

AST · строки 111–118

```
113 Если (ContextObject)
115   Возвращает GEngine->GetWorldFromContextObject(ContextObject, EGetWorldErrorMode::ReturnNull)
117 Возвращает nullptr
```

<a id="sym-1355994"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogSubsystemCollection)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1355995"></a>

## FSubsystemModuleWatcher::OnModulesChanged

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 23 · prototype

```
void FSubsystemModuleWatcher::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356022)

<a id="sym-1355996"></a>

## FSubsystemModuleWatcher::InitializeModuleWatcher

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 26 · prototype

```
void FSubsystemModuleWatcher::InitializeModuleWatcher()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356023)

Комментарий исходника

```
Init / Deinit the Module watcher, this tracks module startup and shutdown to ensure only the appropriate dynamic subsystems are instantiated
```

<a id="sym-1355997"></a>

## FSubsystemModuleWatcher::DeinitializeModuleWatcher

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 27 · prototype

```
void FSubsystemModuleWatcher::DeinitializeModuleWatcher()
```

[Разбор связанной реализации](symbols-1357.md#sym-1356024)

<a id="sym-1355998"></a>

## FSubsystemModuleWatcher::AddClassesForModule

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 30 · prototype

```
void FSubsystemModuleWatcher::AddClassesForModule(const FName & InModuleName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356025)

<a id="sym-1355999"></a>

## FSubsystemModuleWatcher::RemoveClassesForModule

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 31 · prototype

```
void FSubsystemModuleWatcher::RemoveClassesForModule(const FName & InModuleName)
```

[Разбор связанной реализации](symbols-1357.md#sym-1356026)

<a id="sym-1356000"></a>

## FSubsystemCollectionBase::FSubsystemCollectionBase

Source/Runtime/Engine/Private/Subsystems/SubsystemCollection.cpp, строка 55 · function

```
FSubsystemCollectionBase::FSubsystemCollectionBase()
```

AST · строки 55–58

```
56 Инициализирует — : Outer(nullptr)
57 Пустое тело функции.
```

