# Записи 1318001–1319000

[По модулям](README.md) · [Предыдущий том](symbols-1318.md) · [Следующий том](symbols-1320.md)

<a id="sym-1318001"></a>

## FAudioChunkCache::EvictLeastRecentChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1710 · function

```
FAudioChunkCache::FCacheElement * FAudioChunkCache::EvictLeastRecentChunk(bool bBlockForPendingLoads)
```

AST · строки 1710–1813

```
1712 Объявляет — FCacheElement* CacheElement = LeastRecentElement;
1714 Если (!CacheElement)
1717   Возвращает nullptr
1721 Объявляет — bool bIsChunkEvictable = CacheElement->CanEvictChunk();
1722 Объявляет — bool bIsChunkLoadingButUnreferenced = (CacheElement->IsLoadInProgress() && !CacheElement->IsInUse());
1724 Если (bIsChunkEvictable)
1726   Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Evicting ununsed LRU chunk index %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
1728   Вызывает check(CacheElement->MoreRecentElement != nullptr)
1729   Вызывает check(CacheElement->LessRecentElement == nullptr)
1731   Объявляет — FCacheElement* NewLeastRecentElement = CacheElement->MoreRecentElement;
1732   Вызывает check(NewLeastRecentElement)
1734   Записывает в LeastRecentElement значение NewLeastRecentElement
1736 Иначе
1736   Если (bBlockForPendingLoads && bIsChunkLoadingButUnreferenced)
1738     Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Evicting ununsed loading chunk index %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
1739     Вызывает CacheElement->WaitForAsyncLoadCompletion(true)
1741     Объявляет — FCacheElement* NewLeastRecentElement = CacheElement->MoreRecentElement;
1742     Вызывает check(NewLeastRecentElement)
1744     Записывает в LeastRecentElement значение NewLeastRecentElement
1746   Иначе
1749     Вызывает check(MostRecentElement && MostRecentElement->LessRecentElement)
1752     Объявляет — const FCacheElement* ElementToStopAt = MostRecentElement->LessRecentElement;
1755     Цикл с условием — while (CacheElement && CacheElement != ElementToStopAt)
1758       Записывает в bIsChunkEvictable значение CacheElement->CanEvictChunk()
1759       Записывает в bIsChunkLoadingButUnreferenced значение (CacheElement->IsLoadInProgress() && !CacheElement->IsInUse())
1761       Если (bIsChunkEvictable)
1764         Если (CacheElement->MoreRecentElement)
1766           Записывает в CacheElement->MoreRecentElement->LessRecentElement значение CacheElement->LessRecentElement
1770         Вызывает check(CacheElement->LessRecentElement)
1771         Записывает в CacheElement->LessRecentElement->MoreRecentElement значение CacheElement->MoreRecentElement
1772         Выходит из ближайшего цикла или switch — break;
1774       Иначе
1774         Если (bBlockForPendingLoads && bIsChunkLoadingButUnreferenced)
1776           Вызывает CacheElement->WaitForAsyncLoadCompletion(true)
1779           Если (CacheElement->MoreRecentElement)
1781             Записывает в CacheElement->MoreRecentElement->LessRecentElement значение CacheElement->LessRecentElement
1785           Вызывает check(CacheElement->LessRecentElement)
1786           Записывает в CacheElement->LessRecentElement->MoreRecentElement значение CacheElement->MoreRecentElement
1787           Выходит из ближайшего цикла или switch — break;
1789         Иначе
1791           Записывает в CacheElement значение CacheElement->MoreRecentElement
1796     Если (!CacheElement || CacheElement == ElementToStopAt)
1798       Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Cache blown! Please increase the cache size (currently %llu bytes) or load less audio.", ReportCacheSize())
1799       Возвращает nullptr
1802     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1803       Вызывает UE_CLOGF(CacheElement->bWantsExtraLogging, LogAudioStreamCaching, Display, "[%ls] - Evicting unused chunk index %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
1807 Ветка препроцессора — #if DEBUG_STREAM_CACHE
1809   Вызывает CacheElement->DebugInfo.Reset()
1812 Возвращает CacheElement
```

<a id="sym-1318002"></a>

## FClearAudioChunkCacheReadRequestTask::FClearAudioChunkCacheReadRequestTask

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1830 · function

```
FClearAudioChunkCacheReadRequestTask::FClearAudioChunkCacheReadRequestTask(IBulkDataIORequest * InReadRequest)
```

Границы Ctags · строки 1830–1833

```
1832 Пустое тело функции.
```

<a id="sym-1318003"></a>

## FClearAudioChunkCacheReadRequestTask::GetStatId

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1834 · function

```
TStatId FClearAudioChunkCacheReadRequestTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FClearAudioChunkCacheReadRequestTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 1834–1837

```
1836 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FClearAudioChunkCacheReadRequestTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1318004"></a>

## FClearAudioChunkCacheReadRequestTask::GetDesiredThread

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1838 · function

```
ENamedThreads::Type FClearAudioChunkCacheReadRequestTask::GetDesiredThread()
```

Возвращает результат CPrio_ClearAudioChunkCacheReadRequest.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1838–1841

```
1840 Возвращает CPrio_ClearAudioChunkCacheReadRequest.Get()
```

<a id="sym-1318005"></a>

## FClearAudioChunkCacheReadRequestTask::GetSubsequentsMode

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1842 · function

```
ESubsequentsMode::Type FClearAudioChunkCacheReadRequestTask::GetSubsequentsMode()
```

Границы Ctags · строки 1842–1845

```
1844 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-1318006"></a>

## FClearAudioChunkCacheReadRequestTask::DoTask

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1846 · function

```
void FClearAudioChunkCacheReadRequestTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1846–1854

```
1848 Если (ReadRequest)
1850   Вызывает ReadRequest->WaitCompletion()
1851   Операция — delete ReadRequest
1852   Записывает в ReadRequest значение nullptr
```

<a id="sym-1318007"></a>

## FAudioChunkCache::KickOffAsyncLoad

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1857 · function

```
void FAudioChunkCache::KickOffAsyncLoad(FCacheElement * CacheElement,const FChunkKey & InKey,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted,ENamedThreads::Type CallbackThread,bool bNeededForPlayback)
```

AST с фрагментами · строки 1857–2060

```
1859 Объявляет — FStreamedAudioChunk* Chunk = CacheElement->GetChunk(InKey.ChunkIndex);
1861 Если (nullptr == Chunk)
1863   Вызывает UE_LOGF(LogAudioStreamCaching, Error, "Failed to kick off async load of chunk %d in soundwave \"%ls\". Could not find chunk.", InKey.ChunkIndex, *InKey.SoundWaveName.ToString())
1864   Завершает вызов без значения
1867 Объявляет — int32 ChunkDataSize = Chunk->AudioDataSize;
1869 Объявляет — EAsyncIOPriorityAndFlags AsyncIOPriority = GetAsyncPriorityForChunk(InKey, bNeededForPlayback);
1870 Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - KickOffAsyncLoad pri %d outstanding %d chunk index %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), (uint32)AsyncIOPriority, NumberOfLoadsInFlight.GetValue(), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
1872 Обновляет *MemoryCounterBytes операцией -= с CacheElement->ChunkDataSize
1875 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCacheCompressedData)
1878 Записывает в CacheElement->ChunkData значение (uint8*)FMemory::Realloc(CacheElement->ChunkData, Chunk->AudioDataSize)
1879 Записывает в CacheElement->ChunkDataSize значение Chunk->AudioDataSize
1882 Обновляет *MemoryCounterBytes операцией += с CacheElement->ChunkDataSize
1884 Ветка препроцессора — #if DEBUG_STREAM_CACHE
1885   Записывает в CacheElement->DebugInfo.NumTotalChunks значение CacheElement->GetNumChunks() - 1
1886   Вызывает CacheElement->UpdateDebugInfoLoadingBehavior()
1890 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1891   Если (Chunk->DerivedDataKey.IsEmpty() == false)
1893     Записывает в CacheElement->ChunkDataSize значение ChunkDataSize
1895     Вызывает INC_DWORD_STAT_BY(STAT_AudioMemorySize, ChunkDataSize)
1896     Вызывает INC_DWORD_STAT_BY(STAT_AudioMemory, ChunkDataSize)
1898     Если (CacheElement->DDCTask.IsValid())
1900       Вызывает UE_CLOGF(!CacheElement->DDCTask->IsDone(), LogAudioStreamCaching, Display, "DDC work was not finished for a requested audio streaming chunk slot berfore reuse; This may cause a hitch.")
1901       Вызывает CacheElement->DDCTask->EnsureCompletion()
1904     Ветка препроцессора — #if DEBUG_STREAM_CACHE
1905       Записывает в CacheElement->DebugInfo.TimeLoadStartedCycles значение FPlatformTime::Cycles64()
1908     Объявляет — TFunction<void(bool)> OnLoadComplete = [OnLoadCompleted, CallbackThread, CacheElement, InKey, ChunkDataSize](bool bRequestFailed) { // Populate key and DataSize. The async read request was set up to write directly into CacheElement->ChunkData. // The following condition should always be true and there should be no need // to overwrite the Key as it can cause race condition between the callback thread // and other threads trying to search for elements by key. // If this ensure is tripped for some reason, we must find the root cause, not remove the ensure. ensure(CacheElement->Key == InKey); // This can be removed later once we're sure the ensure is never tripped // For now, avoid overwriting when both values are the same to avoid a race condition. if (!(CacheElement->Key == InKey)) { CacheElement->Key = InKey; } CacheElement->ChunkDataSize = ChunkDataSize; CacheElement->bIsLoaded = true; if (bRequestFailed) { FMemory::Memzero(CacheElement->ChunkData, CacheElement->ChunkDataSize); UE_LOGF(LogAudio, Warning, "FAudioChunkCache::KickOffAsyncLoad -> DDCTask.OnLoadComplete: Request Failed. ChunkIdx: %d; SoundWave: %ls", InKey.ChunkIndex, *InKey.SoundWaveName.ToString()); } #if DEBUG_STREAM_CACHE CacheElement->DebugInfo.TimeLoadEndedCycles = FPlatformTime::Cycles64(); CacheElement->DebugInfo.TimeToLoadMs = FPlatformTime::ToMilliseconds64(CacheElement->DebugInfo.TimeLoadEndedCycles - CacheElement->DebugInfo.TimeLoadStartedCycles); #endif EAudioChunkLoadResult ChunkLoadResult = bRequestFailed ? EAudioChunkLoadResult::Interrupted : EAudioChunkLoadResult::Completed; ExecuteOnLoadCompleteCallback(ChunkLoadResult, OnLoadCompleted, CallbackThread); };
1940     Вызывает NumberOfLoadsInFlight.Increment()
1941     Вызывает AddLoadCounters(AsyncIOPriority, 1)
1943     Вызывает CacheElement->DDCTask.Reset(new FAsyncStreamDerivedChunkTask( Chunk->DerivedDataKey, CacheElement->ChunkData, ChunkDataSize, &NumberOfLoadsInFlight, MoveTemp(OnLoadComplete) ))
1952     Вызывает CacheElement->DDCTask->StartBackgroundTask(GThreadPool, EQueuedWorkPriority::Normal, EQueuedWorkFlags::DoNotRunInsideBusyWait)
1954   Фрагмент с неоднозначным синтаксисом — else
1957 Если (CacheElement->IsLoadInProgress())
1960   Если (CacheElement->Read.IsPending() && AsyncIOPriority > CacheElement->Priority)
1962     Вызывает CacheElement->Read.UpdatePriority(AsyncIOPriority)
1963     Записывает в CacheElement->Priority значение AsyncIOPriority
1965   Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Waiting for async load while kicking async load, chunk %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
1966   Вызывает CacheElement->WaitForAsyncLoadCompletion(true)
1970 Объявляет — const int32 ChunkBulkDataSize = Chunk->BulkData.GetBulkDataSize();
1971 Вызывает check(ChunkDataSize <= ChunkBulkDataSize)
1972 Вызывает check(((uint32)ChunkDataSize) <= CacheElement->ChunkDataSize)
1977 Вызывает NumberOfLoadsInFlight.Increment()
1978 Вызывает AddLoadCounters(AsyncIOPriority, 1)
1980 Объявляет — FBulkDataRequest::FCompletionCallback AsyncFileCallBack = [this, OnLoadCompleted, CacheElement, InKey, ChunkDataSize, CallbackThread, AsyncIOPriority](FBulkDataRequest::EStatus Status) { const bool bWasCancelled = Status == FBulkDataRequest::EStatus::Cancelled; // Diagnostic logging. const bool bMatched = CacheElement->Key == InKey; UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - AsyncReadComplete index %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey)); UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Cancelled=%d, Size=%u, InKey %ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), bWasCancelled, ChunkDataSize, bMatched ? TEXT("matched") : TEXT("DID NOT MATCH!")); UE_CLOGF(CacheElement->WantsFilteredLogging() && !bMatched, LogAudioTiming, Verbose, "[%ls] - InKey %ls / %d / %ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), *WriteToString<128>(InKey.SoundWaveName), InKey.ChunkIndex, *WriteToString<40>(InKey.ObjectKey)); // Populate key and DataSize. The async read request was set up to write directly into CacheElement->ChunkData. CacheElement->Key = InKey; CacheElement->ChunkDataSize = ChunkDataSize; CacheElement->bIsLoaded = Status == FBulkDataRequest::EStatus::Ok; if (bWasCancelled) { FMemory::Memzero(CacheElement->ChunkData, CacheElement->ChunkDataSize); UE_LOGF(LogAudio, Warning, "FAudioChunkCache::KickOffAsyncLoad -> AsyncFileCallBack: Request Cancelled. ChunkIdx: %d; SoundWave: %ls", InKey.ChunkIndex, *InKey.SoundWaveName.ToString()); } #if DEBUG_STREAM_CACHE CacheElement->DebugInfo.TimeLoadEndedCycles = FPlatformTime::Cycles64(); CacheElement->DebugInfo.TimeToLoadMs = FPlatformTime::ToMilliseconds64(CacheElement->DebugInfo.TimeLoadEndedCycles - CacheElement->DebugInfo.TimeLoadStartedCycles); #endif const EAudioChunkLoadResult LoadResult = bWasCancelled ? EAudioChunkLoadResult::Interrupted : EAudioChunkLoadResult::Completed; ExecuteOnLoadCompleteCallback(LoadResult, OnLoadCompleted, CallbackThread); NumberOfLoadsInFlight.Decrement(); AddLoadCounters(AsyncIOPriority, -1); };
2011 Ветка препроцессора — #if DEBUG_STREAM_CACHE
2012   Записывает в CacheElement->DebugInfo.TimeLoadStartedCycles значение FPlatformTime::Cycles64()
2015 Записывает в CacheElement->Read значение {}
2016 Если (Chunk->BulkData.IsBulkDataLoaded())
2018   Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Chunk %d has bulk data loaded, , ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
2020   Объявляет — const FBulkDataBuffer<uint8> ChunkMemory = Chunk->MoveOutAsBuffer();
2023   Вызывает check(CacheElement->ChunkDataSize <= ChunkMemory.GetView().Num())
2024   Вызывает FMemory::Memcpy(CacheElement->ChunkData, ChunkMemory.GetView().GetData(), ChunkMemory.GetView().Num())
2026   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2027     Вызывает UE_LOGF(LogAudioStreamCaching, Verbose, "Loading Inlined Chunk: %ls, %d, TimeToLoad=%2.2fms", *InKey.SoundWaveName.ToString(), InKey.ChunkIndex, FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - CacheElement->DebugInfo.TimeLoadStartedCycles))
2030     Записывает в CacheElement->DebugInfo.bWasLoadedFromInlineChunk значение true
2031     Вызывает UE_LOGF(LogAudioStreamCaching, VeryVerbose, "COPY+DISCARD %ls - Bulk=0x%p", *InKey.SoundWaveName.ToString(), &Chunk->BulkData)
2035   Вызывает AsyncFileCallBack(FBulkDataRequest::EStatus::Ok)
2037 Иначе
2039   Вызывает UE_LOGF(LogAudioStreamCaching, VeryVerbose, "DISK %ls - Bulk=0x%p", *InKey.SoundWaveName.ToString(), &Chunk->BulkData)
2041   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2042     Записывает в CacheElement->DebugInfo.bWasInlinedButUnloaded значение Chunk->BulkData.IsInlined() || Chunk->BulkData.GetBulkDataFlags() & BULKDATA_ForceInlinePayload
2043     Вызывает UE_CLOGF(CacheElement->DebugInfo.bWasInlinedButUnloaded,LogAudioStreamCaching, Log, "IO LOAD FOR INLINE %ls - Bulk=0x%p", *InKey.SoundWaveName.ToString(), &Chunk->BulkData)
2046   Вызывает UE_LOGF(LogAudioStreamCaching, Verbose, "Loading Chunk: %ls, %d", *InKey.SoundWaveName.ToString(), InKey.ChunkIndex)
2048   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2049     Вызывает UE_CLOGF(CacheElement->bWantsExtraLogging, LogAudioStreamCaching, Display, "[%ls] - CreateStreamingRequest: chunk %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
2052   Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(InKey.SoundWaveName)
2053   Объявляет — FBulkDataBatchRequest::FBatchBuilder Builder = FBulkDataBatchRequest::NewBatch(1);
2054   Объявляет — FIoBuffer Buffer(FIoBuffer::Wrap, CacheElement->ChunkData,CacheElement->ChunkDataSize);
2055   Вызывает Builder.Read(Chunk->BulkData, 0, CacheElement->ChunkDataSize, AsyncIOPriority | AIOP_FLAG_DONTCACHE, Buffer)
2056   Вызывает Builder.Issue(MoveTemp(AsyncFileCallBack), CacheElement->Read)
2057   Записывает в CacheElement->Priority значение AsyncIOPriority
```

<a id="sym-1318008"></a>

## FAudioChunkCache::KickOffAsyncLoad::__anona7c614680702

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1909 · function

```
FAudioChunkCache::KickOffAsyncLoad::__anona7c614680702(bool bRequestFailed)
```

Лямбда AST · строки 1909–1938

```
1908 Захват лямбды — [OnLoadCompleted, CallbackThread, CacheElement, InKey, ChunkDataSize]
1916 Вызывает ensure(CacheElement->Key == InKey)
1919 Если (!(CacheElement->Key == InKey))
1921   Записывает в CacheElement->Key значение InKey
1924 Записывает в CacheElement->ChunkDataSize значение ChunkDataSize
1925 Записывает в CacheElement->bIsLoaded значение true
1926 Если (bRequestFailed)
1928   Вызывает FMemory::Memzero(CacheElement->ChunkData, CacheElement->ChunkDataSize)
1929   Вызывает UE_LOGF(LogAudio, Warning, "FAudioChunkCache::KickOffAsyncLoad -> DDCTask.OnLoadComplete: Request Failed. ChunkIdx: %d; SoundWave: %ls", InKey.ChunkIndex, *InKey.SoundWaveName.ToString())
1932 Ветка препроцессора — #if DEBUG_STREAM_CACHE
1933   Записывает в CacheElement->DebugInfo.TimeLoadEndedCycles значение FPlatformTime::Cycles64()
1934   Записывает в CacheElement->DebugInfo.TimeToLoadMs значение FPlatformTime::ToMilliseconds64(CacheElement->DebugInfo.TimeLoadEndedCycles - CacheElement->DebugInfo.TimeLoadStartedCycles)
1936 Объявляет — EAudioChunkLoadResult ChunkLoadResult = bRequestFailed ? EAudioChunkLoadResult::Interrupted : EAudioChunkLoadResult::Completed;
1937 Вызывает ExecuteOnLoadCompleteCallback(ChunkLoadResult, OnLoadCompleted, CallbackThread)
```

<a id="sym-1318009"></a>

## FAudioChunkCache::KickOffAsyncLoad::__anona7c614680802

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1981 · function

```
FAudioChunkCache::KickOffAsyncLoad::__anona7c614680802(FBulkDataRequest::EStatus Status)
```

Лямбда AST · строки 1981–2009

```
1980 Захват лямбды — [this, OnLoadCompleted, CacheElement, InKey, ChunkDataSize, CallbackThread, AsyncIOPriority]
1982 Объявляет — const bool bWasCancelled = Status == FBulkDataRequest::EStatus::Cancelled;
1984 Объявляет — const bool bMatched = CacheElement->Key == InKey;
1985 Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - AsyncReadComplete index %d, ObjectKey=%ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), CacheElement->Key.ChunkIndex, *WriteToString<40>(CacheElement->Key.ObjectKey))
1986 Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Cancelled=%d, Size=%u, InKey %ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), bWasCancelled, ChunkDataSize, bMatched ? TEXT("matched") : TEXT("DID NOT MATCH!"))
1987 Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging() && !bMatched, LogAudioTiming, Verbose, "[%ls] - InKey %ls / %d / %ls", *WriteToString<128>(CacheElement->Key.SoundWaveName), *WriteToString<128>(InKey.SoundWaveName), InKey.ChunkIndex, *WriteToString<40>(InKey.ObjectKey))
1990 Записывает в CacheElement->Key значение InKey
1991 Записывает в CacheElement->ChunkDataSize значение ChunkDataSize
1992 Записывает в CacheElement->bIsLoaded значение Status == FBulkDataRequest::EStatus::Ok
1994 Если (bWasCancelled)
1996   Вызывает FMemory::Memzero(CacheElement->ChunkData, CacheElement->ChunkDataSize)
1997   Вызывает UE_LOGF(LogAudio, Warning, "FAudioChunkCache::KickOffAsyncLoad -> AsyncFileCallBack: Request Cancelled. ChunkIdx: %d; SoundWave: %ls", InKey.ChunkIndex, *InKey.SoundWaveName.ToString())
2000 Ветка препроцессора — #if DEBUG_STREAM_CACHE
2001   Записывает в CacheElement->DebugInfo.TimeLoadEndedCycles значение FPlatformTime::Cycles64()
2002   Записывает в CacheElement->DebugInfo.TimeToLoadMs значение FPlatformTime::ToMilliseconds64(CacheElement->DebugInfo.TimeLoadEndedCycles - CacheElement->DebugInfo.TimeLoadStartedCycles)
2004 Объявляет — const EAudioChunkLoadResult LoadResult = bWasCancelled ? EAudioChunkLoadResult::Interrupted : EAudioChunkLoadResult::Completed;
2005 Вызывает ExecuteOnLoadCompleteCallback(LoadResult, OnLoadCompleted, CallbackThread)
2007 Вызывает NumberOfLoadsInFlight.Decrement()
2008 Вызывает AddLoadCounters(AsyncIOPriority, -1)
```

<a id="sym-1318010"></a>

## FAudioChunkCache::GetAsyncPriorityForChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2063 · function

```
EAsyncIOPriorityAndFlags FAudioChunkCache::GetAsyncPriorityForChunk(const FChunkKey & InKey,bool bNeededForPlayback)
```

AST · строки 2063–2070

```
2065 Если (bNeededForPlayback)
2067   Возвращает ToIoPriority(PlaybackRequestPriorityCVar)
2069 Возвращает ToIoPriority(ReadRequestPriorityCVar)
```

<a id="sym-1318011"></a>

## FAudioChunkCache::ExecuteOnLoadCompleteCallback

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2072 · function

```
void FAudioChunkCache::ExecuteOnLoadCompleteCallback(EAudioChunkLoadResult Result,const TFunction<void (EAudioChunkLoadResult)> & OnLoadCompleted,const ENamedThreads::Type & CallbackThread)
```

AST · строки 2072–2086

```
2074 Если (CallbackThread == ENamedThreads::AnyThread)
2076   Вызывает OnLoadCompleted(Result)
2078 Иначе
2081   Вызывает AsyncTask(CallbackThread, [OnLoadCompleted, Result]() { OnLoadCompleted(Result); })
```

<a id="sym-1318012"></a>

## FAudioChunkCache::ExecuteOnLoadCompleteCallback::__anona7c614680902

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2082 · function

```
FAudioChunkCache::ExecuteOnLoadCompleteCallback::__anona7c614680902()
```

Лямбда AST · строки 2082–2084

```
2081 Захват лямбды — [OnLoadCompleted, Result]
2083 Вызывает OnLoadCompleted(Result)
```

<a id="sym-1318013"></a>

## FAudioChunkCache::DoesKeyContainValidChunkIndex

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2088 · function

```
bool FAudioChunkCache::DoesKeyContainValidChunkIndex(const FChunkKey & InKey,const FSoundWaveData & InSoundWaveData)
```

AST · строки 2088–2091

```
2090 Возвращает InKey.ChunkIndex < TNumericLimits<uint32>::Max() && ((int32)InKey.ChunkIndex) < InSoundWaveData.GetNumChunks()
```

<a id="sym-1318014"></a>

## FAudioChunkCache::GetCacheLookupIDForChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2093 · function

```
uint64 FAudioChunkCache::GetCacheLookupIDForChunk(const FChunkKey & InChunkKey) const
```

AST · строки 2093–2106

```
2095 Объявляет — FScopeLock Lock(&CacheMutationCriticalSection.Get());
2096 Объявляет — const uint64* ID = CacheLookupIdMap.Find(InChunkKey);
2098 Если (ID)
2100   Возвращает *ID
2102 Иначе
2104   Возвращает InvalidAudioStreamCacheLookupID
```

<a id="sym-1318015"></a>

## FAudioChunkCache::SetCacheLookupIDForChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2108 · function

```
void FAudioChunkCache::SetCacheLookupIDForChunk(const FChunkKey & InChunkKey,uint64 InCacheLookupID)
```

AST · строки 2108–2113

```
2110 Объявляет — FScopeLock Lock(&CacheMutationCriticalSection.Get());
2111 Объявляет — uint64& ID = CacheLookupIdMap.FindOrAdd(InChunkKey);
2112 Записывает в ID значение InCacheLookupID
```

<a id="sym-1318016"></a>

## FAudioChunkCache::HandleStarvation

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2116 · function

```
void FAudioChunkCache::HandleStarvation(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const uint32 ChunkIndex,const uint32 InBytesProduced,const uint32 InBytesExpected)
```

AST с фрагментами · строки 2116–2148

```
2119 Объявляет — const FChunkKey Key( InSoundWaveData , ChunkIndex #if WITH_EDITOR , (uint32)InSoundWaveData->GetCurrentChunkRevision() #endif );
2126 Если (FCacheElement* FoundElement = FindElementForKey(Key))
2128   Объявляет — const float PercentProduced = InBytesExpected > 0.f ? InBytesProduced / (float)InBytesExpected : 0.f;
2129   Объявляет — const float Starvometer = 1.f - PercentProduced;
2132   Объявляет — static constexpr EAsyncIOPriorityAndFlags StarvingPriority = AIOP_MAX;
2133   Если (FoundElement->Read.IsPending() && FoundElement->Priority != StarvingPriority)
2135     Ветка препроцессора — #if DEBUG_STREAM_CACHE
2136       Объявляет — const float TimeStartedSecs = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64()-FoundElement->DebugInfo.TimeLoadStartedCycles);
2137       Вызывает UE_CLOGF(FoundElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "FAudioChunkCache::HandleStarvation Wave:%ls, Chunk:%d, LoadRequested=-%.2f (secs), OldPriority=%ls, NewPriority=%ls, Starvometer=%2.f", *InSoundWaveData->GetFName().ToString(), ChunkIndex, TimeStartedSecs, LexToString(FoundElement->Priority), LexToString(StarvingPriority), Starvometer)
2141     Вызывает FoundElement->Read.UpdatePriority(AIOP_MAX)
2142     Записывает в FoundElement->Priority значение StarvingPriority
2145   Завершает вызов без значения
2147 Вызывает UE_LOG(LogAudioTiming, Verbose, TEXT("Decoder Starving waiting for Wave:%s, Chunk:%d (not in cache!)"), *InSoundWaveData->GetFName().ToString(), ChunkIndex)
```

<a id="sym-1318017"></a>

## FCachedAudioStreamingManager::RenderStatAudioStreaming

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2150 · function

```
int32 FCachedAudioStreamingManager::RenderStatAudioStreaming(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 2150–2171

```
2152 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Stream Caches:"), UEngine::GetSmallFont(), FLinearColor::White)
2153 Обновляет Y операцией += с 12
2155 Объявляет — int32 CacheIndex = 0;
2156 Объявляет — int32 Height = Y;
2157 Перебор — for (const FAudioChunkCache& Cache : CacheArray)
2159   Объявляет — FString CacheTitle = *FString::Printf(TEXT("Cache %d"), CacheIndex);
2160   Вызывает Canvas->DrawShadowedString(X, Y, *CacheTitle, UEngine::GetSmallFont(), FLinearColor::White)
2161   Обновляет Y операцией += с 12
2163   Объявляет — TPair<int, int> Size = Cache.DebugDisplay(World, Viewport, Canvas, X, Y, ViewLocation, ViewRotation);
2166   Обновляет X операцией += с Size.Key
2167   Записывает в Height значение FMath::Max(Height, Size.Value)
2170 Возвращает Y + Height
```

<a id="sym-1318018"></a>

## FCachedAudioStreamingManager::GenerateMemoryReport

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2173 · function

```
FString FCachedAudioStreamingManager::GenerateMemoryReport()
```

AST · строки 2173–2182

```
2175 Объявляет — FString OutputString;
2176 Перебор — for (FAudioChunkCache& Cache : CacheArray)
2178   Обновляет OutputString операцией += с Cache.DebugPrint()
2181 Возвращает OutputString
```

<a id="sym-1318019"></a>

## FCachedAudioStreamingManager::SetProfilingMode

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2184 · function

```
void FCachedAudioStreamingManager::SetProfilingMode(bool bEnabled)
```

AST · строки 2184–2200

```
2186 Если (bEnabled)
2188   Перебор — for (FAudioChunkCache& Cache : CacheArray)
2190     Вызывает Cache.BeginLoggingCacheMisses()
2193 Иначе
2195   Перебор — for (FAudioChunkCache& Cache : CacheArray)
2197     Вызывает Cache.StopLoggingCacheMisses()
```

<a id="sym-1318020"></a>

## FCachedAudioStreamingManager::TrimMemory

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2202 · function

```
uint64 FCachedAudioStreamingManager::TrimMemory(uint64 NumBytesToFree)
```

AST · строки 2202–2228

```
2204 Объявляет — uint64 NumBytesLeftToFree = NumBytesToFree;
2209 Перебор — for (FAudioChunkCache& Cache : CacheArray)
2211   Объявляет — const uint64 NumBytesFreed = Cache.TrimMemory(NumBytesLeftToFree, false);
2214   Обновляет NumBytesLeftToFree операцией -= с FMath::Min(NumBytesFreed, NumBytesLeftToFree)
2217   Если (NumBytesLeftToFree == 0)
2219     Выходит из ближайшего цикла или switch — break;
2223 Вызывает check(NumBytesLeftToFree <= NumBytesToFree)
2224 Объявляет — const uint64 TotalBytesFreed = NumBytesToFree - NumBytesLeftToFree;
2226 Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Call to IAudioStreamingManager::TrimMemory successfully freed %llu of the requested %llu bytes.", TotalBytesFreed, NumBytesToFree)
2227 Возвращает TotalBytesFreed
```

<a id="sym-1318021"></a>

## FAudioChunkCache::DebugDisplayLegacy

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2233 · function

```
TPair<int,int> FAudioChunkCache::DebugDisplayLegacy(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation) const
```

AST · строки 2233–2469

```
2235 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
2238 Объявляет — static constexpr float ColorMax = 256.0f;
2242 Объявляет — const FLinearColor RetainChunkColor(44.0f / ColorMax, 207.0f / ColorMax, 47 / ColorMax);
2245 Объявляет — const FLinearColor TotalMassRetainChunkColor(204 / ColorMax, 126 / ColorMax, 43 / ColorMax);
2248 Объявляет — const FLinearColor LoadedChunkColor(47 / ColorMax, 44 / ColorMax, 207 / ColorMax);
2251 Объявляет — const FLinearColor TrimmedChunkColor(204 / ColorMax, 46 / ColorMax, 43 / ColorMax);
2254 Объявляет — const FLinearColor StaleChunkColor(143 / ColorMax, 73 / ColorMax, 70 / ColorMax);
2257 Объявляет — const FLinearColor CurrentlyLoadingChunkColor = FLinearColor::Yellow;
2259 Объявляет — TArray<TPair<FCacheElement*, int32>> SortedCacheElements;
2261 Объявляет — int32 SortMethod = CDSM_RecentlyUsed;
2262 Ветка препроцессора — #if DEBUG_STREAM_CACHE
2263   Записывает в SortMethod значение DebugCacheDisplaySortMethod
2267 Объявляет — FCacheElement* CurrentElement = MostRecentElement;
2268 Цикл — for (int32 Index = 0; CurrentElement; Index++, CurrentElement = CurrentElement->LessRecentElement)
2270   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2271     Если (SortMethod == CDSM_LoadTime || SortMethod == CDSM_LoadStartTime)
2275       Если (CurrentElement->DebugInfo.bWasLoadedFromInlineChunk)
2277         Переходит к следующей итерации — continue;
2281   Вызывает SortedCacheElements.Add({CurrentElement, Index})
2286 Выбор ветви — switch (SortMethod)
2288   Ветка CDSM_RecentlyUsed
2288     Выходит из ближайшего цикла или switch — break;
2289   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2290     Ветка CDSM_LoadTime
2292       Вызывает Algo::SortBy(SortedCacheElements, [](TPair<FCacheElement*, int32> ElementPair) { return ElementPair.Key->DebugInfo.TimeToLoadMs; }, TGreater<float>() )
2293       Выходит из ближайшего цикла или switch — break;
2295     Ветка CDSM_AccessCount
2297       Вызывает Algo::SortBy(SortedCacheElements, [](TPair<FCacheElement*, int32> ElementPair) { return ElementPair.Key->DebugInfo.NumTimesTouched; }, TGreater<int32>() )
2298       Выходит из ближайшего цикла или switch — break;
2300     Ветка CDSM_RetainingHandleCount
2302       Вызывает Algo::SortBy(SortedCacheElements, [](TPair<FCacheElement*, int32> ElementPair) { return ElementPair.Key->NumConsumers.GetValue(); }, TGreater<int32>() )
2303       Выходит из ближайшего цикла или switch — break;
2305     Ветка CDSM_LoadStartTime
2307       Вызывает Algo::SortBy(SortedCacheElements, [](TPair<FCacheElement*, int32> ElementPair) { return ElementPair.Key->DebugInfo.TimeLoadStartedCycles; }, TGreater<uint64>() )
2308       Выходит из ближайшего цикла или switch — break;
2311 Операция — ;
2314 Если (SortedCacheElements.Num() > DebugMaxElementsDisplayCVar)
2316   Вызывает SortedCacheElements.SetNum(DebugMaxElementsDisplayCVar)
2319 Объявляет — const int32 InitialX = X;
2320 Объявляет — const int32 InitialY = Y;
2322 Объявляет — FString NumElementsDetail = *FString::Printf(TEXT("Number of chunks loaded: %d of %d"), ChunksInUse, CachePool.Num());
2324 Объявляет — const int32 NumCacheOverflows = CacheOverflowCount.GetValue();
2325 Объявляет — FString CacheOverflowsDetail = *FString::Printf(TEXT("The cache has blown %d times)"), NumCacheOverflows);
2328 Объявляет — int32 CacheTitleOffsetX = 0;
2329 Объявляет — int32 CacheTitleOffsetY = 0;
2330 Вызывает UEngine::GetSmallFont()->GetStringHeightAndWidth(TEXT("Cache XX "), CacheTitleOffsetY, CacheTitleOffsetX)
2334 Объявляет — float ColorLerpAmount = 0.0f;
2335 Объявляет — const float ColorLerpStep = 0.04f;
2336 Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
2338 Объявляет — Audio::FTabularRenderHelper Helper;
2339 Вызывает Helper.AddCol(TEXT("Name"), 64)
2340 Вызывает Helper.AddCol(TEXT("Chunk"), 10)
2341 Вызывает Helper.AddCol(TEXT("Size(kb)"), 10)
2342 Вызывает Helper.AddCol(TEXT("Loadtime(ms)"),20)
2343 Вызывает Helper.AddCol(TEXT("Loaded at(sec)"),20)
2344 Вызывает Helper.AddCol(TEXT("Load-Behavior"), 20)
2345 Вызывает Helper.AddCol(TEXT("Format"), 8)
2346 Вызывает Helper.AddCol(TEXT("Refs"), 6)
2347 Вызывает Helper.AddCol(TEXT("Reqs"), 6)
2348 Вызывает Helper.AddCol(TEXT("Offset(secs)"), 20)
2349 Вызывает Helper.AddCol(TEXT("Inlined"),10)
2350 Вызывает Helper.AddCol(TEXT("Wasinline"),10)
2351 Вызывает Helper.AddCol(TEXT("Cachemiss"),10)
2352 Вызывает Helper.AddCol(TEXT("Stale"), 10)
2353 Вызывает Helper.AddCol(TEXT("Destroyed"),10)
2356 Перебор — for (TPair<FCacheElement*, int32>& ElementPair : SortedCacheElements)
2358   Объявляет — FCacheElement* CurrentElement = ElementPair.Key;
2359   Объявляет — int32 IndexInLRUList = ElementPair.Value;
2361   Объявляет — int32 NumTotalChunks = -1;
2362   Объявляет — int32 NumTimesTouched = -1;
2363   Объявляет — float TimeToLoad = -1.0;
2364   Объявляет — ESoundWaveLoadingBehavior LoadingBehavior = ESoundWaveLoadingBehavior::Uninitialized;
2365   Объявляет — bool bLoadingBehaviorExternallyOverriden = false;
2366   Объявляет — bool bWasCacheMiss = false;
2367   Объявляет — bool bIsStaleChunk = false;
2368   Объявляет — bool bWasLoadedInlined = false;
2369   Объявляет — bool bWasInlinedButUnloaded = false;
2370   Объявляет — bool bWaveDestroyed = false;
2371   Объявляет — float OffsetInSecs = 0;
2372   Объявляет — FName Format;
2373   Объявляет — double LoadedAt = 0;
2375   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2376     Записывает в NumTotalChunks значение CurrentElement->DebugInfo.NumTotalChunks
2377     Записывает в NumTimesTouched значение CurrentElement->DebugInfo.NumTimesTouched
2378     Записывает в TimeToLoad значение CurrentElement->DebugInfo.TimeToLoadMs
2379     Записывает в LoadingBehavior значение CurrentElement->DebugInfo.LoadingBehavior
2380     Записывает в bLoadingBehaviorExternallyOverriden значение CurrentElement->DebugInfo.bLoadingBehaviorExternallyOverriden
2381     Записывает в bWasCacheMiss значение CurrentElement->DebugInfo.bWasCacheMiss
2382     Записывает в bWasLoadedInlined значение CurrentElement->DebugInfo.bWasLoadedFromInlineChunk
2383     Записывает в bWasInlinedButUnloaded значение CurrentElement->DebugInfo.bWasInlinedButUnloaded
2384     Записывает в bWaveDestroyed значение CurrentElement->DebugInfo.bWaveDestroyed
2385     Записывает в OffsetInSecs значение CurrentElement->DebugInfo.OffsetInSeconds
2386     Записывает в Format значение CurrentElement->DebugInfo.Format
2387     Записывает в TimeToLoad значение CurrentElement->DebugInfo.TimeToLoadMs
2388     Записывает в LoadedAt значение -FPlatformTime::ToSeconds64(CurrentTime - CurrentElement->DebugInfo.TimeLoadStartedCycles)
2392     Если (SortMethod == CDSM_LoadStartTime)
2394       Записывает в CurrentTime значение CurrentElement->DebugInfo.TimeLoadStartedCycles
2398   Ветка препроцессора — #if WITH_EDITOR
2400     Записывает в bIsStaleChunk значение CurrentElement->IsChunkStale()
2403   Объявляет — const bool bWasTrimmed = CurrentElement->ChunkDataSize == 0;
2407   Записывает в ColorLerpAmount значение FMath::Min(ColorLerpAmount + ColorLerpStep, 1.0f)
2408   Объявляет — FLinearColor TextColor;
2410   Если (bIsStaleChunk)
2412     Записывает в TextColor значение FLinearColor::LerpUsingHSV(StaleChunkColor, FLinearColor::Gray, ColorLerpAmount)
2414   Иначе
2416     Записывает в TextColor значение FLinearColor::LerpUsingHSV(LoadedChunkColor, FLinearColor::Gray, ColorLerpAmount)
2420   Если (CurrentElement->IsLoadInProgress())
2422     Записывает в TextColor значение FLinearColor::Yellow
2424   Иначе
2424     Если (CurrentElement->IsInUse())
2427       Объявляет — static const float MaxNumHandles = 12.0f;
2429       Записывает в ColorLerpAmount значение FMath::Min(CurrentElement->NumConsumers.GetValue() / MaxNumHandles, 1.0f)
2430       Записывает в TextColor значение FLinearColor::LerpUsingHSV(RetainChunkColor, TotalMassRetainChunkColor, ColorLerpAmount)
2432     Иначе
2432       Если (bWasTrimmed)
2434         Записывает в TextColor значение TrimmedChunkColor
2436   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2437     Если (CurrentElement->bWantsExtraLogging)
2439       Записывает в TextColor значение FLinearColor(1.0f, 0, 1.0f, 1.0f)
2443   Объявляет — const float T = FMath::GetMappedRangeValueClamped( FVector2D(0.f, 100.f), {0.f,1.f}, TimeToLoad);
2444   Объявляет — FLinearColor LoadColor = FLinearColor::LerpUsingHSV(FColor::Green, FColor::Red, T);
2446   Объявляет — using namespace Audio;
2447   Вызывает Helper.AddRow({ {CurrentElement->Key.SoundWaveName.ToString(), TextColor}, // name {FString::Printf(TEXT("%d/%d"), CurrentElement->Key.ChunkIndex, NumTotalChunks), TextColor}, // chunk/count {FString::Printf(TEXT("%u"), CurrentElement->ChunkDataSize >> 10),TextColor}, // size (kb) {FString::Printf(TEXT("%.2f"), TimeToLoad), LoadColor}, // load time (ms) {FString::Printf(TEXT("%.2f"), LoadedAt), LoadColor}, {ShortEnumString(EnumToString(LoadingBehavior)), TextColor }, // load behavior {Format.ToString(), TextColor }, // format {FString::Printf(TEXT("%d"), CurrentElement->NumConsumers.GetValue()), TextColor}, // hard refs {FString::Printf(TEXT("%d"), NumTimesTouched), TextColor}, // requests {FString::Printf(TEXT("%.2f"), OffsetInSecs), TextColor}, // offset(secs) {LexToString(bWasLoadedInlined), TextColor}, // inlined? {LexToString(bWasCacheMiss), TextColor}, // cache miss? {LexToString(bWasInlinedButUnloaded), TextColor}, // inlinedButUnloaded? {LexToString(bIsStaleChunk), TextColor}, // stale? {LexToString(bWaveDestroyed), TextColor}, // destroyed? })
2466 Вызывает Helper.Draw(Canvas,X,Y)
2468 Возвращает TPair<int, int>(X - InitialX, Y - InitialY)
```

<a id="sym-1318022"></a>

## FAudioChunkCache::DebugDisplayLegacy::__anona7c614680a02

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2292 · function

```
FAudioChunkCache::DebugDisplayLegacy::__anona7c614680a02(TPair<FCacheElement*, int32> ElementPair)
```

Лямбда AST · строки 2292–2292

```
2292 Захват лямбды — []
2292 Возвращает ElementPair.Key->DebugInfo.TimeToLoadMs
```

<a id="sym-1318023"></a>

## FAudioChunkCache::DebugDisplayLegacy::__anona7c614680b02

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2297 · function

```
FAudioChunkCache::DebugDisplayLegacy::__anona7c614680b02(TPair<FCacheElement*, int32> ElementPair)
```

Лямбда AST · строки 2297–2297

```
2297 Захват лямбды — []
2297 Возвращает ElementPair.Key->DebugInfo.NumTimesTouched
```

<a id="sym-1318024"></a>

## FAudioChunkCache::DebugDisplayLegacy::__anona7c614680c02

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2302 · function

```
FAudioChunkCache::DebugDisplayLegacy::__anona7c614680c02(TPair<FCacheElement*, int32> ElementPair)
```

Лямбда AST · строки 2302–2302

```
2302 Захват лямбды — []
2302 Возвращает ElementPair.Key->NumConsumers.GetValue()
```

<a id="sym-1318025"></a>

## FAudioChunkCache::DebugDisplayLegacy::__anona7c614680d02

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2307 · function

```
FAudioChunkCache::DebugDisplayLegacy::__anona7c614680d02(TPair<FCacheElement*, int32> ElementPair)
```

Лямбда AST · строки 2307–2307

```
2307 Захват лямбды — []
2307 Возвращает ElementPair.Key->DebugInfo.TimeLoadStartedCycles
```

<a id="sym-1318026"></a>

## FAudioChunkCache::DebugPrint

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2471 · function

```
FString FAudioChunkCache::DebugPrint()
```

AST с фрагментами · строки 2471–2599

```
2473 Объявляет — FScopeLock ScopeLock(const_cast<FCriticalSection*>(&CacheMutationCriticalSection.Get()));
2475 Объявляет — FString OutputString;
2477 Объявляет — FString NumElementsDetail = *FString::Printf(TEXT("Number of chunks loaded: %d of %d"), ChunksInUse, CachePool.Num());
2478 Объявляет — FString NumCacheOverflows = *FString::Printf(TEXT("The cache has blown %d times"), CacheOverflowCount.GetValue());
2480 Обновляет OutputString операцией += с NumElementsDetail + TEXT("\n")
2481 Обновляет OutputString операцией += с NumCacheOverflows + TEXT("\n")
2484 Объявляет — FCacheElement* CurrentElement = MostRecentElement;
2485 Объявляет — uint32 NumBytesCounter = 0;
2487 Объявляет — uint32 NumBytesRetained = 0;
2489 Цикл с условием — while (CurrentElement != nullptr)
2492   Обновляет NumBytesCounter операцией += с CurrentElement->ChunkDataSize
2494   Если (CurrentElement->IsInUse())
2496     Обновляет NumBytesRetained операцией += с CurrentElement->ChunkDataSize
2499   Записывает в CurrentElement значение CurrentElement->LessRecentElement
2503 Обновляет NumBytesCounter операцией += с *ForceInlineMemoryCounterBytes
2506 Обновляет NumBytesCounter операцией += с *FeatureMemoryCounterBytes
2509 Объявляет — const double NumMegabytesInUse = (double)NumBytesCounter / (1024 * 1024);
2510 Объявляет — const double NumMegabytesForceInline = (double)*ForceInlineMemoryCounterBytes / (1024 * 1024);
2511 Объявляет — const double NumMegabytesExternalFeatures = (double)*FeatureMemoryCounterBytes / (1024 * 1024);
2512 Объявляет — const double NumMegabytesRetained = (double)NumBytesRetained / (1024 * 1024);
2514 Объявляет — const double MaxCacheSizeMB = ((double)MemoryLimitBytes) / (1024 * 1024);
2515 Объявляет — const double PercentageOfCacheRetained = NumMegabytesRetained / MaxCacheSizeMB;
2516 Объявляет — const double PercentageOfCacheForceInlined = NumMegabytesForceInline / MaxCacheSizeMB;
2517 Объявляет — const double PercentageOfCacheExternalFeatures = NumMegabytesExternalFeatures / MaxCacheSizeMB;
2519 Объявляет — FString CacheMemoryHeader = *FString::Printf(TEXT("External Features:\t, Force Inline:\t, Retaining:\t, Loaded:\t, Max Potential Usage:\t, \n"));
2520 Объявляет — FString CacheMemoryUsage = *FString::Printf(TEXT("%.4f Megabytes (%.3f%% of total capacity)\t %.4f Megabytes (%.3f%% of total capacity)\t %.4f Megabytes (%.3f%% of total capacity)\t,  %.4f Megabytes (%" UINT64_FMT " bytes)\t, %.4f Megabytes\t, \n"), NumMegabytesExternalFeatures, PercentageOfCacheExternalFeatures, NumMegabytesForceInline, PercentageOfCacheForceInlined, NumMegabytesRetained, PercentageOfCacheRetained, NumMegabytesInUse, MemoryCounterBytes->Load(), MaxCacheSizeMB);
2522 Обновляет OutputString операцией += с CacheMemoryHeader + CacheMemoryUsage + TEXT("\n")
2525 Записывает в CurrentElement значение MostRecentElement
2526 Объявляет — int32 Index = 0;
2528 Обновляет OutputString операцией += с TEXT("Index:\t, Size (KB):\t, Chunk:\t, Request Count:\t, Average Index:\t, Number of Handles Retaining Chunk:\t, Chunk Load Time:\t, Name: \t, LoadingBehavior: \t, Notes:\t, \n")
2531 Цикл с условием — while (CurrentElement != nullptr)
2533   Объявляет — int32 NumTotalChunks = -1;
2534   Объявляет — int32 NumTimesTouched = -1;
2535   Объявляет — double TimeToLoad = -1.0;
2536   Объявляет — float AveragePlaceInCache = -1.0f;
2537   Объявляет — ESoundWaveLoadingBehavior LoadingBehavior = ESoundWaveLoadingBehavior::Uninitialized;
2538   Объявляет — bool bLoadingBehaviorExternallyOverriden = false;
2539   Объявляет — bool bWasCacheMiss = false;
2540   Объявляет — bool bIsStaleChunk = false;
2541   Объявляет — bool bWasLoadedInlined = false;
2542   Объявляет — bool bWasInlinedButUnloaded = false;
2543   Объявляет — bool bWaveDestroyed = false;
2545   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2546     Записывает в NumTotalChunks значение CurrentElement->DebugInfo.NumTotalChunks
2547     Записывает в NumTimesTouched значение CurrentElement->DebugInfo.NumTimesTouched
2548     Записывает в TimeToLoad значение CurrentElement->DebugInfo.TimeToLoadMs
2549     Записывает в AveragePlaceInCache значение CurrentElement->DebugInfo.AverageLocationInCacheWhenNeeded
2550     Записывает в LoadingBehavior значение CurrentElement->DebugInfo.LoadingBehavior
2551     Записывает в bLoadingBehaviorExternallyOverriden значение CurrentElement->DebugInfo.bLoadingBehaviorExternallyOverriden
2552     Записывает в bWasCacheMiss значение CurrentElement->DebugInfo.bWasCacheMiss
2553     Записывает в bWasLoadedInlined значение CurrentElement->DebugInfo.bWasLoadedFromInlineChunk
2554     Записывает в bWasInlinedButUnloaded значение CurrentElement->DebugInfo.bWasInlinedButUnloaded
2555     Записывает в bWaveDestroyed значение CurrentElement->DebugInfo.bWaveDestroyed
2558   Ветка препроцессора — #if WITH_EDITOR
2560     Записывает в bIsStaleChunk значение CurrentElement->IsChunkStale()
2563   Объявляет — const bool bWasTrimmed = CurrentElement->ChunkDataSize == 0;
2565   Объявляет — using namespace Audio;
2566   Объявляет — FString ElementInfo = *FString::Printf(TEXT("%4i.\t, %6.2f\t, %d of %d\t, %d\t, %6.2f\t, %d\t,  %6.4f\t, %s\t, %s%s, %s %s %s %s %s"), Index, CurrentElement->ChunkDataSize / 1024.0f, CurrentElement->Key.ChunkIndex, NumTotalChunks, NumTimesTouched, AveragePlaceInCache, CurrentElement->NumConsumers.GetValue(), TimeToLoad, bWasTrimmed ? TEXT("TRIMMED CHUNK") : *CurrentElement->Key.SoundWaveName.ToString(), ShortEnumString(EnumToString(LoadingBehavior)), bLoadingBehaviorExternallyOverriden ? TEXT("*") : TEXT(""), bWasCacheMiss ? TEXT("(Cache Miss!)") : TEXT(""), bIsStaleChunk ? TEXT("(Stale Chunk)") : TEXT(""), CurrentElement->IsLoadInProgress() ? TEXT("(Loading In Progress)") : TEXT(""), bWasInlinedButUnloaded ? TEXT("(Dumped!)") : bWasLoadedInlined ? TEXT("(Inlined)") : TEXT("(Disk)"), bWaveDestroyed ? TEXT("(GCd!)") : TEXT("(Alive)") );
2586   Если (!bWasTrimmed)
2588     Обновляет OutputString операцией += с ElementInfo + TEXT("\n")
2591   Записывает в CurrentElement значение CurrentElement->LessRecentElement
2592   Операция — Index++
2595 Обновляет OutputString операцией += с TEXT("Cache Miss Log:\n")
2596 Обновляет OutputString операцией += с FlushCacheMissLog()
2598 Возвращает OutputString
```

<a id="sym-1318027"></a>

## FAudioChunkCache::DebugDisplay

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 2624 · function

```
TPair<int,int> FAudioChunkCache::DebugDisplay(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation) const
```

AST с фрагментами · строки 2624–2998

```
2626 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
2629 Объявляет — const int32 InitialX = X;
2630 Объявляет — const int32 InitialY = Y;
2632 Объявляет — FString NumElementsDetail = *FString::Printf(TEXT("Number of chunks loaded: %d of %d"), ChunksInUse, CachePool.Num());
2634 Объявляет — const int32 NumCacheOverflows = CacheOverflowCount.GetValue();
2635 Объявляет — FString CacheOverflowsDetail = *FString::Printf(TEXT("The cache has blown %d times)"), NumCacheOverflows);
2638 Объявляет — int32 CacheTitleOffsetX = 0;
2639 Объявляет — int32 CacheTitleOffsetY = 0;
2640 Вызывает UEngine::GetSmallFont()->GetStringHeightAndWidth(TEXT("Cache XX "), CacheTitleOffsetY, CacheTitleOffsetX)
2642 Вызывает Canvas->DrawShadowedString(X + CacheTitleOffsetX, Y - 12, *NumElementsDetail, UEngine::GetSmallFont(), FLinearColor::Green)
2643 Обновляет Y операцией += с 10
2645 Вызывает Canvas->DrawShadowedString(X + CacheTitleOffsetX, Y - 12, *CacheOverflowsDetail, UEngine::GetSmallFont(), NumCacheOverflows != 0 ? FLinearColor::Red : FLinearColor::Green)
2646 Обновляет Y операцией += с 10
2649 Объявляет — uint32 NumBytesCounter = 0;
2651 Объявляет — int32 NumRetainedAndPlaying = 0;
2652 Объявляет — int32 NumRetained = 0;
2653 Объявляет — int32 NumPrimedAndPlaying = 0;
2654 Объявляет — int32 NumPrimed = 0;
2655 Объявляет — int32 NumRetainedAndPlayingCacheMiss = 0;
2656 Объявляет — int32 NumRetainedCacheMiss = 0;
2657 Объявляет — int32 NumPrimedAndPlayingCacheMiss = 0;
2658 Объявляет — int32 NumPrimedCacheMiss = 0;
2659 Объявляет — int32 NumLODAndPlaying = 0;
2660 Объявляет — int32 NumLOD = 0;
2661 Объявляет — int32 NumTrimmed = 0;
2662 Объявляет — int32 NumLoadInProgress = 0;
2663 Объявляет — int32 NumOther = 0;
2665 Цикл — for (int i = 0; i < ChunksInUse; ++i)
2667   Объявляет — const FAudioChunkCache::FCacheElement* CurrentElement = &CachePool[i];
2669   Обновляет NumBytesCounter операцией += с CurrentElement->ChunkDataSize
2671   Объявляет — ESoundWaveLoadingBehavior LoadingBehavior = ESoundWaveLoadingBehavior::Uninitialized;
2672   Объявляет — bool bWasCacheMiss = false;
2674   Объявляет — bool bIsPlaying = false;
2675   Объявляет — const bool bWasTrimmed = CurrentElement->ChunkDataSize == 0;
2677   Ветка препроцессора — #if DEBUG_STREAM_CACHE
2678     Записывает в bWasCacheMiss значение CurrentElement->DebugInfo.bWasCacheMiss
2679     Записывает в LoadingBehavior значение CurrentElement->DebugInfo.LoadingBehavior
2680     Записывает в bIsPlaying значение CurrentElement->IsBeingPlayed()
2682   Если (bWasTrimmed)
2684     Операция — ++NumTrimmed
2686   Иначе
2686     Если (CurrentElement->IsLoadInProgress())
2688       Операция — ++NumLoadInProgress
2690     Иначе
2692       Выбор ветви — switch (LoadingBehavior)
2694         Ветка ESoundWaveLoadingBehavior::RetainOnLoad
2695           Если (bIsPlaying && bWasCacheMiss)
2697             Операция — ++NumRetainedAndPlayingCacheMiss
2699           Иначе
2699             Если (bIsPlaying && !bWasCacheMiss)
2701               Операция — ++NumRetainedAndPlaying
2703             Иначе
2703               Если (!bIsPlaying && bWasCacheMiss)
2705                 Операция — ++NumRetainedCacheMiss
2707               Иначе
2707                 Если (!bIsPlaying && !bWasCacheMiss)
2709                   Операция — ++NumRetained
2711           Выходит из ближайшего цикла или switch — break;
2712         Ветка ESoundWaveLoadingBehavior::PrimeOnLoad
2713           Если (bIsPlaying && bWasCacheMiss)
2715             Операция — ++NumPrimedAndPlayingCacheMiss
2717           Иначе
2717             Если (bIsPlaying && !bWasCacheMiss)
2719               Операция — ++NumPrimedAndPlaying
2721             Иначе
2721               Если (!bIsPlaying && bWasCacheMiss)
2723                 Операция — ++NumPrimedCacheMiss
2725               Иначе
2725                 Если (!bIsPlaying && !bWasCacheMiss)
2727                   Операция — ++NumPrimed
2729           Выходит из ближайшего цикла или switch — break;
2730         Ветка ESoundWaveLoadingBehavior::LoadOnDemand
2731           Если (bIsPlaying)
2733             Операция — ++NumLODAndPlaying
2735           Иначе
2737             Операция — ++NumLOD
2739           Выходит из ближайшего цикла или switch — break;
2740         Ветка default
2741           Операция — ++NumOther
2742           Выходит из ближайшего цикла или switch — break;
2747 Объявляет — uint64 ForceInlineBytes = ForceInlineMemoryCounterBytes->Load();
2748 Объявляет — uint64 ExternalFeaturesBytes = FeatureMemoryCounterBytes->Load();
2749 Обновляет NumBytesCounter операцией += с ForceInlineBytes
2750 Обновляет NumBytesCounter операцией += с ExternalFeaturesBytes
2752 Объявляет — const double NumMegabytesInUse = (double)NumBytesCounter / (1024 * 1024);
2753 Объявляет — const double MaxCacheSizeMB = ((double)MemoryLimitBytes) / (1024 * 1024);
2756 Объявляет — const double NumMegabytesForceInline = (double)ForceInlineBytes / (1024 * 1024);
2757 Объявляет — const float PercentageForceInline = NumBytesCounter > 0 ? (double)ForceInlineBytes / NumBytesCounter : 0;
2759 Объявляет — const double NumMegabytesExternalFeatures = (double)ExternalFeaturesBytes / (1024 * 1024);
2760 Объявляет — const float PercentageExternalFeatures = NumBytesCounter > 0 ? (double)ExternalFeaturesBytes / NumBytesCounter : 0;
2762 Объявляет — FString CacheMemoryUsage = *FString::Printf(TEXT("Using: %.4f Megabytes (%" UINT64_FMT " bytes). Max Potential Usage: %.4f Megabytes."), NumMegabytesInUse, GetCurrentMemoryUsageBytes(), MaxCacheSizeMB);
2766 Вызывает Canvas->DrawShadowedString(X, Y, *CacheMemoryUsage, UEngine::GetMediumFont(), FLinearColor::White)
2767 Обновляет Y операцией += с 24
2770 Объявляет — float NumChunks = NumRetainedAndPlaying + NumRetained + NumPrimedAndPlaying + NumPrimed + NumRetainedAndPlayingCacheMiss + NumRetainedCacheMiss + NumPrimedAndPlayingCacheMiss + NumPrimedCacheMiss + NumLODAndPlaying + NumLOD + NumTrimmed + NumLoadInProgress + NumOther;
2784 Объявляет — float PercentageExtra = PercentageForceInline + PercentageExternalFeatures;
2785 Если (FMath::IsNearlyEqual(PercentageExtra, 1.0))
2789   Записывает в NumChunks значение UE_BIG_NUMBER
2791 Иначе
2791   Если (PercentageExtra > 0.0)
2794     Объявляет — int32 NumExtra = NumChunks * (PercentageExtra / (1 - PercentageExtra));
2807     Обновляет NumChunks операцией += с NumExtra
2810 Если (NumChunks == 0)
2812   Записывает в NumChunks значение 1.f
2816 Объявляет — const int32 BarWidth = 0.5f * (Canvas->GetParentCanvasSize().X - 2 * X);
2817 Объявляет — const int32 BarHeight = 20;
2818 Объявляет — const int32 BarPad = BarHeight / 7;
2820 Объявляет — const float PercentageRetainedAndPlaying = (NumRetainedAndPlaying / NumChunks);
2821 Объявляет — const float PercentageRetained = (NumRetained / NumChunks);
2822 Объявляет — const float PercentagePrimedAndPlaying = (NumPrimedAndPlaying / NumChunks);
2823 Объявляет — const float PercentagePrimed = (NumPrimed / NumChunks);
2824 Объявляет — const float PercentageRetainedAndPlayingCacheMiss = (NumRetainedAndPlayingCacheMiss / NumChunks);
2825 Объявляет — const float PercentageRetainedCacheMiss = (NumRetainedCacheMiss / NumChunks);
2826 Объявляет — const float PercentagePrimedAndPlayingCacheMiss = (NumPrimedAndPlayingCacheMiss / NumChunks);
2827 Объявляет — const float PercentagePrimedCacheMiss = (NumPrimedCacheMiss / NumChunks);
2828 Объявляет — const float PercentageLODAndPlaying = (NumLODAndPlaying / NumChunks);
2829 Объявляет — const float PercentageLOD = (NumLOD / NumChunks);
2830 Объявляет — const float PercentageTrimmed = (NumTrimmed / NumChunks);
2831 Объявляет — const float PercentageLoadInProgress = (NumLoadInProgress / NumChunks);
2832 Объявляет — const float PercentageOther = (NumOther / NumChunks);
2834 Объявляет — const int32 BarWidthRetainedAndPlaying = PercentageRetainedAndPlaying * BarWidth;
2835 Объявляет — const int32 BarWidthRetained = PercentageRetained * BarWidth;
2836 Объявляет — const int32 BarWidthPrimedAndPlaying = PercentagePrimedAndPlaying * BarWidth;
2837 Объявляет — const int32 BarWidthPrimed = PercentagePrimed * BarWidth;
2838 Объявляет — const int32 BarWidthRetainedAndPlayingCacheMiss = PercentageRetainedAndPlayingCacheMiss * BarWidth;
2839 Объявляет — const int32 BarWidthRetainedCacheMiss = PercentageRetainedCacheMiss * BarWidth;
2840 Объявляет — const int32 BarWidthPrimedAndPlayingCacheMiss = PercentagePrimedAndPlayingCacheMiss * BarWidth;
2841 Объявляет — const int32 BarWidthPrimedCacheMiss = PercentagePrimedCacheMiss * BarWidth;
2842 Объявляет — const int32 BarWidthLODAndPlaying = PercentageLODAndPlaying * BarWidth;
2843 Объявляет — const int32 BarWidthLOD = PercentageLOD * BarWidth;
2844 Объявляет — const int32 BarWidthTrimmed = PercentageTrimmed * BarWidth;
2845 Объявляет — const int32 BarWidthLoadInProgress = PercentageLoadInProgress * BarWidth;
2846 Объявляет — const int32 BarWidthOther = PercentageOther * BarWidth;
2847 Объявляет — const int32 BarWidthForceInline = PercentageForceInline * BarWidth;
2848 Объявляет — const int32 BarWidthExternalFeatures = PercentageExternalFeatures * BarWidth;
2852 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Cache Composition:"), UEngine::GetSmallFont(), FLinearColor::White)
2853 Обновляет Y операцией += с 15
2855 Объявляет — FString TempString = *FString::Printf(TEXT("Retained: %.2f %%"), 100.f * (PercentageRetained + PercentageRetainedAndPlaying));
2856 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorRetainedAndPlaying)
2857 Обновляет Y операцией += с 15
2859 Записывает в TempString значение *FString::Printf(TEXT("Primed: %.2f %%"), 100.f * (PercentagePrimed + PercentagePrimedAndPlaying))
2860 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorPrimedAndPlaying)
2861 Обновляет Y операцией += с 15
2863 Записывает в TempString значение *FString::Printf(TEXT("Load On Demand: %.2f %%"), 100.f * (PercentageLOD + PercentageLODAndPlaying))
2864 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorLODAndPlaying)
2865 Обновляет Y операцией += с 15
2867 Записывает в TempString значение *FString::Printf(TEXT("Trimmed: %.2f %%"), 100.f * PercentageTrimmed)
2868 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorTrimmed)
2869 Обновляет Y операцией += с 15
2871 Записывает в TempString значение *FString::Printf(TEXT("Load In Progress: %.2f %%"), 100.f * PercentageLoadInProgress)
2872 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorLoadInProgress)
2873 Обновляет Y операцией += с 15
2875 Записывает в TempString значение *FString::Printf(TEXT("Force Inline: %.2f %% (%.2f MB)"), 100.f * PercentageForceInline, NumMegabytesForceInline)
2876 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorForceInline)
2877 Обновляет Y операцией += с 15
2879 Записывает в TempString значение *FString::Printf(TEXT("External Features: %.2f %% (%.2f MB)"), 100.f * PercentageExternalFeatures, NumMegabytesExternalFeatures)
2880 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorExternalFeatures)
2881 Обновляет Y операцией += с 25
2883 Записывает в TempString значение *FString::Printf(TEXT("Other: %.2f %%"), 100.f * PercentageOther)
2884 Вызывает Canvas->DrawShadowedString(X, Y, *TempString, UEngine::GetSmallFont(), ColorOther)
2885 Обновляет Y операцией += с 24
2887 Объявляет — int32 CurrHorzOffset = X;
2888 Объявляет — int32 CurrVertOffset = Y;
2891 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidth + 2 * BarPad, BarHeight + 4 * BarPad, 0, 0, 0, 0, FLinearColor::Black)
2892 Обновляет CurrHorzOffset операцией += с BarPad
2893 Обновляет CurrVertOffset операцией += с BarPad
2897 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthRetainedAndPlayingCacheMiss, BarHeight + 2 * BarPad, 0, 0, 0, 0, ColorCacheMiss)
2898 Обновляет CurrHorzOffset операцией += с (BarWidthRetainedAndPlayingCacheMiss + BarWidthRetainedAndPlaying)
2901 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthRetainedCacheMiss, BarHeight + 2 * BarPad, 0, 0, 0, 0, ColorCacheMiss)
2902 Обновляет CurrHorzOffset операцией += с (BarWidthRetainedCacheMiss + BarWidthRetained)
2905 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthPrimedAndPlayingCacheMiss, BarHeight + 2 * BarPad, 0, 0, 0, 0, ColorCacheMiss)
2906 Обновляет CurrHorzOffset операцией += с (BarWidthPrimedAndPlayingCacheMiss + BarWidthPrimedAndPlaying)
2909 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthPrimedCacheMiss, BarHeight + 2 * BarPad, 0, 0, 0, 0, ColorCacheMiss)
2910 Записывает в CurrHorzOffset значение X + BarPad
2911 Обновляет CurrVertOffset операцией += с BarPad
2915 Объявляет — const int32 TotalRetainedAndPlaying = BarWidthRetainedAndPlaying + BarWidthRetainedAndPlayingCacheMiss;
2916 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, TotalRetainedAndPlaying, BarHeight, 0, 0, 0, 0, ColorRetainedAndPlaying)
2917 Обновляет CurrHorzOffset операцией += с TotalRetainedAndPlaying
2920 Объявляет — const int32 TotalRetained = BarWidthRetained + BarWidthRetainedCacheMiss;
2921 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, TotalRetained, BarHeight, 0, 0, 0, 0, ColorRetained)
2922 Обновляет CurrHorzOffset операцией += с TotalRetained
2925 Объявляет — const int32 TotalPrimedAndPlaying = BarWidthPrimedAndPlaying + BarWidthPrimedAndPlayingCacheMiss;
2926 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, TotalPrimedAndPlaying, BarHeight, 0, 0, 0, 0, ColorPrimedAndPlaying)
2927 Обновляет CurrHorzOffset операцией += с TotalPrimedAndPlaying
2930 Объявляет — const int32 TotalPrimed = BarWidthPrimed + BarWidthPrimedCacheMiss;
2931 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, TotalPrimed, BarHeight, 0, 0, 0, 0, ColorPrimed)
2932 Обновляет CurrHorzOffset операцией += с TotalPrimed
2935 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthLODAndPlaying, BarHeight, 0, 0, 0, 0, ColorLODAndPlaying)
2936 Обновляет CurrHorzOffset операцией += с BarWidthLODAndPlaying
2939 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthLOD, BarHeight, 0, 0, 0, 0, ColorLOD)
2940 Обновляет CurrHorzOffset операцией += с BarWidthLOD
2943 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthTrimmed, BarHeight, 0, 0, 0, 0, ColorTrimmed)
2944 Обновляет CurrHorzOffset операцией += с BarWidthTrimmed
2947 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthLoadInProgress, BarHeight, 0, 0, 0, 0, ColorLoadInProgress)
2948 Обновляет CurrHorzOffset операцией += с BarWidthLoadInProgress
2951 Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthOther, BarHeight, 0, 0, 0, 0, ColorOther)
2952 Обновляет CurrHorzOffset операцией += с BarWidthOther
2954 Если (BarWidthForceInline > 0 || BarWidthExternalFeatures > 0)
2957   Объявляет — const int32 DividerWidth = 5;
2958   Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, DividerWidth, BarHeight, 0, 0, 0, 0, FLinearColor::Black)
2959   Обновляет CurrHorzOffset операцией += с DividerWidth
2961   Если (BarWidthForceInline > 0)
2964     Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthForceInline - DividerWidth, BarHeight, 0, 0, 0, 0, ColorForceInline)
2965     Обновляет CurrHorzOffset операцией += с BarWidthForceInline
2968   Если (BarWidthExternalFeatures > 0)
2971     Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, BarWidthExternalFeatures - DividerWidth, BarHeight, 0, 0, 0, 0, ColorExternalFeatures)
2972     Обновляет CurrHorzOffset операцией += с BarWidthExternalFeatures
2976 Записывает в Y значение (CurrVertOffset + 24)
2979 Объявляет — TPair<int, int> Size(X, Y);
2980 Если (DebugViewCVar == 0)
2982   Записывает в Size значение DebugDisplayLegacy(World, Viewport, Canvas, X, Y + 2 * BarPad, ViewLocation, ViewRotation)
2984 Иначе
2984   Если (DebugViewCVar == 1)
2988   Иначе
2988     Если (DebugViewCVar == 2)
2990       Вызывает DebugBirdsEyeDisplay(World, Viewport, Canvas, X, Y, ViewLocation, ViewRotation)
2992     Иначе
2992       Если (DebugViewCVar == 3)
2994         Записывает в Size значение DebugVisualDisplay(World, Viewport, Canvas, X, Y, ViewLocation, ViewRotation)
2997 Возвращает Size
```

<a id="sym-1318028"></a>

## FAudioChunkCache::DebugVisualDisplay

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 3000 · function

```
TPair<int,int> FAudioChunkCache::DebugVisualDisplay(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation) const
```

AST с фрагментами · строки 3000–3111

```
3002 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
3005 Объявляет — FCacheElement* CurrentElement = MostRecentElement;
3006 Объявляет — int32 Index = 0;
3008 Объявляет — const int32 InitialX = X;
3009 Объявляет — const int32 InitialY = Y;
3011 Объявляет — float ColorLerpAmount = 0.0f;
3012 Объявляет — const float ColorLerpStep = 0.04f;
3015 Объявляет — const int32 TileSize = 3;
3016 Объявляет — const int32 TilePadding = 2;
3017 Объявляет — const int32 MaxWidth = 0.5f * (Canvas->GetParentCanvasSize().X - 2 * X);
3019 Объявляет — int32 CurrentXOffset = 0;
3022 Цикл с условием — while (CurrentElement != nullptr)
3025   Объявляет — int32 NumTotalChunks = -1;
3026   Объявляет — int32 NumTimesTouched = -1;
3027   Объявляет — double TimeToLoad = -1.0;
3028   Объявляет — float AveragePlaceInCache = -1.0f;
3029   Объявляет — ESoundWaveLoadingBehavior LoadingBehavior = ESoundWaveLoadingBehavior::Uninitialized;
3030   Объявляет — bool bLoadingBehaviorExternallyOverriden = false;
3031   Объявляет — bool bWasCacheMiss = false;
3032   Объявляет — bool bIsStaleChunk = false;
3033   Объявляет — bool bIsPlaying = false;
3035   Ветка препроцессора — #if DEBUG_STREAM_CACHE
3036     Записывает в NumTotalChunks значение CurrentElement->DebugInfo.NumTotalChunks
3037     Записывает в NumTimesTouched значение CurrentElement->DebugInfo.NumTimesTouched
3038     Записывает в TimeToLoad значение CurrentElement->DebugInfo.TimeToLoadMs
3039     Записывает в AveragePlaceInCache значение CurrentElement->DebugInfo.AverageLocationInCacheWhenNeeded
3040     Записывает в LoadingBehavior значение CurrentElement->DebugInfo.LoadingBehavior
3041     Записывает в bLoadingBehaviorExternallyOverriden значение CurrentElement->DebugInfo.bLoadingBehaviorExternallyOverriden
3042     Записывает в bIsPlaying значение CurrentElement->IsBeingPlayed()
3045     Записывает в bWasCacheMiss значение CurrentElement->DebugInfo.bWasCacheMiss && (LoadingBehavior != ESoundWaveLoadingBehavior::LoadOnDemand)
3048   Ветка препроцессора — #if WITH_EDITOR
3050     Записывает в bIsStaleChunk значение CurrentElement->IsChunkStale()
3052   Объявляет — const bool bWasTrimmed = CurrentElement->ChunkDataSize == 0;
3055   Объявляет — FLinearColor TileColor;
3058   Если (bWasTrimmed)
3060     Записывает в TileColor значение ColorTrimmed
3062   Иначе
3062     Если (CurrentElement->IsLoadInProgress())
3064       Записывает в TileColor значение ColorLoadInProgress
3066   Ветка препроцессора — #if DEBUG_STREAM_CACHE
3067     Объявляет — else if (LoadingBehavior == ESoundWaveLoadingBehavior::RetainOnLoad)
3069     Записывает в TileColor значение bIsPlaying ? ColorRetainedAndPlaying : ColorRetained
3071     Объявляет — else if (LoadingBehavior == ESoundWaveLoadingBehavior::PrimeOnLoad)
3073     Записывает в TileColor значение bIsPlaying ? ColorPrimedAndPlaying : ColorPrimed
3075     Объявляет — else if (LoadingBehavior == ESoundWaveLoadingBehavior::LoadOnDemand)
3077     Записывает в TileColor значение bIsPlaying ? ColorLODAndPlaying : ColorLOD
3080   Операция — else { TileColor = FLinearColor::Gray
3087 Объявляет — const int32 HalfTilePad = TilePadding / 2;
3088 Объявляет — const int32 ErrorTileSize = TileSize + TilePadding;
3090 Если (bWasCacheMiss)
3092   Вызывает Canvas->DrawTile(X + CurrentXOffset, Y, ErrorTileSize, ErrorTileSize, 0, 0, ErrorTileSize, ErrorTileSize, ColorCacheMiss)
3094 Вызывает Canvas->DrawTile(X + CurrentXOffset + HalfTilePad, Y + HalfTilePad, TileSize, TileSize, 0, 0, TileSize, TileSize, TileColor)
3097 Обновляет CurrentXOffset операцией += с TileSize + TilePadding
3100 Если (CurrentXOffset >= MaxWidth)
3102   Записывает в CurrentXOffset значение 0
3103   Обновляет Y операцией += с TileSize + 2 * TilePadding
3107 Записывает в CurrentElement значение CurrentElement->LessRecentElement
```

<a id="sym-1318029"></a>

## FAudioChunkCache::DebugBirdsEyeDisplay

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 3113 · function

```
TPair<int,int> FAudioChunkCache::DebugBirdsEyeDisplay(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation) const
```

AST · строки 3113–3299

```
3115 Объявляет — static const int32 DisplayElementSize = 10;
3117 Объявляет — const int32 NumChunks = ChunksInUse;
3118 Объявляет — const FIntPoint CanvasSize = Canvas->GetParentCanvasSize();
3120 Объявляет — const int32 DisplayWidth = 0.5 * (CanvasSize.X - 2*X);
3121 Объявляет — const int32 DisplayHeight = DisplayElementSize * 4;
3123 Объявляет — const int32 NumDisplayElementsHortz = DisplayWidth / DisplayElementSize;
3124 Объявляет — const int32 NumDisplayElementsVert = 4;
3125 Объявляет — const int32 NumDisplayElements = NumDisplayElementsHortz * NumDisplayElementsVert;
3127 Объявляет — const int32 NumChunksPerDispalyElement = FMath::CeilToInt(FMath::Max(1.f, NumChunks / static_cast<float>(NumDisplayElements)));
3129 Объявляет — int32 CurrHorzOffset = X;
3130 Объявляет — int32 CurrVertOffset = Y;
3132 Объявляет — TArray<int32> DebugDisplayCounters;
3134 Объявляет — FCacheElement* CurrentElement = MostRecentElement;
3135 Цикл с условием — while (CurrentElement != nullptr)
3138   Вызывает DebugDisplayCounters.Reset()
3139   Вызывает DebugDisplayCounters.SetNumZeroed(static_cast<int32>(EDebugDisplayElementTypes::Count))
3142   Цикл — for (int i = 0; CurrentElement && (i < NumChunksPerDispalyElement); ++i)
3145     Объявляет — ESoundWaveLoadingBehavior LoadingBehavior = ESoundWaveLoadingBehavior::Uninitialized;
3146     Объявляет — bool bWasCacheMiss = false;
3148     Объявляет — bool bIsPlaying = false;
3149     Объявляет — const bool bWasTrimmed = CurrentElement->ChunkDataSize == 0;
3151     Ветка препроцессора — #if DEBUG_STREAM_CACHE
3152       Записывает в bWasCacheMiss значение CurrentElement->DebugInfo.bWasCacheMiss
3153       Записывает в LoadingBehavior значение CurrentElement->DebugInfo.LoadingBehavior
3154       Записывает в bIsPlaying значение CurrentElement->IsBeingPlayed()
3157     Если (bWasTrimmed)
3159       Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumTrimmed)]
3161     Иначе
3161       Если (CurrentElement->IsLoadInProgress())
3163         Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumLoadInProgress)]
3165       Иначе
3167         Выбор ветви — switch (LoadingBehavior)
3169           Ветка ESoundWaveLoadingBehavior::RetainOnLoad
3170             Если (bIsPlaying && bWasCacheMiss)
3172               Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumRetainedAndPlayingCacheMiss)]
3174             Иначе
3174               Если (bIsPlaying && !bWasCacheMiss)
3176                 Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumRetainedAndPlaying)]
3178               Иначе
3178                 Если (!bIsPlaying && bWasCacheMiss)
3180                   Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumRetainedCacheMiss)]
3182                 Иначе
3182                   Если (!bIsPlaying && !bWasCacheMiss)
3184                     Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumRetained)]
3186             Выходит из ближайшего цикла или switch — break;
3187           Ветка ESoundWaveLoadingBehavior::PrimeOnLoad
3188             Если (bIsPlaying && bWasCacheMiss)
3190               Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumPrimedAndPlayingCacheMiss)]
3192             Иначе
3192               Если (bIsPlaying && !bWasCacheMiss)
3194                 Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumPrimedAndPlaying)]
3196               Иначе
3196                 Если (!bIsPlaying && bWasCacheMiss)
3198                   Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumPrimedCacheMiss)]
3200                 Иначе
3200                   Если (!bIsPlaying && !bWasCacheMiss)
3202                     Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumPrimed)]
3204             Выходит из ближайшего цикла или switch — break;
3205           Ветка ESoundWaveLoadingBehavior::LoadOnDemand
3206             Если (bIsPlaying)
3208               Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumLODAndPlaying)]
3210             Иначе
3212               Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumLOD)]
3214             Выходит из ближайшего цикла или switch — break;
3215           Ветка default
3216             Операция — ++DebugDisplayCounters[static_cast<int32>(EDebugDisplayElementTypes::NumOther)]
3217             Выходит из ближайшего цикла или switch — break;
3221     Записывает в CurrentElement значение CurrentElement->LessRecentElement
3225   Объявляет — int32 MaxValue = -1;
3226   Объявляет — EDebugDisplayElementTypes PresidingSate = EDebugDisplayElementTypes::NumRetainedAndPlaying;
3229   Цикл — for (int32 j = 0; j < static_cast<int32>(EDebugDisplayElementTypes::Count); ++j)
3231     Объявляет — int32& CurrValue = DebugDisplayCounters[j];
3233     Если (CurrValue > MaxValue)
3235       Записывает в PresidingSate значение static_cast<EDebugDisplayElementTypes>(j)
3236       Записывает в MaxValue значение CurrValue
3241   Объявляет — FLinearColor ElementColor = ColorOther;
3242   Выбор ветви — switch (PresidingSate)
3244     Ветка EDebugDisplayElementTypes::NumRetainedAndPlaying
3245       Записывает в ElementColor значение ColorRetainedAndPlaying
3246       Выходит из ближайшего цикла или switch — break;
3247     Ветка EDebugDisplayElementTypes::NumRetained
3248       Записывает в ElementColor значение ColorRetained
3249       Выходит из ближайшего цикла или switch — break;
3250     Ветка EDebugDisplayElementTypes::NumPrimedAndPlaying
3251       Записывает в ElementColor значение ColorPrimedAndPlaying
3252       Выходит из ближайшего цикла или switch — break;
3253     Ветка EDebugDisplayElementTypes::NumPrimed
3254       Записывает в ElementColor значение ColorPrimed
3255       Выходит из ближайшего цикла или switch — break;
3256     Ветка EDebugDisplayElementTypes::NumRetainedAndPlayingCacheMiss
3257       Записывает в ElementColor значение ColorRetainedAndPlaying
3258       Выходит из ближайшего цикла или switch — break;
3259     Ветка EDebugDisplayElementTypes::NumRetainedCacheMiss
3260       Записывает в ElementColor значение ColorRetained
3261       Выходит из ближайшего цикла или switch — break;
3262     Ветка EDebugDisplayElementTypes::NumPrimedAndPlayingCacheMiss
3263       Записывает в ElementColor значение ColorPrimedAndPlaying
3264       Выходит из ближайшего цикла или switch — break;
3265     Ветка EDebugDisplayElementTypes::NumPrimedCacheMiss
3266       Записывает в ElementColor значение ColorPrimed
3267       Выходит из ближайшего цикла или switch — break;
3268     Ветка EDebugDisplayElementTypes::NumLODAndPlaying
3269       Записывает в ElementColor значение ColorLODAndPlaying
3270       Выходит из ближайшего цикла или switch — break;
3271     Ветка EDebugDisplayElementTypes::NumLOD
3272       Записывает в ElementColor значение ColorLOD
3273       Выходит из ближайшего цикла или switch — break;
3274     Ветка EDebugDisplayElementTypes::NumTrimmed
3275       Записывает в ElementColor значение ColorTrimmed
3276       Выходит из ближайшего цикла или switch — break;
3277     Ветка EDebugDisplayElementTypes::NumLoadInProgress
3278       Записывает в ElementColor значение ColorLoadInProgress
3279       Выходит из ближайшего цикла или switch — break;
3280     Ветка EDebugDisplayElementTypes::NumOther
3281       Записывает в ElementColor значение ColorOther
3282       Выходит из ближайшего цикла или switch — break;
3283     Ветка default
3284       Выходит из ближайшего цикла или switch — break;
3287   Вызывает Canvas->DrawTile(CurrHorzOffset, CurrVertOffset, DisplayElementSize, DisplayElementSize, 0, 0, 0, 0, ElementColor)
3290   Обновляет CurrHorzOffset операцией += с DisplayElementSize
3291   Если (CurrHorzOffset >= (X + DisplayWidth))
3293     Записывает в CurrHorzOffset значение X
3294     Обновляет CurrVertOffset операцией += с DisplayElementSize
3298 Возвращает TPair<int, int>(X, Y)
```

<a id="sym-1318030"></a>

## AudioCommandPrivate::FAudioCommand::FAudioCommand

Source/Runtime/Engine/Private/AudioThread.cpp, строка 65 · prototype

```
AudioCommandPrivate::FAudioCommand::FAudioCommand()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318031"></a>

## AudioCommandPrivate::FAudioCommand::FAudioCommand

Source/Runtime/Engine/Private/AudioThread.cpp, строка 67 · function

```
AudioCommandPrivate::FAudioCommand::FAudioCommand(TUniqueFunction<void ()> InFunction,const TStatId InStatId)
```

AST · строки 67–71

```
68 Инициализирует — : Function(MoveTemp(InFunction)) , StatId(InStatId)
70 Пустое тело функции.
```

<a id="sym-1318032"></a>

## AudioCommandPrivate::FAudioCommand::FAudioCommand

Source/Runtime/Engine/Private/AudioThread.cpp, строка 73 · prototype

```
AudioCommandPrivate::FAudioCommand::FAudioCommand(FAudioCommand && Other)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318033"></a>

## AudioCommandPrivate::FAudioCommand::operator =

Source/Runtime/Engine/Private/AudioThread.cpp, строка 74 · prototype

```
FAudioCommand & AudioCommandPrivate::FAudioCommand::operator =(FAudioCommand && Other)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1318034"></a>

## AudioCommandPrivate::FAudioCommand::Execute

Source/Runtime/Engine/Private/AudioThread.cpp, строка 76 · function

```
void AudioCommandPrivate::FAudioCommand::Execute(const TUniqueFunction<void ()> & InFunction,TStatId InStatId)
```

AST · строки 76–85

```
78 Вызывает check(IsInGameThread())
80 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
81 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioCommandQueue_RunCommandOnGameThread)
82 Объявляет — FScopeCycleCounter ScopeCycleCounter(InStatId);
84 Вызывает InFunction()
```

<a id="sym-1318035"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::FGameThreadAudioCommandQueue

Source/Runtime/Engine/Private/AudioThread.cpp, строка 99 · function

```
AudioCommandPrivate::FGameThreadAudioCommandQueue::FGameThreadAudioCommandQueue()
```

AST · строки 99–110

```
100 Инициализирует — : FTickFunction()
103 Записывает в bCanEverTick значение true
104 Записывает в bTickEvenWhenPaused значение false
105 Записывает в bStartWithTickEnabled значение true
106 Записывает в TickGroup значение TG_PrePhysics
107 Записывает в bAllowTickOnDedicatedServer значение false
108 Записывает в bRunOnAnyThread значение false
109 Записывает в bIsTicking значение false
```

<a id="sym-1318036"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::~FGameThreadAudioCommandQueue

Source/Runtime/Engine/Private/AudioThread.cpp, строка 112 · prototype

```
AudioCommandPrivate::FGameThreadAudioCommandQueue::~FGameThreadAudioCommandQueue()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318037"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::StartTick

Source/Runtime/Engine/Private/AudioThread.cpp, строка 114 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::StartTick()
```

AST · строки 114–126

```
116 Если (!bIsTicking && bBatchGameThreadAudioCommands)
118   Если (GEngine)
120     Вызывает RegisterTickFunctionToWorld(GEngine->GetCurrentPlayWorld())
123   Вызывает FWorldDelegates::OnWorldInitializedActors.AddRaw(this, &FGameThreadAudioCommandQueue::OnWorldActorsInitialized)
124   Записывает в bIsTicking значение true
```

<a id="sym-1318038"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::EndTick

Source/Runtime/Engine/Private/AudioThread.cpp, строка 128 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::EndTick()
```

AST · строки 128–136

```
130 Если (bIsTicking)
132   Вызывает FWorldDelegates::OnWorldInitializedActors.RemoveAll(this)
133   Вызывает UnRegisterTickFunction()
134   Записывает в bIsTicking значение false
```

<a id="sym-1318039"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::CanTick

Source/Runtime/Engine/Private/AudioThread.cpp, строка 138 · function

```
bool AudioCommandPrivate::FGameThreadAudioCommandQueue::CanTick() const
```

AST · строки 138–141

```
140 Возвращает bBatchGameThreadAudioCommands && bIsTicking
```

<a id="sym-1318040"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::RunCommandOnGameThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 143 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::RunCommandOnGameThread(TUniqueFunction<void ()> InFunction,const TStatId InStatId)
```

AST · строки 143–154

```
145 Если (IsAudioThreadRunning())
147   Вызывает check(IsInAudioThread())
148   Вызывает Commands.Enqueue(FAudioCommand(MoveTemp(InFunction), InStatId))
150 Иначе
152   Вызывает FAudioCommand::Execute(InFunction, InStatId)
```

<a id="sym-1318041"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::FlushCommands

Source/Runtime/Engine/Private/AudioThread.cpp, строка 156 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::FlushCommands()
```

AST · строки 156–177

```
158 Объявляет — TOptional<FAudioCommand> AudioCommand = Commands.Dequeue();
159 Цикл с условием — while (AudioCommand.IsSet())
161   Если (IsInAudioThread())
163     Вызывает ExecuteOnGameThread( TEXT("FAudioThread::RunCommandOnGameThread"), [Function = MoveTemp(AudioCommand.GetValue().Function), StatId = AudioCommand.GetValue().StatId]() { FAudioCommand::Execute(Function, StatId); })
170   Иначе
172     Вызывает FAudioCommand::Execute(AudioCommand.GetValue().Function, AudioCommand.GetValue().StatId)
175   Записывает в AudioCommand значение Commands.Dequeue()
```

<a id="sym-1318042"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::FlushCommands::__anoncdbe4d820102

Source/Runtime/Engine/Private/AudioThread.cpp, строка 166 · function

```
AudioCommandPrivate::FGameThreadAudioCommandQueue::FlushCommands::__anoncdbe4d820102()
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [Function = MoveTemp(AudioCommand.GetValue().Function), StatId = AudioCommand.GetValue().StatId]
167 Вызывает FAudioCommand::Execute(Function, StatId)
```

<a id="sym-1318043"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::ExecuteTick

Source/Runtime/Engine/Private/AudioThread.cpp, строка 181 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::ExecuteTick(float InDeltaTime,ELevelTick InTickType,ENamedThreads::Type InCurrentThread,const FGraphEventRef & InMyCompletionGraphEvent)
```

AST · строки 181–189

```
183 Объявляет — TOptional<FAudioCommand> AudioCommand = Commands.Dequeue();
184 Цикл с условием — while (AudioCommand.IsSet())
186   Вызывает FAudioCommand::Execute(AudioCommand.GetValue().Function, AudioCommand.GetValue().StatId)
187   Записывает в AudioCommand значение Commands.Dequeue()
```

<a id="sym-1318044"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::DiagnosticMessage

Source/Runtime/Engine/Private/AudioThread.cpp, строка 191 · function

```
FString AudioCommandPrivate::FGameThreadAudioCommandQueue::DiagnosticMessage()
```

Возвращает результат DiagnosticName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает DiagnosticName.ToString()
```

<a id="sym-1318045"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::DiagnosticContext

Source/Runtime/Engine/Private/AudioThread.cpp, строка 196 · function

```
FName AudioCommandPrivate::FGameThreadAudioCommandQueue::DiagnosticContext(bool bDetailed)
```

AST · строки 196–199

```
198 Возвращает DiagnosticName
```

<a id="sym-1318046"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::OnWorldActorsInitialized

Source/Runtime/Engine/Private/AudioThread.cpp, строка 202 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::OnWorldActorsInitialized(const UWorld::FActorsInitializedParams & InParams)
```

AST · строки 202–208

```
206 Вызывает UnRegisterTickFunction()
207 Вызывает RegisterTickFunctionToWorld(InParams.World)
```

<a id="sym-1318047"></a>

## AudioCommandPrivate::FGameThreadAudioCommandQueue::RegisterTickFunctionToWorld

Source/Runtime/Engine/Private/AudioThread.cpp, строка 210 · function

```
void AudioCommandPrivate::FGameThreadAudioCommandQueue::RegisterTickFunctionToWorld(const UWorld * const InWorld)
```

AST · строки 210–216

```
212 Если (InWorld)
214   Вызывает RegisterTickFunction(InWorld->PersistentLevel)
```

<a id="sym-1318048"></a>

## AudioCommandPrivate::BatchGameThreadAudioCommandsChangedCallback

Source/Runtime/Engine/Private/AudioThread.cpp, строка 224 · function

```
void AudioCommandPrivate::BatchGameThreadAudioCommandsChangedCallback(IConsoleVariable * ConsoleVariable)
```

AST · строки 224–239

```
226 Если (GIsAudioThreadRunning)
228   Объявляет — const bool bBatchCommands = ConsoleVariable->GetBool();
229   Если (bBatchCommands)
231     Вызывает CommandQueue.StartTick()
233   Иначе
235     Вызывает CommandQueue.EndTick()
236     Вызывает CommandQueue.FlushCommands()
```

<a id="sym-1318049"></a>

## FAudioThreadInteractor::UseAudioThreadCVarSinkFunction

Source/Runtime/Engine/Private/AudioThread.cpp, строка 259 · function

```
void FAudioThreadInteractor::UseAudioThreadCVarSinkFunction()
```

AST · строки 259–284

```
261 Объявляет — static bool bLastSuspendAudioThread = false;
262 Объявляет — const bool bSuspendAudioThread = GCVarSuspendAudioThread != 0;
264 Если (bLastSuspendAudioThread != bSuspendAudioThread)
266   Записывает в bLastSuspendAudioThread значение bSuspendAudioThread
267   Если (bSuspendAudioThread && IsAudioThreadRunning())
269     Вызывает FAudioThread::SuspendAudioThread()
271   Иначе
271     Если (GIsAudioThreadSuspended)
273       Вызывает FAudioThread::ResumeAudioThread()
275     Иначе
275       Если (GIsEditor)
277         Вызывает UE_LOGF(LogAudio, Warning, "Audio threading is disabled in the editor.")
279       Иначе
279         Если (!FAudioThread::IsUsingThreadedAudio())
281           Вызывает UE_LOGF(LogAudio, Warning, "Cannot manipulate audio thread when disabled by platform or ini.")
```

<a id="sym-1318050"></a>

## SetAudioTaskPriority

Source/Runtime/Engine/Private/AudioThread.cpp, строка 289 · function

```
void SetAudioTaskPriority(const TArray<FString> & Args)
```

AST · строки 289–309

```
291 Вызывает UE_LOGF(LogConsoleResponse, Display, "AudioTaskPriority was %ls.", LowLevelTasks::ToString(GAudioTaskPriority))
293 Если (Args.Num() > 1)
295   Вызывает UE_LOGF(LogConsoleResponse, Display, "WARNING: This command requires a single argument while %d were provided, all extra arguments will be ignored.", Args.Num())
297 Иначе
297   Если (Args.IsEmpty())
299     Вызывает UE_LOGF(LogConsoleResponse, Display, "ERROR: Please provide a new priority value.")
300     Завершает вызов без значения
303 Если (!LowLevelTasks::ToTaskPriority(*Args[0], GAudioTaskPriority))
305   Вызывает UE_LOGF(LogConsoleResponse, Display, "ERROR: Invalid priority: %ls.", *Args[0])
308 Вызывает UE_LOGF(LogConsoleResponse, Display, "Audio Task Priority was set to %ls.", LowLevelTasks::ToString(GAudioTaskPriority))
```

<a id="sym-1318051"></a>

## CVarUseAudioThreadSink

Source/Runtime/Engine/Private/AudioThread.cpp, строка 317 · prototype

```
FAutoConsoleVariableSink CVarUseAudioThreadSink(FConsoleCommandDelegate::CreateStatic (& FAudioThreadInteractor::UseAudioThreadCVarSinkFunction))
```

Реализация для этой записи пока не установлена.

<a id="sym-1318052"></a>

## FAudioThread::SuspendAudioThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 329 · function

```
void FAudioThread::SuspendAudioThread()
```

AST · строки 329–361

```
331 Вызывает check(IsInGameThread())
333 Если (!GIsAudioThreadRunning)
335   Завершает вызов без значения
338 Если (++SuspendCount != 1)
340   Завершает вызов без значения
343 Вызывает check(!GIsAudioThreadSuspended.load(std::memory_order_relaxed))
345 Объявляет — FEventRef SuspendEvent;
347 Вызывает FAudioThread::RunCommandOnAudioThread( [&SuspendEvent] { GIsAudioThreadSuspended.store(true, std::memory_order_release); UE::Tasks::AddNested(*ResumeEvent); SuspendEvent->Trigger(); } )
357 Вызывает FAudioThread::ProcessAllCommands()
360 Вызывает SuspendEvent->Wait()
```

<a id="sym-1318053"></a>

## FAudioThread::SuspendAudioThread::__anoncdbe4d820202

Source/Runtime/Engine/Private/AudioThread.cpp, строка 349 · function

```
FAudioThread::SuspendAudioThread::__anoncdbe4d820202
```

Лямбда AST · строки 349–353

```
348 Захват лямбды — [&SuspendEvent]
350 Вызывает GIsAudioThreadSuspended.store(true, std::memory_order_release)
351 Вызывает UE::Tasks::AddNested(*ResumeEvent)
352 Вызывает SuspendEvent->Trigger()
```

<a id="sym-1318054"></a>

## FAudioThread::ResumeAudioThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 363 · function

```
void FAudioThread::ResumeAudioThread()
```

AST · строки 363–383

```
365 Вызывает check(IsInGameThread())
367 Если (!GIsAudioThreadRunning)
369   Завершает вызов без значения
372 Если (--SuspendCount != 0)
374   Завершает вызов без значения
377 Вызывает check(GIsAudioThreadSuspended.load(std::memory_order_relaxed))
378 Вызывает GIsAudioThreadSuspended.store(false, std::memory_order_release)
380 Вызывает check(!ResumeEvent->IsCompleted())
381 Вызывает ResumeEvent->Trigger()
382 Записывает в ResumeEvent значение MakeUnique<UE::Tasks::FTaskEvent>(UE_SOURCE_LOCATION)
```

<a id="sym-1318055"></a>

## FAudioThread::SetUseThreadedAudio

Source/Runtime/Engine/Private/AudioThread.cpp, строка 385 · function

```
void FAudioThread::SetUseThreadedAudio(const bool bInUseThreadedAudio)
```

AST · строки 385–395

```
387 Если (IsAudioThreadRunning() && !bInUseThreadedAudio)
389   Вызывает UE_LOGF(LogAudio, Error, "You cannot disable using threaded audio once the thread has already begun running.")
391 Иначе
393   Записывает в bUseThreadedAudio значение bInUseThreadedAudio
```

<a id="sym-1318056"></a>

## FAudioThread::IsUsingThreadedAudio

Source/Runtime/Engine/Private/AudioThread.cpp, строка 397 · function

```
bool FAudioThread::IsUsingThreadedAudio()
```

AST · строки 397–400

```
399 Возвращает bUseThreadedAudio
```

<a id="sym-1318057"></a>

## FAudioAsyncBatcher::Add

Source/Runtime/Engine/Private/AudioThread.cpp, строка 412 · function

```
void FAudioAsyncBatcher::Add(FWork && Work)
```

AST · строки 412–428

```
414 Вызывает check(IsInGameThread())
416 Ветка препроцессора — #if !WITH_EDITOR
417   Если (GCVarEnableBatchProcessing)
419     Если (WorkItems.Num() >= GBatchAudioAsyncBatchSize)
421       Вызывает Flush()
423     Вызывает WorkItems.Add(Forward<FWork>(Work))
425   Ветка препроцессора — #else
426     Записывает в LastBatch значение GAudioPipe.Launch(UE_SOURCE_LOCATION, MoveTemp(Work))
```

<a id="sym-1318058"></a>

## FAudioAsyncBatcher::Flush

Source/Runtime/Engine/Private/AudioThread.cpp, строка 430 · function

```
void FAudioAsyncBatcher::Flush()
```

AST · строки 430–452

```
432 Вызывает check(IsInGameThread())
434 Если (WorkItems.IsEmpty())
436   Завершает вызов без значения
439 Записывает в LastBatch значение GAudioPipe.Launch(TEXT("AudioBatch"), [WorkItems = MoveTemp(WorkItems)]() mutable { LLM_SCOPE(ELLMTag::AudioMisc); for (FWork& Work : WorkItems) { Work(); } }, GAudioTaskPriority )
451 Вызывает WorkItems.Reset()
```

<a id="sym-1318059"></a>

## FAudioAsyncBatcher::Flush::__anoncdbe4d820302

Source/Runtime/Engine/Private/AudioThread.cpp, строка 441 · function

```
FAudioAsyncBatcher::Flush::__anoncdbe4d820302()
```

Лямбда AST · строки 441–448

```
440 Захват лямбды — [WorkItems = MoveTemp(WorkItems)]
442 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
444 Перебор — for (FWork& Work : WorkItems)
446   Вызывает Work()
```

<a id="sym-1318060"></a>

## FAudioThread::GetCommandWrapper

Source/Runtime/Engine/Private/AudioThread.cpp, строка 457 · function

```
TUniqueFunction<void ()> FAudioThread::GetCommandWrapper(TUniqueFunction<void ()> InFunction,const TStatId InStatId)
```

AST · строки 457–492

```
459 Если (GCVarEnableAudioCommandLogging == 1)
461   Возвращает [Function = MoveTemp(InFunction), InStatId]() { CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio); FScopeCycleCounter ScopeCycleCounter(InStatId); FAudioThread::SetCurrentAudioThreadStatId(InStatId); // Time the execution of the function const double StartTime = FPlatformTime::Seconds(); // Execute the function Function(); // Track the longest one const double DeltaTime = (FPlatformTime::Seconds() - StartTime) * 1000.0f; if (DeltaTime > GetCurrentLongestTime()) { SetLongestTimeAndId(InStatId, DeltaTime); } }
482 Иначе
484   Возвращает [Function = MoveTemp(InFunction), InStatId]() { CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio); FScopeCycleCounter ScopeCycleCounter(InStatId); Function(); }
```

<a id="sym-1318061"></a>

## FAudioThread::GetCommandWrapper::__anoncdbe4d820402

Source/Runtime/Engine/Private/AudioThread.cpp, строка 462 · function

```
FAudioThread::GetCommandWrapper::__anoncdbe4d820402()
```

Лямбда AST · строки 462–480

```
461 Захват лямбды — [Function = MoveTemp(InFunction), InStatId]
463 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
465 Объявляет — FScopeCycleCounter ScopeCycleCounter(InStatId);
466 Вызывает FAudioThread::SetCurrentAudioThreadStatId(InStatId)
469 Объявляет — const double StartTime = FPlatformTime::Seconds();
472 Вызывает Function()
475 Объявляет — const double DeltaTime = (FPlatformTime::Seconds() - StartTime) * 1000.0f;
476 Если (DeltaTime > GetCurrentLongestTime())
478   Вызывает SetLongestTimeAndId(InStatId, DeltaTime)
```

<a id="sym-1318062"></a>

## FAudioThread::GetCommandWrapper::__anoncdbe4d820502

Source/Runtime/Engine/Private/AudioThread.cpp, строка 485 · function

```
FAudioThread::GetCommandWrapper::__anoncdbe4d820502()
```

Лямбда AST · строки 485–490

```
484 Захват лямбды — [Function = MoveTemp(InFunction), InStatId]
486 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
488 Объявляет — FScopeCycleCounter ScopeCycleCounter(InStatId);
489 Вызывает Function()
```

<a id="sym-1318063"></a>

## FAudioThread::RunCommandOnAudioThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 494 · function

```
void FAudioThread::RunCommandOnAudioThread(TUniqueFunction<void ()> InFunction,const TStatId InStatId)
```

AST · строки 494–517

```
496 Объявляет — TUniqueFunction<void()> CommandWrapper{ GetCommandWrapper(MoveTemp(InFunction), InStatId) };
497 Если (IsInAudioThread())
500   Вызывает CommandWrapper()
502 Иначе
502   Если (IsInGameThread())
505     Вызывает GAudioAsyncBatcher.Add(MoveTemp(CommandWrapper))
508   Иначе
508     Если (IsUsingThreadedAudio())
510       Вызывает GAudioPipe.Launch(TEXT("AudioCommand"), MoveTemp(CommandWrapper), GAudioTaskPriority)
512     Иначе
515       Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(CommandWrapper))
```

<a id="sym-1318064"></a>

## FAudioThread::SetCurrentAudioThreadStatId

Source/Runtime/Engine/Private/AudioThread.cpp, строка 519 · function

```
void FAudioThread::SetCurrentAudioThreadStatId(TStatId InStatId)
```

AST · строки 519–523

```
521 Объявляет — FScopeLock Lock(&CurrentAudioThreadStatIdCS);
522 Записывает в CurrentAudioThreadStatId значение InStatId
```

<a id="sym-1318065"></a>

## FAudioThread::GetCurrentAudioThreadStatId

Source/Runtime/Engine/Private/AudioThread.cpp, строка 525 · function

```
FString FAudioThread::GetCurrentAudioThreadStatId()
```

AST · строки 525–533

```
527 Объявляет — FScopeLock Lock(&CurrentAudioThreadStatIdCS);
528 Ветка препроцессора — #if STATS
529   Возвращает FString(CurrentAudioThreadStatId.GetStatDescriptionANSI())
530   Ветка препроцессора — #else
531     Возвращает FString("NoStats")
```

<a id="sym-1318066"></a>

## FAudioThread::ResetAudioThreadTimers

Source/Runtime/Engine/Private/AudioThread.cpp, строка 535 · function

```
void FAudioThread::ResetAudioThreadTimers()
```

AST · строки 535–540

```
537 Объявляет — FScopeLock Lock(&CurrentAudioThreadStatIdCS);
538 Записывает в LongestAudioThreadStatId значение TStatId()
539 Записывает в LongestAudioThreadTimeMsec значение 0.0
```

<a id="sym-1318067"></a>

## FAudioThread::SetLongestTimeAndId

Source/Runtime/Engine/Private/AudioThread.cpp, строка 542 · function

```
void FAudioThread::SetLongestTimeAndId(TStatId NewLongestId,double LongestTimeMsec)
```

AST · строки 542–547

```
544 Объявляет — FScopeLock Lock(&CurrentAudioThreadStatIdCS);
545 Записывает в LongestAudioThreadTimeMsec значение LongestTimeMsec
546 Записывает в LongestAudioThreadStatId значение NewLongestId
```

<a id="sym-1318068"></a>

## FAudioThread::GetLongestTaskInfo

Source/Runtime/Engine/Private/AudioThread.cpp, строка 549 · function

```
void FAudioThread::GetLongestTaskInfo(FString & OutLongestTask,double & OutLongestTaskTimeMs)
```

AST · строки 549–558

```
551 Объявляет — FScopeLock Lock(&CurrentAudioThreadStatIdCS);
552 Ветка препроцессора — #if STATS
553   Записывает в OutLongestTask значение FString(LongestAudioThreadStatId.GetStatDescriptionANSI())
554   Ветка препроцессора — #else
555     Записывает в OutLongestTask значение FString("NoStats")
557 Записывает в OutLongestTaskTimeMs значение LongestAudioThreadTimeMsec
```

<a id="sym-1318069"></a>

## FAudioThread::ProcessAllCommands

Source/Runtime/Engine/Private/AudioThread.cpp, строка 560 · function

```
void FAudioThread::ProcessAllCommands()
```

AST · строки 560–570

```
562 Если (IsAudioThreadRunning())
564   Вызывает GAudioAsyncBatcher.Flush()
566 Иначе
568   Вызывает check(GAudioAsyncBatcher.WorkItems.IsEmpty())
```

<a id="sym-1318070"></a>

## FAudioThread::RunCommandOnGameThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 572 · function

```
void FAudioThread::RunCommandOnGameThread(TUniqueFunction<void ()> InFunction,const TStatId InStatId)
```

AST · строки 572–622

```
574 Если (AudioCommandPrivate::CommandQueue.CanTick())
576   Вызывает AudioCommandPrivate::CommandQueue.RunCommandOnGameThread(MoveTemp(InFunction), InStatId)
578 Иначе
580   Если (IsAudioThreadRunning())
582     Вызывает check(IsInAudioThread())
583     Если (GAudioThreadUseSafeRunCommandOnGameThread)
585       Вызывает ExecuteOnGameThread( TEXT("FAudioThread::RunCommandOnGameThread"), [Function = MoveTemp(InFunction), InStatId]() { CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio); QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioThread_RunCommandOnGameThread); FScopeCycleCounter ScopeCycleCounter(InStatId); Function(); } )
596     Иначе
600       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Function = MoveTemp(InFunction), InStatId]() { CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio); QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioThread_RunCommandOnGameThread); FScopeCycleCounter ScopeCycleCounter(InStatId); Function(); }, TStatId(), nullptr, ENamedThreads::GameThread)
613   Иначе
615     Вызывает check(IsInGameThread())
616     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
617     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioThread_RunCommandOnGameThread)
618     Объявляет — FScopeCycleCounter ScopeCycleCounter(InStatId);
619     Вызывает InFunction()
```

<a id="sym-1318071"></a>

## FAudioThread::RunCommandOnGameThread::__anoncdbe4d820602

Source/Runtime/Engine/Private/AudioThread.cpp, строка 588 · function

```
FAudioThread::RunCommandOnGameThread::__anoncdbe4d820602()
```

Лямбда AST · строки 588–593

```
587 Захват лямбды — [Function = MoveTemp(InFunction), InStatId]
589 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
590 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioThread_RunCommandOnGameThread)
591 Объявляет — FScopeCycleCounter ScopeCycleCounter(InStatId);
592 Вызывает Function()
```

<a id="sym-1318072"></a>

## FAudioThread::RunCommandOnGameThread::__anoncdbe4d820702

Source/Runtime/Engine/Private/AudioThread.cpp, строка 602 · function

```
FAudioThread::RunCommandOnGameThread::__anoncdbe4d820702()
```

Лямбда AST · строки 602–607

```
601 Захват лямбды — [Function = MoveTemp(InFunction), InStatId]
603 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Audio)
604 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioThread_RunCommandOnGameThread)
605 Объявляет — FScopeCycleCounter ScopeCycleCounter(InStatId);
606 Вызывает Function()
```

<a id="sym-1318073"></a>

## FAudioThread::StartAudioThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 629 · function

```
void FAudioThread::StartAudioThread()
```

AST · строки 629–652

```
631 Вызывает check(IsInGameThread())
633 Вызывает check(!GIsAudioThreadRunning.load(std::memory_order_relaxed))
635 Если (!bUseThreadedAudio)
637   Завершает вызов без значения
640 Записывает в PreGC значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddStatic(&FAudioThread::SuspendAudioThread)
641 Записывает в PostGC значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&FAudioThread::ResumeAudioThread)
643 Записывает в PreGCDestroy значение FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.AddStatic(&FAudioThread::SuspendAudioThread)
644 Записывает в PostGCDestroy значение FCoreUObjectDelegates::PostGarbageCollectConditionalBeginDestroy.AddStatic(&FAudioThread::ResumeAudioThread)
646 Вызывает check(!ResumeEvent.IsValid())
647 Записывает в ResumeEvent значение MakeUnique<UE::Tasks::FTaskEvent>(UE_SOURCE_LOCATION)
649 Вызывает AudioCommandPrivate::CommandQueue.StartTick()
651 Вызывает GIsAudioThreadRunning.store(true, std::memory_order_release)
```

<a id="sym-1318074"></a>

## FAudioThread::StopAudioThread

Source/Runtime/Engine/Private/AudioThread.cpp, строка 654 · function

```
void FAudioThread::StopAudioThread()
```

AST · строки 654–678

```
656 Если (!IsAudioThreadRunning())
658   Завершает вызов без значения
661 Вызывает GAudioAsyncBatcher.Flush()
662 Вызывает GAudioAsyncBatcher.LastBatch.Wait()
663 Записывает в GAudioAsyncBatcher.LastBatch значение UE::Tasks::FTask{}
665 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(PreGC)
666 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGC)
667 Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.Remove(PreGCDestroy)
668 Вызывает FCoreUObjectDelegates::PostGarbageCollectConditionalBeginDestroy.Remove(PostGCDestroy)
670 Вызывает GIsAudioThreadRunning.store(false, std::memory_order_release)
672 Вызывает check(ResumeEvent.IsValid())
673 Вызывает ResumeEvent->Trigger()
674 Вызывает ResumeEvent.Reset()
676 Вызывает AudioCommandPrivate::CommandQueue.EndTick()
677 Вызывает AudioCommandPrivate::CommandQueue.FlushCommands()
```

<a id="sym-1318075"></a>

## FAudioCommandFence::~FAudioCommandFence

Source/Runtime/Engine/Private/AudioThread.cpp, строка 680 · function

```
FAudioCommandFence::~FAudioCommandFence()
```

AST · строки 680–685

```
682 Вызывает check(IsInGameThread())
683 Вызывает CSV_SCOPED_SET_WAIT_STAT(Audio)
684 Вызывает Fence.Wait()
```

<a id="sym-1318076"></a>

## FAudioCommandFence::BeginFence

Source/Runtime/Engine/Private/AudioThread.cpp, строка 687 · function

```
void FAudioCommandFence::BeginFence()
```

AST · строки 687–703

```
689 Вызывает check(IsInGameThread())
691 Если (!IsAudioThreadRunning())
693   Завершает вызов без значения
697 Вызывает CSV_SCOPED_SET_WAIT_STAT(Audio)
698 Вызывает Fence.Wait()
701 Вызывает FAudioThread::ProcessAllCommands()
702 Записывает в Fence значение GAudioAsyncBatcher.LastBatch
```

<a id="sym-1318077"></a>

## FAudioCommandFence::IsFenceComplete

Source/Runtime/Engine/Private/AudioThread.cpp, строка 705 · function

```
bool FAudioCommandFence::IsFenceComplete() const
```

AST · строки 705–709

```
707 Вызывает check(IsInGameThread())
708 Возвращает Fence.IsCompleted()
```

<a id="sym-1318078"></a>

## FAudioCommandFence::Wait

Source/Runtime/Engine/Private/AudioThread.cpp, строка 714 · function

```
void FAudioCommandFence::Wait(bool bProcessGameThreadTasks) const
```

AST · строки 714–724

```
716 Вызывает check(IsInGameThread())
719 Вызывает CSV_SCOPED_SET_WAIT_STAT(Audio)
720 Вызывает Fence.Wait()
723 Записывает в Fence значение UE::Tasks::FTask{}
```

<a id="sym-1318079"></a>

## FAudioVirtualLoop::FAudioVirtualLoop

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 85 · function

```
FAudioVirtualLoop::FAudioVirtualLoop()
```

AST · строки 85–91

```
86 Инициализирует — : TimeSinceLastUpdate(0.0f) , TimeVirtualized(0.0f) , UpdateInterval(0.0f) , ActiveSound(nullptr)
90 Пустое тело функции.
```

<a id="sym-1318080"></a>

## FAudioVirtualLoop::Virtualize

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 93 · function

```
bool FAudioVirtualLoop::Virtualize(const FActiveSound & InActiveSound,bool bDoRangeCheck,FAudioVirtualLoop & OutVirtualLoop)
```

AST · строки 93–99

```
95 Объявляет — FAudioDevice* AudioDevice = InActiveSound.AudioDevice;
96 Вызывает check(AudioDevice)
98 Возвращает Virtualize(InActiveSound, *AudioDevice, bDoRangeCheck, OutVirtualLoop)
```

<a id="sym-1318081"></a>

## FAudioVirtualLoop::Virtualize

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 101 · function

```
bool FAudioVirtualLoop::Virtualize(const FActiveSound & InActiveSound,FAudioDevice & InAudioDevice,bool bDoRangeCheck,FAudioVirtualLoop & OutVirtualLoop)
```

AST · строки 101–193

```
103 Объявляет — USoundBase* Sound = InActiveSound.GetSound();
104 Вызывает check(Sound)
106 Если (InActiveSound.GetVirtualizationMode() == EVirtualizationMode::Disabled)
108   Возвращает false
111 Если (!bVirtualLoopsEnabledCVar || InActiveSound.bIsPreviewSound || !InActiveSound.IsLooping())
113   Возвращает false
116 Если (InActiveSound.FadeOut != FActiveSound::EFadeOut::None || InActiveSound.bIsStopping)
118   Возвращает false
121 Если (InAudioDevice.CanHaveMultipleActiveSounds(InActiveSound.GetAudioComponentID()))
123   Возвращает false
126 Если (bDoRangeCheck && IsInAudibleRange(InActiveSound, &InAudioDevice))
128   Возвращает false
131 Объявляет — FActiveSound* ActiveSound = FActiveSound::CreateVirtualCopy(InActiveSound, InAudioDevice);
132 Записывает в OutVirtualLoop.ActiveSound значение ActiveSound
133 Вызывает OutVirtualLoop.CalculateUpdateInterval()
135 Если (InActiveSound.GetVirtualizationMode() == EVirtualizationMode::SeekRestart)
137   Перебор — for (const TPair<UPTRINT, FWaveInstance*>& Pair : InActiveSound.GetWaveInstances())
139     Если (const FWaveInstance* WaveInstance = Pair.Value)
141       Объявляет — FWaveInstanceData NewWaveInstanceData;
142       Записывает в NewWaveInstanceData.EffectivePitch значение WaveInstance->Pitch
146       Если (WaveInstance->SoundClass)
148         Записывает в NewWaveInstanceData.SoundClass значение WaveInstance->SoundClass
152       Объявляет — const FSoundModulationDestinationSettings& PitchModulationSettings = WaveInstance->GetEffectiveModulationSettings(EModulationDestination::Pitch);
153       Если (!PitchModulationSettings.Modulators.IsEmpty())
155         Вызывает NewWaveInstanceData.PitchModulationDestination.Init(InAudioDevice.DeviceID, AudioVirtualLoopPrivate::PitchModulationParameterName)
156         Вызывает NewWaveInstanceData.PitchModulationDestination.SetModulators(PitchModulationSettings.Modulators)
159       Вызывает OutVirtualLoop.WaveInstanceData.Add(Pair.Key, NewWaveInstanceData)
160       Вызывает OutVirtualLoop.EffectivePlaybackTimes.Add(Pair.Key, WaveInstance->PlaybackPercent * WaveInstance->WaveData->Duration)
169 Объявляет — TArray<TSet<TObjectPtr<USoundModulatorBase>>> ModulatorSets = ActiveSound->GetEffectiveVolumeModulators();
170 Цикл — for (int32 DestinationIndex = 0; DestinationIndex < ModulatorSets.Num(); ++DestinationIndex)
172   Вызывает OutVirtualLoop.VolumeConcurrencyDestinations.Add(Audio::FModulationDestination())
173   Вызывает OutVirtualLoop.VolumeConcurrencyDestinations[DestinationIndex].Init(InAudioDevice.DeviceID, AudioVirtualLoopPrivate::VolumeModulationParameterName, false /* bInIsBuffered */, true /* bInValueNormalized */)
174   Вызывает OutVirtualLoop.VolumeConcurrencyDestinations[DestinationIndex].SetModulators(ModulatorSets[DestinationIndex])
177 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
178   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
179   Если (bChannelEnabled)
181     Если (const FAudioDevice* AudioDevice = ActiveSound->AudioDevice)
183       Операция — UE_TRACE_LOG(Audio, VirtualLoopVirtualize, AudioChannel) << VirtualLoopVirtualize.DeviceId(static_cast<uint32>(AudioDevice->DeviceID)) << VirtualLoopVirtualize.Timestamp(FPlatformTime::Cycles64()) << VirtualLoopVirtualize.PlayOrder(ActiveSound->GetPlayOrder()) << VirtualLoopVirtualize.ComponentId(ActiveSound->GetAudioComponentID()) << VirtualLoopVirtualize.Name(Sound ? *Sound->GetPathName() : TEXT("N/A"))
192 Возвращает true
```

<a id="sym-1318082"></a>

## FAudioVirtualLoop::CalculateUpdateInterval

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 195 · function

```
void FAudioVirtualLoop::CalculateUpdateInterval()
```

AST · строки 195–205

```
197 Вызывает check(ActiveSound)
198 Объявляет — FAudioDevice* AudioDevice = ActiveSound->AudioDevice;
199 Вызывает check(AudioDevice)
201 Объявляет — const float DistanceToListener = AudioDevice->GetDistanceToNearestListener(ActiveSound->Transform.GetLocation());
202 Объявляет — const float DistanceRatio = (DistanceToListener - ActiveSound->MaxDistance) / FMath::Max(VirtualLoopsPerfDistanceCVar, 1.0f);
203 Объявляет — const float DistanceRatioClamped = FMath::Clamp(DistanceRatio, 0.0f, 1.0f);
204 Записывает в UpdateInterval значение FMath::Lerp(VirtualLoopsUpdateRateMinCVar, VirtualLoopsUpdateRateMaxCVar, DistanceRatioClamped)
```

<a id="sym-1318083"></a>

## FAudioVirtualLoop::GetTimeVirtualized

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 207 · function

```
float FAudioVirtualLoop::GetTimeVirtualized() const
```

AST · строки 207–210

```
209 Возвращает TimeVirtualized
```

<a id="sym-1318084"></a>

## FAudioVirtualLoop::GetEffectivePlaybackTimes

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 212 · function

```
const TSortedMap<UPTRINT,float> & FAudioVirtualLoop::GetEffectivePlaybackTimes()
```

Границы Ctags · строки 212–215

```
214 Возвращает EffectivePlaybackTimes
```

<a id="sym-1318085"></a>

## FAudioVirtualLoop::GetUpdateInterval

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 217 · function

```
float FAudioVirtualLoop::GetUpdateInterval() const
```

AST · строки 217–220

```
219 Возвращает UpdateInterval
```

<a id="sym-1318086"></a>

## FAudioVirtualLoop::GetActiveSound

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 222 · function

```
FActiveSound & FAudioVirtualLoop::GetActiveSound()
```

Границы Ctags · строки 222–226

```
224 Вызывает check(ActiveSound)
225 Возвращает *ActiveSound
```

<a id="sym-1318087"></a>

## FAudioVirtualLoop::GetActiveSound

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 228 · function

```
const FActiveSound & FAudioVirtualLoop::GetActiveSound() const
```

Границы Ctags · строки 228–232

```
230 Вызывает check(ActiveSound)
231 Возвращает *ActiveSound
```

<a id="sym-1318088"></a>

## FAudioVirtualLoop::IsEnabled

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 234 · function

```
bool FAudioVirtualLoop::IsEnabled()
```

Результат определяет оператор != для левого операнда bVirtualLoopsEnabledCVar и правого операнда 0.

AST · строки 234–237

```
236 Возвращает bVirtualLoopsEnabledCVar != 0
```

<a id="sym-1318089"></a>

## FAudioVirtualLoop::IsInAudibleRange

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 239 · function

```
bool FAudioVirtualLoop::IsInAudibleRange(const FActiveSound & InActiveSound,const FAudioDevice * InAudioDevice)
```

AST · строки 239–273

```
241 Если (!InActiveSound.bAllowSpatialization)
243   Возвращает true
246 Объявляет — const FAudioDevice* AudioDevice = InAudioDevice;
247 Если (!AudioDevice)
249   Записывает в AudioDevice значение InActiveSound.AudioDevice
251 Вызывает check(AudioDevice)
253 Если (InActiveSound.IsPlayWhenSilent())
255   Возвращает true
258 Объявляет — float DistanceScale = 1.0f;
259 Если (InActiveSound.bHasAttenuationSettings)
262   Если (!InActiveSound.AttenuationSettings.bAttenuate)
264     Возвращает true
267   Записывает в DistanceScale значение InActiveSound.FocusData.DistanceScale
270 Записывает в DistanceScale значение FMath::Max(DistanceScale, UE_KINDA_SMALL_NUMBER)
271 Объявляет — const FVector Location = InActiveSound.Transform.GetLocation();
272 Возвращает AudioDevice->LocationIsAudible(Location, InActiveSound.MaxDistance / DistanceScale)
```

<a id="sym-1318090"></a>

## FAudioVirtualLoop::UpdateFocusData

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 275 · function

```
void FAudioVirtualLoop::UpdateFocusData(float DeltaTime)
```

AST · строки 275–296

```
277 Вызывает check(ActiveSound)
279 Если (!ActiveSound->bHasAttenuationSettings)
281   Завершает вызов без значения
285 Если (!ActiveSound->AttenuationSettings.bAttenuate)
287   Завершает вызов без значения
290 Вызывает check(ActiveSound->AudioDevice)
291 Объявляет — const FAudioDevice& AudioDevice = *ActiveSound->AudioDevice;
292 Объявляет — const int32 ClosestListenerIndex = AudioDevice.FindClosestListenerIndex(ActiveSound->Transform);
294 Объявляет — FAttenuationListenerData ListenerData = FAttenuationListenerData::Create(AudioDevice, ClosestListenerIndex, ActiveSound->Transform, ActiveSound->AttenuationSettings);
295 Вызывает ActiveSound->UpdateFocusData(DeltaTime, ListenerData)
```

<a id="sym-1318091"></a>

## FAudioVirtualLoop::Update

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 298 · function

```
bool FAudioVirtualLoop::Update(float DeltaTime,bool bForceUpdate)
```

AST · строки 298–425

```
300 Вызывает check(ActiveSound)
305 Объявляет — const float DeltaTimePitchCorrected = DeltaTime * ActiveSound->MinCurrentPitch;
306 Обновляет ActiveSound->PlaybackTime операцией += с DeltaTimePitchCorrected
307 Обновляет TimeVirtualized операцией += с DeltaTimePitchCorrected
309 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
310   Обновляет IsVirtualizedPingTimeSec операцией += с DeltaTime
315 Перебор — for (TPair<UPTRINT, float>& Pair : EffectivePlaybackTimes)
317   Объявляет — FWaveInstanceData& Data = WaveInstanceData[Pair.Key];
318   Записывает в Data.EffectivePitch значение ActiveSound->GetPitch()
320   Если (USoundClass* SoundClass = Data.SoundClass)
323     Цикл с условием — while (SoundClass)
325       Обновляет Data.EffectivePitch операцией *= с SoundClass->Properties.Pitch
326       Записывает в SoundClass значение SoundClass->ParentClass
329   Объявляет — float PitchModulationValue = 1.0f;
330   Если (Data.PitchModulationDestination.IsActive())
332     Вызывает Data.PitchModulationDestination.ProcessControl(0.0f)
333     Записывает в PitchModulationValue значение Audio::GetFrequencyMultiplier(Data.PitchModulationDestination.GetValue())
336   Обновляет EffectivePlaybackTimes[Pair.Key] операцией += с DeltaTime * Data.EffectivePitch * PitchModulationValue
339 Объявляет — const float UpdateDelta = TimeSinceLastUpdate + DeltaTime;
340 Если (bForceUpdate)
342   Записывает в TimeSinceLastUpdate значение 0.0f
344 Иначе
344   Если (UpdateInterval > 0.0f)
346     Записывает в TimeSinceLastUpdate значение UpdateDelta
347     Если (UpdateInterval > TimeSinceLastUpdate)
349       Возвращает false
351     Записывает в TimeSinceLastUpdate значение 0.0f
354 Если (!VolumeConcurrencyDestinations.IsEmpty())
356   Объявляет — float MaxModulationVolume = 0.0f;
357   Перебор — for (Audio::FModulationDestination& Destination : VolumeConcurrencyDestinations)
360     Вызывает Destination.ProcessControl(0.0f)
361     Объявляет — const float DestVolume = Destination.GetValue();
362     Если (DestVolume > MaxModulationVolume)
364       Записывает в MaxModulationVolume значение DestVolume
367   Записывает в ActiveSound->MaxSourceModulationValue значение MaxModulationVolume
370 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
371   Вызывает Audio::FAudioDebugger::DrawDebugInfo(*this)
374 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
375   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
376   Если (bChannelEnabled)
378     Если (const FAudioDevice* AudioDevice = ActiveSound->AudioDevice)
380       Объявляет — const USoundBase* Sound = ActiveSound->GetSound();
382       Объявляет — const FTransform& Transform = ActiveSound->Transform;
383       Объявляет — const FVector& Location = Transform.GetLocation();
384       Объявляет — const FRotator Rotator = Transform.GetRotation().Rotator();
386       Если (IsVirtualizedPingTimeSec >= IsVirtualizedPingWaitTimeSec)
388         Операция — UE_TRACE_LOG(Audio, VirtualLoopIsVirtualizedPing, AudioChannel) << VirtualLoopIsVirtualizedPing.DeviceId(static_cast<uint32>(AudioDevice->DeviceID)) << VirtualLoopIsVirtualizedPing.Timestamp(FPlatformTime::Cycles64()) << VirtualLoopIsVirtualizedPing.PlayOrder(ActiveSound->GetPlayOrder()) << VirtualLoopIsVirtualizedPing.ComponentId(ActiveSound->GetAudioComponentID()) << VirtualLoopIsVirtualizedPing.Name(Sound ? *Sound->GetPathName() : TEXT("N/A"))
395         Записывает в IsVirtualizedPingTimeSec значение 0.0f
398       Операция — UE_TRACE_LOG(Audio, VirtualLoopUpdate, AudioChannel) << VirtualLoopUpdate.DeviceId(static_cast<uint32>(AudioDevice->DeviceID)) << VirtualLoopUpdate.Timestamp(FPlatformTime::Cycles64()) << VirtualLoopUpdate.PlayOrder(ActiveSound->GetPlayOrder()) << VirtualLoopUpdate.TimeVirtualized(TimeVirtualized) << VirtualLoopUpdate.PlaybackTime(ActiveSound->PlaybackTime) << VirtualLoopUpdate.UpdateInterval(UpdateInterval) << VirtualLoopUpdate.LocationX(Location.X) << VirtualLoopUpdate.LocationY(Location.Y) << VirtualLoopUpdate.LocationZ(Location.Z) << VirtualLoopUpdate.RotatorPitch(Rotator.Pitch) << VirtualLoopUpdate.RotatorYaw(Rotator.Yaw) << VirtualLoopUpdate.RotatorRoll(Rotator.Roll)
415 Вызывает UpdateFocusData(UpdateDelta)
418 Если (!IsInAudibleRange(*ActiveSound))
420   Вызывает CalculateUpdateInterval()
421   Возвращает false
424 Возвращает true
```

<a id="sym-1318092"></a>

## FAudioVirtualLoop::OnTraceStarted

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 428 · function

```
void FAudioVirtualLoop::OnTraceStarted()
```

AST · строки 428–448

```
431 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
432 Если (bChannelEnabled && ActiveSound)
434   Вызывает check(ActiveSound)
435   Объявляет — const USoundBase* Sound = ActiveSound->GetSound();
436   Вызывает check(Sound)
438   Если (const FAudioDevice* AudioDevice = ActiveSound->AudioDevice)
440     Операция — UE_TRACE_LOG(Audio, VirtualLoopVirtualize, AudioChannel) << VirtualLoopVirtualize.DeviceId(static_cast<uint32>(AudioDevice->DeviceID)) << VirtualLoopVirtualize.Timestamp(FPlatformTime::Cycles64()) << VirtualLoopVirtualize.PlayOrder(ActiveSound->GetPlayOrder()) << VirtualLoopVirtualize.ComponentId(ActiveSound->GetAudioComponentID()) << VirtualLoopVirtualize.Name(Sound ? *Sound->GetPathName() : TEXT("N/A"))
```

<a id="sym-1318093"></a>

## FAudioVirtualLoop::ShouldListenerMoveForceUpdate

Source/Runtime/Engine/Private/AudioVirtualLoop.cpp, строка 451 · function

```
bool FAudioVirtualLoop::ShouldListenerMoveForceUpdate(const FTransform & LastTransform,const FTransform & CurrentTransform)
```

AST · строки 451–456

```
453 Объявляет — const float DistanceSq = FVector::DistSquared(LastTransform.GetTranslation(), CurrentTransform.GetTranslation());
454 Объявляет — const float ForceUpdateDistSq = VirtualLoopsForceUpdateListenerMoveDistanceCVar * VirtualLoopsForceUpdateListenerMoveDistanceCVar;
455 Возвращает DistanceSq > ForceUpdateDistSq
```

<a id="sym-1318094"></a>

## FInteriorSettings::FInteriorSettings

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 17 · function

```
FInteriorSettings::FInteriorSettings()
```

AST · строки 17–28

```
18 Инициализирует — : bIsWorldSettings(false) , ExteriorVolume(1.0f) , ExteriorTime(0.5f) , ExteriorLPF(MAX_FILTER_FREQUENCY) , ExteriorLPFTime(0.5f) , InteriorVolume(1.0f) , InteriorTime(0.5f) , InteriorLPF(MAX_FILTER_FREQUENCY) , InteriorLPFTime(0.5f)
27 Пустое тело функции.
```

<a id="sym-1318095"></a>

## FInteriorSettings::PostSerialize

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 31 · function

```
void FInteriorSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 31–47

```
33 Если (Ar.UEVer() < VER_UE4_USE_LOW_PASS_FILTER_FREQ)
35   Если (InteriorLPF > 0.0f && InteriorLPF < 1.0f)
37     Объявляет — float FilterConstant = 2.0f * FMath::Sin(UE_PI * 6000.0f * InteriorLPF / 48000);
38     Записывает в InteriorLPF значение FilterConstant * MAX_FILTER_FREQUENCY
41   Если (ExteriorLPF > 0.0f && ExteriorLPF < 1.0f)
43     Объявляет — float FilterConstant = 2.0f * FMath::Sin(UE_PI * 6000.0f * ExteriorLPF / 48000);
44     Записывает в ExteriorLPF значение FilterConstant * MAX_FILTER_FREQUENCY
```

<a id="sym-1318096"></a>

## FInteriorSettings::operator ==

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 50 · function

```
bool FInteriorSettings::operator ==(const FInteriorSettings & Other) const
```

AST · строки 50–57

```
52 Возвращает (Other.bIsWorldSettings == bIsWorldSettings) && (Other.ExteriorVolume == ExteriorVolume) && (Other.ExteriorTime == ExteriorTime) && (Other.ExteriorLPF == ExteriorLPF) && (Other.ExteriorLPFTime == ExteriorLPFTime) && (Other.InteriorVolume == InteriorVolume) && (Other.InteriorTime == InteriorTime) && (Other.InteriorLPF == InteriorLPF) && (Other.InteriorLPFTime == InteriorLPFTime)
```

<a id="sym-1318097"></a>

## FInteriorSettings::operator !=

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 59 · function

```
bool FInteriorSettings::operator !=(const FInteriorSettings & Other) const
```

AST · строки 59–62

```
61 Возвращает !(*this == Other)
```

<a id="sym-1318098"></a>

## AAudioVolume::AAudioVolume

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 64 · function

```
AAudioVolume::AAudioVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–74

```
65 Инициализирует — : Super(ObjectInitializer)
67 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
68 Записывает в GetBrushComponent()->bAlwaysCreatePhysicsState значение true
70 Записывает в bColored значение true
71 Записывает в BrushColor значение FColor(255, 255, 0, 255)
73 Записывает в bEnabled значение true
```

<a id="sym-1318099"></a>

## AAudioVolume::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 76 · function

```
void AAudioVolume::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 76–80

```
78 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
79 Вызывает DOREPLIFETIME(AAudioVolume, bEnabled)
```

<a id="sym-1318100"></a>

## FAudioVolumeProxy::FAudioVolumeProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 82 · function

```
FAudioVolumeProxy::FAudioVolumeProxy(const AAudioVolume * AudioVolume)
```

AST · строки 82–92

```
83 Инициализирует — : AudioVolumeID(AudioVolume->GetUniqueID()) , WorldID(AudioVolume->GetWorld()->GetUniqueID()) , Priority(AudioVolume->GetPriority()) , ReverbSettings(AudioVolume->GetReverbSettings()) , InteriorSettings(AudioVolume->GetInteriorSettings()) , SubmixSendSettings(AudioVolume->GetSubmixSendSettings()) , SubmixOverrideSettings(AudioVolume->GetSubmixOverrideSettings()) , BodyInstance(AudioVolume->GetBrushComponent()->GetBodyInstance())
91 Пустое тело функции.
```

<a id="sym-1318101"></a>

## AAudioVolume::AddProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 94 · function

```
void AAudioVolume::AddProxy() const
```

AST · строки 94–113

```
96 Если (UWorld* World = GetWorld())
98   Если (FAudioDeviceHandle AudioDeviceHandle = World->GetAudioDevice())
100     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AddAudioVolumeProxy"), STAT_AudioAddAudioVolumeProxy, STATGROUP_TaskGraphTasks)
102     Объявляет — FAudioVolumeProxy Proxy(this);
104     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceHandle, Proxy]() mutable { if (AudioDeviceHandle) { AudioDeviceHandle->AddAudioVolumeProxy(Proxy); } }, GET_STATID(STAT_AudioAddAudioVolumeProxy))
```

<a id="sym-1318102"></a>

## AAudioVolume::AddProxy::__anon676355a20102

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 105 · function

```
AAudioVolume::AddProxy::__anon676355a20102()
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [AudioDeviceHandle, Proxy]
106 Если (AudioDeviceHandle)
108   Вызывает AudioDeviceHandle->AddAudioVolumeProxy(Proxy)
```

<a id="sym-1318103"></a>

## FAudioDevice::AddAudioVolumeProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 115 · function

```
void FAudioDevice::AddAudioVolumeProxy(const FAudioVolumeProxy & Proxy)
```

AST · строки 115–123

```
117 Вызывает check(IsInAudioThread())
119 Вызывает AudioVolumeProxies.Add(Proxy.AudioVolumeID, Proxy)
120 Вызывает AudioVolumeProxies.ValueSort([](const FAudioVolumeProxy& A, const FAudioVolumeProxy& B) { return A.Priority > B.Priority; })
122 Вызывает InvalidateCachedInteriorVolumes()
```

<a id="sym-1318104"></a>

## FAudioDevice::AddAudioVolumeProxy::__anon676355a20202

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 120 · function

```
FAudioDevice::AddAudioVolumeProxy::__anon676355a20202(const FAudioVolumeProxy& A, const FAudioVolumeProxy& B)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Возвращает A.Priority > B.Priority
```

<a id="sym-1318105"></a>

## AAudioVolume::RemoveProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 126 · function

```
void AAudioVolume::RemoveProxy() const
```

AST · строки 126–146

```
129 Объявляет — UWorld* World = GetWorld();
130 Если (World)
132   Если (FAudioDeviceHandle AudioDeviceHandle = World->GetAudioDevice())
134     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RemoveAudioVolumeProxy"), STAT_AudioRemoveAudioVolumeProxy, STATGROUP_TaskGraphTasks)
136     Объявляет — const uint32 AudioVolumeID = GetUniqueID();
137     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceHandle, AudioVolumeID]() mutable { if (AudioDeviceHandle) { AudioDeviceHandle->RemoveAudioVolumeProxy(AudioVolumeID); } }, GET_STATID(STAT_AudioRemoveAudioVolumeProxy))
```

<a id="sym-1318106"></a>

## AAudioVolume::RemoveProxy::__anon676355a20302

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 138 · function

```
AAudioVolume::RemoveProxy::__anon676355a20302()
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — [AudioDeviceHandle, AudioVolumeID]
139 Если (AudioDeviceHandle)
141   Вызывает AudioDeviceHandle->RemoveAudioVolumeProxy(AudioVolumeID)
```

<a id="sym-1318107"></a>

## FAudioDevice::RemoveAudioVolumeProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 148 · function

```
void FAudioDevice::RemoveAudioVolumeProxy(const uint32 AudioVolumeID)
```

AST · строки 148–155

```
150 Вызывает check(IsInAudioThread())
152 Вызывает AudioVolumeProxies.Remove(AudioVolumeID)
154 Вызывает InvalidateCachedInteriorVolumes()
```

<a id="sym-1318108"></a>

## AAudioVolume::UpdateProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 157 · function

```
void AAudioVolume::UpdateProxy() const
```

AST · строки 157–173

```
159 Если (UWorld* World = GetWorld())
161   Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
163     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.UpdateAudioVolumeProxy"), STAT_AudioUpdateAudioVolumeProxy, STATGROUP_TaskGraphTasks)
165     Объявляет — FAudioVolumeProxy Proxy(this);
167     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, Proxy]() { AudioDevice->UpdateAudioVolumeProxy(Proxy); }, GET_STATID(STAT_AudioUpdateAudioVolumeProxy))
```

<a id="sym-1318109"></a>

## AAudioVolume::UpdateProxy::__anon676355a20402

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 168 · function

```
AAudioVolume::UpdateProxy::__anon676355a20402()
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — [AudioDevice, Proxy]
169 Вызывает AudioDevice->UpdateAudioVolumeProxy(Proxy)
```

<a id="sym-1318110"></a>

## FAudioDevice::UpdateAudioVolumeProxy

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 175 · function

```
void FAudioDevice::UpdateAudioVolumeProxy(const FAudioVolumeProxy & NewProxy)
```

AST · строки 175–193

```
177 Вызывает check(IsInAudioThread())
179 Если (FAudioVolumeProxy* CurrentProxy = AudioVolumeProxies.Find(NewProxy.AudioVolumeID))
181   Объявляет — const float CurrentPriority = CurrentProxy->Priority;
183   Записывает в *CurrentProxy значение NewProxy
186   Записывает в CurrentProxy->bChanged значение true
188   Если (CurrentPriority != NewProxy.Priority)
190     Вызывает AudioVolumeProxies.ValueSort([](const FAudioVolumeProxy& A, const FAudioVolumeProxy& B) { return A.Priority > B.Priority; })
```

<a id="sym-1318111"></a>

## FAudioDevice::UpdateAudioVolumeProxy::__anon676355a20502

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 190 · function

```
FAudioDevice::UpdateAudioVolumeProxy::__anon676355a20502(const FAudioVolumeProxy& A, const FAudioVolumeProxy& B)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Возвращает A.Priority > B.Priority
```

<a id="sym-1318112"></a>

## AAudioVolume::PostUnregisterAllComponents

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 195 · function

```
void AAudioVolume::PostUnregisterAllComponents()
```

AST · строки 195–211

```
198 Вызывает Super::PostUnregisterAllComponents()
201 Если (GetRootComponent())
203   Вызывает GetRootComponent()->TransformUpdated.RemoveAll(this)
205 Вызывает RemoveProxy()
207 Если (UWorld* World = GetWorld())
209   Вызывает World->AudioVolumes.Remove(this)
```

<a id="sym-1318113"></a>

## AAudioVolume::PostRegisterAllComponents

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 213 · function

```
void AAudioVolume::PostRegisterAllComponents()
```

AST · строки 213–227

```
216 Вызывает Super::PostRegisterAllComponents()
218 Вызывает GetRootComponent()->TransformUpdated.AddUObject(this, &AAudioVolume::TransformUpdated)
219 Если (bEnabled)
221   Вызывает AddProxy()
224 Объявляет — UWorld* World = GetWorld();
225 Вызывает World->AudioVolumes.Add(this)
226 Вызывает World->AudioVolumes.Sort([](const AAudioVolume& A, const AAudioVolume& B) { return (A.GetPriority() > B.GetPriority()); })
```

<a id="sym-1318114"></a>

## AAudioVolume::PostRegisterAllComponents::__anon676355a20602

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 226 · function

```
AAudioVolume::PostRegisterAllComponents::__anon676355a20602(const AAudioVolume& A, const AAudioVolume& B)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Возвращает (A.GetPriority() > B.GetPriority())
```

<a id="sym-1318115"></a>

## AAudioVolume::TransformUpdated

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 229 · function

```
void AAudioVolume::TransformUpdated(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

Передаёт управление UpdateProxy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает UpdateProxy()
```

<a id="sym-1318116"></a>

## AAudioVolume::SetEnabled

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 234 · function

```
void AAudioVolume::SetEnabled(const bool bNewEnabled)
```

AST · строки 234–248

```
236 Если (bNewEnabled != bEnabled)
238   Записывает в bEnabled значение bNewEnabled
239   Если (bEnabled)
241     Вызывает AddProxy()
243   Иначе
245     Вызывает RemoveProxy()
```

<a id="sym-1318117"></a>

## AAudioVolume::OnRep_bEnabled

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 250 · function

```
void AAudioVolume::OnRep_bEnabled()
```

AST · строки 250–260

```
252 Если (bEnabled)
254   Вызывает AddProxy()
256 Иначе
258   Вызывает RemoveProxy()
```

<a id="sym-1318118"></a>

## AAudioVolume::SetPriority

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 262 · function

```
void AAudioVolume::SetPriority(const float NewPriority)
```

AST · строки 262–276

```
264 Если (NewPriority != Priority)
266   Записывает в Priority значение NewPriority
267   Если (UWorld* World = GetWorld())
269     Вызывает World->AudioVolumes.Sort([](const AAudioVolume& A, const AAudioVolume& B) { return (A.GetPriority() > B.GetPriority()); })
270     Если (bEnabled)
272       Вызывает UpdateProxy()
```

<a id="sym-1318119"></a>

## AAudioVolume::SetPriority::__anon676355a20702

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 269 · function

```
AAudioVolume::SetPriority::__anon676355a20702(const AAudioVolume& A, const AAudioVolume& B)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает (A.GetPriority() > B.GetPriority())
```

<a id="sym-1318120"></a>

## AAudioVolume::SetInteriorSettings

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 278 · function

```
void AAudioVolume::SetInteriorSettings(const FInteriorSettings & NewInteriorSettings)
```

AST · строки 278–288

```
280 Если (NewInteriorSettings != AmbientZoneSettings)
282   Записывает в AmbientZoneSettings значение NewInteriorSettings
283   Если (bEnabled)
285     Вызывает UpdateProxy()
```

<a id="sym-1318121"></a>

## AAudioVolume::SetSubmixSendSettings

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 290 · function

```
void AAudioVolume::SetSubmixSendSettings(const TArray<FAudioVolumeSubmixSendSettings> & NewSubmixSendSettings)
```

AST · строки 290–297

```
292 Записывает в SubmixSendSettings значение NewSubmixSendSettings
293 Если (bEnabled)
295   Вызывает UpdateProxy()
```

<a id="sym-1318122"></a>

## AAudioVolume::SetSubmixOverrideSettings

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 299 · function

```
void AAudioVolume::SetSubmixOverrideSettings(const TArray<FAudioVolumeSubmixOverrideSettings> & NewSubmixOverrideSettings)
```

AST · строки 299–306

```
301 Записывает в SubmixOverrideSettings значение NewSubmixOverrideSettings
302 Если (bEnabled)
304   Вызывает UpdateProxy()
```

<a id="sym-1318123"></a>

## AAudioVolume::SetReverbSettings

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 308 · function

```
void AAudioVolume::SetReverbSettings(const FReverbSettings & NewReverbSettings)
```

AST · строки 308–318

```
310 Если (NewReverbSettings != Settings)
312   Записывает в Settings значение NewReverbSettings
313   Если (bEnabled)
315     Вызывает UpdateProxy()
```

<a id="sym-1318124"></a>

## AAudioVolume::PostEditChangeProperty

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 322 · function

```
void AAudioVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 322–373

```
324 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
326 Записывает в Settings.Volume значение FMath::Clamp<float>( Settings.Volume, 0.0f, 1.0f )
327 Записывает в AmbientZoneSettings.InteriorTime значение FMath::Max<float>( 0.01f, AmbientZoneSettings.InteriorTime )
328 Записывает в AmbientZoneSettings.InteriorLPFTime значение FMath::Max<float>( 0.01f, AmbientZoneSettings.InteriorLPFTime )
329 Записывает в AmbientZoneSettings.ExteriorTime значение FMath::Max<float>( 0.01f, AmbientZoneSettings.ExteriorTime )
330 Записывает в AmbientZoneSettings.ExteriorLPFTime значение FMath::Max<float>( 0.01f, AmbientZoneSettings.ExteriorLPFTime )
332 Если (PropertyChangedEvent.Property)
334   Объявляет — static FName NAME_Priority = GET_MEMBER_NAME_CHECKED(AAudioVolume, Priority);
335   Объявляет — static FName NAME_Enabled = GET_MEMBER_NAME_CHECKED(AAudioVolume, bEnabled);
336   Объявляет — static FName NAME_ApplyReverb = GET_MEMBER_NAME_CHECKED(FReverbSettings, bApplyReverb);
338   Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
340   Если (PropertyName == NAME_Priority)
342     Если (UWorld* World = GetWorld())
344       Вызывает World->AudioVolumes.Sort([](const AAudioVolume& A, const AAudioVolume& B) { return (A.GetPriority() > B.GetPriority()); })
347   Иначе
347     Если (PropertyName == NAME_Enabled)
349       Если (bEnabled)
351         Вызывает AddProxy()
353       Иначе
355         Вызывает RemoveProxy()
358     Иначе
358       Если (PropertyName == NAME_ApplyReverb)
360         Если (Settings.ReverbEffect)
362           Записывает в Settings.ReverbEffect->bChanged значение true
366   Если (bEnabled)
368     Вызывает UpdateProxy()
```

<a id="sym-1318125"></a>

## AAudioVolume::PostEditChangeProperty::__anon676355a20802

Source/Runtime/Engine/Private/AudioVolume.cpp, строка 344 · function

```
AAudioVolume::PostEditChangeProperty::__anon676355a20802(const AAudioVolume& A, const AAudioVolume& B)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — []
344 Возвращает (A.GetPriority() > B.GetPriority())
```

<a id="sym-1318126"></a>

## ParseWaveFormatHeader

Source/Runtime/Engine/Private/AudioWaveFormatParser.cpp, строка 18 · function

```
bool ParseWaveFormatHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FWaveFormatInfo & OutHeader)
```

AST · строки 18–141

```
20 Если (!InSrcBufferData || InSrcBufferDataSize < sizeof(OutHeader.RiffWaveHeader))
22   Вызывает UE_LOGF(LogAudio, Error, "Failed to parse wave format header. Buffer data was null or empty.")
23   Возвращает false
26 Записывает в OutHeader.DataStartOffset значение 0
28 Объявляет — uint32 CurrByte = 0;
29 Объявляет — uint32 CurrentChunkDataSize = 0;
32 Вызывает FMemory::Memcpy(&OutHeader.RiffWaveHeader, &InSrcBufferData[CurrByte], sizeof(OutHeader.RiffWaveHeader))
34 Обновляет CurrByte операцией += с sizeof(OutHeader.RiffWaveHeader)
37 Если (OutHeader.RiffWaveHeader.ChunkId != CHUNK_ID_RIFF)
39   Вызывает UE_LOGF(LogAudio, Error, "Beginning of wave file was not \"RIFF\"")
40   Возвращает false
44 Если (OutHeader.RiffWaveHeader.TypeId != CHUNK_TYPE_WAVE)
46   Вызывает UE_LOGF(LogAudio, Error, "First wave RIFF chunk is not a \"WAVE\" type")
47   Возвращает false
51 Цикл с условием — while (CurrByte < InSrcBufferDataSize)
54   Объявляет — FChunkHeader ChunkHeader;
55   Вызывает FMemory::Memcpy(&ChunkHeader, &InSrcBufferData[CurrByte], sizeof(FChunkHeader))
58   Обновляет CurrByte операцией += с sizeof(FChunkHeader)
61   Выбор ветви — switch (ChunkHeader.ChunkId)
63     Ветка CHUNK_ID_FMT
65       Записывает в OutHeader.FmtChunkHeader значение ChunkHeader
67       Вызывает FMemory::Memcpy(&OutHeader.FmtChunk, &InSrcBufferData[CurrByte], sizeof(FFormatChunk))
69       Обновляет CurrByte операцией += с sizeof(FFormatChunk)
72       Записывает в CurrentChunkDataSize значение (CurrentChunkDataSize < sizeof(FFormatChunk)) ? 0 : CurrentChunkDataSize - sizeof(FFormatChunk)
74       Выходит из ближайшего цикла или switch — break;
76     Ветка CHUNK_ID_FACT
78       Записывает в OutHeader.FactChunkHeader значение ChunkHeader
79       Вызывает FMemory::Memcpy(&OutHeader.FactChunk, &InSrcBufferData[CurrByte], sizeof(FFactChunk))
81       Обновляет CurrByte операцией += с sizeof(FFactChunk)
84       Записывает в CurrentChunkDataSize значение (CurrentChunkDataSize < sizeof(FFactChunk)) ? 0 : CurrentChunkDataSize - sizeof(FFactChunk)
86       Выходит из ближайшего цикла или switch — break;
88     Ветка CHUNK_ID_DATA
90       Записывает в OutHeader.DataChunkHeader значение ChunkHeader
93       Записывает в OutHeader.DataStartOffset значение CurrByte
95       Записывает в CurrentChunkDataSize значение OutHeader.DataChunkHeader.ChunkDataSize
97       Выходит из ближайшего цикла или switch — break;
99     Ветка CHUNK_ID_SMPL
101       Записывает в OutHeader.SampleChunkHeader значение ChunkHeader
103       Объявляет — uint32 SampleChunkSize = sizeof(FSampleChunk) - sizeof(FSampleLoop)* STREAM_LOOPINFO_MAX;
105       Вызывает FMemory::Memcpy(&OutHeader.SampleChunk, &InSrcBufferData[CurrByte], SampleChunkSize)
107       Обновляет CurrByte операцией += с SampleChunkSize
110       Объявляет — uint32 ReadSize = 0;
111       Если (OutHeader.SampleChunk.SampleLoops <= STREAM_LOOPINFO_MAX)
113         Записывает в ReadSize значение sizeof(FSampleLoop)* OutHeader.SampleChunk.SampleLoops
114         Вызывает FMemory::Memcpy(&OutHeader.SampleChunk.SampleLoop, &InSrcBufferData[CurrByte], ReadSize)
116       Иначе
118         Записывает в ReadSize значение sizeof(FSampleLoop)* STREAM_LOOPINFO_MAX
119         Вызывает FMemory::Memcpy(&OutHeader.SampleChunk.SampleLoop, &InSrcBufferData[CurrByte], ReadSize)
122       Обновляет CurrByte операцией += с ReadSize
124       Записывает в CurrentChunkDataSize значение (CurrentChunkDataSize < sizeof(FSampleChunk)) ? 0 : CurrentChunkDataSize - sizeof(FSampleChunk)
126       Выходит из ближайшего цикла или switch — break;
128     Ветка default
130       Вызывает UE_LOGF(LogAudio, Warning, "Wave file contained unknown RIFF chunk type (%d)", ChunkHeader.ChunkId)
132       Выходит из ближайшего цикла или switch — break;
137   Обновляет CurrByte операцией += с CurrentChunkDataSize
140 Возвращает true
```

<a id="sym-1318127"></a>

## FBasedPosition::FBasedPosition

Source/Runtime/Engine/Private/BasedPosition.cpp, строка 7 · function

```
FBasedPosition::FBasedPosition()
```

AST · строки 7–14

```
8 Инициализирует — : Base(NULL) , Position(ForceInit) , CachedBaseLocation(ForceInit) , CachedBaseRotation(ForceInit) , CachedTransPosition(ForceInit)
13 Пустое тело функции.
```

<a id="sym-1318128"></a>

## FBasedPosition::FBasedPosition

Source/Runtime/Engine/Private/BasedPosition.cpp, строка 16 · function

```
FBasedPosition::FBasedPosition(class AActor * InBase,const FVector & InPosition)
```

Передаёт управление Set с аргументами  InBase, InPosition . Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Set( InBase, InPosition )
```

<a id="sym-1318129"></a>

## operator <<

Source/Runtime/Engine/Private/BasedPosition.cpp, строка 21 · function

```
FArchive & operator <<(FArchive & Ar,FBasedPosition & T)
```

Границы Ctags · строки 21–26

```
23 Операция — Ar << T.Base
24 Операция — Ar << T.Position
25 Возвращает Ar
```

<a id="sym-1318130"></a>

## FBasedPosition::operator *

Source/Runtime/Engine/Private/BasedPosition.cpp, строка 29 · function

```
FVector FBasedPosition::operator *() const
```

AST · строки 29–47

```
31 Если ( Base )
33   Объявляет — const FVector BaseLocation = Base->GetActorLocation();
34   Объявляет — const FRotator BaseRotation = Base->GetActorRotation();
37   Если ( (CachedBaseLocation != BaseLocation) || (CachedBaseRotation != BaseRotation) )
39     Записывает в CachedBaseLocation значение BaseLocation
40     Записывает в CachedBaseRotation значение BaseRotation
41     Записывает в CachedTransPosition значение BaseLocation + FRotationMatrix(BaseRotation).TransformPosition(Position)
44   Возвращает CachedTransPosition
46 Возвращает Position
```

<a id="sym-1318131"></a>

## FBasedPosition::Set

Source/Runtime/Engine/Private/BasedPosition.cpp, строка 49 · function

```
void FBasedPosition::Set(class AActor * InBase,const FVector & InPosition)
```

AST · строки 49–73

```
51 Если ( InPosition.IsNearlyZero() )
53   Записывает в Base значение NULL
54   Записывает в Position значение FVector::ZeroVector
55   Завершает вызов без значения
58 Записывает в Base значение (InBase && InBase->GetRootComponent() && (InBase->GetRootComponent()->Mobility != EComponentMobility::Static)) ? InBase : NULL
59 Если ( Base )
61   Объявляет — const FVector BaseLocation = Base->GetActorLocation();
62   Объявляет — const FRotator BaseRotation = Base->GetActorRotation();
64   Записывает в CachedBaseLocation значение BaseLocation
65   Записывает в CachedBaseRotation значение BaseRotation
66   Записывает в CachedTransPosition значение InPosition
67   Записывает в Position значение FTransform(BaseRotation).InverseTransformPosition(InPosition - BaseLocation)
69 Иначе
71   Записывает в Position значение InPosition
```

<a id="sym-1318132"></a>

## FBasedPosition::Clear

Source/Runtime/Engine/Private/BasedPosition.cpp, строка 75 · function

```
void FBasedPosition::Clear()
```

AST · строки 75–79

```
77 Записывает в Base значение NULL
78 Записывает в Position значение FVector::ZeroVector
```

<a id="sym-1318133"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBatchedElements,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318134"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 20 · prototype

```
FSimpleElementVertex::FSimpleElementVertex()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318135"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 22 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector4f & InPosition,const FVector2f & InTextureCoordinate,const FLinearColor & InColor,const FColor & InHitProxyColor)
```

AST · строки 22–28

```
23 Инициализирует — : Position(InPosition, FVector4f{0.0f, 0.0f, 0.0f, 0.0f}) , TextureCoordinate(InTextureCoordinate) , Color(InColor) , HitProxyIdColor(InHitProxyColor)
27 Пустое тело функции.
```

<a id="sym-1318136"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 30 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector4f & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,const FColor & InHitProxyColor)
```

AST · строки 30–36

```
31 Инициализирует — : Position(InPosition, FVector4f{0.0f, 0.0f, 0.0f, 0.0f}) , TextureCoordinate(InTextureCoordinate) , Color(InColor) , HitProxyIdColor(InHitProxyColor)
35 Пустое тело функции.
```

<a id="sym-1318137"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 38 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector3f & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,const FColor & InHitProxyColor)
```

AST · строки 38–44

```
39 Инициализирует — : Position(FVector4f{ InPosition, 1.0 }, FVector4f{0.0f, 0.0f, 0.0f, 0.0f}) , TextureCoordinate(FVector2f(InTextureCoordinate)) , Color(InColor) , HitProxyIdColor(InHitProxyColor)
43 Пустое тело функции.
```

<a id="sym-1318138"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 46 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector4d & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,const FColor & InHitProxyColor)
```

AST · строки 46–51

```
47 Инициализирует — : Position(InPosition) , TextureCoordinate(InTextureCoordinate) , Color(InColor) , HitProxyIdColor(InHitProxyColor)
51 Пустое тело функции.
```

<a id="sym-1318139"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 53 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector3d & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,const FColor & InHitProxyColor)
```

AST · строки 53–58

```
54 Инициализирует — : Position(InPosition, 1.0) , TextureCoordinate(InTextureCoordinate) , Color(InColor) , HitProxyIdColor(InHitProxyColor)
58 Пустое тело функции.
```

<a id="sym-1318140"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 60 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector4f & InPosition,const FVector2f & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId InHitProxyId)
```

AST · строки 60–63

```
61 Инициализирует — : FSimpleElementVertex(InPosition, InTextureCoordinate, InColor, InHitProxyId.GetColor())
62 Пустое тело функции.
```

<a id="sym-1318141"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 65 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector4f & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId InHitProxyId)
```

AST · строки 65–68

```
66 Инициализирует — : FSimpleElementVertex(InPosition, InTextureCoordinate, InColor, InHitProxyId.GetColor())
67 Пустое тело функции.
```

<a id="sym-1318142"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 70 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector3f & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId InHitProxyId)
```

AST · строки 70–73

```
71 Инициализирует — : FSimpleElementVertex(InPosition, InTextureCoordinate, InColor, InHitProxyId.GetColor())
72 Пустое тело функции.
```

<a id="sym-1318143"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 75 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector4d & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId InHitProxyId)
```

AST · строки 75–78

```
76 Инициализирует — : FSimpleElementVertex(InPosition, InTextureCoordinate, InColor, InHitProxyId.GetColor())
77 Пустое тело функции.
```

<a id="sym-1318144"></a>

## FSimpleElementVertex::FSimpleElementVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 80 · function

```
FSimpleElementVertex::FSimpleElementVertex(const FVector3d & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId InHitProxyId)
```

AST · строки 80–83

```
81 Инициализирует — : FSimpleElementVertex(InPosition, InTextureCoordinate, InColor, InHitProxyId.GetColor())
82 Пустое тело функции.
```

<a id="sym-1318145"></a>

## FSimpleElementVertexDeclaration::FSimpleElementVertexDeclaration

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 85 · prototype

```
FSimpleElementVertexDeclaration::FSimpleElementVertexDeclaration()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318146"></a>

## FSimpleElementVertexDeclaration::FSimpleElementVertexDeclaration

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 86 · prototype

```
FSimpleElementVertexDeclaration::FSimpleElementVertexDeclaration(FSimpleElementVertexDeclaration &&)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318147"></a>

## FSimpleElementVertexDeclaration::~FSimpleElementVertexDeclaration

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 87 · prototype

```
FSimpleElementVertexDeclaration::~FSimpleElementVertexDeclaration()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318148"></a>

## FSimpleElementVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 89 · function

```
void FSimpleElementVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 89–99

```
91 Объявляет — FVertexDeclarationElementList Elements;
92 Объявляет — uint16 Stride = sizeof(FSimpleElementVertex);
93 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSimpleElementVertex, Position.High), VET_Float4, 0, Stride))
94 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSimpleElementVertex, Position.Low), VET_Float4, 1, Stride))
95 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSimpleElementVertex, TextureCoordinate), VET_Float2, 2, Stride))
96 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSimpleElementVertex, Color), VET_Float4, 3, Stride))
97 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSimpleElementVertex, HitProxyIdColor), VET_Color, 4, Stride))
98 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1318149"></a>

## FSimpleElementVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 101 · function

```
void FSimpleElementVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1318150"></a>

## GetBlendModeFilter

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 109 · function

```
EBlendModeFilter::Type GetBlendModeFilter(ESimpleElementBlendMode BlendMode)
```

AST · строки 109–119

```
111 Если (BlendMode == SE_BLEND_Opaque || BlendMode == SE_BLEND_Masked || BlendMode == SE_BLEND_MaskedDistanceField || BlendMode == SE_BLEND_MaskedDistanceFieldShadowed)
113   Возвращает EBlendModeFilter::OpaqueAndMasked
115 Иначе
117   Возвращает EBlendModeFilter::Translucent
```

<a id="sym-1318151"></a>

## FBatchedElements::FBatchedElements

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 121 · function

```
FBatchedElements::FBatchedElements()
```

AST · строки 121–127

```
122 Инициализирует — : WireTriVerts(/*InNeedsCPUAccess*/true) // Keep vertices on buffer creation , MaxMeshIndicesAllowed(GDrawUPIndexCheckCount / sizeof(int32)) // the index buffer is 2 bytes, so make sure we only address 0xFFFF vertices in the index buffer , MaxMeshVerticesAllowed(FMath::Min<uint32>(0xFFFF, GDrawUPVertexCheckCount / sizeof(FSimpleElementVertex)))
126 Пустое тело функции.
```

<a id="sym-1318152"></a>

## FBatchedElements::AddLine

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 129 · function

```
void FBatchedElements::AddLine(const FVector & Start,const FVector & End,const FLinearColor & Color,FHitProxyId HitProxyId,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 129–163

```
132 Объявляет — FLinearColor OpaqueColor(Color);
133 Записывает в OpaqueColor.A значение 1
135 Если (Thickness == 0.0f)
137   Если (DepthBias == 0.0f)
139     Вызывает LineVertices.Emplace(Start, FVector2D::ZeroVector, OpaqueColor, HitProxyId)
140     Вызывает LineVertices.Emplace(End, FVector2D::ZeroVector, OpaqueColor, HitProxyId)
142   Иначе
145     Объявляет — FBatchedWireTris& WireTri = WireTris.AddDefaulted_GetRef();
146     Записывает в WireTri.DepthBias значение DepthBias
147     Вызывает WireTriVerts.Emplace(Start, FVector2D::ZeroVector, OpaqueColor, HitProxyId)
148     Вызывает WireTriVerts.Emplace(End, FVector2D::ZeroVector, OpaqueColor, HitProxyId)
149     Вызывает WireTriVerts.Emplace(End, FVector2D::ZeroVector, OpaqueColor, HitProxyId)
152 Иначе
154   Объявляет — FBatchedThickLines& ThickLine = ThickLines.AddDefaulted_GetRef();
155   Записывает в ThickLine.Start значение Start
156   Записывает в ThickLine.End значение End
157   Записывает в ThickLine.Thickness значение Thickness
158   Записывает в ThickLine.Color значение OpaqueColor
159   Записывает в ThickLine.HitProxyColor значение HitProxyId.GetColor()
160   Записывает в ThickLine.DepthBias значение DepthBias
161   Записывает в ThickLine.bScreenSpace значение bScreenSpace
```

<a id="sym-1318153"></a>

## FBatchedElements::AddTranslucentLine

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 165 · function

```
void FBatchedElements::AddTranslucentLine(const FVector & Start,const FVector & End,const FLinearColor & Color,FHitProxyId HitProxyId,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 165–196

```
167 Если (Thickness == 0.0f)
169   Если (DepthBias == 0.0f)
171     Вызывает LineVertices.Emplace(Start, FVector2D::ZeroVector, Color, HitProxyId)
172     Вызывает LineVertices.Emplace(End, FVector2D::ZeroVector, Color, HitProxyId)
174   Иначе
177     Объявляет — FBatchedWireTris& WireTri = WireTris.AddDefaulted_GetRef();
178     Записывает в WireTri.DepthBias значение DepthBias
179     Вызывает WireTriVerts.Emplace(Start, FVector2D::ZeroVector, Color, HitProxyId)
180     Вызывает WireTriVerts.Emplace(End, FVector2D::ZeroVector, Color, HitProxyId)
181     Вызывает WireTriVerts.Emplace(End, FVector2D::ZeroVector, Color, HitProxyId)
184 Иначе
186   Объявляет — FBatchedThickLines& ThickLine = ThickLines.AddDefaulted_GetRef();
187   Записывает в ThickLine.Start значение Start
188   Записывает в ThickLine.End значение End
189   Записывает в ThickLine.Thickness значение Thickness
190   Записывает в ThickLine.Color значение Color
191   Записывает в ThickLine.HitProxyColor значение HitProxyId.GetColor()
192   Записывает в ThickLine.DepthBias значение DepthBias
193   Записывает в ThickLine.bScreenSpace значение bScreenSpace
```

<a id="sym-1318154"></a>

## FBatchedElements::AddPoint

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 198 · function

```
void FBatchedElements::AddPoint(const FVector & Position,float Size,const FLinearColor & Color,FHitProxyId HitProxyId)
```

AST · строки 198–209

```
201 Объявляет — FLinearColor OpaqueColor(Color);
202 Записывает в OpaqueColor.A значение 1
204 Объявляет — FBatchedPoint& Point = Points.AddDefaulted_GetRef();
205 Записывает в Point.Position значение Position
206 Записывает в Point.Size значение Size
207 Записывает в Point.Color значение OpaqueColor.ToFColor(true)
208 Записывает в Point.HitProxyColor значение HitProxyId.GetColor()
```

<a id="sym-1318155"></a>

## FBatchedElements::AddVertex

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 211 · function

```
int32 FBatchedElements::AddVertex(const FVector4 & InPosition,const FVector2D & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId HitProxyId)
```

AST · строки 211–216

```
213 Объявляет — int32 VertexIndex = MeshVertices.Num();
214 Вызывает MeshVertices.Emplace(InPosition, InTextureCoordinate, InColor, HitProxyId)
215 Возвращает VertexIndex
```

<a id="sym-1318156"></a>

## FBatchedElements::AddVertexf

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 218 · function

```
int32 FBatchedElements::AddVertexf(const FVector4f & InPosition,const FVector2f & InTextureCoordinate,const FLinearColor & InColor,FHitProxyId HitProxyId)
```

AST · строки 218–223

```
220 Объявляет — int32 VertexIndex = MeshVertices.Num();
221 Вызывает MeshVertices.Emplace(InPosition,InTextureCoordinate,InColor,HitProxyId)
222 Возвращает VertexIndex
```

<a id="sym-1318157"></a>

## FBatchedElements::AddTriangle

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 226 · function

```
void FBatchedElements::AddTriangle(int32 V0,int32 V1,int32 V2,const FTexture * Texture,EBlendMode BlendMode)
```

AST · строки 226–252

```
228 Объявляет — ESimpleElementBlendMode SimpleElementBlendMode = SE_BLEND_Opaque;
229 Выбор ветви — switch (BlendMode)
231   Ветка BLEND_Opaque
232     Записывает в SimpleElementBlendMode значение SE_BLEND_Opaque
233     Выходит из ближайшего цикла или switch — break;
234   Ветка BLEND_Masked
235   Ветка BLEND_Translucent
236     Записывает в SimpleElementBlendMode значение SE_BLEND_Translucent
237     Выходит из ближайшего цикла или switch — break;
238   Ветка BLEND_Additive
239     Записывает в SimpleElementBlendMode значение SE_BLEND_Additive
240     Выходит из ближайшего цикла или switch — break;
241   Ветка BLEND_Modulate
242     Записывает в SimpleElementBlendMode значение SE_BLEND_Modulate
243     Выходит из ближайшего цикла или switch — break;
244   Ветка BLEND_AlphaComposite
245     Записывает в SimpleElementBlendMode значение SE_BLEND_AlphaComposite
246     Выходит из ближайшего цикла или switch — break;
247   Ветка BLEND_AlphaHoldout
248     Записывает в SimpleElementBlendMode значение SE_BLEND_AlphaHoldout
249     Выходит из ближайшего цикла или switch — break;
250 Операция — ;
251 Вызывает AddTriangle(V0,V1,V2,Texture,SimpleElementBlendMode)
```

<a id="sym-1318158"></a>

## FBatchedElements::AddTriangle

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 254 · function

```
void FBatchedElements::AddTriangle(int32 V0,int32 V1,int32 V2,const FTexture * Texture,ESimpleElementBlendMode BlendMode,const FDepthFieldGlowInfo & GlowInfo)
```

Передаёт управление AddTriangleExtensive с аргументами  V0, V1, V2, NULL, Texture, BlendMode, GlowInfo . Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает AddTriangleExtensive( V0, V1, V2, NULL, Texture, BlendMode, GlowInfo )
```

<a id="sym-1318159"></a>

## FBatchedElements::AddTriangle

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 260 · function

```
void FBatchedElements::AddTriangle(int32 V0,int32 V1,int32 V2,FBatchedElementParameters * BatchedElementParameters,ESimpleElementBlendMode BlendMode)
```

Передаёт управление AddTriangleExtensive с аргументами  V0, V1, V2, BatchedElementParameters, GWhiteTexture, BlendMode . Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает AddTriangleExtensive( V0, V1, V2, BatchedElementParameters, GWhiteTexture, BlendMode )
```

<a id="sym-1318160"></a>

## FBatchedElements::AddTriangleExtensive

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 266 · function

```
void FBatchedElements::AddTriangleExtensive(int32 V0,int32 V1,int32 V2,FBatchedElementParameters * BatchedElementParameters,const FTexture * Texture,ESimpleElementBlendMode BlendMode,const FDepthFieldGlowInfo & GlowInfo)
```

AST · строки 266–327

```
268 Вызывает check(Texture)
271 Объявляет — FBatchedMeshElement* MeshElement = NULL;
272 Цикл — for(int32 MeshIndex = 0;MeshIndex < MeshElements.Num();MeshIndex++)
274   Объявляет — const FBatchedMeshElement& CurMeshElement = MeshElements[MeshIndex];
275   Если ( CurMeshElement.Texture == Texture && CurMeshElement.BatchedElementParameters.GetReference() == BatchedElementParameters && CurMeshElement.BlendMode == BlendMode && // make sure we are not overflowing on indices (CurMeshElement.Indices.Num()+3) < MaxMeshIndicesAllowed && CurMeshElement.GlowInfo == GlowInfo )
283     Объявляет — int32 DeltaV0 = (V0 - (int32)CurMeshElement.MinVertex);
284     Объявляет — int32 DeltaV1 = (V1 - (int32)CurMeshElement.MinVertex);
285     Объявляет — int32 DeltaV2 = (V2 - (int32)CurMeshElement.MinVertex);
286     Если ( DeltaV0 >= 0 && DeltaV0 < MaxMeshVerticesAllowed && DeltaV1 >= 0 && DeltaV1 < MaxMeshVerticesAllowed && DeltaV2 >= 0 && DeltaV2 < MaxMeshVerticesAllowed )
290       Записывает в MeshElement значение &MeshElements[MeshIndex]
291       Выходит из ближайшего цикла или switch — break;
295 Если (!MeshElement)
298   Если ( FMath::Abs(V0 - V1) >= MaxMeshVerticesAllowed || FMath::Abs(V0 - V2) >= MaxMeshVerticesAllowed )
301     Вызывает UE_LOGF(LogBatchedElements, Warning, "Omitting FBatchedElements::AddTriangle due to sparce vertices V0=%i,V1=%i,V2=%i",V0,V1,V2)
303   Иначе
306     Записывает в MeshElement значение &MeshElements.AddDefaulted_GetRef()
307     Записывает в MeshElement->Texture значение Texture
308     Записывает в MeshElement->BatchedElementParameters значение BatchedElementParameters
309     Записывает в MeshElement->BlendMode значение BlendMode
310     Записывает в MeshElement->GlowInfo значение GlowInfo
311     Записывает в MeshElement->MaxVertex значение V0
313     Записывает в MeshElement->MinVertex значение FMath::Min(FMath::Min(V0,V1),V2)
317 Если ( MeshElement )
320   Вызывает MeshElement->Indices.Add(V0 - MeshElement->MinVertex)
321   Вызывает MeshElement->Indices.Add(V1 - MeshElement->MinVertex)
322   Вызывает MeshElement->Indices.Add(V2 - MeshElement->MinVertex)
325   Записывает в MeshElement->MaxVertex значение FMath::Max(FMath::Max(FMath::Max(V0,(int32)MeshElement->MaxVertex),V1),V2)
```

<a id="sym-1318161"></a>

## FBatchedElements::AddReserveVertices

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 336 · function

```
void FBatchedElements::AddReserveVertices(int32 NumMeshVerts)
```

AST · строки 336–339

```
338 Вызывает MeshVertices.Reserve( MeshVertices.Num() + NumMeshVerts )
```

<a id="sym-1318162"></a>

## FBatchedElements::ReserveVertices

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 341 · function

```
void FBatchedElements::ReserveVertices(int32 NumMeshVerts)
```

Передаёт управление MeshVertices.Reserve с аргументами  NumMeshVerts . Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает MeshVertices.Reserve( NumMeshVerts )
```

<a id="sym-1318163"></a>

## FBatchedElements::AddReserveLines

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 353 · function

```
void FBatchedElements::AddReserveLines(int32 NumLines,bool bDepthBiased,bool bThickLines)
```

AST · строки 353–371

```
355 Если (!bThickLines)
357   Если (!bDepthBiased)
359     Вызывает LineVertices.Reserve(LineVertices.Num() + NumLines * 2)
361   Иначе
363     Вызывает WireTris.Reserve(WireTris.Num() + NumLines)
364     Вызывает WireTriVerts.Reserve(WireTriVerts.Num() + NumLines * 3)
367 Иначе
369   Вызывает ThickLines.Reserve(ThickLines.Num() + NumLines)
```

<a id="sym-1318164"></a>

## FBatchedElements::AddReserveTriangles

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 380 · function

```
void FBatchedElements::AddReserveTriangles(int32 NumMeshTriangles,const FTexture * Texture,ESimpleElementBlendMode BlendMode)
```

AST · строки 380–394

```
382 Цикл — for(int32 MeshIndex = 0;MeshIndex < MeshElements.Num();MeshIndex++)
384   Объявляет — FBatchedMeshElement& CurMeshElement = MeshElements[MeshIndex];
385   Если ( CurMeshElement.Texture == Texture && CurMeshElement.BatchedElementParameters.GetReference() == NULL && CurMeshElement.BlendMode == BlendMode && (CurMeshElement.Indices.Num()+3) < MaxMeshIndicesAllowed )
390     Вызывает CurMeshElement.Indices.Reserve( CurMeshElement.Indices.Num() + NumMeshTriangles )
391     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1318165"></a>

## FBatchedElements::ReserveTriangles

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 396 · function

```
void FBatchedElements::ReserveTriangles(int32 NumMeshTriangles,const FTexture * Texture,ESimpleElementBlendMode BlendMode)
```

AST · строки 396–410

```
398 Цикл — for (int32 MeshIndex = 0; MeshIndex < MeshElements.Num(); MeshIndex++)
400   Объявляет — FBatchedMeshElement& CurMeshElement = MeshElements[MeshIndex];
401   Если (CurMeshElement.Texture == Texture && CurMeshElement.BatchedElementParameters.GetReference() == NULL && CurMeshElement.BlendMode == BlendMode && (CurMeshElement.Indices.Num()+3) < MaxMeshIndicesAllowed)
406     Вызывает CurMeshElement.Indices.Reserve( NumMeshTriangles )
407     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1318166"></a>

## FBatchedElements::AddSprite

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 412 · function

```
void FBatchedElements::AddSprite(const FVector & Position,float SizeX,float SizeY,const FTexture * Texture,const FLinearColor & Color,FHitProxyId HitProxyId,float U,float UL,float V,float VL,uint8 BlendMode,float OpacityMaskRefVal)
```

AST · строки 412–442

```
427 Вызывает check(Texture)
429 Объявляет — FBatchedSprite& Sprite = Sprites.AddDefaulted_GetRef();
430 Записывает в Sprite.Position значение Position
431 Записывает в Sprite.SizeX значение SizeX
432 Записывает в Sprite.SizeY значение SizeY
433 Записывает в Sprite.Texture значение Texture
434 Записывает в Sprite.Color значение Color
435 Записывает в Sprite.HitProxyColor значение HitProxyId.GetColor()
436 Записывает в Sprite.U значение U
437 Записывает в Sprite.UL значение UL == 0.f ? Texture->GetSizeX() : UL
438 Записывает в Sprite.V значение V
439 Записывает в Sprite.VL значение VL == 0.f ? Texture->GetSizeY() : VL
440 Записывает в Sprite.OpacityMaskRefVal значение OpacityMaskRefVal
441 Записывает в Sprite.BlendMode значение BlendMode
```

<a id="sym-1318167"></a>

## SetBlendState

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 445 · function

```
void SetBlendState(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ESimpleElementBlendMode BlendMode)
```

AST · строки 445–506

```
448 Объявляет — static const auto CVarCompositeMode = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HDR.UI.CompositeMode"));
450 Объявляет — const bool bCompositeUI = GRHISupportsHDROutput && CVarCompositeMode && CVarCompositeMode->GetValueOnRenderThread() != 0 && IsHDREnabled();
454 Если (bCompositeUI)
457   Выбор ветви — switch (BlendMode)
459     Ветка SE_BLEND_Translucent
460     Ветка SE_BLEND_TranslucentDistanceField
461     Ветка SE_BLEND_TranslucentDistanceFieldShadowed
462     Ветка SE_BLEND_TranslucentAlphaOnly
463       Записывает в BlendMode значение SE_BLEND_AlphaBlend
464       Выходит из ближайшего цикла или switch — break;
466     Ветка default
468       Выходит из ближайшего цикла или switch — break;
469   Операция — ;
472 Выбор ветви — switch(BlendMode)
474   Ветка SE_BLEND_Opaque
475   Ветка SE_BLEND_Masked
476   Ветка SE_BLEND_MaskedDistanceField
477   Ветка SE_BLEND_MaskedDistanceFieldShadowed
478     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
479     Выходит из ближайшего цикла или switch — break;
480   Ветка SE_BLEND_Translucent
481   Ветка SE_BLEND_TranslucentDistanceField
482   Ветка SE_BLEND_TranslucentDistanceFieldShadowed
483   Ветка SE_BLEND_TranslucentAlphaOnly
484     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
485     Выходит из ближайшего цикла или switch — break;
486   Ветка SE_BLEND_Additive
487     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_One>::GetRHI()
488     Выходит из ближайшего цикла или switch — break;
489   Ветка SE_BLEND_Modulate
490     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_DestColor, BF_Zero>::GetRHI()
491     Выходит из ближайшего цикла или switch — break;
492   Ветка SE_BLEND_AlphaComposite
493     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
494     Выходит из ближайшего цикла или switch — break;
495   Ветка SE_BLEND_AlphaHoldout
496     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_InverseSourceAlpha>::GetRHI()
497     Выходит из ближайшего цикла или switch — break;
498   Ветка SE_BLEND_TranslucentAlphaOnlyWriteAlpha
499   Ветка SE_BLEND_AlphaBlend
500     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
501     Выходит из ближайшего цикла или switch — break;
502   Ветка SE_BLEND_RGBA_MASK_END
503   Ветка SE_BLEND_RGBA_MASK_START
504     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1318168"></a>

## SetHitTestingBlendState

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 509 · function

```
void SetHitTestingBlendState(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ESimpleElementBlendMode BlendMode)
```

AST · строки 509–541

```
511 Выбор ветви — switch(BlendMode)
513   Ветка SE_BLEND_Opaque
514     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
515     Выходит из ближайшего цикла или switch — break;
516   Ветка SE_BLEND_Masked
517   Ветка SE_BLEND_MaskedDistanceField
518   Ветка SE_BLEND_MaskedDistanceFieldShadowed
519     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
520     Выходит из ближайшего цикла или switch — break;
521   Ветка SE_BLEND_AlphaComposite
522   Ветка SE_BLEND_AlphaHoldout
523   Ветка SE_BLEND_AlphaBlend
524   Ветка SE_BLEND_Translucent
525   Ветка SE_BLEND_TranslucentDistanceField
526   Ветка SE_BLEND_TranslucentDistanceFieldShadowed
527   Ветка SE_BLEND_TranslucentAlphaOnly
528   Ветка SE_BLEND_TranslucentAlphaOnlyWriteAlpha
529     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
530     Выходит из ближайшего цикла или switch — break;
531   Ветка SE_BLEND_Additive
532     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
533     Выходит из ближайшего цикла или switch — break;
534   Ветка SE_BLEND_Modulate
535     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
536     Выходит из ближайшего цикла или switch — break;
537   Ветка SE_BLEND_RGBA_MASK_END
538   Ветка SE_BLEND_RGBA_MASK_START
539     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1318169"></a>

## GetPixelShader

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 550 · function

```
TShaderRef<TSimpleElementPixelShader> GetPixelShader(ESimpleElementBlendMode BlendMode,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 550–553

```
552 Возвращает TShaderMapRef<TSimpleElementPixelShader>(GetGlobalShaderMap(FeatureLevel))
```

<a id="sym-1318170"></a>

## FBatchedElements::PrepareShaders

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 558 · function

```
void FBatchedElements::PrepareShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,uint32 StencilRef,ERHIFeatureLevel::Type FeatureLevel,ESimpleElementBlendMode BlendMode,const FDFRelativeViewMatrices & ViewMatrices,FBatchedElementParameters * BatchedElementParameters,const FTexture * Texture,bool bHitTesting,float Gamma,const FDepthFieldGlowInfo * GlowInfo,const FSceneView * View,float OpacityMaskRefVal) const
```

AST · строки 558–827

```
575 Объявляет — FMatrix ColorWeights( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 0) );
580 Объявляет — float GammaToUse = Gamma;
582 Объявляет — ESimpleElementBlendMode MaskedBlendMode = SE_BLEND_Opaque;
584 Если (BlendMode >= SE_BLEND_RGBA_MASK_START && BlendMode <= SE_BLEND_RGBA_MASK_END)
589   Объявляет — FPlane R( 0.0f, 0.0f, 0.0f, 0.0f );
590   Объявляет — FPlane G( 0.0f, 0.0f, 0.0f, 0.0f );
591   Объявляет — FPlane B( 0.0f, 0.0f, 0.0f, 0.0f );
592   Объявляет — FPlane A( 0.0f, 0.0f, 0.0f, 0.0f );
597   Объявляет — uint32 BlendMask = ( ( uint32 )BlendMode ) - SE_BLEND_RGBA_MASK_START;
599   Объявляет — bool bRedChannel = ( BlendMask & ( 1 << 0 ) ) != 0;
600   Объявляет — bool bGreenChannel = ( BlendMask & ( 1 << 1 ) ) != 0;
601   Объявляет — bool bBlueChannel = ( BlendMask & ( 1 << 2 ) ) != 0;
602   Объявляет — bool bAlphaChannel = ( BlendMask & ( 1 << 3 ) ) != 0;
603   Объявляет — bool bDesaturate = ( BlendMask & ( 1 << 4 ) ) != 0;
604   Объявляет — bool bAlphaOnly = bAlphaChannel && !bRedChannel && !bGreenChannel && !bBlueChannel;
605   Объявляет — uint32 NumChannelsOn = ( bRedChannel ? 1 : 0 ) + ( bGreenChannel ? 1 : 0 ) + ( bBlueChannel ? 1 : 0 );
606   Записывает в GammaToUse значение bAlphaOnly? 1.0f: Gamma
609   Если ( bAlphaOnly )
611     Записывает в MaskedBlendMode значение SE_BLEND_Opaque
612     Вызывает SetBlendState(RHICmdList, GraphicsPSOInit, MaskedBlendMode)
614     Записывает в R.W значение G.W = B.W = 1.0f
616   Иначе
618     Записывает в MaskedBlendMode значение !bAlphaChannel ? SE_BLEND_Opaque : SE_BLEND_Translucent
619     Вызывает SetBlendState(RHICmdList, GraphicsPSOInit, MaskedBlendMode)
622     Записывает в R.X значение bRedChannel ? 1.0f : 0.0f
623     Записывает в G.Y значение bGreenChannel ? 1.0f : 0.0f
624     Записывает в B.Z значение bBlueChannel ? 1.0f : 0.0f
625     Записывает в A.W значение bAlphaChannel ? 1.0f : 0.0f
631     Если ( bDesaturate && NumChannelsOn )
633       Объявляет — float ValR, ValG, ValB;
634       Записывает в ValR значение R.X / NumChannelsOn
635       Записывает в ValG значение G.Y / NumChannelsOn
636       Записывает в ValB значение B.Z / NumChannelsOn
637       Записывает в R значение FPlane( ValR, ValG, ValB, 0 )
638       Записывает в G значение FPlane( ValR, ValG, ValB, 0 )
639       Записывает в B значение FPlane( ValR, ValG, ValB, 0 )
643   Записывает в ColorWeights значение FMatrix( R, G, B, A )
646 Если ( BatchedElementParameters != NULL )
649   Объявляет — FMatrix WorldToClip(ViewMatrices.RelativeWorldToClip);
650   Вызывает WorldToClip.SetOrigin(WorldToClip.GetOrigin() + FVector(ViewMatrices.PositionHigh))
651   Вызывает BatchedElementParameters->BindShaders(RHICmdList, GraphicsPSOInit, FeatureLevel, WorldToClip, GammaToUse, ColorWeights, Texture)
653 Иначе
655   Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(FeatureLevel));
657   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
658   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
660   Если (bHitTesting)
662     Вызывает SetHitTestingBlendState(RHICmdList, GraphicsPSOInit, BlendMode)
664     Объявляет — TShaderMapRef<FSimpleElementHitProxyPS> HitTestingPixelShader(GetGlobalShaderMap(FeatureLevel));
665     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение HitTestingPixelShader.GetPixelShader()
667     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
669     Вызывает SetShaderParametersLegacyPS(RHICmdList, HitTestingPixelShader, Texture)
671   Иначе
673     Если (BlendMode == SE_BLEND_Masked)
677       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
679       Если (Texture->bSRGB)
681         Объявляет — auto MaskedPixelShader = GetPixelShader<FSimpleElementMaskedGammaPS_SRGB>(BlendMode, FeatureLevel);
682         Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение MaskedPixelShader.GetPixelShader()
683         Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
686         Вызывает SetShaderParametersLegacyPS(RHICmdList, MaskedPixelShader, View, Texture, Gamma, OpacityMaskRefVal, BlendMode)
688       Иначе
690         Объявляет — auto MaskedPixelShader = GetPixelShader<FSimpleElementMaskedGammaPS_Linear>(BlendMode, FeatureLevel);
691         Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение MaskedPixelShader.GetPixelShader()
693         Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
695         Вызывает SetShaderParametersLegacyPS(RHICmdList, MaskedPixelShader, View, Texture, Gamma, OpacityMaskRefVal, BlendMode)
699     Иначе
699       Если ( BlendMode == SE_BLEND_MaskedDistanceField || BlendMode == SE_BLEND_MaskedDistanceFieldShadowed || BlendMode == SE_BLEND_TranslucentDistanceField || BlendMode == SE_BLEND_TranslucentDistanceFieldShadowed)
705         Объявляет — float AlphaRefVal = OpacityMaskRefVal;
706         Если (BlendMode == SE_BLEND_TranslucentDistanceField || BlendMode == SE_BLEND_TranslucentDistanceFieldShadowed)
710           Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha>::GetRHI()
711           Записывает в AlphaRefVal значение 0.0f
713         Иначе
716           Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
719         Объявляет — TShaderMapRef<FSimpleElementDistanceFieldGammaPS> DistanceFieldPixelShader(GetGlobalShaderMap(FeatureLevel));
720         Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение DistanceFieldPixelShader.GetPixelShader()
722         Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
725         Объявляет — static FVector2D ShadowDirection(-1.0f/Texture->GetSizeX(),-1.0f/Texture->GetSizeY());
726         Объявляет — static FLinearColor ShadowColor(FLinearColor::Black);
727         Объявляет — const float ShadowSmoothWidth = (GBatchedElementSmoothWidth * 2) / Texture->GetSizeX();
729         Объявляет — const bool EnableShadow = ( BlendMode == SE_BLEND_MaskedDistanceFieldShadowed || BlendMode == SE_BLEND_TranslucentDistanceFieldShadowed );
734         Вызывает SetShaderParametersLegacyPS( RHICmdList, DistanceFieldPixelShader, Texture, Gamma, AlphaRefVal, GBatchedElementSmoothWidth, EnableShadow, ShadowDirection, ShadowColor, ShadowSmoothWidth, (GlowInfo != NULL) ? *GlowInfo : FDepthFieldGlowInfo(), BlendMode )
749       Иначе
749         Если (BlendMode == SE_BLEND_TranslucentAlphaOnly || BlendMode == SE_BLEND_TranslucentAlphaOnlyWriteAlpha)
751           Вызывает SetBlendState(RHICmdList, GraphicsPSOInit, BlendMode)
753           Если (FMath::Abs(Gamma - 1.0f) < UE_KINDA_SMALL_NUMBER)
755             Объявляет — auto AlphaOnlyPixelShader = GetPixelShader<FSimpleElementAlphaOnlyPS>(BlendMode, FeatureLevel);
756             Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение AlphaOnlyPixelShader.GetPixelShader()
758             Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
760             Вызывает SetShaderParametersLegacyPS(RHICmdList, AlphaOnlyPixelShader, View, Texture)
762           Иначе
764             Объявляет — auto GammaAlphaOnlyPixelShader = GetPixelShader<FSimpleElementGammaAlphaOnlyPS>(BlendMode, FeatureLevel);
765             Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение GammaAlphaOnlyPixelShader.GetPixelShader()
767             Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
769             Вызывает SetShaderParametersLegacyPS(RHICmdList, GammaAlphaOnlyPixelShader, View, Texture, Gamma, BlendMode)
772         Иначе
772           Если (BlendMode >= SE_BLEND_RGBA_MASK_START && BlendMode <= SE_BLEND_RGBA_MASK_END)
774             Объявляет — TShaderMapRef<FSimpleElementColorChannelMaskPS> ColorChannelMaskPixelShader(GetGlobalShaderMap(FeatureLevel));
775             Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ColorChannelMaskPixelShader.GetPixelShader()
777             Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
779             Вызывает SetShaderParametersLegacyPS(RHICmdList, ColorChannelMaskPixelShader, Texture, ColorWeights, GammaToUse)
781           Иначе
783             Вызывает SetBlendState(RHICmdList, GraphicsPSOInit, BlendMode)
785             Если (FMath::Abs(Gamma - 1.0f) < UE_KINDA_SMALL_NUMBER)
788               Объявляет — TShaderMapRef<FSimpleElementPS> PixelShader(GetGlobalShaderMap(FeatureLevel));
789               Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
791               Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
793               Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, View, Texture)
795             Иначе
798               Объявляет — TShaderRef<FSimpleElementGammaBasePS> BasePixelShader;
802               Если (Texture->bSRGB)
804                 Объявляет — TShaderMapRef<FSimpleElementGammaPS_SRGB> PixelShader_SRGB(GetGlobalShaderMap(FeatureLevel));
805                 Записывает в BasePixelShader значение PixelShader_SRGB
807               Иначе
809                 Объявляет — TShaderMapRef<FSimpleElementGammaPS_Linear> PixelShader_Linear(GetGlobalShaderMap(FeatureLevel));
810                 Записывает в BasePixelShader значение PixelShader_Linear
813               Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение BasePixelShader.GetPixelShader()
814               Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, StencilRef)
816               Вызывает SetShaderParametersLegacyPS(RHICmdList, BasePixelShader, View, Texture, Gamma, BlendMode)
822   Объявляет — const FSceneView* InstancedView = View->GetInstancedSceneView();
823   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, ViewMatrices, InstancedView ? FDFRelativeViewMatrices::Create(InstancedView->ViewMatrices) : ViewMatrices)
```

<a id="sym-1318171"></a>

## FBatchedElements::DrawPointElements

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 829 · function

```
void FBatchedElements::DrawPointElements(FRHICommandList & RHICmdList,const FMatrix & Transform,const uint32 ViewportSizeX,const uint32 ViewportSizeY,const FVector & CameraX,const FVector & CameraY,const uint32 NumInstances) const
```

AST · строки 829–881

```
832 Если ( Points.Num() > 0 )
835   Объявляет — const uint32 NumTris = ((uint32)Points.Num()) * 2;
836   Объявляет — const uint32 NumVertices = NumTris * 3;
839   Если (NumTris > (UINT32_MAX / 3) || NumVertices > UINT32_MAX / sizeof(FSimpleElementVertex))
842     Вызывает UE_LOGF(LogBatchedElements, Error, "Too many points. Will overflow uint32 buffer size. NumPoints: %d", Points.Num())
843     Завершает вызов без значения
846   Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateVertex<FSimpleElementVertex>(TEXT("FBatchedElements_Points"), NumVertices) .AddUsage(EBufferUsageFlags::Volatile) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
852   Объявляет — TRHIBufferInitializer<FSimpleElementVertex> Initializer = RHICmdList.CreateBufferInitializer(Desc);
854   Объявляет — uint32 VertIdx = 0;
855   Цикл — for(int32 PointIndex = 0; PointIndex < Points.Num(); PointIndex++)
858     Объявляет — const FBatchedPoint& Point = Points[PointIndex];
859     Объявляет — FVector4 TransformedPosition = Transform.TransformFVector4(Point.Position);
862     Объявляет — const uint32 ViewportMajorAxis = ViewportSizeX;
863     Объявляет — const FVector WorldPointX = CameraX * Point.Size / ViewportMajorAxis * TransformedPosition.W;
864     Объявляет — const FVector WorldPointY = CameraY * -Point.Size / ViewportMajorAxis * TransformedPosition.W;
866     Записывает в Initializer[VertIdx + 0] значение FSimpleElementVertex(Point.Position + WorldPointX - WorldPointY,FVector2D(1,0),Point.Color,Point.HitProxyColor)
867     Записывает в Initializer[VertIdx + 1] значение FSimpleElementVertex(Point.Position + WorldPointX + WorldPointY,FVector2D(1,1),Point.Color,Point.HitProxyColor)
868     Записывает в Initializer[VertIdx + 2] значение FSimpleElementVertex(Point.Position - WorldPointX - WorldPointY,FVector2D(0,0),Point.Color,Point.HitProxyColor)
869     Записывает в Initializer[VertIdx + 3] значение FSimpleElementVertex(Point.Position + WorldPointX + WorldPointY,FVector2D(1,1),Point.Color,Point.HitProxyColor)
870     Записывает в Initializer[VertIdx + 4] значение FSimpleElementVertex(Point.Position - WorldPointX - WorldPointY,FVector2D(0,0),Point.Color,Point.HitProxyColor)
871     Записывает в Initializer[VertIdx + 5] значение FSimpleElementVertex(Point.Position - WorldPointX + WorldPointY,FVector2D(0,1),Point.Color,Point.HitProxyColor)
873     Обновляет VertIdx операцией += с 6
876   Объявляет — FBufferRHIRef VertexBufferRHI = Initializer.Finalize();
878   Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
879   Вызывает RHICmdList.DrawPrimitive(0, NumTris, NumInstances)
```

<a id="sym-1318172"></a>

## FBatchedElements::CreateProxySceneView

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 883 · function

```
FSceneView FBatchedElements::CreateProxySceneView(const FMatrix & ProjectionMatrix,const FIntRect & ViewRect)
```

AST · строки 883–892

```
885 Объявляет — FSceneViewInitOptions ProxyViewInitOptions;
886 Вызывает ProxyViewInitOptions.SetViewRectangle(ViewRect)
887 Записывает в ProxyViewInitOptions.ViewOrigin значение FVector::ZeroVector
888 Записывает в ProxyViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
889 Записывает в ProxyViewInitOptions.ProjectionMatrix значение ProjectionMatrix
891 Возвращает FSceneView(ProxyViewInitOptions)
```

<a id="sym-1318173"></a>

## FBatchedElements::Draw

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 894 · function

```
bool FBatchedElements::Draw(FRHICommandList & RHICmdList,const FMeshPassProcessorRenderState & DrawRenderState,ERHIFeatureLevel::Type FeatureLevel,const FSceneView & View,bool bHitTesting,float Gamma,EBlendModeFilter::Type Filter,uint32 NumInstances) const
```

AST с фрагментами · строки 894–1469

```
896 Объявляет — const FDFRelativeViewMatrices RelativeMatrices = FDFRelativeViewMatrices::Create(View.ViewMatrices);
897 Объявляет — const FMatrix& WorldToClip = View.ViewMatrices.GetWorldToClip();
898 Объявляет — const FMatrix& ClipToWorld = View.ViewMatrices.GetClipToWorld();
899 Объявляет — const uint32 ViewportSizeX = View.UnscaledViewRect.Width();
900 Объявляет — const uint32 ViewportSizeY = View.UnscaledViewRect.Height();
902 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
903 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
904 Вызывает DrawRenderState.ApplyToPSO(GraphicsPSOInit)
905 Объявляет — uint32 StencilRef = DrawRenderState.GetStencilRef();
907 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
909 Если (UNLIKELY(!FApp::CanEverRender()))
911   Возвращает false
914 Если ( HasPrimsToDraw() )
916   Объявляет — FVector CameraX = ClipToWorld.TransformVector(FVector(1,0,0)).GetSafeNormal();
917   Объявляет — FVector CameraY = ClipToWorld.TransformVector(FVector(0,1,0)).GetSafeNormal();
918   Объявляет — FVector CameraZ = ClipToWorld.TransformVector(FVector(0,0,1)).GetSafeNormal();
920   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
921   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
923   Если ( (LineVertices.Num() > 0 || Points.Num() > 0 || ThickLines.Num() > 0 || WireTris.Num() > 0) && (Filter & EBlendModeFilter::OpaqueAndMasked))
927     Объявляет — FBatchedElementParameters* BatchedElementParameters = NULL;
930     Если ( LineVertices.Num() > 0 )
933       Если (LineVertices.Num() > UINT32_MAX / sizeof(FSimpleElementVertex))
935         Вызывает UE_LOGF(LogBatchedElements, Error, "Too many line vertices. Will overflow uint32 buffer size. LineVertices: %d", LineVertices.Num())
936         Возвращает false
939       Записывает в GraphicsPSOInit.PrimitiveType значение PT_LineList
942       Вызывает PrepareShaders(RHICmdList, GraphicsPSOInit, StencilRef, FeatureLevel, SE_BLEND_Opaque, RelativeMatrices, BatchedElementParameters, GWhiteTexture, bHitTesting, Gamma, NULL, &View)
944       Объявляет — FBufferRHIRef VertexBufferRHI = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("Lines"), BUF_Volatile, MakeConstArrayView(LineVertices));
946       Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
948       Объявляет — int32 MaxVerticesAllowed = ((GDrawUPVertexCheckCount / sizeof(FSimpleElementVertex)) / 2) * 2;
952       Записывает в MaxVerticesAllowed значение FMath::Min(MaxVerticesAllowed, 64 * 1024)
954       Объявляет — int32 MinVertex=0;
955       Объявляет — int32 TotalVerts = (LineVertices.Num() / 2) * 2;
956       Цикл с условием — while( MinVertex < TotalVerts )
958         Объявляет — int32 NumLinePrims = FMath::Min( MaxVerticesAllowed, TotalVerts - MinVertex ) / 2;
959         Вызывает RHICmdList.DrawPrimitive(MinVertex, NumLinePrims, NumInstances)
960         Обновляет MinVertex операцией += с NumLinePrims * 2
963       Вызывает VertexBufferRHI.SafeRelease()
966     Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
969     Вызывает PrepareShaders(RHICmdList, GraphicsPSOInit, StencilRef, FeatureLevel, SE_BLEND_Opaque, RelativeMatrices, BatchedElementParameters, GWhiteTexture, bHitTesting, Gamma, NULL, &View)
972     Вызывает DrawPointElements(RHICmdList, WorldToClip, ViewportSizeX, ViewportSizeY, CameraX, CameraY, NumInstances)
974     Если ( ThickLines.Num() > 0 )
976       Объявляет — float OrthoZoomFactor = 1.0f;
978       Объявляет — const bool bIsPerspective = View.ViewMatrices.GetViewToClip().M[3][3] < 1.0f ? true : false;
979       Если (!bIsPerspective)
981         Записывает в OrthoZoomFactor значение 1.0f / View.ViewMatrices.GetViewToClip().M[0][0]
984       Объявляет — const double CameraScreenXScale = FVector(WorldToClip.TransformVector(CameraX)).Length();
985       Объявляет — const double CameraScreenYScale = FVector(WorldToClip.TransformVector(CameraY)).Length();
987       Объявляет — int32 LineIndex = 0;
988       Объявляет — int32 MaxVerticesAllowed = ((GDrawUPVertexCheckCount / sizeof(FSimpleElementVertex)) / 3) * 3;
992       Записывает в MaxVerticesAllowed значение FMath::Min(MaxVerticesAllowed, 64 * 1024)
994       Объявляет — constexpr int32 TrisPerLine = 4;
995       Объявляет — constexpr int32 VertPerLine = 3 * TrisPerLine;
996       Объявляет — const int32 MaxLinesPerBatch = MaxVerticesAllowed / VertPerLine;
997       Цикл с условием — while (LineIndex < ThickLines.Num())
999         Объявляет — int32 FirstLineThisBatch = LineIndex;
1000         Объявляет — float DepthBiasThisBatch = ThickLines[LineIndex].DepthBias;
1001         Цикл с условием — while (++LineIndex < ThickLines.Num())
1003           Если ((ThickLines[LineIndex].DepthBias != DepthBiasThisBatch) || ((LineIndex - FirstLineThisBatch) >= MaxLinesPerBatch))
1006             Выходит из ближайшего цикла или switch — break;
1009         Объявляет — int32 NumLinesThisBatch = LineIndex - FirstLineThisBatch;
1010         Вызывает check(NumLinesThisBatch > 0)
1012         Объявляет — const bool bEnableMSAA = true;
1013         Объявляет — FRasterizerStateInitializerRHI Initializer(FM_Solid, CM_None, 0, DepthBiasThisBatch, ERasterizerDepthClipMode::DepthClip, bEnableMSAA);
1014         Объявляет — auto RasterState = RHICreateRasterizerState(Initializer);
1015         Записывает в GraphicsPSOInit.RasterizerState значение RasterState.GetReference()
1016         Вызывает PrepareShaders(RHICmdList, GraphicsPSOInit, StencilRef, FeatureLevel, SE_BLEND_AlphaBlend, RelativeMatrices, BatchedElementParameters, GWhiteTexture, bHitTesting, Gamma, NULL, &View)
1018         Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateVertex<FSimpleElementVertex>(TEXT("ThickLines"), VertPerLine * NumLinesThisBatch) .AddUsage(EBufferUsageFlags::Volatile) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
1024         Объявляет — TRHIBufferInitializer<FSimpleElementVertex> InitialData = RHICmdList.CreateBufferInitializer(Desc);
1025         Объявляет — FSimpleElementVertex* ThickVertices = InitialData.GetWritableData();
1027         Объявляет — int32 AddedTris = 0;
1028         Цикл — for (int i = 0; i < NumLinesThisBatch; ++i)
1030           Объявляет — const FBatchedThickLines& Line = ThickLines[FirstLineThisBatch + i];
1031           Объявляет — const double Thickness = FMath::Abs( Line.Thickness );
1033           Объявляет — FVector4 StartClip = WorldToClip.TransformFVector4(Line.Start);
1034           Объявляет — FVector4 EndClip = WorldToClip.TransformFVector4(Line.End);
1037           Объявляет — FVector LineStart = Line.Start;
1038           Объявляет — FVector LineEnd = Line.End;
1039           Объявляет — const double ClipAt = View.NearClippingDistance + UE_DOUBLE_KINDA_SMALL_NUMBER;
1040           Если (bIsPerspective)
1042             Если (StartClip.W < ClipAt && EndClip.W < ClipAt)
1044               Переходит к следующей итерации — continue;
1046             Иначе
1046               Если (StartClip.W < ClipAt)
1048                 Объявляет — double Along = (ClipAt - StartClip.W) / (EndClip.W - StartClip.W);
1049                 Записывает в LineStart значение FMath::Lerp(LineStart, LineEnd, Along)
1050                 Записывает в StartClip значение FMath::Lerp(StartClip, EndClip, Along)
1052               Иначе
1052                 Если (EndClip.W < ClipAt)
1054                   Объявляет — double Along = (ClipAt - EndClip.W) / (StartClip.W - EndClip.W);
1055                   Записывает в LineEnd значение FMath::Lerp(LineEnd, LineStart, Along)
1056                   Записывает в EndClip значение FMath::Lerp(EndClip, StartClip, Along)
1060           Объявляет — const double StartW = StartClip.W;
1061           Объявляет — const double EndW = EndClip.W;
1064           Объявляет — const double ScalingStart = Line.bScreenSpace ? StartW / ViewportSizeX : 1.0;
1065           Объявляет — const double ScalingEnd = Line.bScreenSpace ? EndW / ViewportSizeX : 1.0;
1067           Объявляет — const double CurrentOrthoZoomFactor = Line.bScreenSpace ? OrthoZoomFactor : 1.0;
1069           Объявляет — const double ScreenSpaceScaling = Line.bScreenSpace ? 2.0 : 1.0;
1071           Объявляет — const double StartThickness = Thickness * ScreenSpaceScaling * CurrentOrthoZoomFactor * ScalingStart;
1072           Объявляет — const double EndThickness = Thickness * ScreenSpaceScaling * CurrentOrthoZoomFactor * ScalingEnd;
1088           Объявляет — const double InvStartW = 1.0 / StartW, InvEndW = 1.0 / EndW;
1089           Объявляет — const double ScreenShiftX = EndClip.X * InvEndW - StartClip.X * InvStartW;
1090           Объявляет — const double ScreenShiftY = EndClip.Y * InvEndW - StartClip.Y * InvStartW;
1091           Объявляет — const bool bLineRight = ScreenShiftX >= 0;
1092           Объявляет — const bool bLineUp = ScreenShiftY >= 0;
1095           Объявляет — const double XSign = bLineRight ? 1.0 : -1.0;
1096           Объявляет — const double YSign = bLineUp ? 1.0 : -1.0;
1098           Объявляет — const double RightUVX = (double)bLineRight, LeftUVX = (double)!bLineRight;
1099           Объявляет — const double UpUVY = (double)bLineUp, DownUVY = (double)!bLineUp;
1102           Объявляет — const FVector WorldPointXS = CameraX * (StartThickness * 0.5 * XSign);
1103           Объявляет — const FVector WorldPointYS = CameraY * (StartThickness * 0.5 * YSign);
1104           Объявляет — const FVector WorldPointXE = CameraX * (EndThickness * 0.5 * XSign);
1105           Объявляет — const FVector WorldPointYE = CameraY * (EndThickness * 0.5 * YSign);
1108           Объявляет — FVector S0 = LineStart + WorldPointXS - WorldPointYS;
1109           Объявляет — FVector S1 = LineStart + WorldPointXS + WorldPointYS;
1110           Объявляет — FVector S2 = LineStart - WorldPointXS - WorldPointYS;
1111           Объявляет — FVector S3 = LineStart - WorldPointXS + WorldPointYS;
1113           Объявляет — FVector E0 = LineEnd + WorldPointXE - WorldPointYE;
1114           Объявляет — FVector E1 = LineEnd + WorldPointXE + WorldPointYE;
1115           Объявляет — FVector E2 = LineEnd - WorldPointXE - WorldPointYE;
1116           Объявляет — FVector E3 = LineEnd - WorldPointXE + WorldPointYE;
1119           Объявляет — FVector2D S0UV = FVector2D(RightUVX, DownUVY);
1120           Объявляет — FVector2D S1UV = FVector2D(RightUVX, UpUVY);
1121           Объявляет — FVector2D S2UV = FVector2D(LeftUVX, DownUVY);
1122           Объявляет — FVector2D S3UV = FVector2D(LeftUVX, UpUVY);
1124           Объявляет — FVector2D E0UV = FVector2D(RightUVX, DownUVY);
1125           Объявляет — FVector2D E1UV = FVector2D(RightUVX, UpUVY);
1126           Объявляет — FVector2D E2UV = FVector2D(LeftUVX, DownUVY);
1127           Объявляет — FVector2D E3UV = FVector2D(LeftUVX, UpUVY);
1131           Если (!Line.bScreenSpace)
1142             Объявляет — const double ScreenStartRadius = StartThickness * InvStartW * .5;
1143             Объявляет — const double ScreenEndRadius = EndThickness * InvEndW * .5;
1144             Объявляет — const double RadDiff = ScreenEndRadius - ScreenStartRadius;
1145             Объявляет — const bool bStartIsBigger = RadDiff < 0;
1146             Объявляет — const double AbsRadDiff = bStartIsBigger ? -RadDiff : RadDiff;
1148             Объявляет — bool bOnlyVertical = ScreenShiftX * XSign < AbsRadDiff * CameraScreenXScale, bOnlyHorizontal = ScreenShiftY * YSign < AbsRadDiff * CameraScreenYScale;
1150             Если (bOnlyVertical && bOnlyHorizontal)
1152               Если (bStartIsBigger)
1155                 Записывает в ThickVertices[0] значение FSimpleElementVertex(S0, S0UV, Line.Color, Line.HitProxyColor)
1156                 Записывает в ThickVertices[1] значение FSimpleElementVertex(S1, S1UV, Line.Color, Line.HitProxyColor)
1157                 Записывает в ThickVertices[2] значение FSimpleElementVertex(S2, S2UV, Line.Color, Line.HitProxyColor)
1159                 Записывает в ThickVertices[3] значение FSimpleElementVertex(S2, S2UV, Line.Color, Line.HitProxyColor)
1160                 Записывает в ThickVertices[4] значение FSimpleElementVertex(S1, S1UV, Line.Color, Line.HitProxyColor)
1161                 Записывает в ThickVertices[5] значение FSimpleElementVertex(S3, S3UV, Line.Color, Line.HitProxyColor)
1163               Иначе
1166                 Записывает в ThickVertices[0] значение FSimpleElementVertex(E0, E0UV, Line.Color, Line.HitProxyColor)
1167                 Записывает в ThickVertices[1] значение FSimpleElementVertex(E1, E1UV, Line.Color, Line.HitProxyColor)
1168                 Записывает в ThickVertices[2] значение FSimpleElementVertex(E2, E2UV, Line.Color, Line.HitProxyColor)
1170                 Записывает в ThickVertices[3] значение FSimpleElementVertex(E2, E2UV, Line.Color, Line.HitProxyColor)
1171                 Записывает в ThickVertices[4] значение FSimpleElementVertex(E1, E1UV, Line.Color, Line.HitProxyColor)
1172                 Записывает в ThickVertices[5] значение FSimpleElementVertex(E3, E3UV, Line.Color, Line.HitProxyColor)
1174               Обновляет ThickVertices операцией += с 6
1175               Обновляет AddedTris операцией += с 2
1176               Переходит к следующей итерации — continue;
1178             Иначе
1178               Если (bOnlyVertical)
1180                 Если (bStartIsBigger)
1183                   Записывает в E0 значение S1
1184                   Записывает в E0UV значение S1UV
1186                 Иначе
1189                   Записывает в S3 значение E2
1190                   Записывает в S3UV значение E2UV
1193               Иначе
1193                 Если (bOnlyHorizontal)
1195                   Если (bStartIsBigger)
1198                     Записывает в E3 значение S1
1199                     Записывает в E3UV значение S1UV
1201                   Иначе
1204                     Записывает в S0 значение E2
1205                     Записывает в S0UV значение E2UV
1213           Записывает в ThickVertices[0] значение FSimpleElementVertex(S2, S2UV, Line.Color, Line.HitProxyColor)
1214           Записывает в ThickVertices[1] значение FSimpleElementVertex(S0, S0UV, Line.Color, Line.HitProxyColor)
1215           Записывает в ThickVertices[2] значение FSimpleElementVertex(E0, E0UV, Line.Color, Line.HitProxyColor)
1217           Записывает в ThickVertices[3] значение FSimpleElementVertex(S2, S2UV, Line.Color, Line.HitProxyColor)
1218           Записывает в ThickVertices[4] значение FSimpleElementVertex(E1, E1UV, Line.Color, Line.HitProxyColor)
1219           Записывает в ThickVertices[5] значение FSimpleElementVertex(E0, E0UV, Line.Color, Line.HitProxyColor)
1223           Записывает в ThickVertices[6] значение FSimpleElementVertex(S2, S2UV, Line.Color, Line.HitProxyColor)
1224           Записывает в ThickVertices[7] значение FSimpleElementVertex(E3, E3UV, Line.Color, Line.HitProxyColor)
1225           Записывает в ThickVertices[8] значение FSimpleElementVertex(E1, E1UV, Line.Color, Line.HitProxyColor)
1227           Записывает в ThickVertices[9] значение FSimpleElementVertex(S2, S2UV, Line.Color, Line.HitProxyColor)
1228           Записывает в ThickVertices[10] значение FSimpleElementVertex(S3, S3UV, Line.Color, Line.HitProxyColor)
1229           Записывает в ThickVertices[11] значение FSimpleElementVertex(E3, E3UV, Line.Color, Line.HitProxyColor)
1231           Обновляет ThickVertices операцией += с VertPerLine
1232           Обновляет AddedTris операцией += с 4
1235         Объявляет — FBufferRHIRef VertexBufferRHI = InitialData.Finalize();
1237         Если (AddedTris > 0)
1239           Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
1240           Вызывает RHICmdList.DrawPrimitive(0, AddedTris, NumInstances)
1244       Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
1247     Если (WireTris.Num() > 0)
1249       Вызывает check(WireTriVerts.Num() == WireTris.Num() * 3)
1251       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("WireTris"), WireTriVerts.GetResourceDataSize()) .AddUsage(BUF_Volatile) .SetInitActionResourceArray(&WireTriVerts) .SetInitialState(ERHIAccess::VertexOrIndexBuffer);
1257       Объявляет — FBufferRHIRef VertexBufferRHI = RHICmdList.CreateBuffer(CreateDesc);
1259       Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
1261       Объявляет — const bool bEnableMSAA = true;
1262       Объявляет — FRasterizerStateInitializerRHI Initializer(FM_Wireframe, CM_None, bEnableMSAA);
1264       Объявляет — int32 MaxVerticesAllowed = ((GDrawUPVertexCheckCount / sizeof(FSimpleElementVertex)) / 3) * 3;
1268       Записывает в MaxVerticesAllowed значение FMath::Min(MaxVerticesAllowed, 64 * 1024)
1270       Объявляет — const int32 MaxTrisAllowed = MaxVerticesAllowed / 3;
1272       Объявляет — int32 MinTri=0;
1273       Объявляет — int32 TotalTris = WireTris.Num();
1274       Цикл с условием — while( MinTri < TotalTris )
1276         Объявляет — int32 MaxTri = FMath::Min(MinTri + MaxTrisAllowed, TotalTris);
1277         Объявляет — float DepthBias = WireTris[MinTri].DepthBias;
1278         Цикл — for (int32 i = MinTri + 1; i < MaxTri; ++i)
1280           Если (DepthBias != WireTris[i].DepthBias)
1282             Записывает в MaxTri значение i
1283             Выходит из ближайшего цикла или switch — break;
1287         Записывает в Initializer.DepthBias значение DepthBias
1288         Объявляет — auto RasterState = RHICreateRasterizerState(Initializer);
1289         Записывает в GraphicsPSOInit.RasterizerState значение RasterState.GetReference()
1290         Вызывает PrepareShaders(RHICmdList, GraphicsPSOInit, StencilRef, FeatureLevel, SE_BLEND_Opaque, RelativeMatrices, BatchedElementParameters, GWhiteTexture, bHitTesting, Gamma, NULL, &View)
1292         Объявляет — int32 NumTris = MaxTri - MinTri;
1293         Вызывает RHICmdList.DrawPrimitive(MinTri * 3, NumTris, NumInstances)
1294         Записывает в MinTri значение MaxTri
1296       Вызывает VertexBufferRHI.SafeRelease()
1297       Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
1302   Если ( Sprites.Num() > 0 )
1305     Объявляет — FBatchedElementParameters* BatchedElementParameters = NULL;
1308     Операция — struct FCompareSprite { explicit FCompareSprite(EBlendModeFilter::Type InFilter) : ValidBlendFilter(InFilter) {} FORCEINLINE bool operator()( const FBatchedElements::FBatchedSprite& SpriteA, const FBatchedElements::FBatchedSprite& SpriteB ) const { if (SpriteA.BlendMode != SpriteB.BlendMode) { const bool bBlendAValid = (ValidBlendFilter & SpriteA.BlendMode) != 0; const bool bBlendBValid = (ValidBlendFilter & SpriteB.BlendMode) != 0; if (bBlendAValid != bBlendBValid) return bBlendAValid; // we want valid blend modes to sort in front of invalid blend modes return SpriteA.BlendMode < SpriteB.BlendMode; } return SpriteA.Texture < SpriteB.Texture; } EBlendModeFilter::Type ValidBlendFilter; }
1327     Объявляет — TArray<FBatchedSprite> SortedSprites = Sprites;
1329     Вызывает SortedSprites.Sort(FCompareSprite(Filter))
1333     Объявляет — int32 ValidSpriteCount = 0;
1334     Цикл с условием — while (ValidSpriteCount < SortedSprites.Num() && (Filter & GetBlendModeFilter((ESimpleElementBlendMode)SortedSprites[ValidSpriteCount].BlendMode)))
1337       Операция — ++ValidSpriteCount
1340     Если (ValidSpriteCount > 0)
1343       Если (ValidSpriteCount > UINT32_MAX / sizeof(FSimpleElementVertex) * 6)
1345         Вызывает UE_LOGF(LogBatchedElements, Error, "Too many sprites. Will overflow uint32 buffer size. ValidSpriteCount: %d", ValidSpriteCount)
1346         Возвращает false
1349       Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateVertex<FSimpleElementVertex>(TEXT("Sprites"), ValidSpriteCount * 6) .AddUsage(EBufferUsageFlags::Volatile) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
1355       Объявляет — TRHIBufferInitializer<FSimpleElementVertex> Initializer = RHICmdList.CreateBufferInitializer(Desc);
1356       Объявляет — FSimpleElementVertex* SpriteList = Initializer.GetWritableData();
1358       Цикл — for (int32 SpriteIndex = 0; SpriteIndex < ValidSpriteCount; SpriteIndex++)
1360         Объявляет — const FBatchedSprite& Sprite = SortedSprites[SpriteIndex];
1361         Объявляет — FSimpleElementVertex* Vertex = &SpriteList[SpriteIndex * 6];
1364         Объявляет — const FVector WorldSpriteX = CameraX * Sprite.SizeX;
1365         Объявляет — const FVector WorldSpriteY = CameraY * -Sprite.SizeY * GProjectionSignY;
1367         Объявляет — const float UStart = Sprite.U / Sprite.Texture->GetSizeX();
1368         Объявляет — const float UEnd = (Sprite.U + Sprite.UL) / Sprite.Texture->GetSizeX();
1369         Объявляет — const float VStart = Sprite.V / Sprite.Texture->GetSizeY();
1370         Объявляет — const float VEnd = (Sprite.V + Sprite.VL) / Sprite.Texture->GetSizeY();
1372         Записывает в Vertex[0] значение FSimpleElementVertex(Sprite.Position + WorldSpriteX - WorldSpriteY, FVector2D(UEnd, VStart), Sprite.Color, Sprite.HitProxyColor)
1373         Записывает в Vertex[1] значение FSimpleElementVertex(Sprite.Position + WorldSpriteX + WorldSpriteY, FVector2D(UEnd, VEnd), Sprite.Color, Sprite.HitProxyColor)
1374         Записывает в Vertex[2] значение FSimpleElementVertex(Sprite.Position - WorldSpriteX - WorldSpriteY, FVector2D(UStart, VStart), Sprite.Color, Sprite.HitProxyColor)
1376         Записывает в Vertex[3] значение FSimpleElementVertex(Sprite.Position + WorldSpriteX + WorldSpriteY, FVector2D(UEnd, VEnd), Sprite.Color, Sprite.HitProxyColor)
1377         Записывает в Vertex[4] значение FSimpleElementVertex(Sprite.Position - WorldSpriteX - WorldSpriteY, FVector2D(UStart, VStart), Sprite.Color, Sprite.HitProxyColor)
1378         Записывает в Vertex[5] значение FSimpleElementVertex(Sprite.Position - WorldSpriteX + WorldSpriteY, FVector2D(UStart, VEnd), Sprite.Color, Sprite.HitProxyColor)
1381       Объявляет — FBufferRHIRef VertexBufferRHI = Initializer.Finalize();
1384       Объявляет — const FTexture* CurrentTexture = SortedSprites[0].Texture;
1385       Объявляет — ESimpleElementBlendMode CurrentBlendMode = (ESimpleElementBlendMode)SortedSprites[0].BlendMode;
1386       Объявляет — int32 BatchStartIndex = 0;
1387       Объявляет — float CurrentOpacityMask = SortedSprites[0].OpacityMaskRefVal;
1390       Цикл — for (int32 SpriteIndex = 1; SpriteIndex < ValidSpriteCount + 1; SpriteIndex++)
1393         Если (SpriteIndex == ValidSpriteCount || CurrentTexture != SortedSprites[SpriteIndex].Texture || CurrentBlendMode != SortedSprites[SpriteIndex].BlendMode || CurrentOpacityMask != SortedSprites[SpriteIndex].OpacityMaskRefVal)
1398           Объявляет — const int32 SpriteNum = SpriteIndex - BatchStartIndex;
1399           Объявляет — const int32 BaseVertex = BatchStartIndex * 6;
1400           Объявляет — const int32 PrimCount = SpriteNum * 2;
1401           Вызывает PrepareShaders(RHICmdList, GraphicsPSOInit, StencilRef, FeatureLevel, CurrentBlendMode, RelativeMatrices, BatchedElementParameters, CurrentTexture, bHitTesting, Gamma, NULL, &View, CurrentOpacityMask)
1402           Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
1403           Вызывает RHICmdList.DrawPrimitive(BaseVertex, PrimCount, NumInstances)
1406           Если (SpriteIndex < ValidSpriteCount)
1408             Записывает в BatchStartIndex значение SpriteIndex
1409             Записывает в CurrentTexture значение SortedSprites[SpriteIndex].Texture
1410             Записывает в CurrentBlendMode значение (ESimpleElementBlendMode)SortedSprites[SpriteIndex].BlendMode
1411             Записывает в CurrentOpacityMask значение SortedSprites[SpriteIndex].OpacityMaskRefVal
1415       Вызывает VertexBufferRHI.SafeRelease()
1419   Если ( MeshElements.Num() > 0)
1422     Если (MeshVertices.Num() > UINT32_MAX / sizeof(FSimpleElementVertex))
1424       Вызывает UE_LOGF(LogBatchedElements, Error, "Too many mesh vertices. Will overflow uint32 buffer size. MeshVertices.Num(): %d", MeshVertices.Num())
1425       Возвращает false
1428     Объявляет — FBufferRHIRef VertexBufferRHI = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("MeshElements"), BUF_Volatile, MakeConstArrayView(MeshVertices));
1431     Цикл — for(int32 MeshIndex = 0;MeshIndex < MeshElements.Num();MeshIndex++)
1433       Объявляет — const FBatchedMeshElement& MeshElement = MeshElements[MeshIndex];
1434       Объявляет — const EBlendModeFilter::Type MeshFilter = GetBlendModeFilter(MeshElement.BlendMode);
1437       Если (Filter & MeshFilter)
1440         Вызывает checkf( MeshElement.Texture && MeshElement.Texture->SamplerStateRHI.GetReference(), TEXT("MeshElement.Texture=%p, bInitialized=%d, name=%s"), MeshElement.Texture, MeshElement.Texture ? MeshElement.Texture->IsInitialized() : -1, MeshElement.Texture ? *MeshElement.Texture->GetFriendlyName() : TEXT(""))
1448         Вызывает PrepareShaders(RHICmdList, GraphicsPSOInit, StencilRef, FeatureLevel, MeshElement.BlendMode, RelativeMatrices, MeshElement.BatchedElementParameters, MeshElement.Texture, bHitTesting, Gamma, &MeshElement.GlowInfo, &View)
1450         Объявляет — FBufferRHIRef IndexBufferRHI = UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("MeshElements"), EBufferUsageFlags::Volatile, MakeConstArrayView(MeshElement.Indices));
1453         Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, MeshElement.MinVertex * sizeof(FSimpleElementVertex))
1454         Вызывает RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, MeshElement.MaxVertex - MeshElement.MinVertex + 1, 0, MeshElement.Indices.Num() / 3, NumInstances)
1456         Вызывает IndexBufferRHI.SafeRelease()
1460     Вызывает VertexBufferRHI.SafeRelease()
1463   Возвращает true
1465 Иначе
1467   Возвращает false
```

<a id="sym-1318174"></a>

## FBatchedElements::Draw::FCompareSprite::FCompareSprite

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 1310 · function

```
FBatchedElements::Draw::FCompareSprite::FCompareSprite(EBlendModeFilter::Type InFilter)
```

AST · строки 1310–1310

```
1310 Инициализирует — : ValidBlendFilter(InFilter)
1310 Пустое тело функции.
```

<a id="sym-1318175"></a>

## FBatchedElements::Draw::FCompareSprite::operator ()

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 1312 · function

```
bool FBatchedElements::Draw::FCompareSprite::operator ()(const FBatchedElements::FBatchedSprite & SpriteA,const FBatchedElements::FBatchedSprite & SpriteB) const
```

AST · строки 1312–1322

```
1314 Если (SpriteA.BlendMode != SpriteB.BlendMode)
1316   Объявляет — const bool bBlendAValid = (ValidBlendFilter & SpriteA.BlendMode) != 0;
1317   Объявляет — const bool bBlendBValid = (ValidBlendFilter & SpriteB.BlendMode) != 0;
1318   Если (bBlendAValid != bBlendBValid)
1318     Возвращает bBlendAValid
1319   Возвращает SpriteA.BlendMode < SpriteB.BlendMode
1321 Возвращает SpriteA.Texture < SpriteB.Texture
```

<a id="sym-1318176"></a>

## FBatchedElements::Clear

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 1471 · function

```
void FBatchedElements::Clear()
```

AST · строки 1471–1481

```
1473 Вызывает LineVertices.Empty()
1474 Вызывает Points.Empty()
1475 Вызывает WireTris.Empty()
1476 Вызывает WireTriVerts.Empty()
1477 Вызывает ThickLines.Empty()
1478 Вызывает Sprites.Empty()
1479 Вызывает MeshElements.Empty()
1480 Вызывает MeshVertices.Empty()
```

<a id="sym-1318177"></a>

## FBatchedElements::AddAllocationInfo

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 1483 · function

```
void FBatchedElements::AddAllocationInfo(FAllocationInfo & AllocationInfo) const
```

AST · строки 1483–1493

```
1485 Обновляет AllocationInfo.NumLineVertices операцией += с LineVertices.Num()
1486 Обновляет AllocationInfo.NumPoints операцией += с Points.Num()
1487 Обновляет AllocationInfo.NumWireTris операцией += с WireTris.Num()
1488 Обновляет AllocationInfo.NumWireTriVerts операцией += с WireTriVerts.Num()
1489 Обновляет AllocationInfo.NumThickLines операцией += с ThickLines.Num()
1490 Обновляет AllocationInfo.NumSprites операцией += с Sprites.Num()
1491 Обновляет AllocationInfo.NumMeshElements операцией += с MeshElements.Num()
1492 Обновляет AllocationInfo.NumMeshVertices операцией += с MeshVertices.Num()
```

<a id="sym-1318178"></a>

## FBatchedElements::Reserve

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 1495 · function

```
void FBatchedElements::Reserve(const FAllocationInfo & AllocationInfo)
```

AST · строки 1495–1505

```
1497 Вызывает LineVertices.Reserve(AllocationInfo.NumLineVertices)
1498 Вызывает Points.Reserve(AllocationInfo.NumPoints)
1499 Вызывает WireTris.Reserve(AllocationInfo.NumWireTris)
1500 Вызывает WireTriVerts.Reserve(AllocationInfo.NumWireTriVerts)
1501 Вызывает ThickLines.Reserve(AllocationInfo.NumThickLines)
1502 Вызывает Sprites.Reserve(AllocationInfo.NumSprites)
1503 Вызывает MeshElements.Reserve(AllocationInfo.NumMeshElements)
1504 Вызывает MeshVertices.Reserve(AllocationInfo.NumMeshVertices)
```

<a id="sym-1318179"></a>

## FBatchedElements::Append

Source/Runtime/Engine/Private/BatchedElements.cpp, строка 1507 · function

```
void FBatchedElements::Append(FBatchedElements & Other)
```

AST · строки 1507–1518

```
1509 Вызывает LineVertices.Append(Other.LineVertices)
1510 Вызывает Points.Append(Other.Points)
1511 Вызывает WireTris.Append(Other.WireTris)
1512 Вызывает WireTriVerts.Append(Other.WireTriVerts)
1513 Вызывает ThickLines.Append(Other.ThickLines)
1514 Вызывает Sprites.Append(Other.Sprites)
1515 Вызывает MeshElements.Append(Other.MeshElements)
1516 Вызывает MeshVertices.Append(Other.MeshVertices)
1517 Вызывает Other.Clear()
```

<a id="sym-1318180"></a>

## ABlockingVolume::ABlockingVolume

Source/Runtime/Engine/Private/BlockingVolume.cpp, строка 12 · function

```
ABlockingVolume::ABlockingVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает GetBrushComponent()->SetCanEverAffectNavigation(true)
16 Вызывает GetBrushComponent()->SetCollisionProfileName(InvisibleWall_NAME)
```

<a id="sym-1318181"></a>

## ABlockingVolume::LoadedFromAnotherClass

Source/Runtime/Engine/Private/BlockingVolume.cpp, строка 23 · function

```
void ABlockingVolume::LoadedFromAnotherClass(const FName & OldClassName)
```

AST · строки 23–41

```
25 Вызывает Super::LoadedFromAnotherClass(OldClassName)
27 Если (GetLinkerUEVersion() < VER_UE4_REMOVE_DYNAMIC_VOLUME_CLASSES)
29   Объявляет — static FName DynamicBlockingVolume_NAME("DynamicBlockingVolume");
31   Если (OldClassName == DynamicBlockingVolume_NAME)
33     Записывает в GetBrushComponent()->Mobility значение EComponentMobility::Movable
35     Если (GetBrushComponent()->GetCollisionProfileName() == InvisibleWall_NAME)
37       Вызывает GetBrushComponent()->SetCollisionProfileName(InvisibleWallDynamic_NAME)
```

<a id="sym-1318182"></a>

## ABlockingVolume::PostEditChangeChainProperty

Source/Runtime/Engine/Private/BlockingVolume.cpp, строка 43 · function

```
void ABlockingVolume::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 43–68

```
45 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
48 Объявляет — const FName TailPropName = PropertyChangedEvent.PropertyChain.GetTail()->GetValue()->GetFName();
49 Объявляет — static FName Mobility_NAME("Mobility");
50 Если ( TailPropName == Mobility_NAME )
54   Объявляет — FName CurrentProfileName = GetBrushComponent()->GetCollisionProfileName();
55   Если ( CurrentProfileName == InvisibleWall_NAME || CurrentProfileName == InvisibleWallDynamic_NAME )
58     Если (GetBrushComponent()->Mobility == EComponentMobility::Movable)
60       Вызывает GetBrushComponent()->SetCollisionProfileName(InvisibleWallDynamic_NAME)
62     Иначе
64       Вызывает GetBrushComponent()->SetCollisionProfileName(InvisibleWall_NAME)
```

<a id="sym-1318183"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Blueprint.cpp, строка 57 · prototype

```
DEFINE_LOG_CATEGORY(LogBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1318184"></a>

## UBlueprint::ConformNativeComponents

Source/Runtime/Engine/Private/Blueprint.cpp, строка 69 · function

```
void UBlueprint::ConformNativeComponents()
```

AST · строки 69–128

```
71 Если (UClass* const BlueprintClass = GeneratedClass)
73   Если (AActor* BlueprintCDO = Cast<AActor>(BlueprintClass->GetDefaultObject(false)))
75     Объявляет — TInlineComponentArray<UActorComponent*> OldNativeComponents;
78     Вызывает BlueprintCDO->GetComponents(OldNativeComponents)
80     Объявляет — UClass* const NativeSuperClass = FBlueprintEditorUtils::FindFirstNativeClass(BlueprintClass);
81     Объявляет — AActor* NativeCDO = CastChecked<AActor>(NativeSuperClass->GetDefaultObject(false));
84     Объявляет — TInlineComponentArray<UActorComponent*> NewNativeComponents;
85     Вызывает NativeCDO->GetComponents(NewNativeComponents)
89     Перебор — for (UActorComponent* Component : OldNativeComponents)
91       Если (UActorComponent* NativeComponent = FComponentEditorUtils::FindMatchingComponent(Component, NewNativeComponents))
93         Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Component);
94         Если (SceneComponent == nullptr)
98           Переходит к следующей итерации — continue;
100         Объявляет — USceneComponent* OldNativeParent = Cast<USceneComponent>(FComponentEditorUtils::FindMatchingComponent(SceneComponent->GetAttachParent(), NewNativeComponents));
101         Объявляет — USceneComponent* NativeSceneComponent = CastChecked<USceneComponent>(NativeComponent);
104         Если (OldNativeParent != NativeSceneComponent->GetAttachParent())
106           Объявляет — USceneComponent* NewParent = nullptr;
107           Если (NativeSceneComponent->GetAttachParent() != nullptr)
109             Записывает в NewParent значение CastChecked<USceneComponent>(FComponentEditorUtils::FindMatchingComponent(NativeSceneComponent->GetAttachParent(), OldNativeComponents))
111           Вызывает SceneComponent->SetupAttachment(NewParent, SceneComponent->GetAttachSocketName())
114       Иначе
```

<a id="sym-1318185"></a>

## FBPVariableDescription::FBPVariableDescription

Source/Runtime/Engine/Private/Blueprint.cpp, строка 136 · function

```
FBPVariableDescription::FBPVariableDescription()
```

AST · строки 136–140

```
137 Инициализирует — : PropertyFlags(CPF_Edit) , ReplicationCondition(ELifetimeCondition::COND_None)
139 Пустое тело функции.
```

<a id="sym-1318186"></a>

## FBPVariableDescription::FindMetaDataEntryIndexForKey

Source/Runtime/Engine/Private/Blueprint.cpp, строка 142 · function

```
int32 FBPVariableDescription::FindMetaDataEntryIndexForKey(const FName Key) const
```

AST · строки 142–152

```
144 Цикл — for(int32 i=0; i<MetaDataArray.Num(); i++)
146   Если (MetaDataArray[i].DataKey == Key)
148     Возвращает i
151 Возвращает INDEX_NONE
```

<a id="sym-1318187"></a>

## FBPVariableDescription::HasMetaData

Source/Runtime/Engine/Private/Blueprint.cpp, строка 154 · function

```
bool FBPVariableDescription::HasMetaData(const FName Key) const
```

AST · строки 154–157

```
156 Возвращает FindMetaDataEntryIndexForKey(Key) != INDEX_NONE
```

<a id="sym-1318188"></a>

## FBPVariableDescription::GetMetaData

Source/Runtime/Engine/Private/Blueprint.cpp, строка 160 · function

```
const FString & FBPVariableDescription::GetMetaData(const FName Key) const
```

Границы Ctags · строки 160–165

```
162 Объявляет — int32 EntryIndex = FindMetaDataEntryIndexForKey(Key);
163 Вызывает check(EntryIndex != INDEX_NONE)
164 Возвращает MetaDataArray[EntryIndex].DataValue
```

<a id="sym-1318189"></a>

## FBPVariableDescription::SetMetaData

Source/Runtime/Engine/Private/Blueprint.cpp, строка 167 · function

```
void FBPVariableDescription::SetMetaData(const FName Key,FString Value)
```

AST · строки 167–178

```
169 Объявляет — int32 EntryIndex = FindMetaDataEntryIndexForKey(Key);
170 Если (EntryIndex != INDEX_NONE)
172   Записывает в MetaDataArray[EntryIndex].DataValue значение MoveTemp(Value)
174 Иначе
176   Вызывает MetaDataArray.Emplace( FBPVariableMetaDataEntry(Key, MoveTemp(Value)) )
```

<a id="sym-1318190"></a>

## FBPVariableDescription::RemoveMetaData

Source/Runtime/Engine/Private/Blueprint.cpp, строка 180 · function

```
void FBPVariableDescription::RemoveMetaData(const FName Key)
```

AST · строки 180–187

```
182 Объявляет — int32 EntryIndex = FindMetaDataEntryIndexForKey(Key);
183 Если (EntryIndex != INDEX_NONE)
185   Вызывает MetaDataArray.RemoveAtSwap(EntryIndex)
```

<a id="sym-1318191"></a>

## BlueprintLocalization::GatherForLocalization

Source/Runtime/Engine/Private/Blueprint.cpp, строка 198 · function

```
void BlueprintLocalization::GatherForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 198–273

```
200 Объявляет — const UBlueprintCore* const BlueprintCore = CastChecked<UBlueprintCore>(Object);
203 Объявляет — EPropertyLocalizationGathererTextFlags BlueprintGatherFlags = GatherTextFlags | (bSkipGraphProperties ? EPropertyLocalizationGathererTextFlags::SkipProperties : EPropertyLocalizationGathererTextFlags::ForceEditorOnlyProperties);
205 Ветка препроцессора — #if WITH_EDITOR
206   Если (const UBlueprint* const Blueprint = Cast<UBlueprint>(Object))
209     Объявляет — bool bForceHasScript = !FBlueprintEditorUtils::IsDataOnlyBlueprint(Blueprint);
210     Если (!bForceHasScript)
213       Если (UClass* BlueprintParentClass = Blueprint->ParentClass.Get())
215         Объявляет — TArray<UStruct*> TypesToCheck;
216         Вызывает TypesToCheck.Add(BlueprintParentClass)
218         Объявляет — TSet<UStruct*> TypesChecked;
219         Цикл с условием — while (!bForceHasScript && TypesToCheck.Num() > 0)
221           Объявляет — UStruct* TypeToCheck = TypesToCheck.Pop(EAllowShrinking::No);
222           Вызывает TypesChecked.Add(TypeToCheck)
224           Цикл — for (TFieldIterator<const FProperty> PropIt(TypeToCheck, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); !bForceHasScript && PropIt; ++PropIt)
226             Объявляет — auto ProcessInnerProperty = [&bForceHasScript, &TypesToCheck, &TypesChecked](const FProperty* InProp) -> bool { if (const FTextProperty* TextProp = CastField<const FTextProperty>(InProp)) { bForceHasScript = true; return true; } if (const FStructProperty* StructProp = CastField<const FStructProperty>(InProp)) { if (!TypesChecked.Contains(StructProp->Struct)) { TypesToCheck.Add(StructProp->Struct); } return true; } return false; };
244             Если (!ProcessInnerProperty(*PropIt))
246               Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(*PropIt))
248                 Вызывает ProcessInnerProperty(ArrayProp->Inner)
250               Если (const FMapProperty* MapProp = CastField<const FMapProperty>(*PropIt))
252                 Вызывает ProcessInnerProperty(MapProp->KeyProp)
253                 Вызывает ProcessInnerProperty(MapProp->ValueProp)
255               Если (const FSetProperty* SetProp = CastField<const FSetProperty>(*PropIt))
257                 Вызывает ProcessInnerProperty(SetProp->ElementProp)
265     Если (bForceHasScript)
267       Обновляет BlueprintGatherFlags операцией |= с EPropertyLocalizationGathererTextFlags::ForceHasScript
272 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromObject(BlueprintCore, BlueprintGatherFlags)
```

<a id="sym-1318192"></a>

## BlueprintLocalization::GatherForLocalization::__anon11152e2d0102

Source/Runtime/Engine/Private/Blueprint.cpp, строка 227 · function

```
bool BlueprintLocalization::GatherForLocalization::__anon11152e2d0102(const FProperty* InProp)
```

Лямбда AST · строки 227–242

```
226 Захват лямбды — [&bForceHasScript, &TypesToCheck, &TypesChecked]
228 Если (const FTextProperty* TextProp = CastField<const FTextProperty>(InProp))
230   Записывает в bForceHasScript значение true
231   Возвращает true
233 Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProp))
235   Если (!TypesChecked.Contains(StructProp->Struct))
237     Вызывает TypesToCheck.Add(StructProp->Struct)
239   Возвращает true
241 Возвращает false
```

<a id="sym-1318193"></a>

## UBlueprintCore::UBlueprintCore

Source/Runtime/Engine/Private/Blueprint.cpp, строка 277 · function

```
UBlueprintCore::UBlueprintCore(const FObjectInitializer & ObjectInitializer)
```

AST · строки 277–285

```
278 Инициализирует — : Super(ObjectInitializer)
280 Ветка препроцессора — #if WITH_EDITORONLY_DATA
281   Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback AutomaticRegistrationOfLocalizationGatherer(UBlueprintCore::StaticClass(), &BlueprintLocalization::GatherForLocalization);
284 Записывает в bLegacyNeedToPurgeSkelRefs значение true
```

<a id="sym-1318194"></a>

## UBlueprintCore::Serialize

Source/Runtime/Engine/Private/Blueprint.cpp, строка 287 · function

```
void UBlueprintCore::Serialize(FArchive & Ar)
```

AST · строки 287–341

```
289 Вызывает Super::Serialize(Ar)
291 Ветка препроцессора — #if WITH_EDITOR
292   Вызывает Ar.UsingCustomVersion(FBlueprintsObjectVersion::GUID)
293   Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
295   Если (Ar.IsLoading() && Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::BlueprintGeneratedClassIsAlwaysAuthoritative)
298     Объявляет — bool bLegacyGeneratedClassIsAuthoritative;
299     Операция — Ar << bLegacyGeneratedClassIsAuthoritative
303 Если ((Ar.UEVer() < VER_UE4_BLUEPRINT_SKEL_CLASS_TRANSIENT_AGAIN) && (Ar.UEVer() != VER_UE4_BLUEPRINT_SKEL_TEMPORARY_TRANSIENT))
306   Операция — Ar << SkeletonGeneratedClass
307   Если ( SkeletonGeneratedClass )
310     Вызывает SkeletonGeneratedClass->SetFlags(RF_Transient)
311     Объявляет — TArray<UObject*> SubObjs;
312     Вызывает GetObjectsWithOuter(SkeletonGeneratedClass, SubObjs, EGetObjectsFlags::IncludeNestedObjects)
313     Цикл — for(auto SubObjIt = SubObjs.CreateIterator(); SubObjIt; ++SubObjIt)
315       Вызывает (*SubObjIt)->SetFlags(RF_Transient)
320   Объявляет — bool bSerializeGeneratedClass = true;
321   Если (UBlueprint* BP = Cast<UBlueprint>(this))
323     Записывает в bSerializeGeneratedClass значение !Ar.IsLoading() || !BP->bHasBeenRegenerated
326   Если (bSerializeGeneratedClass)
328     Операция — Ar << GeneratedClass
330   Иначе
330     Если (Ar.IsLoading())
332       Объявляет — UClass* DummyClass = NULL;
333       Операция — Ar << DummyClass
337 Если ( Ar.IsLoading() && !BlueprintGuid.IsValid() )
339   Вызывает GenerateDeterministicGuid()
```

<a id="sym-1318195"></a>

## UBlueprintCore::GenerateDeterministicGuid

Source/Runtime/Engine/Private/Blueprint.cpp, строка 343 · function

```
void UBlueprintCore::GenerateDeterministicGuid()
```

AST · строки 343–356

```
345 Объявляет — FString HashString = GetPathName();
346 Вызывает HashString.Shrink()
347 Вызывает ensure( HashString.Len() )
349 Объявляет — uint32 HashBuffer[ 5 ];
350 Объявляет — uint32 BufferLength = HashString.Len() * sizeof( HashString[0] );
351 Вызывает FSHA1::HashBuffer(*HashString, BufferLength, reinterpret_cast< uint8* >( HashBuffer ))
352 Записывает в BlueprintGuid.A значение HashBuffer[ 1 ]
353 Записывает в BlueprintGuid.B значение HashBuffer[ 2 ]
354 Записывает в BlueprintGuid.C значение HashBuffer[ 3 ]
355 Записывает в BlueprintGuid.D значение HashBuffer[ 4 ]
```

<a id="sym-1318196"></a>

## UBlueprint::UBlueprint

Source/Runtime/Engine/Private/Blueprint.cpp, строка 358 · function

```
UBlueprint::UBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 358–370

```
359 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bRunConstructionScriptOnDrag(true) , bRunConstructionScriptInSequencer(false) , bGenerateConstClass(false) #endif #if WITH_EDITORONLY_DATA , bDuplicatingReadOnly(false) , bCachedDependenciesUpToDate(false)
369 Пустое тело функции.
```

<a id="sym-1318197"></a>

## UBlueprint::PreSave

Source/Runtime/Engine/Private/Blueprint.cpp, строка 385 · function

```
void UBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 385–418

```
387 Вызывает Super::PreSave(ObjectSaveContext)
390 Вызывает UpgradeNotesLog.Reset()
391 Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
393 Если (!TargetPlatform || TargetPlatform->HasEditorOnlyData())
396   Объявляет — EAddOrUpdateBlueprintSearchMetadataFlags Flags = EAddOrUpdateBlueprintSearchMetadataFlags::ForceRecache;
400   Если (CVarBPDisableSearchDataUpdateOnSave.GetValueOnGameThread())
402     Обновляет Flags операцией |= с EAddOrUpdateBlueprintSearchMetadataFlags::ClearCachedValue
407   Объявляет — EFiBVersion OverrideVersion = EFiBVersion::FIB_VER_NONE;
408   Если (CVarBPForceOldSearchDataFormatVersionOnSave.GetValueOnGameThread())
410     Записывает в OverrideVersion значение EFiBVersion::FIB_VER_BASE
414   Вызывает FFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(this, Flags, OverrideVersion)
416   Вызывает FBlueprintEditorUtils::RecompileBeforeSaveIfNeeded(this)
```

<a id="sym-1318198"></a>

## UBlueprint::GetPreloadDependencies

Source/Runtime/Engine/Private/Blueprint.cpp, строка 420 · function

```
void UBlueprint::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 420–430

```
422 Вызывает Super::GetPreloadDependencies(OutDeps)
423 Цикл — for (UClass* ClassIt = ParentClass; (ClassIt != NULL) && !(ClassIt->HasAnyClassFlags(CLASS_Native)); ClassIt = ClassIt->GetSuperClass())
425   Если (ClassIt->ClassGeneratedBy)
427     Вызывает OutDeps.Add(ClassIt->ClassGeneratedBy)
```

<a id="sym-1318199"></a>

## UBlueprint::Serialize

Source/Runtime/Engine/Private/Blueprint.cpp, строка 433 · function

```
void UBlueprint::Serialize(FArchive & Ar)
```

AST · строки 433–517

```
435 Вызывает Super::Serialize(Ar)
437 Ветка препроцессора — #if WITH_EDITORONLY_DATA
438   Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
440   Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_BLUEPRINT_VARS_NOT_READ_ONLY)
443     Цикл — for (int32 i = 0; i < NewVariables.Num(); ++i)
445       Объявляет — FBPVariableDescription& Variable = NewVariables[i];
446       Обновляет Variable.PropertyFlags операцией &= с ~CPF_BlueprintReadOnly
450   Если (Ar.UEVer() < VER_UE4_K2NODE_REFERENCEGUIDS)
452     Цикл — for (int32 Index = 0; Index < NewVariables.Num(); ++Index)
454       Записывает в NewVariables[Index].VarGuid значение FGuid::NewGuid()
459   Если (Ar.IsLoading())
461     Цикл — for (UClass* ClassIt = ParentClass; ClassIt && !ClassIt->HasAnyClassFlags(CLASS_Native); ClassIt = ClassIt->GetSuperClass())
464       Если (ClassIt->ClassGeneratedBy)
466         Вызывает ClassIt->ClassGeneratedBy->ConditionalPreload()
471   Цикл — for (int32 i = 0; i < NewVariables.Num(); ++i)
473     Объявляет — FBPVariableDescription& Variable = NewVariables[i];
477     Если (Ar.UEVer() < VER_UE4_FIX_BLUEPRINT_VARIABLE_FLAGS)
479       Объявляет — const FEdGraphPinType& VarType = Variable.VarType;
481       Объявляет — bool bDisableEditOnTemplate = false;
482       Если (VarType.PinSubCategoryObject.IsValid())
484         Объявляет — const UClass* ClassObject = Cast<UClass>(VarType.PinSubCategoryObject.Get());
486         Если ((ClassObject != NULL) && ClassObject->IsChildOf(AActor::StaticClass()))
489           Записывает в bDisableEditOnTemplate значение true
493       Если (bDisableEditOnTemplate)
495         Обновляет Variable.PropertyFlags операцией |= с CPF_DisableEditOnTemplate
497       Иначе
499         Обновляет Variable.PropertyFlags операцией &= с ~CPF_DisableEditOnTemplate
503     Если (Ar.IsLoading())
506       Вызывает FBlueprintEditorUtils::FixupVariableDescription(this, Variable)
512   Если (!HasAnyFlags(RF_ClassDefaultObject) && Ar.IsPersistent())
514     Вызывает GetOutermost()->ThisShouldLoadUncooked(Ar)
```

<a id="sym-1318200"></a>

## UBlueprint::RenameGeneratedClasses

Source/Runtime/Engine/Private/Blueprint.cpp, строка 521 · function

```
bool UBlueprint::RenameGeneratedClasses(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 521–575

```
523 Объявляет — const bool bRenameGeneratedClasses = !(Flags & REN_SkipGeneratedClasses);
524 Объявляет — const bool bIsTest = Flags & REN_Test;
526 Если (bRenameGeneratedClasses)
528   Объявляет — const auto TryFreeName = [](const FString& NewClassString, UObject* NewOuter, ERenameFlags InFlags) { if (UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), NewOuter, *NewClassString)) { const FName NewName = MakeUniqueObjectName(NewOuter, ExistingObject->GetClass(), *NewClassString); ExistingObject->Rename(*(NewName.ToString()), NewOuter, InFlags | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch); } };
537   Объявляет — FName NewSkelClassName;
538   Объявляет — FName NewGenClassName;
539   Вызывает GetBlueprintClassNames(NewGenClassName, NewSkelClassName, FName(NewName))
541   Объявляет — UPackage* NewTopLevelObjectOuter = NewOuter ? NewOuter->GetOutermost() : nullptr;
543   Если (GeneratedClass != nullptr)
545     Объявляет — const FString NewGenClassNameString = NewGenClassName.ToString();
546     Если (!bIsTest)
548       Вызывает TryFreeName(NewGenClassNameString, NewTopLevelObjectOuter, Flags)
550     Если (!GeneratedClass->Rename(*NewGenClassNameString, NewTopLevelObjectOuter, Flags))
552       Возвращает false
557   Объявляет — const bool bShouldMoveSkeleton = (SkeletonGeneratedClass != nullptr) && (SkeletonGeneratedClass != GeneratedClass);
561   Если (bShouldMoveSkeleton)
563     Объявляет — const FString NewSkelClassNameString = NewSkelClassName.ToString();
564     Если (!bIsTest)
566       Вызывает TryFreeName(NewSkelClassNameString, NewTopLevelObjectOuter, Flags)
568     Если (!SkeletonGeneratedClass->Rename(*NewSkelClassNameString, NewTopLevelObjectOuter, Flags))
570       Возвращает false
574 Возвращает true
```

<a id="sym-1318201"></a>

## UBlueprint::RenameGeneratedClasses::__anon11152e2d0202

Source/Runtime/Engine/Private/Blueprint.cpp, строка 529 · function

```
UBlueprint::RenameGeneratedClasses::__anon11152e2d0202(const FString& NewClassString, UObject* NewOuter, ERenameFlags InFlags)
```

Лямбда AST · строки 529–535

```
528 Захват лямбды — []
530 Если (UObject* ExistingObject = StaticFindObjectFast(UObject::StaticClass(), NewOuter, *NewClassString))
532   Объявляет — const FName NewName = MakeUniqueObjectName(NewOuter, ExistingObject->GetClass(), *NewClassString);
533   Вызывает ExistingObject->Rename(*(NewName.ToString()), NewOuter, InFlags | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
```

<a id="sym-1318202"></a>

## UBlueprint::Rename

Source/Runtime/Engine/Private/Blueprint.cpp, строка 577 · function

```
bool UBlueprint::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 577–613

```
579 Объявляет — const FName OldName = GetFName();
581 Объявляет — TArray<UObject*> LastEditedDocumentsObjects;
582 Если (!(Flags & REN_Test))
584   Вызывает LastEditedDocumentsObjects.Reserve(LastEditedDocuments.Num())
585   Перебор — for (const FEditedDocumentInfo& LastEditedDocument : LastEditedDocuments)
587     Вызывает LastEditedDocumentsObjects.Add(LastEditedDocument.EditedObjectPath.ResolveObject())
592 Если ( !RenameGeneratedClasses(InName, NewOuter, Flags) )
594   Возвращает false
597 Если (Super::Rename( InName, NewOuter, Flags ))
599   Если (!(Flags & REN_Test))
601     Цикл — for (int32 i=0; i<LastEditedDocuments.Num(); i++)
603       Если (LastEditedDocumentsObjects[i])
605         Записывает в LastEditedDocuments[i].EditedObjectPath значение FSoftObjectPath(LastEditedDocumentsObjects[i])
609   Возвращает true
612 Возвращает false
```

<a id="sym-1318203"></a>

## UBlueprint::PostDuplicate

Source/Runtime/Engine/Private/Blueprint.cpp, строка 615 · function

```
void UBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 615–627

```
617 Вызывает Super::PostDuplicate(bDuplicateForPIE)
618 Если ( !bDuplicatingReadOnly )
620   Вызывает FBlueprintEditorUtils::PostDuplicateBlueprint(this, bDuplicateForPIE)
623 Если (GeneratedClass)
625   Вызывает GeneratedClass->GetDefaultObject()->PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1318204"></a>

## UBlueprint::RegenerateClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 629 · function

```
UClass * UBlueprint::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

AST с фрагментами · строки 629–705

```
631 Вызывает LoadModulesRequiredForCompilation()
634 Если (!GeneratedClass || !HasAnyFlags(RF_BeingRegenerated) || bIsRegeneratingOnLoad || bHasBeenRegenerated)
636   Возвращает GeneratedClass
640 Записывает в bIsRegeneratingOnLoad значение true
642 Объявляет — UPackage* Package = GetOutermost();
643 Объявляет — bool bIsPackageDirty = Package ? Package->IsDirty() : false;
645 Объявляет — UClass* GeneratedClassResolved = GeneratedClass;
647 Если (ensure(GeneratedClassResolved->GetDefaultObject(false)))
649   Вызывает UBlueprint::ForceLoadMembers(GeneratedClassResolved)
650   Если (UE::Private::bRunArchetypePostLoadEarly)
652     Вызывает UBlueprint::ForceLoadGraph(GeneratedClassResolved->GetDefaultObject(false))
654   Иначе
656     Вызывает UBlueprint::ForceLoadMembers(GeneratedClassResolved->GetDefaultObject(false))
659 Вызывает UBlueprint::ForceLoadMembers(this)
661 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (auto It = Extensions.CreateIterator();
662 Операция — It
662 Фрагмент с неоднозначным синтаксисом — ++It)
664 Если (!*It)
666   Вызывает It.RemoveCurrent()
670 Перебор — for (UBlueprintExtension* Extension : Extensions)
672   Вызывает ForceLoad(Extension)
673   Вызывает Extension->PreloadObjectsForCompilation(this)
675 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FBlueprintEditorUtils::PreloadConstructionScript( this );
679 Вызывает FBlueprintEditorUtils::LinkExternalDependencies( this )
681 Вызывает FBlueprintEditorUtils::RefreshVariables(this)
684 Если (InheritableComponentHandler)
686   Вызывает InheritableComponentHandler->PreloadAll()
689 Вызывает FBlueprintCompilationManager::NotifyBlueprintLoaded( this )
691 Вызывает FBlueprintEditorUtils::PreloadBlueprintSpecificData( this )
693 Вызывает FBlueprintEditorUtils::UpdateOutOfDateAnimBlueprints(this)
697 Записывает в bIsRegeneratingOnLoad значение false
699 Если ( Package )
701   Вызывает Package->SetDirtyFlag(bIsPackageDirty)
704 Возвращает GeneratedClassResolved
```

<a id="sym-1318205"></a>

## UBlueprint::RemoveChildRedirectors

Source/Runtime/Engine/Private/Blueprint.cpp, строка 707 · function

```
void UBlueprint::RemoveChildRedirectors()
```

AST · строки 707–720

```
709 Объявляет — TArray<UObject*> ChildObjects;
710 Вызывает GetObjectsWithOuter(this, ChildObjects)
711 Перебор — for (UObject* ChildObject : ChildObjects)
713   Если (ChildObject->IsA<UObjectRedirector>())
715     Вызывает ChildObject->ClearFlags(RF_Public|RF_Standalone)
716     Вызывает ChildObject->SetFlags(RF_Transient)
717     Вызывает ChildObject->RemoveFromRoot()
```

<a id="sym-1318206"></a>

## UBlueprint::RemoveGeneratedClasses

Source/Runtime/Engine/Private/Blueprint.cpp, строка 722 · function

```
void UBlueprint::RemoveGeneratedClasses()
```

Передаёт управление FBlueprintEditorUtils::RemoveGeneratedClasses с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает FBlueprintEditorUtils::RemoveGeneratedClasses(this)
```

<a id="sym-1318207"></a>

## UBlueprint::PostLoad

Source/Runtime/Engine/Private/Blueprint.cpp, строка 727 · function

```
void UBlueprint::PostLoad()
```

AST · строки 727–836

```
729 Вызывает Super::PostLoad()
732 Объявляет — struct FScopedRegeneratingOnLoad { UBlueprint& Blueprint; bool bPreviousValue; FScopedRegeneratingOnLoad(UBlueprint& InBlueprint) : Blueprint(InBlueprint) , bPreviousValue(InBlueprint.bIsRegeneratingOnLoad) { // if the blueprint's package is still in the midst of loading, then
			// bIsRegeneratingOnLoad needs to be set to prevent UObject renames
			// from resetting loaders
			Blueprint.bIsRegeneratingOnLoad = true;
			if (UPackage* Package = Blueprint.GetOutermost())
			{
				// checking (Package->LinkerLoad != nullptr) ensures this 
				// doesn't get set when duplicating blueprints (which also calls // PostLoad), and checking RF_WasLoaded makes sure we only // forcefully set bIsRegeneratingOnLoad for blueprints that need // it (ones still actively loading) Blueprint.bIsRegeneratingOnLoad = bPreviousValue || ((Package->GetLinker() != nullptr) && !Package->HasAnyFlags(RF_WasLoaded)); } } ~FScopedRegeneratingOnLoad() { Blueprint.bIsRegeneratingOnLoad = bPreviousValue; } } GuardIsRegeneratingOnLoad(*this);
761 Если (BlueprintSystemVersion < UBlueprint::GetCurrentBlueprintSystemVersion())
763   Записывает в Status значение BS_Error
767 Вызывает FBlueprintEditorUtils::PurgeNullGraphs(this)
769 Ветка препроцессора — #if WITH_EDITOR
771   Вызывает FKismetDebugUtilities::RestoreBreakpointsOnLoad(this)
773 Вызывает Breakpoints_DEPRECATED.Empty()
776 Если ( FBlueprintEditorUtils::SupportsConstructionScript(this) )
778   Если (SimpleConstructionScript == nullptr)
780     Вызывает check(nullptr != GeneratedClass)
781     Записывает в SimpleConstructionScript значение NewObject<USimpleConstructionScript>(GeneratedClass)
782     Вызывает SimpleConstructionScript->SetFlags(RF_Transactional)
784     Объявляет — UBlueprintGeneratedClass* BPGClass = Cast<UBlueprintGeneratedClass>(*GeneratedClass);
785     Если (BPGClass)
787       Записывает в BPGClass->SimpleConstructionScript значение SimpleConstructionScript
790   Иначе
792     Если (!SimpleConstructionScript->HasAnyFlags(RF_Transactional))
794       Вызывает SimpleConstructionScript->SetFlags(RF_Transactional)
800 Вызывает FBlueprintEditorUtils::UpdateRootComponentReference(this)
803 Вызывает FBlueprintEditorUtils::UpdateComponentTemplates(this)
806 Вызывает FBlueprintEditorUtils::ConformCallsToParentFunctions(this)
809 Вызывает FBlueprintEditorUtils::ConformImplementedEvents(this)
812 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(this)
816 Если (GetLinkerCustomVersion(FBlueprintsObjectVersion::GUID) < FBlueprintsObjectVersion::AllowDeletionConformed)
818   Вызывает FBlueprintEditorUtils::ConformAllowDeletionFlag(this)
821 Ветка препроцессора — #if WITH_EDITORONLY_DATA
823   Вызывает FBlueprintEditorUtils::UpdateStalePinWatches(this)
826 Вызывает FStructureEditorUtils::RemoveInvalidStructureMemberVariableFromBlueprint(this)
828 Ветка препроцессора — #if WITH_EDITOR
830   Если (GEditor && GIsEditor && !IsRunningCommandlet())
833     Вызывает FFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(this)
```

<a id="sym-1318208"></a>

## UBlueprint::PostLoad::FScopedRegeneratingOnLoad::FScopedRegeneratingOnLoad

Source/Runtime/Engine/Private/Blueprint.cpp, строка 736 · function

```
UBlueprint::PostLoad::FScopedRegeneratingOnLoad::FScopedRegeneratingOnLoad(UBlueprint & InBlueprint)
```

AST · строки 736–753

```
737 Инициализирует — : Blueprint(InBlueprint) , bPreviousValue(InBlueprint.bIsRegeneratingOnLoad)
743 Записывает в Blueprint.bIsRegeneratingOnLoad значение true
744 Если (UPackage* Package = Blueprint.GetOutermost())
751   Записывает в Blueprint.bIsRegeneratingOnLoad значение bPreviousValue || ((Package->GetLinker() != nullptr) && !Package->HasAnyFlags(RF_WasLoaded))
```

<a id="sym-1318209"></a>

## UBlueprint::PostLoad::FScopedRegeneratingOnLoad::~FScopedRegeneratingOnLoad

Source/Runtime/Engine/Private/Blueprint.cpp, строка 754 · function

```
UBlueprint::PostLoad::FScopedRegeneratingOnLoad::~FScopedRegeneratingOnLoad()
```

Выполняет присваивание Blueprint.bIsRegeneratingOnLoad из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 754–757

```
756 Записывает в Blueprint.bIsRegeneratingOnLoad значение bPreviousValue
```

<a id="sym-1318210"></a>

## UBlueprint::DeclareConstructClasses

Source/Runtime/Engine/Private/Blueprint.cpp, строка 839 · function

```
void UBlueprint::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 839–843

```
841 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
842 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UObjectRedirector::StaticClass()))
```

<a id="sym-1318211"></a>

## UBlueprint::DebuggingWorldRegistrationHelper

Source/Runtime/Engine/Private/Blueprint.cpp, строка 847 · function

```
void UBlueprint::DebuggingWorldRegistrationHelper(UObject * ObjectProvidingWorld,UObject * ValueToRegister)
```

AST · строки 847–880

```
849 Если (ObjectProvidingWorld != NULL)
852   Объявляет — UWorld* ObjWorld = NULL;
853   Объявляет — UObject* ObjOuter = ObjectProvidingWorld->GetOuter();
854   Цикл с условием — while (ObjOuter != NULL)
856     Записывает в ObjWorld значение Cast<UWorld>(ObjOuter)
857     Если (ObjWorld != NULL)
859       Выходит из ближайшего цикла или switch — break;
862     Записывает в ObjOuter значение ObjOuter->GetOuter()
866   Если (ObjWorld == NULL)
868     Записывает в ObjWorld значение ObjectProvidingWorld->GetWorld()
871   Если (ObjWorld != NULL)
873     Если ( !ObjWorld->HasAnyFlags(RF_BeginDestroyed))
875       Вызывает ObjWorld->NotifyOfBlueprintDebuggingAssociation(this, ValueToRegister)
877     Вызывает OnSetObjectBeingDebuggedDelegate.Broadcast(ValueToRegister)
```

<a id="sym-1318212"></a>

## UBlueprint::ForceLoadGraph

Source/Runtime/Engine/Private/Blueprint.cpp, строка 882 · function

```
void UBlueprint::ForceLoadGraph(UObject * Object)
```

AST · строки 882–936

```
885 Объявляет — TArray<UObject*> ReachableInnerObjects;
886 Вызывает ReachableInnerObjects.Add(Object)
887 Объявляет — FReferenceFinder InnerCollector(ReachableInnerObjects, Object, false, true, true, true);
888 Вызывает InnerCollector.FindReferences(Object)
891 Объявляет — TSet<UObject*> LoadedObjects;
892 Объявляет — TArray<UObject*> NewObjects = ReachableInnerObjects;
893 Цикл с условием — while(NewObjects.Num())
895   Вызывает LoadedObjects.Append(NewObjects)
896   Объявляет — TArray<UObject*> ExternalObjects;
897   Перебор — for(UObject* InnerObject : NewObjects)
899     Вызывает ForceLoad(InnerObject)
901   Объявляет — TArray<UObject*> ReachableObjects;
902   Перебор — for(UObject* InnerObject : NewObjects)
904     Объявляет — FReferenceFinder ComponentCollector(ReachableObjects, nullptr, false, true, true);
905     Вызывает ComponentCollector.FindReferences(InnerObject)
908   Вызывает NewObjects.Reset()
909   Перебор — for(UObject* ReachableObject : ReachableObjects) //-V1078
911     Если (LoadedObjects.Contains(ReachableObject))
913       Переходит к следующей итерации — continue;
916     Если (ReachableObject->HasAnyFlags(RF_WasLoaded) && !ReachableObject->HasAnyFlags(RF_LoadCompleted))
918       Вызывает NewObjects.Add(ReachableObject)
920     Иначе
924       Объявляет — TArray<UObject*> SubObjs;
925       Вызывает GetObjectsWithOuter(ReachableObject, SubObjs, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
926       Перебор — for(UObject* SubObj : SubObjs)
928         Если (SubObj->HasAnyFlags(RF_WasLoaded) && !SubObj->HasAnyFlags(RF_LoadCompleted))
930           Вызывает NewObjects.Add(SubObj)
```

<a id="sym-1318213"></a>

## UBlueprint::OnCookEvent

Source/Runtime/Engine/Private/Blueprint.cpp, строка 939 · function

```
void UBlueprint::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 939–955

```
941 Объявляет — using namespace UE::Cook;
942 Вызывает Super::OnCookEvent(CookEvent, CookContext)
944 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
946   Объявляет — static bool bIgnoreBlueprintCookDependencies = FParse::Param(FCommandLine::Get(), TEXT("IgnoreBlueprintCookDependencies"));
947   Если (bIgnoreBlueprintCookDependencies)
949     Завершает вызов без значения
952   Вызывает CookContext.AddLoadBuildDependency( UE::Private::BlueprintDependencies::RecordCookDependencies(this))
```

<a id="sym-1318214"></a>

## UBlueprint::GetBlueprintClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 958 · function

```
UClass * UBlueprint::GetBlueprintClass() const
```

Возвращает результат UBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–961

```
960 Возвращает UBlueprintGeneratedClass::StaticClass()
```

<a id="sym-1318215"></a>

## UBlueprint::GetDefaultCompileOptions

Source/Runtime/Engine/Private/Blueprint.cpp, строка 963 · function

```
EBlueprintCompileOptions UBlueprint::GetDefaultCompileOptions() const
```

AST · строки 963–966

```
965 Возвращает EBlueprintCompileOptions::None
```

<a id="sym-1318216"></a>

## UBlueprint::SetObjectBeingDebugged

Source/Runtime/Engine/Private/Blueprint.cpp, строка 968 · function

```
void UBlueprint::SetObjectBeingDebugged(UObject * NewObject)
```

AST · строки 968–1009

```
971 Если (UObject* OldObject = CurrentObjectBeingDebugged.Get(true))
973   Если (OldObject == NewObject)
976     Завершает вызов без значения
979   Вызывает DebuggingWorldRegistrationHelper(OldObject, nullptr)
983 Если ((NewObject != nullptr) && !GCompilingBlueprint && BlueprintType != BPTYPE_MacroLibrary)
986   Если (!ensureMsgf( NewObject->IsA(this->GeneratedClass), TEXT("Type mismatch: Expected %s, Found %s"), this->GeneratedClass ? *(this->GeneratedClass->GetName()) : TEXT("NULL"), NewObject->GetClass() ? *(NewObject->GetClass()->GetName()) : TEXT("NULL")))
992     Записывает в NewObject значение nullptr
997 Записывает в CurrentObjectBeingDebugged значение NewObject
1000 Если (NewObject != nullptr)
1002   Записывает в ObjectPathToDebug значение NewObject->GetPathName()
1003   Вызывает DebuggingWorldRegistrationHelper(NewObject, NewObject)
1005 Иначе
1007   Записывает в ObjectPathToDebug значение FString()
```

<a id="sym-1318217"></a>

## UBlueprint::UnregisterObjectBeingDebugged

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1011 · function

```
void UBlueprint::UnregisterObjectBeingDebugged()
```

AST · строки 1011–1017

```
1014 Объявляет — FString LastPath = ObjectPathToDebug;
1015 Вызывает SetObjectBeingDebugged(nullptr)
1016 Записывает в ObjectPathToDebug значение LastPath
```

<a id="sym-1318218"></a>

## UBlueprint::SetWorldBeingDebugged

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1019 · function

```
void UBlueprint::SetWorldBeingDebugged(UWorld * NewWorld)
```

Выполняет присваивание CurrentWorldBeingDebugged из NewWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1019–1022

```
1021 Записывает в CurrentWorldBeingDebugged значение NewWorld
```

<a id="sym-1318219"></a>

## UBlueprint::GetReparentingRules

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1024 · function

```
void UBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

AST · строки 1024–1027

```
1025 Пустое тело функции.
```

<a id="sym-1318220"></a>

## UBlueprint::CanAlwaysRecompileWhilePlayingInEditor

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1029 · function

```
bool UBlueprint::CanAlwaysRecompileWhilePlayingInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1029–1032

```
1031 Возвращает false
```

<a id="sym-1318221"></a>

## UBlueprint::GetAssetRegistryTags

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1034 · function

```
void UBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1034–1193

```
1037 Объявляет — UObject* BlueprintCDO = nullptr;
1038 Если (GeneratedClass)
1040   Записывает в BlueprintCDO значение GeneratedClass->GetDefaultObject(/*bCreateIfNeeded*/false)
1041   Если (BlueprintCDO)
1043     Вызывает BlueprintCDO->GetAssetRegistryTags(Context)
1047 Вызывает Super::GetAssetRegistryTags(Context)
1050 Объявляет — FString GeneratedClassVal;
1051 Если (GeneratedClass)
1053   Записывает в GeneratedClassVal значение FObjectPropertyBase::GetExportPath(GeneratedClass)
1055 Иначе
1057   Записывает в GeneratedClassVal значение TEXT("None")
1060 Объявляет — FString NativeParentClassName, ParentClassName;
1061 Если ( ParentClass )
1063   Записывает в ParentClassName значение FObjectPropertyBase::GetExportPath(ParentClass)
1066   Объявляет — UClass* NativeParentClass = ParentClass;
1067   Цикл с условием — while (Cast<UBlueprintGeneratedClass>(NativeParentClass) != nullptr) // can't use IsA on UClass
1069     Записывает в NativeParentClass значение NativeParentClass->GetSuperClass()
1071   Записывает в NativeParentClassName значение FObjectPropertyBase::GetExportPath(NativeParentClass)
1073 Иначе
1075   Записывает в NativeParentClassName значение ParentClassName = TEXT("None")
1079 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::BlueprintPathWithinPackage, GetPathName(GetOutermost()), FAssetRegistryTag::TT_Hidden))
1080 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::GeneratedClassPath, GeneratedClassVal, FAssetRegistryTag::TT_Hidden))
1081 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::ParentClassPath, ParentClassName, FAssetRegistryTag::TT_Alphabetical))
1082 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::NativeParentClassPath, NativeParentClassName, FAssetRegistryTag::TT_Alphabetical))
1085 Объявляет — int32 NumReplicatedProperties = 0;
1086 Объявляет — UBlueprintGeneratedClass* BlueprintClass = Cast<UBlueprintGeneratedClass>(SkeletonGeneratedClass);
1087 Если (BlueprintClass)
1089   Записывает в NumReplicatedProperties значение BlueprintClass->NumReplicatedProperties
1091 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::NumReplicatedProperties, FString::FromInt(NumReplicatedProperties), FAssetRegistryTag::TT_Numerical))
1092 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::BlueprintDescription, BlueprintDescription, FAssetRegistryTag::TT_Hidden))
1093 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::BlueprintCategory, BlueprintCategory, FAssetRegistryTag::TT_Hidden))
1094 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::BlueprintDisplayName, BlueprintDisplayName, FAssetRegistryTag::TT_Hidden))
1096 Объявляет — uint32 ClassFlagsTagged = 0;
1097 Если (BlueprintClass)
1099   Записывает в ClassFlagsTagged значение BlueprintClass->GetClassFlags()
1101 Иначе
1103   Записывает в ClassFlagsTagged значение GetClass()->GetClassFlags()
1105 Вызывает Context.AddTag( FAssetRegistryTag(FBlueprintTags::ClassFlags, FString::FromInt(ClassFlagsTagged), FAssetRegistryTag::TT_Hidden) )
1107 Вызывает Context.AddTag( FAssetRegistryTag(FBlueprintTags::IsDataOnly, FBlueprintEditorUtils::IsDataOnlyBlueprint(this) ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical ) )
1112 Если ( ParentClass && GIsEditor && !GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing) && !IsRunningCookCommandlet())
1114   Объявляет — FString Value;
1115   Объявляет — const bool bRebuildSearchData = false;
1116   Объявляет — FSearchData SearchData = FFindInBlueprintSearchManager::Get().QuerySingleBlueprint((UBlueprint*)this, bRebuildSearchData);
1117   Если (SearchData.IsValid())
1119     Записывает в Value значение SearchData.Value
1122   Вызывает Context.AddTag( FAssetRegistryTag(FBlueprintTags::FindInBlueprintsData, Value, FAssetRegistryTag::TT_Hidden) )
1127 Если (ExactCast<UBlueprint>(this) != nullptr)
1130   Объявляет — int32 NumNativeComponents = 0;
1131   Если (BlueprintCDO != nullptr)
1133     Объявляет — TArray<UObject*> PotentialComponents;
1134     Вызывает BlueprintCDO->GetDefaultSubobjects(/*out*/ PotentialComponents)
1136     Перебор — for (UObject* TestSubObject : PotentialComponents)
1138       Если (Cast<UActorComponent>(TestSubObject) != nullptr)
1140         Операция — ++NumNativeComponents
1144   Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::NumNativeComponents, FString::FromInt(NumNativeComponents), UObject::FAssetRegistryTag::TT_Numerical))
1147   Объявляет — int32 NumAddedComponents = 0;
1148   Цикл — for (UBlueprintGeneratedClass* TestBPClass = BlueprintClass; TestBPClass != nullptr; TestBPClass = Cast<UBlueprintGeneratedClass>(TestBPClass->GetSuperClass()))
1150     Объявляет — const UBlueprint* AssociatedBP = Cast<const UBlueprint>(TestBPClass->ClassGeneratedBy);
1151     Если (AssociatedBP && AssociatedBP->SimpleConstructionScript != nullptr)
1153       Обновляет NumAddedComponents операцией += с AssociatedBP->SimpleConstructionScript->GetAllNodes().Num()
1156   Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::NumBlueprintComponents, FString::FromInt(NumAddedComponents), UObject::FAssetRegistryTag::TT_Numerical))
1159 Ветка препроцессора — #if WITH_EDITOR
1160   Если (Context.IsSaving())
1162     Если (ParentClass && GIsEditor && !GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing) && IsRunningCookCommandlet())
1164       Если (!Context.GetTargetPlatform() || Context.GetTargetPlatform()->HasEditorOnlyData())
1166         Объявляет — FString Value;
1167         Объявляет — const bool bRebuildSearchData = false;
1168         Объявляет — FSearchData SearchData = FFindInBlueprintSearchManager::Get().QuerySingleBlueprint((UBlueprint*)this, bRebuildSearchData);
1169         Если (SearchData.IsValid())
1171           Записывает в Value значение SearchData.Value
1174         Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::FindInBlueprintsData, Value, FAssetRegistryTag::TT_Hidden))
1186     Объявляет — AActor* BlueprintCDOAsActor = Cast<AActor>(BlueprintCDO);
1187     Если (BlueprintCDOAsActor)
1189       Вызывает FWorldPartitionActorDescUtils::AppendAssetDataTagsFromActor(BlueprintCDOAsActor, Context)
```

<a id="sym-1318222"></a>

## UBlueprint::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1196 · function

```
void UBlueprint::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 1196–1223

```
1198 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
1200 Вызывает OutMetadata.Emplace(FBlueprintTags::ParentClassPath, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UBlueprint", "ParentClass", "Parent Class")) .SetTooltip(NSLOCTEXT("UBlueprint", "ParentClassTooltip", "The parent class of this blueprint.")))
1204 Вызывает OutMetadata.Emplace(FBlueprintTags::NativeParentClassPath, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UBlueprint", "NativeParentClass", "Native Parent Class")) .SetTooltip(NSLOCTEXT("UBlueprint", "NativeParentClassTooltip", "The native parent class of this blueprint.")))
1208 Вызывает OutMetadata.Emplace(FBlueprintTags::NumReplicatedProperties, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UBlueprint", "NumReplicatedProperties", "Replicated Properties")) .SetTooltip(NSLOCTEXT("UBlueprint", "NumReplicatedPropertiesTooltip", "The number of replicated properties in this blueprint.")))
1212 Вызывает OutMetadata.Emplace(FBlueprintTags::IsDataOnly, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UBlueprint", "IsDataOnly", "Is Data Only")) .SetTooltip(NSLOCTEXT("UBlueprint", "IsDataOnlyTooltip", "Whether this is a data-only blueprint.")))
1216 Вызывает OutMetadata.Emplace(FBlueprintTags::NumNativeComponents, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UBlueprint", "NumNativeComponents", "Native Components")) .SetTooltip(NSLOCTEXT("UBlueprint", "NumNativeComponentsTooltip", "The number of native components in this blueprint.")))
1220 Вызывает OutMetadata.Emplace(FBlueprintTags::NumBlueprintComponents, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UBlueprint", "NumBlueprintComponents", "Blueprint Components")) .SetTooltip(NSLOCTEXT("UBlueprint", "NumBlueprintComponentsTooltip", "The number of blueprint components in this blueprint.")))
```

<a id="sym-1318223"></a>

## UBlueprint::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1226 · function

```
void UBlueprint::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 1226–1230

```
1228 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
1229 Вызывает PostLoadBlueprintAssetRegistryTags(Context)
```

<a id="sym-1318224"></a>

## UBlueprint::PostLoadBlueprintAssetRegistryTags

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1232 · function

```
void UBlueprint::PostLoadBlueprintAssetRegistryTags(const FAssetData & InAssetData,TArray<FAssetRegistryTag> & OutTagsAndValuesToUpdate)
```

AST · строки 1232–1236

```
1234 Объявляет — FPostLoadAssetRegistryTagsContext Context(InAssetData, OutTagsAndValuesToUpdate, IsInGameThread());
1235 Вызывает PostLoadBlueprintAssetRegistryTags(Context)
```

<a id="sym-1318225"></a>

## UBlueprint::PostLoadBlueprintAssetRegistryTags

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1238 · function

```
void UBlueprint::PostLoadBlueprintAssetRegistryTags(FPostLoadAssetRegistryTagsContext & Context)
```

AST · строки 1238–1256

```
1240 Объявляет — auto FixTagValueShortClassName = [&Context](FName TagName, FAssetRegistryTag::ETagType TagType) { FString TagValue = Context.GetAssetData().GetTagValueRef<FString>(TagName); if (!TagValue.IsEmpty() && TagValue != TEXT("None")) { if (UClass::TryFixShortClassNameExportPath(TagValue, ELogVerbosity::Warning, TEXT("UBlueprint::PostLoadBlueprintAssetRegistryTags"), true /* bClearOnError */)) { Context.AddTagToUpdate(FAssetRegistryTag(TagName, TagValue, TagType)); } } };
1253 Вызывает FixTagValueShortClassName(FBlueprintTags::GeneratedClassPath, FAssetRegistryTag::TT_Hidden)
1254 Вызывает FixTagValueShortClassName(FBlueprintTags::ParentClassPath, FAssetRegistryTag::TT_Alphabetical)
1255 Вызывает FixTagValueShortClassName(FBlueprintTags::NativeParentClassPath, FAssetRegistryTag::TT_Alphabetical)
```

<a id="sym-1318226"></a>

## UBlueprint::PostLoadBlueprintAssetRegistryTags::__anon11152e2d0302

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1241 · function

```
UBlueprint::PostLoadBlueprintAssetRegistryTags::__anon11152e2d0302(FName TagName, FAssetRegistryTag::ETagType TagType)
```

Лямбда AST · строки 1241–1251

```
1240 Захват лямбды — [&Context]
1242 Объявляет — FString TagValue = Context.GetAssetData().GetTagValueRef<FString>(TagName);
1243 Если (!TagValue.IsEmpty() && TagValue != TEXT("None"))
1245   Если (UClass::TryFixShortClassNameExportPath(TagValue, ELogVerbosity::Warning, TEXT("UBlueprint::PostLoadBlueprintAssetRegistryTags"), true /* bClearOnError */))
1248     Вызывает Context.AddTagToUpdate(FAssetRegistryTag(TagName, TagValue, TagType))
```

<a id="sym-1318227"></a>

## UBlueprint::GetPrimaryAssetId

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1258 · function

```
FPrimaryAssetId UBlueprint::GetPrimaryAssetId() const
```

AST · строки 1258–1268

```
1262 Если (GeneratedClass && GeneratedClass->GetDefaultObject(false))
1264   Возвращает GeneratedClass->GetPrimaryAssetId()
1267 Возвращает FPrimaryAssetId()
```

<a id="sym-1318228"></a>

## UBlueprint::GetFriendlyName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1270 · function

```
FString UBlueprint::GetFriendlyName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1270–1273

```
1272 Возвращает GetName()
```

<a id="sym-1318229"></a>

## UBlueprint::AllowsDynamicBinding

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1275 · function

```
bool UBlueprint::AllowsDynamicBinding() const
```

Возвращает результат FBlueprintEditorUtils::IsActorBased с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1278

```
1277 Возвращает FBlueprintEditorUtils::IsActorBased(this)
```

<a id="sym-1318230"></a>

## UBlueprint::SupportsInputEvents

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1280 · function

```
bool UBlueprint::SupportsInputEvents() const
```

AST · строки 1280–1283

```
1282 Возвращает ParentClass && ParentClass->IsChildOf(UObject::StaticClass())
```

<a id="sym-1318231"></a>

## FBlueprintInnerHelper::FindObjectByName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1288 · function

```
TOBJ * FBlueprintInnerHelper::FindObjectByName(TARR & Array,const FName & TimelineName)
```

AST · строки 1288–1299

```
1290 Цикл — for(int32 i=0; i<Array.Num(); i++)
1292   Объявляет — TOBJ* Obj = Array[i];
1293   Если ((NULL != Obj) && (Obj->GetFName() == TimelineName))
1295     Возвращает Obj
1298 Возвращает NULL
```

<a id="sym-1318232"></a>

## UBlueprint::FindTemplateByName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1302 · function

```
UActorComponent * UBlueprint::FindTemplateByName(const FName & TemplateName) const
```

AST · строки 1302–1305

```
1304 Возвращает FBlueprintInnerHelper::FindObjectByName<UActorComponent>(ComponentTemplates, TemplateName)
```

<a id="sym-1318233"></a>

## UBlueprint::FindTimelineTemplateByVariableName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1307 · function

```
const UTimelineTemplate * UBlueprint::FindTimelineTemplateByVariableName(const FName & TimelineName) const
```

AST · строки 1307–1328

```
1309 Объявляет — const FName TimelineTemplateName = *UTimelineTemplate::TimelineVariableNameToTemplateName(TimelineName);
1310 Объявляет — const UTimelineTemplate* Timeline = FBlueprintInnerHelper::FindObjectByName<const UTimelineTemplate>(Timelines, TimelineTemplateName);
1313 Если (Timeline)
1315   Вызывает ensure(Timeline->GetOuter() && Timeline->GetOuter()->IsA(UClass::StaticClass()))
1317 Иначе
1319   Записывает в Timeline значение FBlueprintInnerHelper::FindObjectByName<const UTimelineTemplate>(Timelines, TimelineName)
1320   Если (Timeline)
1322     Вызывает ensure(Timeline->GetOuter() && Timeline->GetOuter() == this)
1327 Возвращает Timeline
```

<a id="sym-1318234"></a>

## UBlueprint::FindTimelineTemplateByVariableName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1330 · function

```
UTimelineTemplate * UBlueprint::FindTimelineTemplateByVariableName(const FName & TimelineName)
```

AST · строки 1330–1351

```
1332 Объявляет — const FName TimelineTemplateName = *UTimelineTemplate::TimelineVariableNameToTemplateName(TimelineName);
1333 Объявляет — UTimelineTemplate* Timeline = FBlueprintInnerHelper::FindObjectByName<UTimelineTemplate>(Timelines, TimelineTemplateName);
1336 Если (Timeline)
1338   Вызывает ensure(Timeline->GetOuter() && Timeline->GetOuter()->IsA(UClass::StaticClass()))
1340 Иначе
1342   Записывает в Timeline значение FBlueprintInnerHelper::FindObjectByName<UTimelineTemplate>(Timelines, TimelineName)
1343   Если (Timeline)
1345     Вызывает ensure(Timeline->GetOuter() && Timeline->GetOuter() == this)
1350 Возвращает Timeline
```

<a id="sym-1318235"></a>

## UBlueprint::ForceLoad

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1353 · function

```
bool UBlueprint::ForceLoad(UObject * Obj)
```

AST · строки 1353–1364

```
1355 Объявляет — FLinkerLoad* Linker = Obj->GetLinker();
1356 Если (Linker && !Obj->HasAnyFlags(RF_LoadCompleted))
1358   Объявляет — UE::TUniqueLock LinkerLock(Linker->Mutex);
1359   Вызывает Obj->SetFlags(RF_NeedLoad)
1360   Вызывает Linker->Preload(Obj)
1361   Возвращает true
1363 Возвращает false
```

<a id="sym-1318236"></a>

## UBlueprint::ForceLoadMembers

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1366 · function

```
void UBlueprint::ForceLoadMembers(UObject * InObject)
```

AST · строки 1366–1390

```
1368 Если (const UBlueprint* Blueprint = Cast<UBlueprint>(InObject))
1370   Вызывает ForceLoadMembers(InObject, Blueprint)
1371   Завершает вызов без значения
1374 Если (const UClass* Class = Cast<UClass>(InObject))
1376   Вызывает ForceLoadMembers(InObject, Cast<UBlueprint>(Class->ClassGeneratedBy))
1377   Завершает вызов без значения
1380 Если (InObject->HasAnyFlags(RF_ClassDefaultObject))
1382   Если (const UClass* Class = InObject->GetClass())
1384     Вызывает ForceLoadMembers(InObject, Cast<UBlueprint>(Class->ClassGeneratedBy))
1385     Завершает вызов без значения
1389 Вызывает ForceLoadMembers(InObject, nullptr)
```

<a id="sym-1318237"></a>

## UBlueprint::ForceLoadMembers

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1392 · function

```
void UBlueprint::ForceLoadMembers(UObject * InObject,const UBlueprint * InBlueprint)
```

AST · строки 1392–1418

```
1394 Вызывает check(InObject)
1396 Если (InObject && InBlueprint)
1398   Если (!InBlueprint->RequiresForceLoadMembers(InObject))
1400     Завершает вызов без значения
1405 Объявляет — TArray<UObject*> MemberReferences;
1406 Объявляет — FReferenceFinder ComponentCollector(MemberReferences, InObject, false, true, true, true);
1407 Вызывает ComponentCollector.FindReferences(InObject)
1410 Цикл — for (TArray<UObject*>::TIterator it(MemberReferences); it; ++it)
1412   Объявляет — UObject* CurrentObject = *it;
1413   Если (ForceLoad(CurrentObject))
1415     Вызывает ForceLoadMembers(CurrentObject, InBlueprint)
```

<a id="sym-1318238"></a>

## UBlueprint::ValidateGeneratedClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1420 · function

```
bool UBlueprint::ValidateGeneratedClass(const UClass * InClass)
```

AST · строки 1420–1499

```
1422 Объявляет — const UBlueprintGeneratedClass* GeneratedClass = Cast<const UBlueprintGeneratedClass>(InClass);
1423 Если (!ensure(GeneratedClass))
1425   Возвращает false
1427 Объявляет — const UBlueprint* Blueprint = GetBlueprintFromClass(GeneratedClass);
1428 Если (!ensure(Blueprint))
1430   Возвращает false
1433 Цикл — for (auto CompIt = Blueprint->ComponentTemplates.CreateConstIterator(); CompIt; ++CompIt)
1435   Объявляет — const UActorComponent* Component = (*CompIt);
1436   Если (!ensure(Component && (Component->GetOuter() == GeneratedClass)))
1438     Возвращает false
1441 Цикл — for (auto CompIt = GeneratedClass->ComponentTemplates.CreateConstIterator(); CompIt; ++CompIt)
1443   Объявляет — const UActorComponent* Component = (*CompIt);
1444   Если (!ensure(Component && (Component->GetOuter() == GeneratedClass)))
1446     Возвращает false
1450 Цикл — for (auto CompIt = Blueprint->Timelines.CreateConstIterator(); CompIt; ++CompIt)
1452   Объявляет — const UTimelineTemplate* Template = (*CompIt);
1453   Если (!ensure(Template && (Template->GetOuter() == GeneratedClass)))
1455     Возвращает false
1458 Цикл — for (auto CompIt = GeneratedClass->Timelines.CreateConstIterator(); CompIt; ++CompIt)
1460   Объявляет — const UTimelineTemplate* Template = (*CompIt);
1461   Если (!ensure(Template && (Template->GetOuter() == GeneratedClass)))
1463     Возвращает false
1467 Если (const USimpleConstructionScript* SimpleConstructionScript = Blueprint->SimpleConstructionScript)
1469   Если (!ensure(SimpleConstructionScript->GetOuter() == GeneratedClass))
1471     Возвращает false
1474 Если (const USimpleConstructionScript* SimpleConstructionScript = GeneratedClass->SimpleConstructionScript)
1476   Если (!ensure(SimpleConstructionScript->GetOuter() == GeneratedClass))
1478     Возвращает false
1482 Если (const UInheritableComponentHandler* InheritableComponentHandler = Blueprint->InheritableComponentHandler)
1484   Если (!ensure(InheritableComponentHandler->GetOuter() == GeneratedClass))
1486     Возвращает false
1490 Если (const UInheritableComponentHandler* InheritableComponentHandler = GeneratedClass->InheritableComponentHandler)
1492   Если (!ensure(InheritableComponentHandler->GetOuter() == GeneratedClass))
1494     Возвращает false
1498 Возвращает true
```

<a id="sym-1318239"></a>

## UBlueprint::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1501 · function

```
void UBlueprint::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1501–1613

```
1503 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
1506 Вызывает ClearAllCachedCookedPlatformData()
1508 Если (GeneratedClass && GeneratedClass->IsChildOf<AActor>())
1510   Объявляет — int32 NumCookedComponents = 0;
1511   Объявляет — const double StartTime = FPlatformTime::Seconds();
1514   Объявляет — auto ShouldCookBlueprintComponentTemplate = [TargetPlatform](const UActorComponent* InComponentTemplate) -> bool { if (InComponentTemplate) { return InComponentTemplate->NeedsLoadForTargetPlatform(TargetPlatform) && (!TargetPlatform->IsClientOnly() || InComponentTemplate->NeedsLoadForClient()) && (!TargetPlatform->IsServerOnly() || InComponentTemplate->NeedsLoadForServer()); } return false; };
1526   Объявляет — auto ShouldCookBlueprintComponentTemplateData = [](UBlueprintGeneratedClass* InBPGClass) -> bool { // Check to see if we should cook component data for the given class type. bool bResult = false; switch (GetDefault<UCookerSettings>()->BlueprintComponentDataCookingMethod) { case EBlueprintComponentDataCookingMethod::EnabledBlueprintsOnly: if (AActor* CDO = Cast<AActor>(InBPGClass->GetDefaultObject(false))) { bResult = CDO->ShouldCookOptimizedBPComponentData(); } break; case EBlueprintComponentDataCookingMethod::AllBlueprints: bResult = true; break; case EBlueprintComponentDataCookingMethod::Disabled: default: break; } return bResult; };
1552   Если (UBlueprintGeneratedClass* BPGClass = CastChecked<UBlueprintGeneratedClass>(*GeneratedClass))
1554     Если (ShouldCookBlueprintComponentTemplateData(BPGClass))
1557       Если (UInheritableComponentHandler* TargetInheritableComponentHandler = BPGClass->GetInheritableComponentHandler())
1559         Цикл — for (auto RecordIt = TargetInheritableComponentHandler->CreateRecordIterator(); RecordIt; ++RecordIt)
1562           Если (!RecordIt->CookedComponentInstancingData.bHasValidCookedData && ShouldCookBlueprintComponentTemplate(RecordIt->ComponentTemplate))
1566             Вызывает FBlueprintEditorUtils::BuildComponentInstancingData(RecordIt->ComponentTemplate, RecordIt->CookedComponentInstancingData)
1567             Операция — ++NumCookedComponents
1573       Если (BPGClass->SimpleConstructionScript)
1575         Перебор — for (auto Node : BPGClass->SimpleConstructionScript->GetAllNodes())
1578           Если (ShouldCookBlueprintComponentTemplate(Node->ComponentTemplate))
1582             Вызывает FBlueprintEditorUtils::BuildComponentInstancingData(Node->ComponentTemplate, Node->CookedComponentInstancingData)
1583             Операция — ++NumCookedComponents
1589       Перебор — for (UActorComponent* ComponentTemplate : BPGClass->ComponentTemplates)
1592         Если (ShouldCookBlueprintComponentTemplate(ComponentTemplate))
1594           Объявляет — FBlueprintCookedComponentInstancingData& CookedComponentInstancingData = BPGClass->CookedComponentInstancingData.FindOrAdd(ComponentTemplate->GetFName());
1598           Вызывает FBlueprintEditorUtils::BuildComponentInstancingData(ComponentTemplate, CookedComponentInstancingData)
1599           Операция — ++NumCookedComponents
1604       Записывает в BPGClass->bHasCookedComponentInstancingData значение true
1608   Если (NumCookedComponents > 0)
1610     Вызывает UE_LOGF(LogBlueprint, Log, "%ls: Cooked %d component(s) in %.02g ms", *GetName(), NumCookedComponents, (FPlatformTime::Seconds() - StartTime) * 1000.0)
```

<a id="sym-1318240"></a>

## UBlueprint::BeginCacheForCookedPlatformData::__anon11152e2d0402

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1515 · function

```
bool UBlueprint::BeginCacheForCookedPlatformData::__anon11152e2d0402(const UActorComponent* InComponentTemplate)
```

Лямбда AST · строки 1515–1524

```
1514 Захват лямбды — [TargetPlatform]
1516 Если (InComponentTemplate)
1518   Возвращает InComponentTemplate->NeedsLoadForTargetPlatform(TargetPlatform) && (!TargetPlatform->IsClientOnly() || InComponentTemplate->NeedsLoadForClient()) && (!TargetPlatform->IsServerOnly() || InComponentTemplate->NeedsLoadForServer())
1523 Возвращает false
```

<a id="sym-1318241"></a>

## UBlueprint::BeginCacheForCookedPlatformData::__anon11152e2d0502

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1527 · function

```
bool UBlueprint::BeginCacheForCookedPlatformData::__anon11152e2d0502(UBlueprintGeneratedClass* InBPGClass)
```

Лямбда AST · строки 1527–1549

```
1526 Захват лямбды — []
1529 Объявляет — bool bResult = false;
1530 Выбор ветви — switch (GetDefault<UCookerSettings>()->BlueprintComponentDataCookingMethod)
1532   Ветка EBlueprintComponentDataCookingMethod::EnabledBlueprintsOnly
1533     Если (AActor* CDO = Cast<AActor>(InBPGClass->GetDefaultObject(false)))
1535       Записывает в bResult значение CDO->ShouldCookOptimizedBPComponentData()
1537     Выходит из ближайшего цикла или switch — break;
1539   Ветка EBlueprintComponentDataCookingMethod::AllBlueprints
1540     Записывает в bResult значение true
1541     Выходит из ближайшего цикла или switch — break;
1543   Ветка EBlueprintComponentDataCookingMethod::Disabled
1544   Ветка default
1545     Выходит из ближайшего цикла или switch — break;
1548 Возвращает bResult
```

<a id="sym-1318242"></a>

## UBlueprint::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1615 · function

```
bool UBlueprint::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1615–1619

```
1618 Возвращает true
```

<a id="sym-1318243"></a>

## UBlueprint::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1621 · function

```
void UBlueprint::ClearAllCachedCookedPlatformData()
```

AST · строки 1621–1648

```
1623 Вызывает Super::ClearAllCachedCookedPlatformData()
1625 Если (UBlueprintGeneratedClass* BPGClass = Cast<UBlueprintGeneratedClass>(*GeneratedClass))
1628   Если (UInheritableComponentHandler* TargetInheritableComponentHandler = BPGClass->GetInheritableComponentHandler())
1630     Цикл — for (auto RecordIt = TargetInheritableComponentHandler->CreateRecordIterator(); RecordIt; ++RecordIt)
1632       Записывает в RecordIt->CookedComponentInstancingData значение FBlueprintCookedComponentInstancingData()
1637   Если (BPGClass->SimpleConstructionScript)
1639     Перебор — for (auto Node : BPGClass->SimpleConstructionScript->GetAllNodes())
1641       Записывает в Node->CookedComponentInstancingData значение FBlueprintCookedComponentInstancingData()
1646   Вызывает BPGClass->CookedComponentInstancingData.Empty()
```

<a id="sym-1318244"></a>

## UBlueprint::BeginDestroy

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1650 · function

```
void UBlueprint::BeginDestroy()
```

AST · строки 1650–1664

```
1652 Вызывает Super::BeginDestroy()
1654 Вызывает FBlueprintEditorUtils::RemoveAllLocalBookmarks(this)
1657 Перебор — for (const TWeakObjectPtr<UBlueprint>& DependencyReference : CachedDependencies)
1659   Если (UBlueprint* Dependency = DependencyReference.Get())
1661     Вызывает Dependency->CachedDependents.Remove(MakeWeakObjectPtr(this))
```

<a id="sym-1318245"></a>

## UBlueprint::ShouldCookPropertyGuids

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1669 · function

```
bool UBlueprint::ShouldCookPropertyGuids() const
```

AST · строки 1669–1688

```
1671 Выбор ветви — switch (ShouldCookPropertyGuidsValue)
1673   Ветка EShouldCookBlueprintPropertyGuids::No
1674     Возвращает false
1676   Ветка EShouldCookBlueprintPropertyGuids::Yes
1677     Возвращает true
1679   Ветка EShouldCookBlueprintPropertyGuids::Inherit
1680     Если (const UBlueprint* ParentBlueprint = UBlueprint::GetBlueprintFromClass(ParentClass))
1682       Возвращает ParentBlueprint->ShouldCookPropertyGuids()
1684     Выходит из ближайшего цикла или switch — break;
1687 Возвращает false
```

<a id="sym-1318246"></a>

## UBlueprint::GetBlueprintFromClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1690 · function

```
UBlueprint * UBlueprint::GetBlueprintFromClass(const UClass * InClass)
```

AST · строки 1690–1698

```
1692 Объявляет — UBlueprint* BP = NULL;
1693 Если (InClass != NULL)
1695   Записывает в BP значение Cast<UBlueprint>(InClass->ClassGeneratedBy)
1697 Возвращает BP
```

<a id="sym-1318247"></a>

## UBlueprint::GetBlueprintHierarchyFromClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1700 · function

```
bool UBlueprint::GetBlueprintHierarchyFromClass(const UClass * InClass,TArray<UBlueprint * > & OutBlueprintParents)
```

AST · строки 1700–1725

```
1702 Вызывает OutBlueprintParents.Reset()
1704 Объявляет — bool bNoErrors = true;
1705 Объявляет — const UClass* CurrentClass = InClass;
1706 Цикл с условием — while (UBlueprint* BP = UBlueprint::GetBlueprintFromClass(CurrentClass))
1708   Вызывает OutBlueprintParents.Add(BP)
1710   Обновляет bNoErrors операцией &= с (BP->Status != BS_Error)
1713   Если (BP->ParentClass)
1715     Записывает в CurrentClass значение BP->ParentClass
1717   Иначе
1719     Вызывает check(CurrentClass)
1720     Записывает в CurrentClass значение CurrentClass->GetSuperClass()
1724 Возвращает bNoErrors
```

<a id="sym-1318248"></a>

## UBlueprint::GetBlueprintHierarchyFromClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1728 · function

```
bool UBlueprint::GetBlueprintHierarchyFromClass(const UClass * InClass,TArray<UBlueprintGeneratedClass * > & OutBlueprintParents)
```

AST с фрагментами · строки 1728–1760

```
1730 Вызывает OutBlueprintParents.Reset()
1732 Объявляет — bool bNoErrors = true;
1733 Объявляет — UBlueprintGeneratedClass* CurrentClass = Cast<UBlueprintGeneratedClass>(const_cast<UClass*>(InClass));
1734 Цикл с условием — while (CurrentClass)
1736   Вызывает OutBlueprintParents.Add(CurrentClass)
1738   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1739     Объявляет — UBlueprint* BP = UBlueprint::GetBlueprintFromClass(CurrentClass);
1741     Если (BP)
1743       Обновляет bNoErrors операцией &= с (BP->Status != BS_Error)
1747     Если (BP && BP->ParentClass)
1749       Записывает в CurrentClass значение Cast<UBlueprintGeneratedClass>(BP->ParentClass)
1751     Фрагмент с неоднозначным синтаксисом — else
1754   Вызывает check(CurrentClass)
1755   Записывает в CurrentClass значение Cast<UBlueprintGeneratedClass>(CurrentClass->GetSuperClass())
1759 Возвращает bNoErrors
```

<a id="sym-1318249"></a>

## UBlueprint::GetBlueprintHierarchyFromClass

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1762 · function

```
bool UBlueprint::GetBlueprintHierarchyFromClass(const UClass * InClass,TArray<IBlueprintPropertyGuidProvider * > & OutBlueprintParents)
```

AST с фрагментами · строки 1762–1798

```
1764 Вызывает OutBlueprintParents.Reset()
1766 Объявляет — bool bNoErrors = true;
1768 Объявляет — UBlueprintGeneratedClass* CurrentClass = Cast<UBlueprintGeneratedClass>(const_cast<UClass*>(InClass));
1769 Цикл с условием — while (CurrentClass)
1771   Объявляет — IBlueprintPropertyGuidProvider* GuidProviderToAdd = CurrentClass;
1773   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1774     Объявляет — UBlueprint* BP = UBlueprint::GetBlueprintFromClass(CurrentClass);
1776     Если (BP)
1778       Записывает в GuidProviderToAdd значение BP
1779       Обновляет bNoErrors операцией &= с (BP->Status != BS_Error)
1783     Если (BP && BP->ParentClass)
1785       Записывает в CurrentClass значение Cast<UBlueprintGeneratedClass>(BP->ParentClass)
1787     Фрагмент с неоднозначным синтаксисом — else
1790   Вызывает check(CurrentClass)
1791   Записывает в CurrentClass значение Cast<UBlueprintGeneratedClass>(CurrentClass->GetSuperClass())
1794   Вызывает OutBlueprintParents.Add(GuidProviderToAdd)
1797 Возвращает bNoErrors
```

<a id="sym-1318250"></a>

## UBlueprint::IsBlueprintHierarchyErrorFree

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1801 · function

```
bool UBlueprint::IsBlueprintHierarchyErrorFree(const UClass * InClass)
```

AST · строки 1801–1824

```
1803 Объявляет — const UClass* CurrentClass = InClass;
1804 Цикл с условием — while (UBlueprint* BP = UBlueprint::GetBlueprintFromClass(CurrentClass))
1806   Если (BP->Status == BS_Error)
1808     Возвращает false
1812   Если (const UClass* ParentClass = BP->ParentClass)
1814     Записывает в CurrentClass значение ParentClass
1816   Иначе
1818     Вызывает check(CurrentClass)
1819     Записывает в CurrentClass значение CurrentClass->GetSuperClass()
1823 Возвращает true
```

<a id="sym-1318251"></a>

## UBlueprint::FindBlueprintPropertyNameFromGuid

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1827 · function

```
FName UBlueprint::FindBlueprintPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

AST · строки 1827–1848

```
1829 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1830   Перебор — for (const FBPVariableDescription& BPVarDesc : NewVariables)
1832     Если (BPVarDesc.VarGuid == PropertyGuid)
1834       Возвращает BPVarDesc.VarName
1838   Перебор — for (const FBPVariableDescription& BPVarDesc : GeneratedVariables)
1840     Если (BPVarDesc.VarGuid == PropertyGuid)
1842       Возвращает BPVarDesc.VarName
1847 Возвращает NAME_None
```

<a id="sym-1318252"></a>

## UBlueprint::FindBlueprintPropertyGuidFromName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1850 · function

```
FGuid UBlueprint::FindBlueprintPropertyGuidFromName(const FName PropertyName) const
```

AST · строки 1850–1871

```
1852 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1853   Перебор — for (const FBPVariableDescription& BPVarDesc : NewVariables)
1855     Если (BPVarDesc.VarName == PropertyName)
1857       Возвращает BPVarDesc.VarGuid
1861   Перебор — for (const FBPVariableDescription& BPVarDesc : GeneratedVariables)
1863     Если (BPVarDesc.VarName == PropertyName)
1865       Возвращает BPVarDesc.VarGuid
1870 Возвращает FGuid()
```

<a id="sym-1318253"></a>

## UBlueprint::GetTimelineSignatureForFunctionByName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1873 · function

```
ETimelineSigType UBlueprint::GetTimelineSignatureForFunctionByName(const FName & FunctionName,const FName & ObjectPropertyName)
```

AST · строки 1873–1904

```
1875 Вызывает check(SkeletonGeneratedClass != NULL)
1877 Объявляет — UClass* UseClass = SkeletonGeneratedClass;
1880 Если (ObjectPropertyName != NAME_None)
1882   Объявляет — FObjectPropertyBase* ObjProperty = FindFProperty<FObjectPropertyBase>(SkeletonGeneratedClass, ObjectPropertyName);
1883   Если (ObjProperty == NULL)
1885     Вызывает UE_LOGF(LogBlueprint, Log, "GetTimelineSignatureForFunction: Object Property '%ls' not found.", *ObjectPropertyName.ToString())
1886     Возвращает ETS_InvalidSignature
1889   Записывает в UseClass значение ObjProperty->PropertyClass
1892 Объявляет — UFunction* Function = FindUField<UFunction>(UseClass, FunctionName);
1893 Если (Function == NULL)
1895   Вызывает UE_LOGF(LogBlueprint, Log, "GetTimelineSignatureForFunction: Function '%ls' not found in class '%ls'.", *FunctionName.ToString(), *UseClass->GetName())
1896   Возвращает ETS_InvalidSignature
1899 Возвращает UTimelineComponent::GetTimelineSignatureForFunction(Function)
```

<a id="sym-1318254"></a>

## UBlueprint::GetDesc

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1906 · function

```
FString UBlueprint::GetDesc(void)
```

AST · строки 1906–1928

```
1908 Объявляет — FString BPType;
1909 Выбор ветви — switch (BlueprintType)
1911   Ветка BPTYPE_MacroLibrary
1912     Записывает в BPType значение TEXT("macros for")
1913     Выходит из ближайшего цикла или switch — break;
1914   Ветка BPTYPE_Const
1915     Записывает в BPType значение TEXT("const extends")
1916     Выходит из ближайшего цикла или switch — break;
1917   Ветка BPTYPE_Interface
1919     Записывает в BPType значение TEXT("")
1920     Выходит из ближайшего цикла или switch — break;
1921   Ветка default
1922     Записывает в BPType значение TEXT("extends")
1923     Выходит из ближайшего цикла или switch — break;
1925 Объявляет — const FString ResultString = FString::Printf(TEXT("%s %s"), *BPType, *ParentClass->GetName());
1927 Возвращает ResultString
```

<a id="sym-1318255"></a>

## UBlueprint::NeedsLoadForClient

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1930 · function

```
bool UBlueprint::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1930–1933

```
1932 Возвращает false
```

<a id="sym-1318256"></a>

## UBlueprint::NeedsLoadForServer

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1935 · function

```
bool UBlueprint::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1935–1938

```
1937 Возвращает false
```

<a id="sym-1318257"></a>

## UBlueprint::NeedsLoadForEditorGame

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1940 · function

```
bool UBlueprint::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1940–1943

```
1942 Возвращает true
```

<a id="sym-1318258"></a>

## UBlueprint::HasNonEditorOnlyReferences

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1945 · function

```
bool UBlueprint::HasNonEditorOnlyReferences() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1945–1950

```
1949 Возвращает true
```

<a id="sym-1318259"></a>

## UBlueprint::TagSubobjects

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1952 · function

```
void UBlueprint::TagSubobjects(EObjectFlags NewFlags)
```

AST · строки 1952–1967

```
1954 Вызывает Super::TagSubobjects(NewFlags)
1956 Если (GeneratedClass && !GeneratedClass->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS))
1958   Вызывает GeneratedClass->SetFlags(NewFlags)
1959   Вызывает GeneratedClass->TagSubobjects(NewFlags)
1962 Если (SkeletonGeneratedClass && SkeletonGeneratedClass != GeneratedClass && !SkeletonGeneratedClass->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS))
1964   Вызывает SkeletonGeneratedClass->SetFlags(NewFlags)
1965   Вызывает SkeletonGeneratedClass->TagSubobjects(NewFlags)
```

<a id="sym-1318260"></a>

## UBlueprint::GetAllGraphs

Source/Runtime/Engine/Private/Blueprint.cpp, строка 1969 · function

```
void UBlueprint::GetAllGraphs(TArray<UEdGraph * > & Graphs) const
```

AST · строки 1969–2043

```
1971 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1972   Цикл — for (int32 i = 0; i < FunctionGraphs.Num(); ++i)
1974     Объявляет — UEdGraph* Graph = FunctionGraphs[i];
1975     Если (Graph)
1977       Вызывает Graphs.Add(Graph)
1978       Вызывает Graph->GetAllChildrenGraphs(Graphs)
1981   Цикл — for (int32 i = 0; i < MacroGraphs.Num(); ++i)
1983     Объявляет — UEdGraph* Graph = MacroGraphs[i];
1984     Если (Graph)
1986       Вызывает Graphs.Add(Graph)
1987       Вызывает Graph->GetAllChildrenGraphs(Graphs)
1991   Цикл — for (int32 i = 0; i < UbergraphPages.Num(); ++i)
1993     Объявляет — UEdGraph* Graph = UbergraphPages[i];
1994     Если (Graph)
1996       Вызывает Graphs.Add(Graph)
1997       Вызывает Graph->GetAllChildrenGraphs(Graphs)
2001   Цикл — for (int32 i = 0; i < DelegateSignatureGraphs.Num(); ++i)
2003     Объявляет — UEdGraph* Graph = DelegateSignatureGraphs[i];
2004     Если (Graph)
2006       Вызывает Graphs.Add(Graph)
2007       Вызывает Graph->GetAllChildrenGraphs(Graphs)
2011   Цикл — for (int32 BPIdx=0; BPIdx<ImplementedInterfaces.Num(); BPIdx++)
2013     Объявляет — const FBPInterfaceDescription& InterfaceDesc = ImplementedInterfaces[BPIdx];
2014     Цикл — for (int32 GraphIdx = 0; GraphIdx < InterfaceDesc.Graphs.Num(); GraphIdx++)
2016       Объявляет — UEdGraph* Graph = InterfaceDesc.Graphs[GraphIdx];
2017       Если (Graph)
2019         Вызывает Graphs.Add(Graph)
2020         Вызывает Graph->GetAllChildrenGraphs(Graphs)
2025   Перебор — for (const UBlueprintExtension* Extension : GetExtensions())
2027     Если (Extension != nullptr)
2029       Объявляет — TArray<UEdGraph*> ExtensionGraphs;
2030       Вызывает Extension->GetAllGraphs(ExtensionGraphs)
2031       Цикл — for (int32 i = 0; i < ExtensionGraphs.Num(); ++i)
2033         Объявляет — UEdGraph* Graph = ExtensionGraphs[i];
2034         Если (Graph)
2036           Вызывает Graphs.Add(Graph)
2037           Вызывает Graph->GetAllChildrenGraphs(Graphs)
```

<a id="sym-1318261"></a>

## UBlueprint::ChangeOwnerOfTemplates

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2046 · function

```
bool UBlueprint::ChangeOwnerOfTemplates()
```

AST · строки 2046–2178

```
2048 Операция — struct FUniqueNewNameHelper { private: FString NewName; bool isValid; public: FUniqueNewNameHelper(const FString& Name, UObject* Outer) : isValid(false) { const uint32 Hash = FCrc::StrCrc32<TCHAR>(*Name); NewName = FString::Printf(TEXT("%s__%08X"), *Name, Hash); isValid = IsUniqueObjectName(FName(*NewName), Outer); if (!isValid) { check(Outer); UE_LOGF(LogBlueprint, Warning, "ChangeOwnerOfTemplates: Cannot generate a deterministic new name. Old name: %ls New outer: %ls", *Name, *Outer->GetName()); } } const TCHAR* Get() const { return isValid ? *NewName : NULL; } }
2072 Объявляет — UBlueprintGeneratedClass* BPGClass = Cast<UBlueprintGeneratedClass>(*GeneratedClass);
2073 Объявляет — bool bIsStillStale = false;
2074 Если (BPGClass)
2077   Объявляет — bool bMigratedOwner = false;
2078   Объявляет — TSet<class UCurveBase*> Curves;
2079   Цикл — for( auto CompIt = ComponentTemplates.CreateIterator(); CompIt; ++CompIt )
2081     Объявляет — UActorComponent* Component = (*CompIt);
2082     Если (Component)
2084       Если (Component->GetOuter() == this)
2086         Объявляет — const bool bRenamed = Component->Rename(*Component->GetName(), BPGClass, REN_DoNotDirty | REN_AllowPackageLinkerMismatch);
2087         Вызывает ensure(bRenamed)
2088         Обновляет bIsStillStale операцией |= с !bRenamed
2089         Записывает в bMigratedOwner значение true
2091       Если (auto TimelineComponent = Cast<UTimelineComponent>(Component))
2093         Вызывает TimelineComponent->GetAllCurves(Curves)
2098   Цикл — for( auto CompIt = Timelines.CreateIterator(); CompIt; ++CompIt )
2100     Объявляет — UTimelineTemplate* Template = (*CompIt);
2101     Если (Template)
2103       Если (Template->GetOuter() == this)
2105         Объявляет — const FName OldTemplateName = Template->GetFName();
2106         Вызывает ensure(!OldTemplateName.ToString().EndsWith(UTimelineTemplate::TemplatePostfix))
2107         Объявляет — const bool bRenamed = Template->Rename(*UTimelineTemplate::TimelineVariableNameToTemplateName(Template->GetFName()), BPGClass, REN_DoNotDirty | REN_AllowPackageLinkerMismatch);
2108         Вызывает ensure(bRenamed)
2109         Обновляет bIsStillStale операцией |= с !bRenamed
2110         Вызывает ensure(OldTemplateName == Template->GetVariableName())
2111         Записывает в bMigratedOwner значение true
2113       Вызывает Template->GetAllCurves(Curves)
2116   Перебор — for (auto Curve : Curves)
2118     Если (Curve && (Curve->GetOuter() == this))
2120       Объявляет — const bool bRenamed = Curve->Rename(FUniqueNewNameHelper(Curve->GetName(), BPGClass).Get(), BPGClass, REN_DoNotDirty | REN_AllowPackageLinkerMismatch);
2121       Вызывает ensure(bRenamed)
2122       Обновляет bIsStillStale операцией |= с !bRenamed
2126   Если (USimpleConstructionScript* SCS = SimpleConstructionScript)
2128     Если (SCS->GetOuter() == this)
2130       Объявляет — const bool bRenamed = SCS->Rename(FUniqueNewNameHelper(SCS->GetName(), BPGClass).Get(), BPGClass, REN_DoNotDirty | REN_AllowPackageLinkerMismatch);
2131       Вызывает ensure(bRenamed)
2132       Обновляет bIsStillStale операцией |= с !bRenamed
2133       Записывает в bMigratedOwner значение true
2136     Перебор — for (USCS_Node* SCSNode : SCS->GetAllNodes())
2138       Объявляет — UActorComponent* Component = SCSNode ? ToRawPtr(SCSNode->ComponentTemplate) : NULL;
2139       Если (Component && Component->GetOuter() == this)
2141         Объявляет — const bool bRenamed = Component->Rename(FUniqueNewNameHelper(Component->GetName(), BPGClass).Get(), BPGClass, REN_DoNotDirty | REN_AllowPackageLinkerMismatch);
2142         Вызывает ensure(bRenamed)
2143         Обновляет bIsStillStale операцией |= с !bRenamed
2144         Записывает в bMigratedOwner значение true
2149   Если (bMigratedOwner)
2151     Если ( !HasAnyFlags( RF_Transient ))
2154       Вызывает FMessageLog("BlueprintLog").Warning( FText::Format( NSLOCTEXT( "Blueprint", "MigrationWarning", "Blueprint {0} has been migrated and requires re-saving to avoid import errors" ), FText::FromString( *GetName() )))
2156       Если ( GetDefault<UEditorLoadingSavingSettings>()->bDirtyMigratedBlueprints )
2158         Объявляет — UPackage* BPPackage = GetOutermost();
2160         Если ( BPPackage )
2162           Вызывает BPPackage->SetDirtyFlag( true )
2167     Записывает в BPGClass->ComponentTemplates значение ComponentTemplates
2168     Записывает в BPGClass->Timelines значение Timelines
2169     Записывает в BPGClass->SimpleConstructionScript значение SimpleConstructionScript
2173 Иначе
2175   Вызывает UE_LOGF(LogBlueprint, Log, "ChangeOwnerOfTemplates: No BlueprintGeneratedClass in %ls", *GetName())
2177 Возвращает !bIsStillStale
```

<a id="sym-1318262"></a>

## UBlueprint::ChangeOwnerOfTemplates::FUniqueNewNameHelper::FUniqueNewNameHelper

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2054 · function

```
UBlueprint::ChangeOwnerOfTemplates::FUniqueNewNameHelper::FUniqueNewNameHelper(const FString & Name,UObject * Outer)
```

AST · строки 2054–2064

```
2054 Инициализирует — : isValid(false)
2056 Объявляет — const uint32 Hash = FCrc::StrCrc32<TCHAR>(*Name);
2057 Записывает в NewName значение FString::Printf(TEXT("%s__%08X"), *Name, Hash)
2058 Записывает в isValid значение IsUniqueObjectName(FName(*NewName), Outer)
2059 Если (!isValid)
2061   Вызывает check(Outer)
2062   Вызывает UE_LOGF(LogBlueprint, Warning, "ChangeOwnerOfTemplates: Cannot generate a deterministic new name. Old name: %ls New outer: %ls", *Name, *Outer->GetName())
```

<a id="sym-1318263"></a>

## UBlueprint::ChangeOwnerOfTemplates::FUniqueNewNameHelper::Get

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2066 · function

```
const TCHAR * UBlueprint::ChangeOwnerOfTemplates::FUniqueNewNameHelper::Get() const
```

AST · строки 2066–2069

```
2068 Возвращает isValid ? *NewName : NULL
```

<a id="sym-1318264"></a>

## UBlueprint::Modify

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2181 · function

```
bool UBlueprint::Modify(bool bAlwaysMarkDirty)
```

AST · строки 2181–2185

```
2183 Записывает в bCachedDependenciesUpToDate значение false
2184 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-1318265"></a>

## UBlueprint::GatherDependencies

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2188 · function

```
void UBlueprint::GatherDependencies(TSet<TWeakObjectPtr<UBlueprint>> & InDependencies) const
```

AST · строки 2188–2191

```
2189 Пустое тело функции.
```

<a id="sym-1318266"></a>

## UBlueprint::ReplaceDeprecatedNodes

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2193 · function

```
void UBlueprint::ReplaceDeprecatedNodes()
```

AST · строки 2193–2204

```
2195 Объявляет — TArray<UEdGraph*> Graphs;
2196 Вызывает GetAllGraphs(Graphs)
2198 Цикл — for ( auto It = Graphs.CreateIterator(); It; ++It )
2200   Объявляет — UEdGraph* const Graph = *It;
2201   Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
2202   Вызывает Schema->BackwardCompatibilityNodeConversion(Graph, true)
```

<a id="sym-1318267"></a>

## UBlueprint::ClearEditorReferences

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2206 · function

```
void UBlueprint::ClearEditorReferences()
```

AST · строки 2206–2213

```
2208 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.Broadcast(this)
2209 Если (UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(GeneratedClass))
2211   Вызывает FKismetEditorUtilities::OnBlueprintGeneratedClassUnloaded.Broadcast(BPGC)
```

<a id="sym-1318268"></a>

## UBlueprint::GetInheritableComponentHandler

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2215 · function

```
UInheritableComponentHandler * UBlueprint::GetInheritableComponentHandler(bool bCreateIfNecessary)
```

AST · строки 2215–2230

```
2217 Объявляет — static const FBoolConfigValueHelper EnableInheritableComponents(TEXT("Kismet"), TEXT("bEnableInheritableComponents"), GEngineIni);
2218 Если (!EnableInheritableComponents)
2220   Возвращает nullptr
2223 Если (!InheritableComponentHandler && bCreateIfNecessary)
2225   Объявляет — UBlueprintGeneratedClass* BPGC = CastChecked<UBlueprintGeneratedClass>(GeneratedClass);
2226   Вызывает ensure(!BPGC->InheritableComponentHandler)
2227   Записывает в InheritableComponentHandler значение BPGC->GetInheritableComponentHandler(true)
2229 Возвращает InheritableComponentHandler
```

<a id="sym-1318269"></a>

## UBlueprint::IsDataValid

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2233 · function

```
EDataValidationResult UBlueprint::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 2233–2270

```
2235 Объявляет — const UObject* GeneratedClassCDO = GeneratedClass ? GeneratedClass->GetDefaultObject() : nullptr;
2236 Объявляет — EDataValidationResult IsValid = GeneratedClassCDO ? GeneratedClassCDO->IsDataValid(Context) : EDataValidationResult::Invalid;
2237 Записывает в IsValid значение (IsValid == EDataValidationResult::NotValidated) ? EDataValidationResult::Valid : IsValid
2239 Если (SimpleConstructionScript)
2241   Объявляет — EDataValidationResult IsSCSValid = SimpleConstructionScript->IsDataValid(Context);
2242   Записывает в IsValid значение CombineDataValidationResults(IsValid, IsSCSValid)
2245 Если (InheritableComponentHandler)
2247   Объявляет — EDataValidationResult IsICHValid = InheritableComponentHandler->IsDataValid(Context);
2248   Записывает в IsValid значение CombineDataValidationResults(IsValid, IsICHValid)
2251 Перебор — for (const UActorComponent* Component : ComponentTemplates)
2253   Если (Component)
2255     Объявляет — EDataValidationResult IsComponentValid = Component->IsDataValid(Context);
2256     Записывает в IsValid значение CombineDataValidationResults(IsValid, IsComponentValid)
2260 Перебор — for (const UTimelineTemplate* Timeline : Timelines)
2262   Если (Timeline)
2264     Объявляет — EDataValidationResult IsTimelineValid = Timeline->IsDataValid(Context);
2265     Записывает в IsValid значение CombineDataValidationResults(IsValid, IsTimelineValid)
2269 Возвращает IsValid
```

<a id="sym-1318270"></a>

## UBlueprint::FindDiffs

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2272 · function

```
bool UBlueprint::FindDiffs(const UBlueprint * OtherBlueprint,FDiffResults & Results) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2272–2275

```
2274 Возвращает false
```

<a id="sym-1318271"></a>

## UBlueprint::GetFunctionNameFromClassByGuid

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2277 · function

```
FName UBlueprint::GetFunctionNameFromClassByGuid(const UClass * InClass,const FGuid FunctionGuid)
```

Возвращает результат FBlueprintEditorUtils::GetFunctionNameFromClassByGuid с аргументами InClass, FunctionGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2277–2280

```
2279 Возвращает FBlueprintEditorUtils::GetFunctionNameFromClassByGuid(InClass, FunctionGuid)
```

<a id="sym-1318272"></a>

## UBlueprint::GetFunctionGuidFromClassByFieldName

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2282 · function

```
bool UBlueprint::GetFunctionGuidFromClassByFieldName(const UClass * InClass,const FName FunctionName,FGuid & FunctionGuid)
```

Возвращает результат FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName с аргументами InClass, FunctionName, FunctionGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2282–2285

```
2284 Возвращает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(InClass, FunctionName, FunctionGuid)
```

<a id="sym-1318273"></a>

## UBlueprint::GetLastEditedUberGraph

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2287 · function

```
UEdGraph * UBlueprint::GetLastEditedUberGraph() const
```

AST · строки 2287–2312

```
2289 Цикл — for ( int32 LastEditedIndex = LastEditedDocuments.Num() - 1; LastEditedIndex >= 0; LastEditedIndex-- )
2291   Если ( UObject* Obj = LastEditedDocuments[LastEditedIndex].EditedObjectPath.ResolveObject() )
2293     Если ( UEdGraph* Graph = Cast<UEdGraph>(Obj) )
2295       Цикл — for ( int32 GraphIndex = 0; GraphIndex < UbergraphPages.Num(); GraphIndex++ )
2297         Если ( Graph == UbergraphPages[GraphIndex] )
2299           Возвращает UbergraphPages[GraphIndex]
2306 Если ( UbergraphPages.Num() > 0 )
2308   Возвращает UbergraphPages[0]
2311 Возвращает nullptr
```

<a id="sym-1318274"></a>

## UBlueprint::GetBlueprintParentClassFromAssetTags

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2316 · function

```
UClass * UBlueprint::GetBlueprintParentClassFromAssetTags(const FAssetData & BlueprintAsset)
```

AST · строки 2316–2333

```
2318 Объявляет — UClass* ParentClass = nullptr;
2319 Объявляет — FString ParentClassName;
2320 Если (!BlueprintAsset.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
2322   Вызывает BlueprintAsset.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
2325 Если (!ParentClassName.IsEmpty())
2327   Объявляет — UObject* Outer = nullptr;
2328   Вызывает ResolveName(Outer, ParentClassName, false, false)
2329   Записывает в ParentClass значение FindObject<UClass>(Outer, *ParentClassName)
2332 Возвращает ParentClass
```

<a id="sym-1318275"></a>

## UBlueprint::BroadcastChanged

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2337 · function

```
void UBlueprint::BroadcastChanged()
```

AST · строки 2337–2345

```
2339 Если (bBeingCompiled)
2341   Завершает вызов без значения
2344 Вызывает ChangedEvent.Broadcast(this)
```

<a id="sym-1318276"></a>

## UBlueprint::GetExtensions

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2349 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArrayView<const TObjectPtr<UBlueprintExtension>> UBlueprint::GetExtensions() const
```

AST · строки 2349–2352

```
2351 Возвращает Extensions
```

<a id="sym-1318277"></a>

## UBlueprint::AddExtension

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2354 · function

```
int32 UBlueprint::AddExtension(const TObjectPtr<UBlueprintExtension> & InExtension)
```

AST · строки 2354–2359

```
2356 Объявляет — int32 Index = Extensions.Add(InExtension);
2357 Вызывает OnExtensionAdded.Broadcast(InExtension)
2358 Возвращает Index
```

<a id="sym-1318278"></a>

## UBlueprint::RemoveExtension

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2361 · function

```
int32 UBlueprint::RemoveExtension(const TObjectPtr<UBlueprintExtension> & InExtension)
```

AST · строки 2361–2369

```
2363 Объявляет — int32 NumRemoved = Extensions.RemoveSingleSwap(InExtension);
2364 Если (NumRemoved > 0)
2366   Вызывает OnExtensionRemoved.Broadcast(InExtension)
2368 Возвращает NumRemoved
```

<a id="sym-1318279"></a>

## UBlueprint::GeneratedClassPreSaveRoot

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2373 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UBlueprint::GeneratedClassPreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 2373–2375

```
2374 Пустое тело функции.
```

<a id="sym-1318280"></a>

## UBlueprint::GeneratedClassPostSaveRoot

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2377 · function

```
void UBlueprint::GeneratedClassPostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 2377–2379

```
2378 Пустое тело функции.
```

<a id="sym-1318281"></a>

## UBlueprint::LoadModulesRequiredForCompilation

Source/Runtime/Engine/Private/Blueprint.cpp, строка 2384 · function

```
void UBlueprint::LoadModulesRequiredForCompilation()
```

AST · строки 2384–2391

```
2386 Объявляет — static const FName KismetCompilerModuleName("KismetCompiler");
2387 Объявляет — static const FName MovieSceneToolsModuleName("MovieSceneTools");
2389 Вызывает FModuleManager::Get().LoadModule(KismetCompilerModuleName)
2390 Вызывает FModuleManager::Get().LoadModule(MovieSceneToolsModuleName)
```

<a id="sym-1318282"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/BlueprintFunctionLibrary.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintFuncLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318283"></a>

## UBlueprintFunctionLibrary::UBlueprintFunctionLibrary

Source/Runtime/Engine/Private/BlueprintFunctionLibrary.cpp, строка 13 · function

```
UBlueprintFunctionLibrary::UBlueprintFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1318284"></a>

## UBlueprintFunctionLibrary::GetFunctionCallspace

Source/Runtime/Engine/Private/BlueprintFunctionLibrary.cpp, строка 18 · function

```
int32 UBlueprintFunctionLibrary::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

Возвращает результат GEngine->GetGlobalFunctionCallspace с аргументами Function, this, Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
```

<a id="sym-1318285"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 55 · prototype

```
DEFINE_STAT(STAT_PersistentUberGraphFrameMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1318286"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 56 · prototype

```
DEFINE_STAT(STAT_BPCompInstancingFastPathMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1318287"></a>

## WriteBPGCBreadcrumbs

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 93 · function

```
void WriteBPGCBreadcrumbs(FCrashContextExtendedWriter & Writer,const BPGCBreadcrumbsParams & Params)
```

AST · строки 93–122

```
95 Объявляет — constexpr int32 MAX_DATA_SIZE = 1024;
96 Объявляет — constexpr int32 MAX_FILENAME_SIZE = 64;
97 Объявляет — constexpr int32 MAX_THREADS_TO_LOG = 16;
99 Объявляет — static int32 ThreadCount = 0;
103 Если (ThreadCount < MAX_THREADS_TO_LOG)
107   Объявляет — TStringBuilder<MAX_DATA_SIZE> Builder;
109   Вызывает Params.Object.GetPathName(nullptr, Builder)
110   Вызывает Builder.AppendChar(TEXT('\n'))
111   Вызывает Params.BPGC.GetPathName(nullptr, Builder)
112   Вызывает Builder.AppendChar(TEXT('\n'))
114   Объявляет — TStringBuilder<MAX_FILENAME_SIZE> Filename;
116   Вызывает Filename.Appendf(TEXT("BPGCBreadcrumb_%u"), Params.ThreadId)
118   Вызывает Writer.AddString(Filename.ToString(), Builder.ToString())
121 Операция — ++ThreadCount
```

<a id="sym-1318288"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::FindFirstNativeClassInHierarchy

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 129 · function

```
UClass * UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::FindFirstNativeClassInHierarchy(UClass * InClass)
```

AST · строки 129–138

```
131 Объявляет — UClass* CurrentClass = InClass;
132 Цикл с условием — while (CurrentClass && !CurrentClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
134   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
137 Возвращает CurrentClass
```

<a id="sym-1318289"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::RequiresCompleteValueForPostConstruction

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 140 · function

```
bool UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::RequiresCompleteValueForPostConstruction(FProperty * Property)
```

AST · строки 140–199

```
142 Объявляет — static TSet<FProperty*> PropertiesRequiringCompleteValueInitialization;
144 Объявляет — static bool bIsInitialized = false;
145 Ветка препроцессора — #if WITH_EDITOR
146   Объявляет — static bool bNeedsDelegateRegistration = true;
147   Если (bNeedsDelegateRegistration)
149     Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddLambda([](EReloadCompleteReason Reason) { switch (Reason) { case EReloadCompleteReason::HotReloadManual: case EReloadCompleteReason::HotReloadAutomatic: { // Re-initialize after hot reload in editor context. bIsInitialized = false; PropertiesRequiringCompleteValueInitialization.Reset(); } break; default: break; } })
167     Записывает в bNeedsDelegateRegistration значение false
171 Если (!bIsInitialized && GConfig)
173   Объявляет — static constexpr TCHAR ConfigSection[] = TEXT("/Script/Engine.BlueprintGeneratedClass");
174   Объявляет — static constexpr TCHAR ConfigKeyName[] = TEXT("RequiresCompleteValueForPostConstruction");
178   Объявляет — TArray<FString> RequiresCompleteValueForPostConstruction_Value;
179   Если (GConfig->GetArray(ConfigSection, ConfigKeyName, RequiresCompleteValueForPostConstruction_Value, GEngineIni))
181     Вызывает PropertiesRequiringCompleteValueInitialization.Reserve(RequiresCompleteValueForPostConstruction_Value.Num())
183     Перебор — for (const FString& PropertyPathString : RequiresCompleteValueForPostConstruction_Value)
185       Объявляет — TFieldPath<FProperty> PropertyPath;
186       Вызывает PropertyPath.Generate(*PropertyPathString)
187       Если (FProperty* ResolvedProperty = PropertyPath.Get())
189         Вызывает check(ResolvedProperty->IsNative())
190         Вызывает PropertiesRequiringCompleteValueInitialization.Add(ResolvedProperty)
195   Записывает в bIsInitialized значение true
198 Возвращает PropertiesRequiringCompleteValueInitialization.Contains(Property)
```

<a id="sym-1318290"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::RequiresCompleteValueForPostConstruction::__anone1b96d320102

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 150 · function

```
UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::RequiresCompleteValueForPostConstruction::__anone1b96d320102(EReloadCompleteReason Reason)
```

Лямбда AST · строки 150–165

```
149 Захват лямбды — []
151 Выбор ветви — switch (Reason)
153   Ветка EReloadCompleteReason::HotReloadManual
154   Ветка EReloadCompleteReason::HotReloadAutomatic
157     Записывает в bIsInitialized значение false
158     Вызывает PropertiesRequiringCompleteValueInitialization.Reset()
160     Выходит из ближайшего цикла или switch — break;
162   Ветка default
163     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1318291"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ShouldInitializePropertyDuringPostConstruction

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 201 · function

```
bool UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ShouldInitializePropertyDuringPostConstruction(const FProperty & Property)
```

AST · строки 201–215

```
203 Объявляет — const UClass* OwnerClass = Property.GetOwnerClass();
204 Объявляет — const bool bIsConfigProperty = Property.HasAnyPropertyFlags(CPF_Config) && !(OwnerClass && OwnerClass->HasAnyClassFlags(CLASS_PerObjectConfig));
205 Объявляет — const bool bIsTransientProperty = Property.HasAnyPropertyFlags(CPF_Transient | CPF_DuplicateTransient | CPF_NonPIEDuplicateTransient);
206 Объявляет — const bool bIsForcePostConstructLink = Property.HasAnyPropertyFlags(CPF_ForcePostConstructLink);
209 Если (!bIsConfigProperty && !bIsForcePostConstructLink &&(!bIsTransientProperty || !Property.ContainsInstancedObjectProperty()))
211   Возвращает true
214 Возвращает false
```

<a id="sym-1318292"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateObjectPropertyValue

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 219 · function

```
void UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateObjectPropertyValue(UObject * InOuter,const FObjectProperty * InProperty,void * InValuePtr,const void * InDefValuePtr)
```

AST · строки 219–271

```
221 Вызывает check(InProperty)
224 Объявляет — UObject* ObjValue = InProperty->GetObjectPropertyValue(InValuePtr);
225 Если (!ObjValue)
228   Записывает в ObjValue значение InProperty->GetObjectPropertyValue(InDefValuePtr)
229   Если (ObjValue && ObjValue->IsDefaultSubobject() && ObjValue->HasAllFlags(RF_DefaultSubObject))
231     Вызывает check(InOuter)
234     Объявляет — UObject* CurrentValue = InOuter->GetDefaultSubobjectByName(ObjValue->GetFName());
235     Если (CurrentValue)
239       Если (CurrentValue->HasAllFlags(RF_DefaultSubObject))
241         Вызывает UE_LOGF(LogBlueprint, Warning, "%ls: Detected a NULL reference value for the class member named (%ls). Changes to this property may not be restored on load. Check to see if any changes need to be re-applied, then re-save the asset to fix this warning.", *InOuter->GetPathName(), *InProperty->GetName())
250         Вызывает InProperty->SetObjectPropertyValue(InValuePtr, CurrentValue)
255     Иначе
262       Вызывает UE_LOGF(LogBlueprint, Warning, "%ls: Missing a default subobject instance named \'%ls\'. This should have been instanced at construction time for \'%ls\'.", *InOuter->GetPathName(), *ObjValue->GetName(), *InProperty->GetOwnerStruct()->GetName())
266 Иначе
266   Если (ObjValue->IsDefaultSubobject())
269     Вызывает ValidateDefaultSubobjects(ObjValue)
```

<a id="sym-1318293"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateInstancedObjectProperty

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 273 · function

```
void UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateInstancedObjectProperty(UObject * InOuter,const FProperty * InProperty,void * InDataPtr,const void * InDefaultDataPtr)
```

AST · строки 273–331

```
276 Цикл — for (int32 ArrayIdx = 0; ArrayIdx < InProperty->ArrayDim; ++ArrayIdx)
278   Если (const FObjectProperty* ObjProp = CastField<FObjectProperty>(InProperty))
281     Объявляет — UObject* ObjValuePtr = ObjProp->ContainerPtrToValuePtr<UObject>(InDataPtr, ArrayIdx);
282     Объявляет — const UObject* DefValuePtr = ObjProp->ContainerPtrToValuePtr<UObject>(InDefaultDataPtr, ArrayIdx);
283     Вызывает ValidateObjectPropertyValue(InOuter, ObjProp, ObjValuePtr, DefValuePtr)
285   Иначе
285     Если (const FStructProperty* StructProp = CastField<FStructProperty>(InProperty))
288       Вызывает ValidateDefaultSubobjects_Inner( InOuter, StructProp->Struct, StructProp->ContainerPtrToValuePtr<void>(InDataPtr, ArrayIdx), StructProp->ContainerPtrToValuePtr<void>(InDefaultDataPtr, ArrayIdx))
294     Иначе
294       Если (const FArrayProperty* ArrProp = CastField<FArrayProperty>(InProperty))
299         Объявляет — FScriptArrayHelper_InContainer ArrValue(ArrProp, InDataPtr, ArrayIdx);
300         Объявляет — FScriptArrayHelper_InContainer DefValue(ArrProp, InDefaultDataPtr, ArrayIdx);
301         Цикл — for (int32 ValueIdx = 0; ValueIdx < ArrValue.Num() && ValueIdx < DefValue.Num(); ++ValueIdx)
303           Вызывает ValidateInstancedObjectProperty(InOuter, ArrProp->Inner, ArrValue.GetRawPtr(ValueIdx), DefValue.GetRawPtr(ValueIdx))
306       Иначе
306         Если (const FSetProperty* SetProp = CastField<FSetProperty>(InProperty))
311           Объявляет — FScriptSetHelper_InContainer SetValue(SetProp, InDataPtr, ArrayIdx);
312           Объявляет — FScriptSetHelper_InContainer DefValue(SetProp, InDefaultDataPtr, ArrayIdx);
313           Цикл — for (int32 ValueIdx = 0; ValueIdx < SetValue.Num() && ValueIdx < DefValue.Num(); ++ValueIdx)
315             Вызывает ValidateInstancedObjectProperty(InOuter, SetProp->ElementProp, SetValue.GetElementPtr(ValueIdx), DefValue.GetElementPtr(ValueIdx))
318         Иначе
318           Если (const FMapProperty* MapProp = CastField<FMapProperty>(InProperty))
323             Объявляет — FScriptMapHelper_InContainer MapValue(MapProp, InDataPtr, ArrayIdx);
324             Объявляет — FScriptMapHelper_InContainer DefValue(MapProp, InDefaultDataPtr, ArrayIdx);
325             Цикл — for (int32 ValueIdx = 0; ValueIdx < MapValue.Num() && ValueIdx < DefValue.Num(); ++ValueIdx)
327               Вызывает ValidateInstancedObjectProperty(InOuter, MapProp->ValueProp, MapValue.GetValuePtr(ValueIdx), DefValue.GetValuePtr(ValueIdx))
```

<a id="sym-1318294"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects_Inner

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 333 · function

```
void UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects_Inner(UObject * InOuter,UStruct * InStruct,void * InDataPtr,const void * InDefaultDataPtr)
```

AST · строки 333–344

```
336 Цикл — for (const FProperty* RefProp = InStruct->RefLink; RefProp; RefProp = RefProp->NextRef)
339   Если (RefProp->ContainsInstancedObjectProperty())
341     Вызывает ValidateInstancedObjectProperty(InOuter, RefProp, InDataPtr, InDefaultDataPtr)
```

<a id="sym-1318295"></a>

## UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 363 · function

```
void UE::Runtime::Engine::Private::FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects(UObject * InObject)
```

AST · строки 363–393

```
365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects)
367 Если (GBlueprintDefaultSubobjectValidationDisabled)
369   Завершает вызов без значения
372 Вызывает check(InObject)
374 Объявляет — UClass* ObjClass = InObject->GetClass();
375 Вызывает check(ObjClass)
378 Если (ObjClass->IsNative())
380   Завершает вызов без значения
384 Объявляет — UClass* NativeParentClass = FindFirstNativeClassInHierarchy(ObjClass);
385 Вызывает check(NativeParentClass)
388 Объявляет — UObject* NativeParentCDO = NativeParentClass->GetDefaultObject(false);
389 Вызывает check(NativeParentCDO)
392 Вызывает ValidateDefaultSubobjects_Inner(InObject, NativeParentClass, InObject, NativeParentCDO)
```

<a id="sym-1318296"></a>

## UBlueprintGeneratedClass::UBlueprintGeneratedClass

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 398 · function

```
UBlueprintGeneratedClass::UBlueprintGeneratedClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 398–412

```
399 Инициализирует — : Super(ObjectInitializer) #if VALIDATE_UBER_GRAPH_PERSISTENT_FRAME , UberGraphFunctionKey(0)
404 Записывает в NumReplicatedProperties значение 0
405 Записывает в bHasCookedComponentInstancingData значение false
406 Записывает в bSupportsDynamicInstancedReference значение false
407 Записывает в bCustomPropertyListForPostConstructionInitialized значение false
408 Ветка препроцессора — #if WITH_EDITORONLY_DATA
409   Записывает в bIsInternalClass значение false
410   Записывает в bIsSparseClassDataSerializable значение false
```

<a id="sym-1318297"></a>

## UBlueprintGeneratedClass::PostInitProperties

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 414 · function

```
void UBlueprintGeneratedClass::PostInitProperties()
```

AST · строки 414–422

```
416 Вызывает Super::PostInitProperties()
417 Если (HasAnyFlags(RF_ClassDefaultObject))
420   Записывает в CppClassStaticFunctions значение UOBJECT_CPPCLASS_STATICFUNCTIONS_FORCLASS(UBlueprintGeneratedClass)
```

<a id="sym-1318298"></a>

## UBlueprintGeneratedClass::PostLoad

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 424 · function

```
void UBlueprintGeneratedClass::PostLoad()
```

AST · строки 424–515

```
426 Вызывает Super::PostLoad()
428 Ветка препроцессора — #if WITH_EDITORONLY_DATA
429   Ветка препроцессора — #if WITH_EDITOR
431     Если (GEditor && bCooked)
433       Вызывает SetFlags(RF_Standalone)
437   Если (!bCooked)
439     Если (GetAuthoritativeClass() != this)
441       Завершает вызов без значения
444     Объявляет — UObject* ClassCDO = GetDefaultObject(false);
447     Операция — struct FCheckIfComponentChildHelper { static bool IsComponentChild(UObject* CurrObj, const UObject* CDO) { UObject* OuterObject = CurrObj ? CurrObj->GetOuter() : nullptr; const bool bValidOuter = OuterObject && (OuterObject != CDO); return bValidOuter ? (OuterObject->IsDefaultSubobject() || IsComponentChild(OuterObject, CDO)) : false; }; }
457     Если (ClassCDO)
459       Вызывает ForEachObjectWithOuter(ClassCDO, [ClassCDO](UObject* CurrObj) { const bool bComponentChild = FCheckIfComponentChildHelper::IsComponentChild(CurrObj, ClassCDO); if (!CurrObj->IsDefaultSubobject() && !CurrObj->IsRooted() && !bComponentChild) { CurrObj->MarkAsGarbage(); } })
469     Если (GetLinkerUEVersion() < VER_UE4_CLASS_NOTPLACEABLE_ADDED)
472       Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(ClassGeneratedBy);
473       Если (ensure(Blueprint) && Blueprint->BlueprintType != BPTYPE_MacroLibrary)
475         Обновляет ClassFlags операцией &= с ~CLASS_NotPlaceable
479     Ветка препроцессора — #if UE_BLUEPRINT_EVENTGRAPH_FASTCALLS
481       Перебор — for (const FEventGraphFastCallPair& Pair : FastCallPairs_DEPRECATED)
483         Записывает в Pair.FunctionToPatch->EventGraphFunction значение UberGraphFunction
484         Записывает в Pair.FunctionToPatch->EventGraphCallOffset значение Pair.EventGraphCallOffset
491 Если (!FPlatformProperties::RequiresCookedData() && GetAllowNativeComponentClassOverrides())
493   Перебор — for (FBPComponentClassOverride& Override : ComponentClassOverrides)
495     Объявляет — const FString ComponentName = Override.ComponentName.ToString();
496     Объявляет — UClass* ClassToCheck = this;
497     Цикл с условием — while (ClassToCheck)
499       Если (const TMap<FString, FString>* ValueChanges = FCoreRedirects::GetValueRedirects(ECoreRedirectFlags::Type_Class, ClassToCheck))
501         Если (const FString* NewComponentName = ValueChanges->Find(ComponentName))
503           Записывает в Override.ComponentName значение **NewComponentName
504           Выходит из ближайшего цикла или switch — break;
507       Записывает в ClassToCheck значение ClassToCheck->GetSuperClass()
512 Вызывает InitializeFieldNotifies()
514 Вызывает AssembleReferenceTokenStream(true)
```

<a id="sym-1318299"></a>

## UBlueprintGeneratedClass::PostLoad::FCheckIfComponentChildHelper::IsComponentChild

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 449 · function

```
bool UBlueprintGeneratedClass::PostLoad::FCheckIfComponentChildHelper::IsComponentChild(UObject * CurrObj,const UObject * CDO)
```

AST · строки 449–454

```
451 Объявляет — UObject* OuterObject = CurrObj ? CurrObj->GetOuter() : nullptr;
452 Объявляет — const bool bValidOuter = OuterObject && (OuterObject != CDO);
453 Возвращает bValidOuter ? (OuterObject->IsDefaultSubobject() || IsComponentChild(OuterObject, CDO)) : false
```

<a id="sym-1318300"></a>

## UBlueprintGeneratedClass::PostLoad::__anone1b96d320202

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 460 · function

```
UBlueprintGeneratedClass::PostLoad::__anone1b96d320202(UObject* CurrObj)
```

Лямбда AST · строки 460–466

```
459 Захват лямбды — [ClassCDO]
461 Объявляет — const bool bComponentChild = FCheckIfComponentChildHelper::IsComponentChild(CurrObj, ClassCDO);
462 Если (!CurrObj->IsDefaultSubobject() && !CurrObj->IsRooted() && !bComponentChild)
464   Вызывает CurrObj->MarkAsGarbage()
```

<a id="sym-1318301"></a>

## UBlueprintGeneratedClass::InitializeFieldNotifies

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 517 · function

```
void UBlueprintGeneratedClass::InitializeFieldNotifies()
```

AST · строки 517–532

```
520 Записывает в FieldNotifiesStartBitNumber значение 0
521 Если (FieldNotifies.Num() && ImplementsInterface(UNotifyFieldValueChanged::StaticClass()) && ensure(GetDefaultObject(false)))
523   Объявляет — int32 NumberOfField = 0;
524   Вызывает TScriptInterface<INotifyFieldValueChanged>(GetDefaultObject(false))->GetFieldNotificationDescriptor().ForEachField(this, [&NumberOfField](::UE::FieldNotification::FFieldId FielId) { ++NumberOfField; return true; })
529   Записывает в FieldNotifiesStartBitNumber значение NumberOfField - FieldNotifies.Num()
530   Вызывает ensureMsgf(FieldNotifiesStartBitNumber >= 0, TEXT("The FieldNotifyStartIndex is negative. The number of field should be positive."))
```

<a id="sym-1318302"></a>

## UBlueprintGeneratedClass::InitializeFieldNotifies::__anone1b96d320302

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 525 · function

```
UBlueprintGeneratedClass::InitializeFieldNotifies::__anone1b96d320302(::UE::FieldNotification::FFieldId FielId)
```

Лямбда AST · строки 525–528

```
524 Захват лямбды — [&NumberOfField]
526 Операция — ++NumberOfField
527 Возвращает true
```

<a id="sym-1318303"></a>

## UBlueprintGeneratedClass::GetAssetRegistryTags

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 534 · function

```
void UBlueprintGeneratedClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 534–612

```
536 Вызывает Super::GetAssetRegistryTags(Context)
538 Объявляет — FString NativeParentClassName;
539 Объявляет — FString ParentClassName;
541 Если (UClass* ParentClass = GetSuperClass())
543   Записывает в ParentClassName значение FObjectPropertyBase::GetExportPath(ParentClass)
546   Объявляет — UClass* NativeParentClass = ParentClass;
547   Цикл с условием — while (Cast<UBlueprintGeneratedClass>(NativeParentClass))
549     Записывает в NativeParentClass значение NativeParentClass->GetSuperClass()
551   Записывает в NativeParentClassName значение FObjectPropertyBase::GetExportPath(NativeParentClass)
553 Иначе
555   Записывает в NativeParentClassName значение ParentClassName = TEXT("None")
558 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::ParentClassPath, ParentClassName, FAssetRegistryTag::TT_Alphabetical))
559 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::NativeParentClassPath, NativeParentClassName, FAssetRegistryTag::TT_Alphabetical))
560 Вызывает Context.AddTag(FAssetRegistryTag(FBlueprintTags::ClassFlags, FString::FromInt((uint32)GetClassFlags()), FAssetRegistryTag::TT_Hidden))
562 Ветка препроцессора — #if WITH_EDITORONLY_DATA
564   Объявляет — const FEditorTags* EditorTagsToAdd = &CookedEditorTags;
565   Объявляет — FEditorTags EditorTags;
566   Если (CookedEditorTags.Num() == 0)
568     Вызывает GetEditorTags(EditorTags)
569     Записывает в EditorTagsToAdd значение &EditorTags
572   Перебор — for (const auto& EditorTag : *EditorTagsToAdd)
574     Вызывает Context.AddTag(FAssetRegistryTag(EditorTag.Key, EditorTag.Value, FAssetRegistryTag::TT_Hidden))
577   Если (const UObject* CDO = GetDefaultObject())
579     Если (const IAssetRegistryTagProviderInterface* AssetRegistryProvider = Cast<IAssetRegistryTagProviderInterface>(CDO))
581       Если (AssetRegistryProvider->ShouldAddCDOTagsToBlueprintClass())
583         Вызывает CDO->GetAssetRegistryTags(Context)
589 Ветка препроцессора — #if WITH_EDITOR
598   Если (UE::IsSavingPackage() && !IsRunningCookCommandlet())
600     Если (AActor* BlueprintCDO = Cast<AActor>(GetDefaultObject(false)))
602       Если (UPackage* BlueprintCDOPackage = BlueprintCDO->GetPackage())
604         Если (!FPackageName::IsTempPackage(BlueprintCDOPackage->GetName()) && !BlueprintCDOPackage->HasAnyPackageFlags(PKG_PlayInEditor))
606           Вызывает FWorldPartitionActorDescUtils::AppendAssetDataTagsFromActor(BlueprintCDO, Context)
```

<a id="sym-1318304"></a>

## UBlueprintGeneratedClass::GetAdditionalAssetDataObjectsForCook

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 615 · function

```
void UBlueprintGeneratedClass::GetAdditionalAssetDataObjectsForCook(FArchiveCookContext & CookContext,TArray<UObject * > & OutObjects) const
```

AST · строки 615–624

```
618 Вызывает Super::GetAdditionalAssetDataObjectsForCook(CookContext, OutObjects)
619 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(ClassGeneratedBy);
620 Если (Blueprint && Blueprint->GetPackage() == GetPackage())
622   Вызывает OutObjects.Add(Blueprint)
```

<a id="sym-1318305"></a>

## UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 626 · function

```
void UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 626–645

```
628 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
630 Объявляет — auto FixTagValueShortClassName = [&Context](FName TagName, FAssetRegistryTag::ETagType TagType) { FString TagValue = Context.GetAssetData().GetTagValueRef<FString>(TagName); if (!TagValue.IsEmpty() && TagValue != TEXT("None")) { if (UClass::TryFixShortClassNameExportPath(TagValue, ELogVerbosity::Warning, TEXT("UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride"), true /* bClearOnError */)) { Context.AddTagToUpdate(FAssetRegistryTag(TagName, TagValue, TagType)); } } };
643 Вызывает FixTagValueShortClassName(FBlueprintTags::ParentClassPath, FAssetRegistryTag::TT_Alphabetical)
644 Вызывает FixTagValueShortClassName(FBlueprintTags::NativeParentClassPath, FAssetRegistryTag::TT_Alphabetical)
```

<a id="sym-1318306"></a>

## UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride::__anone1b96d320402

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 631 · function

```
UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride::__anone1b96d320402(FName TagName, FAssetRegistryTag::ETagType TagType)
```

Лямбда AST · строки 631–641

```
630 Захват лямбды — [&Context]
632 Объявляет — FString TagValue = Context.GetAssetData().GetTagValueRef<FString>(TagName);
633 Если (!TagValue.IsEmpty() && TagValue != TEXT("None"))
635   Если (UClass::TryFixShortClassNameExportPath(TagValue, ELogVerbosity::Warning, TEXT("UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride"), true /* bClearOnError */))
638     Вызывает Context.AddTagToUpdate(FAssetRegistryTag(TagName, TagValue, TagType))
```

<a id="sym-1318307"></a>

## UBlueprintGeneratedClass::GetPrimaryAssetId

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 648 · function

```
FPrimaryAssetId UBlueprintGeneratedClass::GetPrimaryAssetId() const
```

AST · строки 648–671

```
650 Объявляет — FPrimaryAssetId AssetId;
651 Если (!GetDefaultObject(false))
655   Вызывает verify(HasAnyFlags(RF_ClassDefaultObject))
656   Возвращает AssetId
659 Записывает в AssetId значение GetDefaultObject(false)->GetPrimaryAssetId()
670 Возвращает AssetId
```

<a id="sym-1318308"></a>

## UBlueprintGeneratedClass::GetAuthoritativeClass

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 675 · function

```
UClass * UBlueprintGeneratedClass::GetAuthoritativeClass()
```

AST · строки 675–693

```
677 Если (nullptr == ClassGeneratedBy)
680   Если (bCooked || RootPackageHasAnyFlags(PKG_Cooked))
682     Возвращает this
684   Иначе
686     Вызывает UE_LOGF(LogBlueprint, Fatal, "UBlueprintGeneratedClass::GetAuthoritativeClass: ClassGeneratedBy is null. class '%ls'", *GetPathName())
690 Объявляет — UBlueprint* GeneratingBP = CastChecked<UBlueprint>(ClassGeneratedBy);
692 Возвращает (GeneratingBP->GeneratedClass != NULL) ? GeneratingBP->GeneratedClass : this
```

<a id="sym-1318309"></a>

## UBlueprintGeneratedClass::ConditionalRecompileClass

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 695 · function

```
void UBlueprintGeneratedClass::ConditionalRecompileClass(FUObjectSerializeContext * InLoadContext)
```

Передаёт управление FBlueprintCompilationManager::FlushCompilationQueue с аргументами InLoadContext. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает FBlueprintCompilationManager::FlushCompilationQueue(InLoadContext)
```

<a id="sym-1318310"></a>

## UBlueprintGeneratedClass::FlushCompilationQueueForLevel

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 700 · function

```
void UBlueprintGeneratedClass::FlushCompilationQueueForLevel()
```

AST · строки 700–706

```
702 Если (Cast<ULevelScriptBlueprint>(ClassGeneratedBy))
704   Вызывает FBlueprintCompilationManager::FlushCompilationQueue(nullptr)
```

<a id="sym-1318311"></a>

## UBlueprintGeneratedClass::GetArchetypeForCDO

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 708 · function

```
UObject * UBlueprintGeneratedClass::GetArchetypeForCDO() const
```

AST · строки 708–717

```
710 Если (OverridenArchetypeForCDO)
712   Вызывает ensure(OverridenArchetypeForCDO->IsA(GetSuperClass()))
713   Возвращает OverridenArchetypeForCDO
716 Возвращает Super::GetArchetypeForCDO()
```

<a id="sym-1318312"></a>

## UBlueprintGeneratedClass::SerializeDefaultObject

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 720 · function

```
void UBlueprintGeneratedClass::SerializeDefaultObject(UObject * Object,FStructuredArchive::FSlot Slot)
```

AST с фрагментами · строки 720–900

```
722 Объявляет — UE::TScopeLock SerializeAndPostLoadLock(SerializeAndPostLoadCritical);
723 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
725 Ветка препроцессора — #if WITH_EDITOR
726   Объявляет — using namespace UE::Runtime::Engine::Private;
727   Если (UnderlyingArchive.IsSaving() && !UnderlyingArchive.IsObjectReferenceCollector() && Object == GetDefaultObject(false))
730     Вызывает FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects(Object)
734 Вызывает Super::SerializeDefaultObject(Object, Slot)
736 Если (UnderlyingArchive.IsLoading() && !UnderlyingArchive.IsObjectReferenceCollector() && Object == GetDefaultObject(false))
738   Ветка препроцессора — #if WITH_EDITOR
740     Вызывает FBlueprintGeneratedClassUtils::ValidateDefaultSubobjects(Object)
743   Вызывает CreatePersistentUberGraphFrame(Object, true)
747   Вызывает UpdateCustomPropertyListForPostConstruction()
749   Объявляет — const FString BPGCName = GetName();
750   Объявляет — auto BuildCachedPropertyDataLambda = [BPGCName](FBlueprintCookedComponentInstancingData& CookedData, UActorComponent* SourceTemplate, FString CompVarName) { if (CookedData.bHasValidCookedData) { // This feature requires EDL at cook time, so ensure that the source template is also fully loaded at this point. // Also ensure that the source template is not a class default object; it must always be a unique archetype object. if (SourceTemplate != nullptr && ensure(!SourceTemplate->HasAnyFlags(RF_NeedLoad)) && ensure(!SourceTemplate->HasAnyFlags(RF_ClassDefaultObject))) { CookedData.BuildCachedPropertyDataFromTemplate(SourceTemplate); } else { // This situation is unexpected; templates that are filtered out by context should not be generating fast path data at cook time. Emit a warning about this. UE_LOGF(LogBlueprint, Warning, "BPComp fast path (%ls.%ls) : Invalid source template. Will use slow path for dynamic instancing.", *BPGCName, *CompVarName); // Invalidate the cooked data so that we fall back to using the slow path when dynamically instancing this node. CookedData.bHasValidCookedData = false; } } };
773   Ветка препроцессора — #if WITH_EDITOR
774     Объявляет — const bool bShouldUseCookedComponentInstancingData = bHasCookedComponentInstancingData && !GIsEditor;
775     Ветка препроцессора — #else
776       Объявляет — const bool bShouldUseCookedComponentInstancingData = bHasCookedComponentInstancingData;
779   Если (InheritableComponentHandler && bShouldUseCookedComponentInstancingData)
781     Цикл — for (auto RecordIt = InheritableComponentHandler->CreateRecordIterator(); RecordIt; ++RecordIt)
783       Вызывает BuildCachedPropertyDataLambda(RecordIt->CookedComponentInstancingData, RecordIt->ComponentTemplate, RecordIt->ComponentKey.GetSCSVariableName().ToString())
787   Если (bShouldUseCookedComponentInstancingData)
790     Если (SimpleConstructionScript)
792       Объявляет — const TArray<USCS_Node*>& AllSCSNodes = SimpleConstructionScript->GetAllNodes();
793       Перебор — for (USCS_Node* SCSNode : AllSCSNodes)
795         Вызывает BuildCachedPropertyDataLambda(SCSNode->CookedComponentInstancingData, SCSNode->ComponentTemplate, SCSNode->GetVariableName().ToString())
800     Если (CookedComponentInstancingData.Num() > 0)
802       Перебор — for (UActorComponent* ComponentTemplate : ComponentTemplates)
804         Если (ComponentTemplate)
806           Объявляет — FBlueprintCookedComponentInstancingData* ComponentInstancingData = CookedComponentInstancingData.Find(ComponentTemplate->GetFName());
807           Если (ComponentInstancingData != nullptr)
809             Вызывает BuildCachedPropertyDataLambda(*ComponentInstancingData, ComponentTemplate, ComponentTemplate->GetName())
817 Вызывает UnderlyingArchive.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
819 Объявляет — bool bSkipSparseClassDataSerialization = false;
820 Если (UnderlyingArchive.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SparseClassDataStructSerialization)
822   Если (UnderlyingArchive.IsSaving())
824     Объявляет — UScriptStruct* SerializedSparseClassDataStruct = SparseClassDataStruct;
825     Если (!UE::Reflection::DoesSparseClassDataOverrideArchetype(this, [&UnderlyingArchive](FProperty* P) { return P->ShouldSerializeValue(UnderlyingArchive);}))
829       Записывает в SerializedSparseClassDataStruct значение nullptr
830       Записывает в bSkipSparseClassDataSerialization значение true
832     Операция — UnderlyingArchive << SerializedSparseClassDataStruct
834   Иначе
834     Если (UnderlyingArchive.IsLoading())
836       Объявляет — UScriptStruct* SerializedSparseClassDataStruct = nullptr;
837       Операция — UnderlyingArchive << SerializedSparseClassDataStruct
838       Если (SparseClassDataStruct != SerializedSparseClassDataStruct)
840         Вызывает CleanupSparseClassData()
841         Записывает в SparseClassDataStruct значение SerializedSparseClassDataStruct
843       Если (!SparseClassDataStruct)
849         Записывает в bSkipSparseClassDataSerialization значение true
854 Ветка препроцессора — #if WITH_EDITORONLY_DATA
855   Если (bIsSparseClassDataSerializable || GetPackage()->HasAnyPackageFlags(PKG_Cooked))
855     Операция — 
858 Если (bSkipSparseClassDataSerialization)
861   Если (UnderlyingArchive.IsLoading())
863     Если (const FLinkerLoad* Linker = Object->GetLinker())
865       Объявляет — const int32 LinkerIndex = Object->GetLinkerIndex();
866       Объявляет — const FObjectExport& Export = Linker->ExportMap[LinkerIndex];
867       Вызывает UnderlyingArchive.Seek(Export.SerialOffset + Export.SerialSize)
871 Иначе
871   Если (SparseClassDataStruct)
873     Вызывает SerializeSparseClassData(FStructuredArchiveFromArchive(UnderlyingArchive).GetSlot())
877 Если (UnderlyingArchive.IsLoading())
879   Если (!SparseClassDataStruct)
881     Записывает в SparseClassDataStruct значение GetSparseClassDataArchetypeStruct()
884   Ветка препроцессора — #if WITH_EDITOR
885     Если (!GetPackage()->HasAnyPackageFlags(PKG_Cooked))
887       Вызывает PrepareToConformSparseClassData(GetSparseClassDataArchetypeStruct())
888       Если (UObject* CDO = GetDefaultObject(false))
894         Вызывает ConformSparseClassData(CDO)
895         Вызывает CDO->MoveDataToSparseClassDataStruct()
```

<a id="sym-1318313"></a>

## UBlueprintGeneratedClass::SerializeDefaultObject::__anone1b96d320502

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 751 · function

```
UBlueprintGeneratedClass::SerializeDefaultObject::__anone1b96d320502(FBlueprintCookedComponentInstancingData& CookedData, UActorComponent* SourceTemplate, FString CompVarName)
```

Лямбда AST · строки 751–771

```
750 Захват лямбды — [BPGCName]
752 Если (CookedData.bHasValidCookedData)
756   Если (SourceTemplate != nullptr && ensure(!SourceTemplate->HasAnyFlags(RF_NeedLoad)) && ensure(!SourceTemplate->HasAnyFlags(RF_ClassDefaultObject)))
760     Вызывает CookedData.BuildCachedPropertyDataFromTemplate(SourceTemplate)
762   Иначе
765     Вызывает UE_LOGF(LogBlueprint, Warning, "BPComp fast path (%ls.%ls) : Invalid source template. Will use slow path for dynamic instancing.", *BPGCName, *CompVarName)
768     Записывает в CookedData.bHasValidCookedData значение false
```

<a id="sym-1318314"></a>

## UBlueprintGeneratedClass::SerializeDefaultObject::__anone1b96d320602

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 825 · function

```
UBlueprintGeneratedClass::SerializeDefaultObject::__anone1b96d320602(FProperty* P)
```

Лямбда AST · строки 825–825

```
825 Захват лямбды — [&UnderlyingArchive]
825 Возвращает P->ShouldSerializeValue(UnderlyingArchive)
```

<a id="sym-1318315"></a>

## UBlueprintGeneratedClass::PostLoadDefaultObject

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 902 · function

```
void UBlueprintGeneratedClass::PostLoadDefaultObject(UObject * Object)
```

AST · строки 902–933

```
904 Объявляет — UE::TScopeLock SerializeAndPostLoadLock(SerializeAndPostLoadCritical);
906 Вызывает Super::PostLoadDefaultObject(Object)
908 Если (Object == GetDefaultObject(false))
911   Вызывает UpdateCustomPropertyListForPostConstruction()
914   Если (HasAnyClassFlags(CLASS_Config))
916     Вызывает GetDefaultObject(false)->LoadConfig()
920 Ветка препроцессора — #if WITH_EDITOR
921   Если (!GetPackage()->HasAnyPackageFlags(PKG_Cooked))
923     Вызывает ConformSparseClassData(Object)
924     Вызывает Object->MoveDataToSparseClassDataStruct()
927   Если (Object->GetSparseClassDataStruct())
930     Записывает в bIsSparseClassDataSerializable значение true
```

<a id="sym-1318316"></a>

## UBlueprintGeneratedClass::ReinitializeObjectAfterCompile

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 936 · function

```
void UBlueprintGeneratedClass::ReinitializeObjectAfterCompile(UObject * Object) const
```

Передаёт управление HandleReinitializeObjectAfterCompile с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает HandleReinitializeObjectAfterCompile(Object)
```

<a id="sym-1318317"></a>

## UBlueprintGeneratedClass::PrepareToConformSparseClassData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 941 · function

```
void UBlueprintGeneratedClass::PrepareToConformSparseClassData(UScriptStruct * SparseClassDataArchetypeStruct)
```

AST · строки 941–964

```
943 Вызывает checkf(SparseClassDataPendingConformStruct.IsExplicitlyNull() && SparseClassDataPendingConform == nullptr, TEXT("PrepareToConformSparseClassData was called while data was already pending conform!"))
945 Если (SparseClassDataStruct)
947   Если (SparseClassDataStruct != SparseClassDataArchetypeStruct)
949     Если (SparseClassDataArchetypeStruct)
951       Записывает в SparseClassDataPendingConformStruct значение SparseClassDataStruct
952       Записывает в SparseClassDataPendingConform значение SparseClassData
954       Записывает в SparseClassDataStruct значение SparseClassDataArchetypeStruct
955       Записывает в SparseClassData значение nullptr
957     Иначе
959       Вызывает CleanupSparseClassData()
960       Записывает в SparseClassDataStruct значение nullptr
```

<a id="sym-1318318"></a>

## UBlueprintGeneratedClass::ConformSparseClassData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 966 · function

```
void UBlueprintGeneratedClass::ConformSparseClassData(UObject * Object)
```

AST · строки 966–1007

```
968 Если (UScriptStruct* SparseClassDataPendingConformStructPtr = SparseClassDataPendingConformStruct.Get(); SparseClassDataPendingConformStructPtr && SparseClassDataPendingConform)
972   Если (!Object->ConformSparseClassDataStruct(SparseClassDataPendingConformStructPtr, SparseClassDataPendingConform))
974     Объявляет — UScriptStruct* SparseClassDataArchetypeStruct = GetSparseClassDataArchetypeStruct();
977     Объявляет — UScriptStruct* SparseClassDataStructToCopy = nullptr;
978     Если (SparseClassDataArchetypeStruct->IsChildOf(SparseClassDataPendingConformStructPtr))
980       Записывает в SparseClassDataStructToCopy значение SparseClassDataPendingConformStructPtr
982     Иначе
982       Если (SparseClassDataPendingConformStructPtr->IsChildOf(SparseClassDataArchetypeStruct))
984         Записывает в SparseClassDataStructToCopy значение SparseClassDataArchetypeStruct
986     Если (SparseClassDataStructToCopy)
990       Объявляет — void* const ThisSparseClassData = GetOrCreateSparseClassData();
991       Цикл — for (TFieldIterator<FProperty> It(SparseClassDataStructToCopy); It; ++It)
993         Вызывает It->CopyCompleteValue_InContainer(ThisSparseClassData, SparseClassDataPendingConform)
998   Вызывает SparseClassDataPendingConformStructPtr->DestroyStruct(SparseClassDataPendingConform)
1001 Записывает в SparseClassDataPendingConformStruct значение nullptr
1002 Если (SparseClassDataPendingConform)
1004   Вызывает FMemory::Free(SparseClassDataPendingConform)
1005   Записывает в SparseClassDataPendingConform значение nullptr
```

<a id="sym-1318319"></a>

## UBlueprintGeneratedClass::BuildCustomPropertyListForPostConstruction

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1010 · function

```
bool UBlueprintGeneratedClass::BuildCustomPropertyListForPostConstruction(FCustomPropertyListNode * & InPropertyList,UStruct * InStruct,const uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

AST · строки 1010–1111

```
1012 Объявляет — using namespace UE::Runtime::Engine::Private;
1014 Объявляет — const UClass* OwnerClass = Cast<UClass>(InStruct);
1015 Объявляет — FCustomPropertyListNode** CurrentNodePtr = &InPropertyList;
1017 Цикл — for (FProperty* Property = InStruct->PropertyLink; Property; Property = Property->PropertyLinkNext)
1019   Если (FBlueprintGeneratedClassUtils::ShouldInitializePropertyDuringPostConstruction(*Property))
1022     Объявляет — const bool bAlwaysUseCompleteValue = FBlueprintGeneratedClassUtils::RequiresCompleteValueForPostConstruction(Property);
1024     Цикл — for (int32 Idx = 0; Idx < Property->ArrayDim; Idx++)
1026       Объявляет — const uint8* PropertyValue = Property->ContainerPtrToValuePtr<uint8>(DataPtr, Idx);
1027       Объявляет — const uint8* DefaultPropertyValue = Property->ContainerPtrToValuePtrForDefaults<uint8>(InStruct, DefaultDataPtr, Idx);
1029       Объявляет — bool bUseCompleteValue = bAlwaysUseCompleteValue;
1030       Если (!bUseCompleteValue)
1033         Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1036           Записывает в *CurrentNodePtr значение new FCustomPropertyListNode(Property, Idx)
1037           Вызывает CustomPropertyListForPostConstruction.Add(*CurrentNodePtr)
1039           Объявляет — UScriptStruct::ICppStructOps* CppStructOps = nullptr;
1040           Если (StructProperty->Struct)
1042             Записывает в CppStructOps значение StructProperty->Struct->GetCppStructOps()
1046           Объявляет — bool bIsIdentical = false;
1047           Объявляет — const uint32 PortFlags = 0;
1048           Если (!CppStructOps || !CppStructOps->HasIdentical() || !CppStructOps->Identical(PropertyValue, DefaultPropertyValue, PortFlags, bIsIdentical))
1051             Записывает в bIsIdentical значение !BuildCustomPropertyListForPostConstruction((*CurrentNodePtr)->SubPropertyList, StructProperty->Struct, PropertyValue, DefaultPropertyValue)
1054           Если (!bIsIdentical)
1057             Записывает в CurrentNodePtr значение &(*CurrentNodePtr)->PropertyListNext
1059           Иначе
1062             Вызывает CustomPropertyListForPostConstruction.RemoveAt(CustomPropertyListForPostConstruction.Num() - 1)
1065             Записывает в *CurrentNodePtr значение nullptr
1068         Иначе
1068           Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
1071             Записывает в *CurrentNodePtr значение new FCustomPropertyListNode(Property, Idx)
1072             Вызывает CustomPropertyListForPostConstruction.Add(*CurrentNodePtr)
1075             Если (BuildCustomArrayPropertyListForPostConstruction(ArrayProperty, (*CurrentNodePtr)->SubPropertyList, PropertyValue, DefaultPropertyValue))
1078               Записывает в CurrentNodePtr значение &(*CurrentNodePtr)->PropertyListNext
1080             Иначе
1083               Вызывает CustomPropertyListForPostConstruction.RemoveAt(CustomPropertyListForPostConstruction.Num() - 1)
1086               Записывает в *CurrentNodePtr значение nullptr
1089           Иначе
1092             Записывает в bUseCompleteValue значение true
1096       Если (bUseCompleteValue && !Property->Identical(PropertyValue, DefaultPropertyValue))
1099         Записывает в *CurrentNodePtr значение new FCustomPropertyListNode(Property, Idx)
1100         Вызывает CustomPropertyListForPostConstruction.Add(*CurrentNodePtr)
1103         Записывает в CurrentNodePtr значение &(*CurrentNodePtr)->PropertyListNext
1110 Возвращает (InPropertyList != nullptr)
```

<a id="sym-1318320"></a>

## UBlueprintGeneratedClass::BuildCustomArrayPropertyListForPostConstruction

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1113 · function

```
bool UBlueprintGeneratedClass::BuildCustomArrayPropertyListForPostConstruction(FArrayProperty * ArrayProperty,FCustomPropertyListNode * & InPropertyList,const uint8 * DataPtr,const uint8 * DefaultDataPtr,int32 StartIndex)
```

AST · строки 1113–1207

```
1115 Объявляет — FCustomPropertyListNode** CurrentArrayNodePtr = &InPropertyList;
1117 Объявляет — FScriptArrayHelper ArrayValueHelper(ArrayProperty, DataPtr);
1118 Объявляет — FScriptArrayHelper DefaultArrayValueHelper(ArrayProperty, DefaultDataPtr);
1120 Цикл — for (int32 ArrayValueIndex = StartIndex; ArrayValueIndex < ArrayValueHelper.Num(); ++ArrayValueIndex)
1122   Объявляет — const int32 DefaultArrayValueIndex = ArrayValueIndex - StartIndex;
1123   Если (DefaultArrayValueIndex < DefaultArrayValueHelper.Num())
1125     Объявляет — const uint8* ArrayPropertyValue = ArrayValueHelper.GetRawPtr(ArrayValueIndex);
1126     Объявляет — const uint8* DefaultArrayPropertyValue = DefaultArrayValueHelper.GetRawPtr(DefaultArrayValueIndex);
1128     Если (FStructProperty* InnerStructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
1131       Записывает в *CurrentArrayNodePtr значение new FCustomPropertyListNode(ArrayProperty, ArrayValueIndex)
1132       Вызывает CustomPropertyListForPostConstruction.Add(*CurrentArrayNodePtr)
1134       Объявляет — UScriptStruct::ICppStructOps* CppStructOps = nullptr;
1135       Если (InnerStructProperty->Struct)
1137         Записывает в CppStructOps значение InnerStructProperty->Struct->GetCppStructOps()
1141       Объявляет — bool bIsIdentical = false;
1142       Объявляет — const uint32 PortFlags = 0;
1143       Если (!CppStructOps || !CppStructOps->HasIdentical() || !CppStructOps->Identical(ArrayPropertyValue, DefaultArrayPropertyValue, PortFlags, bIsIdentical))
1146         Записывает в bIsIdentical значение !BuildCustomPropertyListForPostConstruction((*CurrentArrayNodePtr)->SubPropertyList, InnerStructProperty->Struct, ArrayPropertyValue, DefaultArrayPropertyValue)
1149       Если (!bIsIdentical)
1152         Записывает в CurrentArrayNodePtr значение &(*CurrentArrayNodePtr)->PropertyListNext
1154       Иначе
1157         Вызывает CustomPropertyListForPostConstruction.RemoveAt(CustomPropertyListForPostConstruction.Num() - 1)
1160         Записывает в *CurrentArrayNodePtr значение nullptr
1163     Иначе
1163       Если (FArrayProperty* InnerArrayProperty = CastField<FArrayProperty>(ArrayProperty->Inner))
1166         Записывает в *CurrentArrayNodePtr значение new FCustomPropertyListNode(ArrayProperty, ArrayValueIndex)
1167         Вызывает CustomPropertyListForPostConstruction.Add(*CurrentArrayNodePtr)
1170         Если (BuildCustomArrayPropertyListForPostConstruction(InnerArrayProperty, (*CurrentArrayNodePtr)->SubPropertyList, ArrayPropertyValue, DefaultArrayPropertyValue))
1173           Записывает в CurrentArrayNodePtr значение &(*CurrentArrayNodePtr)->PropertyListNext
1175         Иначе
1178           Вызывает CustomPropertyListForPostConstruction.RemoveAt(CustomPropertyListForPostConstruction.Num() - 1)
1181           Записывает в *CurrentArrayNodePtr значение nullptr
1184       Иначе
1184         Если (!ArrayProperty->Inner->Identical(ArrayPropertyValue, DefaultArrayPropertyValue))
1187           Записывает в *CurrentArrayNodePtr значение new FCustomPropertyListNode(ArrayProperty, ArrayValueIndex)
1188           Вызывает CustomPropertyListForPostConstruction.Add(*CurrentArrayNodePtr)
1191           Записывает в CurrentArrayNodePtr значение &(*CurrentArrayNodePtr)->PropertyListNext
1194   Иначе
1197     Записывает в *CurrentArrayNodePtr значение new FCustomPropertyListNode(nullptr, ArrayValueIndex)
1198     Вызывает CustomPropertyListForPostConstruction.Add(*CurrentArrayNodePtr)
1201     Выходит из ближайшего цикла или switch — break;
1206 Возвращает (InPropertyList != nullptr || ArrayValueHelper.Num() != DefaultArrayValueHelper.Num())
```

<a id="sym-1318321"></a>

## UBlueprintGeneratedClass::UpdateCustomPropertyListForPostConstruction

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1209 · function

```
void UBlueprintGeneratedClass::UpdateCustomPropertyListForPostConstruction()
```

AST · строки 1209–1228

```
1211 Объявляет — using namespace UE::Runtime::Engine::Private;
1214 Вызывает CustomPropertyListForPostConstruction.Reset()
1215 Записывает в bCustomPropertyListForPostConstructionInitialized значение false
1218 Если (UClass* SuperClass = FBlueprintGeneratedClassUtils::FindFirstNativeClassInHierarchy(GetSuperClass()))
1220   Вызывает check(GetDefaultObject(false) != nullptr)
1223   Объявляет — FCustomPropertyListNode* PropertyList = nullptr;
1224   Вызывает BuildCustomPropertyListForPostConstruction(PropertyList, SuperClass, (uint8*)GetDefaultObject(false), (uint8*)SuperClass->GetDefaultObject(false))
1227 Записывает в bCustomPropertyListForPostConstructionInitialized значение true
```

<a id="sym-1318322"></a>

## UBlueprintGeneratedClass::SetupObjectInitializer

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1230 · function

```
void UBlueprintGeneratedClass::SetupObjectInitializer(FObjectInitializer & ObjectInitializer) const
```

AST · строки 1230–1238

```
1232 Перебор — for (const FBPComponentClassOverride& Override : ComponentClassOverrides)
1234   Вызывает ObjectInitializer.SetDefaultSubobjectClass(Override.ComponentName, Override.ComponentClass)
1237 Вызывает GetSuperClass()->SetupObjectInitializer(ObjectInitializer)
```

<a id="sym-1318323"></a>

## UBlueprintGeneratedClass::PostInitInstance

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1240 · function

```
void UBlueprintGeneratedClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 1240–1243

```
1242 Вызывает GetSuperClass()->PostInitInstance(InObj, InstanceGraph)
```

<a id="sym-1318324"></a>

## UBlueprintGeneratedClass::PostLoadInstance

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1245 · function

```
void UBlueprintGeneratedClass::PostLoadInstance(UObject * InObj)
```

AST · строки 1245–1248

```
1247 Вызывает GetSuperClass()->PostLoadInstance(InObj)
```

<a id="sym-1318325"></a>

## UBlueprintGeneratedClass::InitPropertiesFromCustomList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1250 · function

```
void UBlueprintGeneratedClass::InitPropertiesFromCustomList(uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

AST · строки 1250–1284

```
1252 Объявляет — UE::TScopeLock SerializeAndPostLoadLock(SerializeAndPostLoadCritical);
1254 Если (GBlueprintNativePropertyInitFastPathDisabled || !ensureMsgf(bCustomPropertyListForPostConstructionInitialized, TEXT("Custom Property List Not Initialized for %s"), *GetPathNameSafe(this)))
1258   Объявляет — using namespace UE::Runtime::Engine::Private;
1259   Если (const UClass* NativeParentClass = FBlueprintGeneratedClassUtils::FindFirstNativeClassInHierarchy(GetSuperClass()))
1261     Цикл — for (TFieldIterator<FProperty> It(NativeParentClass); It; ++It)
1263       Объявляет — const FProperty* Property = *It;
1264       Вызывает check(Property)
1266       Если (FBlueprintGeneratedClassUtils::ShouldInitializePropertyDuringPostConstruction(*Property))
1268         Вызывает Property->CopyCompleteValue_InContainer(DataPtr, DefaultDataPtr)
1273 Иначе
1277   Если (const FCustomPropertyListNode* CustomPropertyList = GetCustomPropertyListForPostConstruction())
1281     Вызывает InitPropertiesFromCustomList(CustomPropertyList, this, DataPtr, DefaultDataPtr)
```

<a id="sym-1318326"></a>

## UBlueprintGeneratedClass::InitPropertiesFromCustomList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1286 · function

```
void UBlueprintGeneratedClass::InitPropertiesFromCustomList(const FCustomPropertyListNode * InPropertyList,UStruct * InStruct,uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

AST · строки 1286–1299

```
1288 Цикл — for (const FCustomPropertyListNode* CustomPropertyListNode = InPropertyList; CustomPropertyListNode; CustomPropertyListNode = CustomPropertyListNode->PropertyListNext)
1290   Объявляет — uint8* PropertyValue = CustomPropertyListNode->Property->ContainerPtrToValuePtr<uint8>(DataPtr, CustomPropertyListNode->ArrayIndex);
1291   Объявляет — const uint8* DefaultPropertyValue = CustomPropertyListNode->Property->ContainerPtrToValuePtr<uint8>(DefaultDataPtr, CustomPropertyListNode->ArrayIndex);
1293   Если (!InitPropertyFromSubPropertyList(CustomPropertyListNode->Property, CustomPropertyListNode->SubPropertyList, PropertyValue, DefaultPropertyValue))
1296     Вызывает CustomPropertyListNode->Property->CopySingleValue(PropertyValue, DefaultPropertyValue)
```

<a id="sym-1318327"></a>

## UBlueprintGeneratedClass::InitArrayPropertyFromCustomList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1301 · function

```
void UBlueprintGeneratedClass::InitArrayPropertyFromCustomList(const FArrayProperty * ArrayProperty,const FCustomPropertyListNode * InPropertyList,uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

AST · строки 1301–1381

```
1303 Объявляет — FScriptArrayHelper DstArrayValueHelper(ArrayProperty, DataPtr);
1304 Объявляет — FScriptArrayHelper SrcArrayValueHelper(ArrayProperty, DefaultDataPtr);
1306 Объявляет — const int32 SrcNum = SrcArrayValueHelper.Num();
1307 Объявляет — const int32 DstNum = DstArrayValueHelper.Num();
1309 Если (SrcNum > DstNum)
1311   Вызывает DstArrayValueHelper.AddValues(SrcNum - DstNum)
1313 Иначе
1313   Если (SrcNum < DstNum)
1315     Вызывает DstArrayValueHelper.RemoveValues(SrcNum, DstNum - SrcNum)
1318 Объявляет — int32 ArrayIndex = 0;
1319 Цикл — for (const FCustomPropertyListNode* CustomArrayPropertyListNode = InPropertyList; CustomArrayPropertyListNode; CustomArrayPropertyListNode = CustomArrayPropertyListNode->PropertyListNext)
1321   Записывает в ArrayIndex значение CustomArrayPropertyListNode->ArrayIndex
1322   Если (CustomArrayPropertyListNode->Property == nullptr)
1325     Выходит из ближайшего цикла или switch — break;
1328   Объявляет — uint8* DstArrayItemValue = DstArrayValueHelper.GetRawPtr(ArrayIndex);
1329   Объявляет — const uint8* SrcArrayItemValue = SrcArrayValueHelper.GetRawPtr(ArrayIndex);
1331   Если (DstArrayItemValue == nullptr && SrcArrayItemValue == nullptr)
1333     Переходит к следующей итерации — continue;
1336   Если (!SrcArrayValueHelper.IsValidIndex(ArrayIndex))
1338     Вызывает ensureMsgf(false, TEXT("InitArrayPropertyFromCustomList attempted out of bounds access within %s," "this indicates a template was mutated without calling UpdateCustomPropertyListForPostConstruction"), *ArrayProperty->GetOwner<UStruct>()->GetFullName() )
1343     Переходит к следующей итерации — continue;
1346   Если (!InitPropertyFromSubPropertyList(ArrayProperty->Inner, CustomArrayPropertyListNode->SubPropertyList, DstArrayItemValue, SrcArrayItemValue))
1349     Вызывает ArrayProperty->Inner->CopyCompleteValue(DstArrayItemValue, SrcArrayItemValue)
1356 Если (ArrayIndex < SrcNum)
1358   Если (ArrayProperty->Inner->HasAnyPropertyFlags(CPF_IsPlainOldData))
1360     Объявляет — uint8* DstArrayItemValue = DstArrayValueHelper.GetRawPtr(ArrayIndex);
1361     Объявляет — const uint8* SrcArrayItemValue = SrcArrayValueHelper.GetRawPtr(ArrayIndex);
1363     Вызывает FMemory::Memcpy(DstArrayItemValue, SrcArrayItemValue, (SrcNum - ArrayIndex) * ArrayProperty->Inner->GetElementSize())
1365   Иначе
1367     Цикл — for (; ArrayIndex < SrcNum; ++ArrayIndex)
1369       Объявляет — uint8* DstArrayItemValue = DstArrayValueHelper.GetRawPtr(ArrayIndex);
1370       Объявляет — const uint8* SrcArrayItemValue = SrcArrayValueHelper.GetRawPtr(ArrayIndex);
1372       Если (DstArrayItemValue == nullptr && SrcArrayItemValue == nullptr)
1374         Переходит к следующей итерации — continue;
1377       Вызывает ArrayProperty->Inner->CopyCompleteValue(DstArrayItemValue, SrcArrayItemValue)
```

<a id="sym-1318328"></a>

## UBlueprintGeneratedClass::InitPropertyFromSubPropertyList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1383 · function

```
bool UBlueprintGeneratedClass::InitPropertyFromSubPropertyList(const FProperty * Property,const FCustomPropertyListNode * SubPropertyList,uint8 * PropertyValue,const uint8 * DefaultPropertyValue)
```

AST · строки 1383–1400

```
1385 Если (SubPropertyList != nullptr)
1387   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1389     Вызывает InitPropertiesFromCustomList(SubPropertyList, StructProperty->Struct, PropertyValue, DefaultPropertyValue)
1390     Возвращает true
1392   Иначе
1392     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
1394       Вызывает InitArrayPropertyFromCustomList(ArrayProperty, SubPropertyList, PropertyValue, DefaultPropertyValue)
1395       Возвращает true
1399 Возвращает false
```

<a id="sym-1318329"></a>

## UBlueprintGeneratedClass::IsFunctionImplementedInScript

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1402 · function

```
bool UBlueprintGeneratedClass::IsFunctionImplementedInScript(FName InFunctionName) const
```

AST · строки 1402–1406

```
1404 Объявляет — UFunction* Function = FindFunctionByName(InFunctionName);
1405 Возвращает Function && Function->GetOuter() && Function->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-1318330"></a>

## UBlueprintGeneratedClass::GetInheritableComponentHandler

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1408 · function

```
UInheritableComponentHandler * UBlueprintGeneratedClass::GetInheritableComponentHandler(const bool bCreateIfNecessary)
```

AST · строки 1408–1422

```
1410 Объявляет — static const FBoolConfigValueHelper EnableInheritableComponents(TEXT("Kismet"), TEXT("bEnableInheritableComponents"), GEngineIni);
1411 Если (!EnableInheritableComponents)
1413   Возвращает nullptr
1416 Если (!InheritableComponentHandler && bCreateIfNecessary)
1418   Записывает в InheritableComponentHandler значение NewObject<UInheritableComponentHandler>(this, FName("InheritableComponentHandler"))
1421 Возвращает InheritableComponentHandler
```

<a id="sym-1318331"></a>

## UBlueprintGeneratedClass::FindArchetype

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1425 · function

```
UObject * UBlueprintGeneratedClass::FindArchetype(const UClass * ArchetypeClass,const FName ArchetypeName) const
```

AST · строки 1425–1603

```
1427 Объявляет — UObject* Archetype = nullptr;
1431 Если (SimpleConstructionScript && !IsChildOf<ALevelScriptActor>())
1433   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1436     Объявляет — const UBlueprint* Blueprint = Cast<const UBlueprint>(ClassGeneratedBy);
1437     Объявляет — const FName NewArchetypeName = Blueprint ? Blueprint->OldToNewComponentTemplateNames.FindRef(ArchetypeName) : NAME_None;
1459   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1460     Объявляет — const FName ArchetypeBaseName = (NewArchetypeName != NAME_None) ? NewArchetypeName : FName(ArchetypeName, 0);
1461     Ветка препроцессора — #else
1462       Объявляет — const FName ArchetypeBaseName = FName(ArchetypeName, 0);
1464   Объявляет — UBlueprintGeneratedClass* Class = const_cast<UBlueprintGeneratedClass*>(this);
1465   Цикл с условием — while (Class)
1467     Объявляет — USimpleConstructionScript* ClassSCS = Class->SimpleConstructionScript;
1468     Объявляет — USCS_Node* SCSNode = nullptr;
1469     Если (ClassSCS)
1471       Если (ClassSCS->HasAnyFlags(RF_NeedLoad))
1473         Вызывает ClassSCS->PreloadChain()
1479       Записывает в SCSNode значение ClassSCS->FindSCSNode(ArchetypeName)
1482     Если (SCSNode)
1489       Если (SCSNode->ComponentTemplate)
1491         Если (SCSNode->ComponentTemplate->IsA(ArchetypeClass))
1493           Записывает в Archetype значение SCSNode->ComponentTemplate
1499         Иначе
1499           Если (ArchetypeClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
1501             Объявляет — const FString ArchetypeClassName = ArchetypeClass->GetName();
1502             Если (ArchetypeClassName.StartsWith("REINST_") && FStringView(ArchetypeClassName).RightChop(7).StartsWith(SCSNode->ComponentTemplate->GetClass()->GetName()))
1504               Записывает в Archetype значение SCSNode->ComponentTemplate
1509     Иначе
1509       Если (UInheritableComponentHandler* ICH = Class->GetInheritableComponentHandler())
1511         Если (ICH->HasAnyFlags(RF_NeedLoad))
1514           Вызывает ICH->PreloadAll()
1520         Объявляет — FComponentKey ComponentKey = ICH->FindKey(ArchetypeName);
1521         Если (!ComponentKey.IsValid() && ArchetypeName != ArchetypeBaseName)
1526           Записывает в ComponentKey значение ICH->FindKey(ArchetypeBaseName)
1531           Если (ComponentKey.IsValid() && ComponentKey.IsSCSKey())
1533             Записывает в ComponentKey значение FComponentKey()
1538         Если (ComponentKey.IsValid())
1540           Записывает в Archetype значение ICH->GetOverridenComponentTemplate(ComponentKey)
1543           Если (Archetype && Archetype->HasAnyFlags(RF_Transient))
1545             Записывает в Archetype значение nullptr
1550     Если (Archetype == nullptr)
1555       Записывает в Archetype значение static_cast<UObject*>(FindObjectWithOuter(Class, ArchetypeClass, ArchetypeBaseName))
1556       Если (Archetype == nullptr && ArchetypeName != ArchetypeBaseName)
1558         Записывает в Archetype значение static_cast<UObject*>(FindObjectWithOuter(Class, ArchetypeClass, ArchetypeName))
1562       Записывает в Class значение (Archetype ? nullptr : Cast<UBlueprintGeneratedClass>(Class->GetSuperClass()))
1564     Иначе
1566       Записывает в Class значение nullptr
1570   Если (Archetype == nullptr)
1575     Объявляет — static const FName DefaultSceneRootSCS("DefaultSceneRoot_GEN_VARIABLE");
1576     Объявляет — static const FName ICHDefaultSceneRoot("ICH-DefaultSceneRoot_GEN_VARIABLE");
1577     Если (ArchetypeName == DefaultSceneRootSCS || ArchetypeName == ICHDefaultSceneRoot)
1579       Записывает в Class значение const_cast<UBlueprintGeneratedClass*>(this)
1580       Цикл с условием — while (Class && !Archetype)
1583         Если (const USimpleConstructionScript* SCS = Class->SimpleConstructionScript)
1585           Если (const USCS_Node* Node = SCS->GetDefaultSceneRootNode())
1589             Если (SCS->GetRootNodes().Contains(Node))
1591               Записывает в Archetype значение Node->ComponentTemplate
1596         Записывает в Class значение Cast<UBlueprintGeneratedClass>(Class->GetSuperClass())
1602 Возвращает Archetype
```

<a id="sym-1318332"></a>

## UBlueprintGeneratedClass::GetDynamicBindingObject

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1605 · function

```
UDynamicBlueprintBinding * UBlueprintGeneratedClass::GetDynamicBindingObject(const UClass * ThisClass,UClass * BindingClass)
```

AST · строки 1605–1622

```
1607 Вызывает check(ThisClass)
1608 Объявляет — UDynamicBlueprintBinding* DynamicBlueprintBinding = nullptr;
1609 Если (const UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(ThisClass))
1611   Перебор — for (UDynamicBlueprintBinding* DynamicBindingObject : BPGC->DynamicBindingObjects)
1613     Если (DynamicBindingObject && (DynamicBindingObject->GetClass() == BindingClass))
1615       Записывает в DynamicBlueprintBinding значение DynamicBindingObject
1616       Выходит из ближайшего цикла или switch — break;
1621 Возвращает DynamicBlueprintBinding
```

<a id="sym-1318333"></a>

## UBlueprintGeneratedClass::BindDynamicDelegates

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1624 · function

```
void UBlueprintGeneratedClass::BindDynamicDelegates(const UClass * ThisClass,UObject * InInstance)
```

AST · строки 1624–1648

```
1626 Вызывает check(ThisClass && InInstance)
1627 Если (!InInstance->IsA(ThisClass))
1629   Вызывает UE_LOGF(LogBlueprint, Warning, "BindComponentDelegates: '%ls' is not an instance of '%ls'.", *InInstance->GetName(), *ThisClass->GetName())
1630   Завершает вызов без значения
1633 Если (const UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(ThisClass))
1635   Перебор — for (UDynamicBlueprintBinding* DynamicBindingObject : BPGC->DynamicBindingObjects)
1637     Если (ensure(DynamicBindingObject))
1639       Вызывает DynamicBindingObject->BindDynamicDelegates(InInstance)
1644 Если (UClass* TheSuperClass = ThisClass->GetSuperClass())
1646   Вызывает BindDynamicDelegates(TheSuperClass, InInstance)
```

<a id="sym-1318334"></a>

## UBlueprintGeneratedClass::UnbindDynamicDelegates

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1651 · function

```
void UBlueprintGeneratedClass::UnbindDynamicDelegates(const UClass * ThisClass,UObject * InInstance)
```

AST · строки 1651–1675

```
1653 Вызывает check(ThisClass && InInstance)
1654 Если (!InInstance->IsA(ThisClass))
1656   Вызывает UE_LOGF(LogBlueprint, Warning, "UnbindDynamicDelegates: '%ls' is not an instance of '%ls'.", *InInstance->GetName(), *ThisClass->GetName())
1657   Завершает вызов без значения
1660 Если (const UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(ThisClass))
1662   Перебор — for (UDynamicBlueprintBinding* DynamicBindingObject : BPGC->DynamicBindingObjects)
1664     Если (ensure(DynamicBindingObject))
1666       Вызывает DynamicBindingObject->UnbindDynamicDelegates(InInstance)
1671 Если (UClass* TheSuperClass = ThisClass->GetSuperClass())
1673   Вызывает UnbindDynamicDelegates(TheSuperClass, InInstance)
```

<a id="sym-1318335"></a>

## UBlueprintGeneratedClass::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1677 · function

```
void UBlueprintGeneratedClass::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty)
```

AST · строки 1677–1686

```
1679 Цикл — for (int32 Index = 0; Index < DynamicBindingObjects.Num(); ++Index)
1681   Если ( ensure(DynamicBindingObjects[Index] != NULL) )
1683     Вызывает DynamicBindingObjects[Index]->UnbindDynamicDelegatesForProperty(InInstance, InObjectProperty)
```

<a id="sym-1318336"></a>

## UBlueprintGeneratedClass::GetGeneratedClassesHierarchy

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1689 · function

```
bool UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(const UClass * InClass,TArray<const UBlueprintGeneratedClass * > & OutBPGClasses)
```

AST · строки 1689–1698

```
1691 Вызывает OutBPGClasses.Empty()
1693 Возвращает ForEachGeneratedClassInHierarchy(InClass, [&OutBPGClasses](const UBlueprintGeneratedClass* BPGClass) { OutBPGClasses.Add(BPGClass); return true; })
```

<a id="sym-1318337"></a>

## UBlueprintGeneratedClass::GetGeneratedClassesHierarchy::__anone1b96d320702

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1694 · function

```
UBlueprintGeneratedClass::GetGeneratedClassesHierarchy::__anone1b96d320702(const UBlueprintGeneratedClass* BPGClass)
```

Лямбда AST · строки 1694–1697

```
1693 Захват лямбды — [&OutBPGClasses]
1695 Вызывает OutBPGClasses.Add(BPGClass)
1696 Возвращает true
```

<a id="sym-1318338"></a>

## UBlueprintGeneratedClass::ForEachGeneratedClassInHierarchy

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1700 · function

```
bool UBlueprintGeneratedClass::ForEachGeneratedClassInHierarchy(const UClass * InClass,TFunctionRef<bool (const UBlueprintGeneratedClass *)> InFunc)
```

AST · строки 1700–1721

```
1702 Объявляет — bool bNoErrors = true;
1703 Цикл с условием — while (const UBlueprintGeneratedClass* BPGClass = Cast<const UBlueprintGeneratedClass>(InClass))
1705   Если (!InFunc(BPGClass))
1707     Возвращает bNoErrors
1710   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1712     Если (!BPGClass->bCooked)
1714       Объявляет — const UBlueprint* BP = Cast<const UBlueprint>(BPGClass->ClassGeneratedBy);
1715       Обновляет bNoErrors операцией &= с (NULL != BP) && (BP->Status != BS_Error)
1718   Записывает в InClass значение BPGClass->GetSuperClass()
1720 Возвращает bNoErrors
```

<a id="sym-1318339"></a>

## UBlueprintGeneratedClass::FindComponentTemplateByName

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1723 · function

```
UActorComponent * UBlueprintGeneratedClass::FindComponentTemplateByName(const FName & TemplateName) const
```

AST · строки 1723–1735

```
1725 Цикл — for(int32 i = 0; i < ComponentTemplates.Num(); i++)
1727   Объявляет — UActorComponent* Template = ComponentTemplates[i];
1728   Если (Template != NULL && Template->GetFName() == TemplateName)
1730     Возвращает Template
1734 Возвращает NULL
```

<a id="sym-1318340"></a>

## UBlueprintGeneratedClass::CreateTimelineComponent

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1737 · function

```
void UBlueprintGeneratedClass::CreateTimelineComponent(AActor * Actor,const UTimelineTemplate * TimelineTemplate)
```

AST · строки 1737–1854

```
1739 Если (!IsValid(Actor) || !TimelineTemplate || Actor->IsTemplate())
1743   Завершает вызов без значения
1746 Объявляет — FName NewName = TimelineTemplate->GetVariableName();
1747 Объявляет — UTimelineComponent* NewTimeline = NewObject<UTimelineComponent>(Actor, NewName);
1748 Записывает в NewTimeline->CreationMethod значение EComponentCreationMethod::UserConstructionScript
1749 Вызывает Actor->BlueprintCreatedComponents.Add(NewTimeline)
1750 Вызывает NewTimeline->SetNetAddressable()
1752 Вызывает NewTimeline->SetPropertySetObject(Actor)
1753 Вызывает NewTimeline->SetDirectionPropertyName(TimelineTemplate->GetDirectionPropertyName())
1755 Вызывает NewTimeline->SetTimelineLength(TimelineTemplate->TimelineLength)
1756 Вызывает NewTimeline->SetTimelineLengthMode(TimelineTemplate->LengthMode)
1758 Записывает в NewTimeline->PrimaryComponentTick.TickGroup значение TimelineTemplate->TimelineTickGroup
1761 Объявляет — UClass* ActorClass = Actor->GetClass();
1762 Объявляет — FObjectPropertyBase* Prop = FindFProperty<FObjectPropertyBase>(ActorClass, TimelineTemplate->GetVariableName());
1763 Если (Prop)
1765   Вызывает Prop->SetObjectPropertyValue_InContainer(Actor, NewTimeline)
1770 Цикл — for (int32 TrackIdx = 0; TrackIdx < TimelineTemplate->EventTracks.Num(); TrackIdx++)
1772   Объявляет — const FTTEventTrack* EventTrackTemplate = &TimelineTemplate->EventTracks[TrackIdx];
1773   Если (EventTrackTemplate->CurveKeys != nullptr)
1776     Объявляет — FScriptDelegate EventDelegate;
1777     Вызывает EventDelegate.BindUFunction(Actor, EventTrackTemplate->GetFunctionName())
1780     Цикл — for (auto It(EventTrackTemplate->CurveKeys->FloatCurve.GetKeyIterator()); It; ++It)
1782       Вызывает NewTimeline->AddEvent(It->Time, FOnTimelineEvent(EventDelegate))
1788 Цикл — for (int32 TrackIdx = 0; TrackIdx < TimelineTemplate->FloatTracks.Num(); TrackIdx++)
1790   Объявляет — const FTTFloatTrack* FloatTrackTemplate = &TimelineTemplate->FloatTracks[TrackIdx];
1791   Если (FloatTrackTemplate->CurveFloat != NULL)
1793     Вызывает NewTimeline->AddInterpFloat(FloatTrackTemplate->CurveFloat, FOnTimelineFloat(), FloatTrackTemplate->GetPropertyName(), FloatTrackTemplate->GetTrackName())
1798 Цикл — for (int32 TrackIdx = 0; TrackIdx < TimelineTemplate->VectorTracks.Num(); TrackIdx++)
1800   Объявляет — const FTTVectorTrack* VectorTrackTemplate = &TimelineTemplate->VectorTracks[TrackIdx];
1801   Если (VectorTrackTemplate->CurveVector != NULL)
1803     Вызывает NewTimeline->AddInterpVector(VectorTrackTemplate->CurveVector, FOnTimelineVector(), VectorTrackTemplate->GetPropertyName(), VectorTrackTemplate->GetTrackName())
1808 Цикл — for (int32 TrackIdx = 0; TrackIdx < TimelineTemplate->LinearColorTracks.Num(); TrackIdx++)
1810   Объявляет — const FTTLinearColorTrack* LinearColorTrackTemplate = &TimelineTemplate->LinearColorTracks[TrackIdx];
1811   Если (LinearColorTrackTemplate->CurveLinearColor != NULL)
1813     Вызывает NewTimeline->AddInterpLinearColor(LinearColorTrackTemplate->CurveLinearColor, FOnTimelineLinearColor(), LinearColorTrackTemplate->GetPropertyName(), LinearColorTrackTemplate->GetTrackName())
1818 Объявляет — FScriptDelegate UpdateDelegate;
1819 Вызывает UpdateDelegate.BindUFunction(Actor, TimelineTemplate->GetUpdateFunctionName())
1820 Вызывает NewTimeline->SetTimelinePostUpdateFunc(FOnTimelineEvent(UpdateDelegate))
1823 Объявляет — FScriptDelegate FinishedDelegate;
1824 Вызывает FinishedDelegate.BindUFunction(Actor, TimelineTemplate->GetFinishedFunctionName())
1825 Вызывает NewTimeline->SetTimelineFinishedFunc(FOnTimelineEvent(FinishedDelegate))
1827 Вызывает NewTimeline->RegisterComponent()
1830 Если (TimelineTemplate->bAutoPlay)
1833   Записывает в NewTimeline->bAutoActivate значение true
1834   Вызывает NewTimeline->Play()
1838 Если (TimelineTemplate->bLoop)
1840   Вызывает NewTimeline->SetLooping(true)
1844 Если (TimelineTemplate->bReplicated)
1846   Вызывает NewTimeline->SetIsReplicated(true)
1850 Если (TimelineTemplate->bIgnoreTimeDilation)
1852   Вызывает NewTimeline->SetIgnoreTimeDilation(true)
```

<a id="sym-1318341"></a>

## UBlueprintGeneratedClass::CreateComponentsForActor

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1856 · function

```
void UBlueprintGeneratedClass::CreateComponentsForActor(const UClass * ThisClass,AActor * Actor)
```

AST · строки 1856–1875

```
1858 Вызывает check(ThisClass && Actor)
1859 Если (Actor->IsTemplate() || !IsValid(Actor))
1861   Завершает вызов без значения
1864 Если (const UBlueprintGeneratedClass* BPGC = Cast<const UBlueprintGeneratedClass>(ThisClass))
1866   Перебор — for (UTimelineTemplate* TimelineTemplate : BPGC->Timelines)
1869     Если (TimelineTemplate)
1871       Вызывает CreateTimelineComponent(Actor, TimelineTemplate)
```

<a id="sym-1318342"></a>

## UBlueprintGeneratedClass::UseFastPathComponentInstancing

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1877 · function

```
bool UBlueprintGeneratedClass::UseFastPathComponentInstancing()
```

AST · строки 1877–1880

```
1879 Возвращает bHasCookedComponentInstancingData && FPlatformProperties::RequiresCookedData() && !GBlueprintComponentInstancingFastPathDisabled
```

<a id="sym-1318343"></a>

## UBlueprintGeneratedClass::GetPersistentUberGraphFrame

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1882 · function

```
uint8 * UBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

AST · строки 1882–1897

```
1884 Если (Obj && UsePersistentUberGraphFrame() && UberGraphFramePointerProperty && UberGraphFunction)
1886   Если (UberGraphFunction == FuncToCheck)
1888     Объявляет — FPointerToUberGraphFrame* PointerToUberGraphFrame = UberGraphFramePointerProperty->ContainerPtrToValuePtr<FPointerToUberGraphFrame>(Obj);
1889     Вызывает checkSlow(PointerToUberGraphFrame)
1890     Вызывает ensure(PointerToUberGraphFrame->RawPointer)
1891     Возвращает PointerToUberGraphFrame->RawPointer
1894 Объявляет — UClass* ParentClass = GetSuperClass();
1895 Вызывает checkSlow(ParentClass)
1896 Возвращает ParentClass->GetPersistentUberGraphFrame(Obj, FuncToCheck)
```

<a id="sym-1318344"></a>

## UBlueprintGeneratedClass::CreatePersistentUberGraphFrame

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1899 · function

```
void UBlueprintGeneratedClass::CreatePersistentUberGraphFrame(UObject * Obj,bool bCreateOnlyIfEmpty,bool bSkipSuperClass,UClass * OldClass) const
```

AST · строки 1899–1959

```
1901 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1903   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(ClassGeneratedBy);
1904   Если (Blueprint && Blueprint->BlueprintType == BPTYPE_MacroLibrary)
1906     Завершает вызов без значения
1910 Вызывает ensure(!UberGraphFramePointerProperty == !UberGraphFunction)
1911 Если (Obj && UsePersistentUberGraphFrame() && UberGraphFramePointerProperty && UberGraphFunction)
1913   Объявляет — FPointerToUberGraphFrame* PointerToUberGraphFrame = UberGraphFramePointerProperty->ContainerPtrToValuePtr<FPointerToUberGraphFrame>(Obj);
1914   Вызывает check(PointerToUberGraphFrame)
1916   Если ( !ensureMsgf(bCreateOnlyIfEmpty || !PointerToUberGraphFrame->RawPointer , TEXT("Attempting to recreate an object's UberGraphFrame when the previous one was not properly destroyed (transitioning '%s' from '%s' to '%s'). We'll attempt to free the frame memory, but cannot clean up its properties (this may result in leaks and undesired side effects).") , *Obj->GetPathName() , (OldClass == nullptr) ? TEXT("<NULL>") : *OldClass->GetName() , *GetName()) )
1922     Вызывает FMemory::Free(PointerToUberGraphFrame->RawPointer)
1923     Записывает в PointerToUberGraphFrame->RawPointer значение nullptr
1926   Если (!PointerToUberGraphFrame->RawPointer)
1928     Объявляет — uint8* FrameMemory = NULL;
1929     Объявляет — const bool bUberGraphFunctionIsReady = UberGraphFunction->HasAllFlags(RF_LoadCompleted);
1930     Если (bUberGraphFunctionIsReady)
1932       Вызывает INC_MEMORY_STAT_BY(STAT_PersistentUberGraphFrameMemory, UberGraphFunction->GetStructureSize())
1933       Записывает в FrameMemory значение (uint8*)FMemory::Malloc(UberGraphFunction->GetStructureSize(), UberGraphFunction->GetMinAlignment())
1935       Вызывает FMemory::Memzero(FrameMemory, UberGraphFunction->GetStructureSize())
1936       Цикл — for (FProperty* Property = UberGraphFunction->PropertyLink; Property; Property = Property->PropertyLinkNext)
1938         Вызывает Property->InitializeValue_InContainer(FrameMemory)
1941     Иначе
1943       Вызывает UE_LOGF(LogBlueprint, Verbose, "Function '%ls' is not ready to create frame for '%ls'", *GetPathNameSafe(UberGraphFunction), *GetPathNameSafe(Obj))
1946     Записывает в PointerToUberGraphFrame->RawPointer значение FrameMemory
1947     Ветка препроцессора — #if VALIDATE_UBER_GRAPH_PERSISTENT_FRAME
1948       Записывает в PointerToUberGraphFrame->UberGraphFunctionKey значение UberGraphFunctionKey
1953 Если (!bSkipSuperClass)
1955   Объявляет — UClass* ParentClass = GetSuperClass();
1956   Вызывает checkSlow(ParentClass)
1957   Вызывает ParentClass->CreatePersistentUberGraphFrame(Obj, bCreateOnlyIfEmpty)
```

<a id="sym-1318345"></a>

## UBlueprintGeneratedClass::DestroyPersistentUberGraphFrame

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1961 · function

```
void UBlueprintGeneratedClass::DestroyPersistentUberGraphFrame(UObject * Obj,bool bSkipSuperClass) const
```

AST · строки 1961–1995

```
1963 Вызывает ensure(!UberGraphFramePointerProperty == !UberGraphFunction)
1964 Если (Obj && UsePersistentUberGraphFrame() && UberGraphFramePointerProperty && UberGraphFunction)
1966   Объявляет — FPointerToUberGraphFrame* PointerToUberGraphFrame = UberGraphFramePointerProperty->ContainerPtrToValuePtr<FPointerToUberGraphFrame>(Obj);
1967   Вызывает checkSlow(PointerToUberGraphFrame)
1968   Объявляет — uint8* FrameMemory = PointerToUberGraphFrame->RawPointer;
1969   Записывает в PointerToUberGraphFrame->RawPointer значение NULL
1970   Если (FrameMemory)
1972     Цикл — for (FProperty* Property = UberGraphFunction->PropertyLink; Property; Property = Property->PropertyLinkNext)
1974       Вызывает Property->DestroyValue_InContainer(FrameMemory)
1976     Вызывает FMemory::Free(FrameMemory)
1977     Вызывает DEC_MEMORY_STAT_BY(STAT_PersistentUberGraphFrameMemory, UberGraphFunction->GetStructureSize())
1979   Иначе
1981     Вызывает UE_LOGF(LogBlueprint, Log, "Object '%ls' had no Uber Graph Persistent Frame", *GetPathNameSafe(Obj))
1985 Если (!bSkipSuperClass)
1987   Объявляет — UClass* ParentClass = GetSuperClass();
1988   Вызывает checkSlow(ParentClass)
1990   Если (IsValid(ParentClass))
1992     Вызывает ParentClass->DestroyPersistentUberGraphFrame(Obj)
```

<a id="sym-1318346"></a>

## UBlueprintGeneratedClass::GetPreloadDependencies

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 1997 · function

```
void UBlueprintGeneratedClass::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 1997–2031

```
1999 Вызывает Super::GetPreloadDependencies(OutDeps)
2002 Вызывает OutDeps.Add(GetSuperClass()->GetDefaultObject())
2004 Если (UberGraphFunction)
2006   Вызывает OutDeps.Add(UberGraphFunction)
2009 Объявляет — UObject *CDO = GetDefaultObject();
2010 Если (CDO)
2012   Вызывает ForEachObjectWithOuter(CDO, [&OutDeps](UObject* SubObj) { if (SubObj->HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject)) { OutDeps.Add(SubObj->GetClass()); OutDeps.Add(SubObj->GetArchetype()); } })
2022 Если (InheritableComponentHandler)
2024   Вызывает OutDeps.Add(InheritableComponentHandler)
2027 Если (SimpleConstructionScript)
2029   Вызывает OutDeps.Add(SimpleConstructionScript)
```

<a id="sym-1318347"></a>

## UBlueprintGeneratedClass::GetPreloadDependencies::__anone1b96d320802

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2013 · function

```
UBlueprintGeneratedClass::GetPreloadDependencies::__anone1b96d320802(UObject* SubObj)
```

Лямбда AST · строки 2013–2019

```
2012 Захват лямбды — [&OutDeps]
2014 Если (SubObj->HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject))
2016   Вызывает OutDeps.Add(SubObj->GetClass())
2017   Вызывает OutDeps.Add(SubObj->GetArchetype())
```

<a id="sym-1318348"></a>

## UBlueprintGeneratedClass::GetDefaultObjectPreloadDependencies

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2033 · function

```
void UBlueprintGeneratedClass::GetDefaultObjectPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 2033–2129

```
2035 Вызывает Super::GetDefaultObjectPreloadDependencies(OutDeps)
2038 Вызывает OutDeps.Add(GetSuperClass()->GetDefaultObject())
2056 Объявляет — UBlueprintGeneratedClass* CurrentBPClass = this;
2057 Цикл с условием — while (CurrentBPClass)
2059   Если (CurrentBPClass->SimpleConstructionScript)
2061     Объявляет — const TArray<USCS_Node*>& AllSCSNodes = CurrentBPClass->SimpleConstructionScript->GetAllNodes();
2062     Перебор — for (USCS_Node* SCSNode : AllSCSNodes)
2066       Если (CurrentBPClass == this)
2068         Вызывает OutDeps.Add(SCSNode)
2071       Вызывает OutDeps.Add(SCSNode->GetActualComponentTemplate(this))
2075   Записывает в CurrentBPClass значение Cast<UBlueprintGeneratedClass>(CurrentBPClass->GetSuperClass())
2079 Перебор — for (UActorComponent* ComponentTemplate : ComponentTemplates)
2081   Если (ComponentTemplate)
2083     Вызывает OutDeps.Add(ComponentTemplate)
2087 Если (GetAllowNativeComponentClassOverrides())
2090   Перебор — for (const FBPComponentClassOverride& Override : ComponentClassOverrides)
2092     Если (Override.ComponentClass)
2094       Вызывает OutDeps.Add(const_cast<UClass*>(Override.ComponentClass.Get()))
2100 Если (SparseClassDataStruct)
2103   Вызывает OutDeps.Add(SparseClassDataStruct)
2107   Если (UScriptStruct* SparseClassDataArchetype = GetSparseClassDataArchetypeStruct())
2109     Вызывает OutDeps.Add(SparseClassDataArchetype)
2113   Объявляет — const void* SparseClassDataToUse = GetSparseClassData(EGetSparseClassDataMethod::ArchetypeIfNull);
2114   Если (UScriptStruct::ICppStructOps* CppStructOps = SparseClassDataStruct->GetCppStructOps())
2116     Вызывает CppStructOps->GetPreloadDependencies(const_cast<void*>(SparseClassDataToUse), OutDeps)
2119   Цикл — for (TPropertyValueIterator<FStructProperty> It(SparseClassDataStruct, SparseClassDataToUse); It; ++It)
2121     Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
2122     Если (UScriptStruct::ICppStructOps* CppStructOps = StructType->GetCppStructOps())
2124       Объявляет — void* StructDataPtr = const_cast<void*>(It.Value());
2125       Вызывает CppStructOps->GetPreloadDependencies(StructDataPtr, OutDeps)
```

<a id="sym-1318349"></a>

## UBlueprintGeneratedClass::NeedsLoadForServer

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2131 · function

```
bool UBlueprintGeneratedClass::NeedsLoadForServer() const
```

AST · строки 2131–2150

```
2138 Если (IsRunningCommandlet() && !HasAnyFlags(RF_ClassDefaultObject))
2140   Если (ensure(GetSuperClass()) && !GetSuperClass()->NeedsLoadForServer())
2142     Возвращает false
2144   Если (ensure(GetDefaultObject(false)) && !GetDefaultObject(false)->NeedsLoadForServer())
2146     Возвращает false
2149 Возвращает Super::NeedsLoadForServer()
```

<a id="sym-1318350"></a>

## UBlueprintGeneratedClass::NeedsLoadForClient

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2152 · function

```
bool UBlueprintGeneratedClass::NeedsLoadForClient() const
```

AST · строки 2152–2171

```
2159 Если (IsRunningCommandlet() && !HasAnyFlags(RF_ClassDefaultObject))
2161   Если (ensure(GetSuperClass()) && !GetSuperClass()->NeedsLoadForClient())
2163     Возвращает false
2165   Если (ensure(GetDefaultObject(false)) && !GetDefaultObject(false)->NeedsLoadForClient())
2167     Возвращает false
2170 Возвращает Super::NeedsLoadForClient()
```

<a id="sym-1318351"></a>

## UBlueprintGeneratedClass::NeedsLoadForEditorGame

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2173 · function

```
bool UBlueprintGeneratedClass::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2173–2176

```
2175 Возвращает true
```

<a id="sym-1318352"></a>

## UBlueprintGeneratedClass::CanBeClusterRoot

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2178 · function

```
bool UBlueprintGeneratedClass::CanBeClusterRoot() const
```

AST · строки 2178–2182

```
2181 Возвращает !GetOutermost()->ContainsMap()
```

<a id="sym-1318353"></a>

## UBlueprintGeneratedClass::RegenerateClass

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2185 · function

```
UClass * UBlueprintGeneratedClass::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

AST · строки 2185–2231

```
2187 Если (HasAnyFlags(RF_BeingRegenerated))
2189   Если (ensure(GetDefaultObject(false)))
2191     Вызывает UBlueprint::ForceLoadMembers(this)
2192     Вызывает UBlueprint::ForceLoadMembers(GetDefaultObject(false))
2195   Если (SimpleConstructionScript)
2197     Вызывает FBlueprintEditorUtils::PreloadConstructionScript(SimpleConstructionScript)
2200   Если (InheritableComponentHandler)
2202     Вызывает InheritableComponentHandler->PreloadAll()
2206   Если (GEditor && bCooked)
2208     Вызывает SetFlags(RF_Standalone)
2212   Если (bCooked)
2214     Объявляет — const UBlueprintGeneratedClass* CurrentBPGC = this;
2215     Цикл с условием — while (const UBlueprintGeneratedClass* ParentBPGC = Cast<const UBlueprintGeneratedClass>(CurrentBPGC->GetSuperClass()))
2217       Если (!ParentBPGC->bCooked)
2219         Вызывает UE_LOGF(LogBlueprint, Warning, "%ls: found an uncooked class (%ls) as an ancestor of a cooked class (%ls) in the hierarchy.", *this->GetPathName(), *ParentBPGC->GetPathName(), *CurrentBPGC->GetPathName())
2225       Записывает в CurrentBPGC значение ParentBPGC
2230 Возвращает this
```

<a id="sym-1318354"></a>

## UBlueprintGeneratedClass::PreSaveRoot

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2233 · function

```
void UBlueprintGeneratedClass::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 2233–2301

```
2235 Вызывает Super::PreSaveRoot(ObjectSaveContext)
2237 Объявляет — auto ShouldCookBlueprintPropertyGuids = [this]() -> bool { switch (GetDefault<UCookerSettings>()->BlueprintPropertyGuidsCookingMethod) { case EBlueprintPropertyGuidsCookingMethod::EnabledBlueprintsOnly: if (const UBlueprint* BP = Cast<UBlueprint>(ClassGeneratedBy)) { return BP->ShouldCookPropertyGuids(); } break; case EBlueprintPropertyGuidsCookingMethod::AllBlueprints: return true; case EBlueprintPropertyGuidsCookingMethod::Disabled: default: break; } return false; };
2259 Если (ObjectSaveContext.IsCooking() && ShouldCookBlueprintPropertyGuids())
2261   Записывает в CookedPropertyGuids значение PropertyGuids
2263   Если (GetDefault<UCookerSettings>()->BlueprintPropertyGuidsCookingMethod == EBlueprintPropertyGuidsCookingMethod::EnabledBlueprintsOnly)
2266     Цикл — for (UBlueprintGeneratedClass* ParentBPGC = Cast<UBlueprintGeneratedClass>(GetSuperClass()); ParentBPGC; ParentBPGC = Cast<UBlueprintGeneratedClass>(ParentBPGC->GetSuperClass()))
2268       Объявляет — const UBlueprint* ParentBP = Cast<UBlueprint>(ParentBPGC->ClassGeneratedBy);
2269       Если (!ParentBP || ParentBP->ShouldCookPropertyGuids())
2271         Выходит из ближайшего цикла или switch — break;
2273       Вызывает CookedPropertyGuids.Append(ParentBPGC->PropertyGuids)
2277 Иначе
2279   Вызывает CookedPropertyGuids.Reset()
2282 Если (ObjectSaveContext.IsCooking() && (ObjectSaveContext.GetSaveFlags() & SAVE_Optional))
2284   Объявляет — UClassCookedMetaData* CookedMetaData = NewCookedMetaData();
2285   Вызывает CookedMetaData->CacheMetaData(this)
2287   Если (!CookedMetaData->HasMetaData())
2289     Вызывает PurgeCookedMetaData()
2292 Иначе
2294   Вызывает PurgeCookedMetaData()
2297 Если (UBlueprint* BP = Cast<UBlueprint>(ClassGeneratedBy))
2299   Вызывает BP->GeneratedClassPreSaveRoot(ObjectSaveContext)
```

<a id="sym-1318355"></a>

## UBlueprintGeneratedClass::PreSaveRoot::__anone1b96d320902

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2238 · function

```
bool UBlueprintGeneratedClass::PreSaveRoot::__anone1b96d320902()
```

Лямбда AST · строки 2238–2257

```
2237 Захват лямбды — [this]
2239 Выбор ветви — switch (GetDefault<UCookerSettings>()->BlueprintPropertyGuidsCookingMethod)
2241   Ветка EBlueprintPropertyGuidsCookingMethod::EnabledBlueprintsOnly
2242     Если (const UBlueprint* BP = Cast<UBlueprint>(ClassGeneratedBy))
2244       Возвращает BP->ShouldCookPropertyGuids()
2246     Выходит из ближайшего цикла или switch — break;
2248   Ветка EBlueprintPropertyGuidsCookingMethod::AllBlueprints
2249     Возвращает true
2251   Ветка EBlueprintPropertyGuidsCookingMethod::Disabled
2252   Ветка default
2253     Выходит из ближайшего цикла или switch — break;
2256 Возвращает false
```

<a id="sym-1318356"></a>

## UBlueprintGeneratedClass::PostSaveRoot

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2303 · function

```
void UBlueprintGeneratedClass::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 2303–2315

```
2305 Вызывает Super::PostSaveRoot(ObjectSaveContext)
2307 Вызывает CookedPropertyGuids.Reset()
2309 Вызывает PurgeCookedMetaData()
2311 Если (UBlueprint* BP = Cast<UBlueprint>(ClassGeneratedBy))
2313   Вызывает BP->GeneratedClassPostSaveRoot(ObjectSaveContext)
```

<a id="sym-1318357"></a>

## UBlueprintGeneratedClass::IsAsset

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2318 · function

```
bool UBlueprintGeneratedClass::IsAsset() const
```

AST · строки 2318–2333

```
2320 Ветка препроцессора — #if WITH_EDITOR
2323   Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderType(this))
2325     Возвращает false
2332 Возвращает UObject::IsAsset() && !HasAnyClassFlags(CLASS_NewerVersionExists)
```

<a id="sym-1318358"></a>

## UBlueprintGeneratedClass::Link

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2335 · function

```
void UBlueprintGeneratedClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 2335–2364

```
2337 Вызывает Super::Link(Ar, bRelinkExistingProperties)
2339 Если (UsePersistentUberGraphFrame())
2341   Если (UberGraphFunction)
2343     Вызывает Ar.Preload(UberGraphFunction)
2345     Перебор — for (FStructProperty* Property : TFieldRange<FStructProperty>(this, EFieldIteratorFlags::ExcludeSuper))
2347       Если (Property->GetFName() == GetUberGraphFrameName())
2349         Записывает в UberGraphFramePointerProperty значение Property
2350         Выходит из ближайшего цикла или switch — break;
2353     Вызывает checkSlow(UberGraphFramePointerProperty)
2357 Вызывает AssembleReferenceTokenStream(true)
2360 Записывает в bNeedsDynamicSubobjectInstancing значение bSupportsDynamicInstancedReference || GetSuperClass()->ShouldUseDynamicSubobjectInstancing()
2363 Записывает в bNeedsPostLoadSubobjectInstancing значение GetSuperClass()->RequiresPostLoadSubobjectInstancing()
```

<a id="sym-1318359"></a>

## UBlueprintGeneratedClass::PurgeClass

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2366 · function

```
void UBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

AST · строки 2366–2383

```
2368 Вызывает Super::PurgeClass(bRecompilingOnLoad)
2370 Записывает в UberGraphFramePointerProperty значение NULL
2371 Записывает в UberGraphFunction значение NULL
2372 Ветка препроцессора — #if VALIDATE_UBER_GRAPH_PERSISTENT_FRAME
2373   Записывает в UberGraphFunctionKey значение 0
2375 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2376   Записывает в OverridenArchetypeForCDO значение NULL
2378   Ветка препроцессора — #if UE_BLUEPRINT_EVENTGRAPH_FASTCALLS
2379     Вызывает FastCallPairs_DEPRECATED.Empty()
2381   Вызывает CalledFunctions.Empty()
```

<a id="sym-1318360"></a>

## UBlueprintGeneratedClass::Bind

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2385 · function

```
void UBlueprintGeneratedClass::Bind()
```

AST · строки 2385–2393

```
2387 Вызывает Super::Bind()
2389 Если (UsePersistentUberGraphFrame() && UberGraphFunction)
2391   Вызывает CppClassStaticFunctions.SetAddReferencedObjects(&UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame)
```

<a id="sym-1318361"></a>

## FPersistentFrameCollector::FPersistentFrameCollector

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2406 · function

```
FPersistentFrameCollector::FPersistentFrameCollector(FReferenceCollector & Collector,uint8 * Instance,UObject * InBlueprint)
```

AST · строки 2406–2412

```
2407 Инициализирует — : InnerCollector(Collector) #if UE_CHECK_BLUEPRINT_REFERENCES , PersistentFrameDataAddr(Instance) #endif , Blueprint(InBlueprint)
2412 Пустое тело функции.
```

<a id="sym-1318362"></a>

## FPersistentFrameCollector::HandleObjectReference

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2415 · function

```
void FPersistentFrameCollector::HandleObjectReference(UObject * & Object,const UObject * Referencer,const FProperty * ReferencingProperty)
```

AST · строки 2415–2496

```
2417 Вызывает check(Referencer)
2419 Ветка препроцессора — #if UE_CHECK_BLUEPRINT_REFERENCES
2420   Объявляет — const bool bIsValidObjectReference = (Object == nullptr || Object->IsValidLowLevelFast());
2421   Если (!bIsValidObjectReference)
2423     Если (const UFunction* UberGraphFunction = Cast<UFunction>(Referencer))
2425       Объявляет — const int32 PersistentFrameDataSize = UberGraphFunction->GetStructureSize();
2427       Объявляет — FString PersistentFrameDataText;
2428       Объявляет — const int32 MaxBytesToDisplayPerLine = 32;
2429       Вызывает PersistentFrameDataText.Reserve(PersistentFrameDataSize * 2 + PersistentFrameDataSize / MaxBytesToDisplayPerLine)
2430       Цикл — for (int32 PersistentFrameDataIdx = 0; PersistentFrameDataIdx < PersistentFrameDataSize; ++PersistentFrameDataIdx)
2432         Если (PersistentFrameDataIdx % MaxBytesToDisplayPerLine == 0)
2434           Обновляет PersistentFrameDataText операцией += с TEXT("\n")
2437         Обновляет PersistentFrameDataText операцией += с FString::Printf(TEXT("%02x "), PersistentFrameDataAddr[PersistentFrameDataIdx])
2440       Вызывает UE_LOGF(LogUObjectGlobals, Log, "PersistentFrame: Addr=0x%016llx, Size=%d%ls", (int64)(PTRINT)PersistentFrameDataAddr, PersistentFrameDataSize, *PersistentFrameDataText)
2447   Объявляет — auto GetBlueprintObjectNameLambda = [](const UObject* Referencer) -> FString { if (const UClass* BPGC = Referencer->GetTypedOuter<UClass>()) { #if WITH_EDITORONLY_DATA if (BPGC->ClassGeneratedBy) { return BPGC->ClassGeneratedBy->GetFullName(); } #endif return BPGC->GetFullName(); } return TEXT("NULL"); };
2463   Если (!ensureMsgf(bIsValidObjectReference , TEXT("Invalid object referenced by the PersistentFrame: 0x%016llx (Blueprint object: %s, ReferencingProperty: %s, Instance: %s, Address: 0x%016llx) - If you have a reliable repro for this, please contact the development team with it.") , (int64)(PTRINT)Object , *GetBlueprintObjectNameLambda(Referencer) , *ReferencingProperty->GetFullName() , *Blueprint->GetFullName() , (int64)(PTRINT)&Object))
2473     Записывает в Object значение nullptr
2474     Завершает вызов без значения
2478 Если (Object)
2481   Если (!Object->HasAnyFlags(RF_StrongRefOnFrame))
2483     Если (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(ReferencingProperty))
2486       Если (InnerCollector.MarkWeakObjectReferenceForClearing(&Object, Blueprint))
2488         Завершает вызов без значения
2494   Вызывает InnerCollector.AddReferencedObject(ObjectPtrWrap(Object), Referencer, ReferencingProperty)
```

<a id="sym-1318363"></a>

## FPersistentFrameCollector::HandleObjectReference::__anone1b96d320a02

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2448 · function

```
FString FPersistentFrameCollector::HandleObjectReference::__anone1b96d320a02(const UObject* Referencer)
```

Лямбда AST · строки 2448–2461

```
2447 Захват лямбды — []
2449 Если (const UClass* BPGC = Referencer->GetTypedOuter<UClass>())
2451   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2452     Если (BPGC->ClassGeneratedBy)
2454       Возвращает BPGC->ClassGeneratedBy->GetFullName()
2457   Возвращает BPGC->GetFullName()
2460 Возвращает TEXT("NULL")
```

<a id="sym-1318364"></a>

## FPersistentFrameCollector::HandleObjectReferences

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2498 · function

```
void FPersistentFrameCollector::HandleObjectReferences(UObject ** Objects,int32 Num,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 2498–2513

```
2500 Если (Num <= 0)
2502   Завершает вызов без значения
2506 Объявляет — const FProperty* InnerProperty = ReferencingProperty && ReferencingProperty->IsA<FArrayProperty>() ? static_cast<const FArrayProperty*>(ReferencingProperty)->Inner : ReferencingProperty;
2509 Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
2511   Вызывает HandleObjectReference(Objects[Idx], ReferencingObject, InnerProperty)
```

<a id="sym-1318365"></a>

## FPersistentFrameCollector::IsIgnoringArchetypeRef

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2515 · function

```
bool FPersistentFrameCollector::IsIgnoringArchetypeRef() const
```

Возвращает результат InnerCollector.IsIgnoringArchetypeRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2515–2515

```
2515 Возвращает InnerCollector.IsIgnoringArchetypeRef()
```

<a id="sym-1318366"></a>

## FPersistentFrameCollector::IsIgnoringTransient

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2516 · function

```
bool FPersistentFrameCollector::IsIgnoringTransient() const
```

Возвращает результат InnerCollector.IsIgnoringArchetypeRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2516–2516

```
2516 Возвращает InnerCollector.IsIgnoringArchetypeRef()
```

<a id="sym-1318367"></a>

## UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2519 · function

```
void UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame(UObject * InThis,FReferenceCollector & Collector)
```

AST с фрагментами · строки 2519–2580

```
2521 Вызывает checkSlow(InThis)
2522 Вызывает checkSlow(InThis->GetClass())
2523 Вызывает checkSlow(InThis->GetClass() == Cast<UBlueprintGeneratedClass>(InThis->GetClass()))
2525 Объявляет — UBlueprintGeneratedClass* BPGC = static_cast<UBlueprintGeneratedClass*>(InThis->GetClass());
2526 Объявляет — UClass* SuperClass = BPGC->GetSuperClass();
2528 Цикл с условием — while (true)
2530   Объявляет — UFunction* UberGraphFunction = BPGC->UberGraphFunction;
2531   Если (BPGC->UberGraphFramePointerProperty)
2533     Объявляет — FPointerToUberGraphFrame* PointerToUberGraphFrame = BPGC->UberGraphFramePointerProperty->ContainerPtrToValuePtr<FPointerToUberGraphFrame>(InThis);
2534     Вызывает checkSlow(PointerToUberGraphFrame)
2537     Объявляет — FPersistentFrameCollector ProxyCollector(Collector, PointerToUberGraphFrame->RawPointer, InThis);
2538     Если (uint8* Instance = PointerToUberGraphFrame->RawPointer)
2540       Ветка препроцессора — #if VALIDATE_UBER_GRAPH_PERSISTENT_FRAME
2541         Вызывает ensureMsgf( PointerToUberGraphFrame->UberGraphFunctionKey == BPGC->UberGraphFunctionKey, TEXT("Detected key mismatch in uber graph frame for instance %s of type %s, iteration will be unsafe"), *InThis->GetPathName(), *BPGC->GetPathName() )
2549       Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
2550         Объявляет — BPGCBreadcrumbsParams Params = { *InThis, *BPGC, FPlatformTLS::GetCurrentThreadId() };
2557         Вызывает UE_ADD_CRASH_CONTEXT_SCOPE([&](FCrashContextExtendedWriter& Writer) { WriteBPGCBreadcrumbs(Writer, Params); })
2561       Вызывает Collector.SetIsProcessingNativeReferences(false)
2563       Вызывает ProxyCollector.AddPropertyReferences(UberGraphFunction, Instance, UberGraphFunction)
2564       Вызывает Collector.SetIsProcessingNativeReferences(true)
2569   Если (SuperClass->HasAllClassFlags(CLASS_Native))
2571     Вызывает checkSlow(Cast<UBlueprintGeneratedClass>(SuperClass) == nullptr)
2572     Вызывает SuperClass->CallAddReferencedObjects(InThis, Collector)
2573     Выходит из ближайшего цикла или switch — break;
2576   Вызывает checkSlow(SuperClass == Cast<UBlueprintGeneratedClass>(SuperClass))
2577   Записывает в BPGC значение static_cast<UBlueprintGeneratedClass*>(SuperClass)
2578   Записывает в SuperClass значение SuperClass->GetSuperClass()
```

<a id="sym-1318368"></a>

## UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame::__anone1b96d320b02

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2557 · function

```
UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame::__anone1b96d320b02(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 2557–2557

```
2557 Захват лямбды — [&]
2557 Вызывает WriteBPGCBreadcrumbs(Writer, Params)
```

<a id="sym-1318369"></a>

## UBlueprintGeneratedClass::GetUberGraphFrameName

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2582 · function

```
FName UBlueprintGeneratedClass::GetUberGraphFrameName()
```

AST · строки 2582–2586

```
2584 Объявляет — static const FName UberGraphFrameName("UberGraphFrame");
2585 Возвращает UberGraphFrameName
```

<a id="sym-1318370"></a>

## UBlueprintGeneratedClass::UsePersistentUberGraphFrame

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2588 · function

```
bool UBlueprintGeneratedClass::UsePersistentUberGraphFrame()
```

AST · строки 2588–2592

```
2590 Объявляет — static const FBoolConfigValueHelper PersistentUberGraphFrame(TEXT("Kismet"), TEXT("bPersistentUberGraphFrame"), GEngineIni);
2591 Возвращает PersistentUberGraphFrame
```

<a id="sym-1318371"></a>

## IncrementUberGraphSerialNumber

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2597 · function

```
int32 IncrementUberGraphSerialNumber()
```

AST · строки 2597–2600

```
2599 Возвращает ++GUberGraphSerialNumber
```

<a id="sym-1318372"></a>

## UBlueprintGeneratedClass::GetVersePath

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2603 · function

```
UE::Core::FVersePath UBlueprintGeneratedClass::GetVersePath() const
```

AST · строки 2603–2620

```
2605 Объявляет — FTopLevelAssetPath AssetPath(this);
2607 Объявляет — FNameBuilder AssetNameBuilder;
2608 Вызывает AssetPath.GetAssetName().ToString(AssetNameBuilder)
2610 Объявляет — FStringView AssetName = AssetNameBuilder.ToView();
2611 Если (AssetName.EndsWith(TEXT("_C"), ESearchCase::CaseSensitive))
2614   Вызывает AssetName.LeftChopInline(2)
2616   Вызывает AssetPath.TrySetPath(AssetPath.GetPackageName(), FName(AssetName))
2619 Возвращает FPackageName::GetVersePath(AssetPath)
```

<a id="sym-1318373"></a>

## UBlueprintGeneratedClass::Serialize

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2622 · function

```
void UBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

AST · строки 2622–2694

```
2624 Ветка препроцессора — #if VALIDATE_UBER_GRAPH_PERSISTENT_FRAME
2625   Если (Ar.IsLoading() && 0 == (Ar.GetPortFlags() & PPF_Duplicate))
2627     Записывает в UberGraphFunctionKey значение IncrementUberGraphSerialNumber()
2631 Вызывает Super::Serialize(Ar)
2633 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
2634 Если ((Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::BPGCCookedEditorTags) && Ar.IsFilterEditorOnly())
2637   Ветка препроцессора — #if !WITH_EDITORONLY_DATA
2638     Объявляет — FEditorTags CookedEditorTags;
2639     Ветка препроцессора — #else
2640       Вызывает CookedEditorTags.Reset()
2641       Если (Ar.IsSaving())
2643         Вызывает GetEditorTags(CookedEditorTags)
2646   Операция — Ar << CookedEditorTags
2649 Если (Ar.IsLoading() && 0 == (Ar.GetPortFlags() & PPF_Duplicate))
2651   Объявляет — UPackage* Package = GetOutermost();
2652   Если (Package && Package->HasAnyPackageFlags(PKG_ForDiffing))
2655     Обновляет ClassFlags операцией |= с CLASS_Deprecated
2659 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2660   Если (Ar.IsSaving() && Ar.IsCooking() && Ar.IsObjectReferenceCollector())
2666     Объявляет — FImportExportCollector Collector(this->GetPackage());
2667     Вызывает Collector.SetSavePackageData(Ar.GetSavePackageData())
2668     Вызывает Collector.AddExportToIgnore(this)
2669     Вызывает Collector.SetFilterEditorOnly(Ar.IsFilterEditorOnly())
2670     Объявляет — UObject* ClassGeneratedByPtr = ClassGeneratedBy;
2671     Вызывает Collector.SetCallbackIsEditorOnlyObjectAllowed( [ClassGeneratedByPtr](const UObject* Object) { return Object == ClassGeneratedByPtr || Object->IsIn(ClassGeneratedByPtr); })
2676     Вызывает Collector.SerializeObjectAndReferencedExports(ClassGeneratedByPtr)
2677     Перебор — for (const TPair<FName, ESoftObjectPathCollectType>& Pair : Collector.GetImportedPackages())
2679       Если (Pair.Value != ESoftObjectPathCollectType::AlwaysCollect)
2681         Переходит к следующей итерации — continue;
2683       Объявляет — FName PackageName = Pair.Key;
2684       Если (FPackageName::IsScriptPackage(WriteToString<256>(PackageName)))
2687         Переходит к следующей итерации — continue;
2689       Объявляет — FSoftObjectPath PackageSoftPath(FTopLevelAssetPath(PackageName, NAME_None));
2690       Операция — Ar << PackageSoftPath
```

<a id="sym-1318374"></a>

## UBlueprintGeneratedClass::Serialize::__anone1b96d320c02

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2673 · function

```
UBlueprintGeneratedClass::Serialize::__anone1b96d320c02(const UObject* Object)
```

Лямбда AST · строки 2673–2675

```
2672 Захват лямбды — [ClassGeneratedByPtr]
2674 Возвращает Object == ClassGeneratedByPtr || Object->IsIn(ClassGeneratedByPtr)
```

<a id="sym-1318375"></a>

## UBlueprintGeneratedClass::GetLifetimeBlueprintReplicationList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2696 · function

```
void UBlueprintGeneratedClass::GetLifetimeBlueprintReplicationList(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 2696–2716

```
2698 Объявляет — uint32 PropertiesLeft = NumReplicatedProperties;
2700 Цикл — for (TFieldIterator<FProperty> It(this, EFieldIteratorFlags::ExcludeSuper); It && PropertiesLeft > 0; ++It)
2702   Объявляет — FProperty * Prop = *It;
2703   Если (Prop != NULL && Prop->GetPropertyFlags() & CPF_Net)
2705     Операция — PropertiesLeft--
2707     Вызывает OutLifetimeProps.AddUnique(FLifetimeProperty(Prop->RepIndex, Prop->GetBlueprintReplicationCondition(), REPNOTIFY_OnChanged, PUSH_MAKE_BP_PROPERTIES_PUSH_MODEL()))
2711 Объявляет — UBlueprintGeneratedClass* SuperBPClass = Cast<UBlueprintGeneratedClass>(GetSuperStruct());
2712 Если (SuperBPClass != NULL)
2714   Вызывает SuperBPClass->GetLifetimeBlueprintReplicationList(OutLifetimeProps)
```

<a id="sym-1318376"></a>

## FBlueprintCookedComponentInstancingData::~FBlueprintCookedComponentInstancingData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2718 · function

```
FBlueprintCookedComponentInstancingData::~FBlueprintCookedComponentInstancingData()
```

AST · строки 2718–2722

```
2720 Вызывает DEC_MEMORY_STAT_BY(STAT_BPCompInstancingFastPathMemory, CachedPropertyData.GetAllocatedSize())
2721 Вызывает DEC_MEMORY_STAT_BY(STAT_BPCompInstancingFastPathMemory, CachedPropertyListForSerialization.GetAllocatedSize())
```

<a id="sym-1318377"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedPropertyList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2724 · function

```
void FBlueprintCookedComponentInstancingData::BuildCachedPropertyList(FCustomPropertyListNode ** CurrentNode,const UStruct * CurrentScope,int32 * CurrentSourceIdx) const
```

AST · строки 2724–2770

```
2726 Объявляет — int32 LocalSourceIdx = 0;
2728 Если (CurrentSourceIdx == nullptr)
2730   Записывает в CurrentSourceIdx значение &LocalSourceIdx
2734 Цикл с условием — while (*CurrentSourceIdx < ChangedPropertyList.Num() && ChangedPropertyList[*CurrentSourceIdx].PropertyScope == CurrentScope)
2737   Объявляет — const FBlueprintComponentChangedPropertyInfo& ChangedPropertyInfo = ChangedPropertyList[(*CurrentSourceIdx)++];
2738   Объявляет — FProperty* Property = nullptr;
2739   Объявляет — const UStruct* PropertyScope = CurrentScope;
2740   Цикл с условием — while (!Property && PropertyScope)
2742     Записывает в Property значение FindFProperty<FProperty>(PropertyScope, ChangedPropertyInfo.PropertyName)
2743     Записывает в PropertyScope значение PropertyScope->GetSuperStruct()
2747   Объявляет — FCustomPropertyListNode* NewNode = new FCustomPropertyListNode(Property, ChangedPropertyInfo.ArrayIndex);
2748   Вызывает CachedPropertyListForSerialization.Add(NewNode)
2751   Если (CurrentNode)
2753     Записывает в *CurrentNode значение NewNode
2757   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
2759     Вызывает BuildCachedPropertyList(&NewNode->SubPropertyList, StructProperty->Struct, CurrentSourceIdx)
2761   Иначе
2761     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
2764       Вызывает BuildCachedArrayPropertyList(ArrayProperty, &NewNode->SubPropertyList, CurrentSourceIdx)
2768   Записывает в CurrentNode значение &NewNode->PropertyListNext
```

<a id="sym-1318378"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedArrayPropertyList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2772 · function

```
void FBlueprintCookedComponentInstancingData::BuildCachedArrayPropertyList(const FArrayProperty * ArrayProperty,FCustomPropertyListNode ** ArraySubPropertyNode,int32 * CurrentSourceIdx) const
```

AST · строки 2772–2798

```
2775 Цикл с условием — while (*CurrentSourceIdx < ChangedPropertyList.Num() && (ChangedPropertyList[*CurrentSourceIdx].PropertyName == NAME_None || ChangedPropertyList[*CurrentSourceIdx].PropertyName == ArrayProperty->GetFName()))
2779   Объявляет — const FBlueprintComponentChangedPropertyInfo& ChangedArrayPropertyInfo = ChangedPropertyList[(*CurrentSourceIdx)++];
2780   Объявляет — FProperty* InnerProperty = ChangedArrayPropertyInfo.PropertyName != NAME_None ? ArrayProperty->Inner : nullptr;
2782   Записывает в *ArraySubPropertyNode значение new FCustomPropertyListNode(InnerProperty, ChangedArrayPropertyInfo.ArrayIndex)
2783   Вызывает CachedPropertyListForSerialization.Add(*ArraySubPropertyNode)
2786   Если (const FStructProperty* InnerStructProperty = CastField<FStructProperty>(InnerProperty))
2788     Вызывает BuildCachedPropertyList(&(*ArraySubPropertyNode)->SubPropertyList, InnerStructProperty->Struct, CurrentSourceIdx)
2790   Иначе
2790     Если (const FArrayProperty* InnerArrayProperty = CastField<FArrayProperty>(InnerProperty))
2793       Вызывает BuildCachedArrayPropertyList(InnerArrayProperty, &(*ArraySubPropertyNode)->SubPropertyList, CurrentSourceIdx)
2796   Записывает в ArraySubPropertyNode значение &(*ArraySubPropertyNode)->PropertyListNext
```

<a id="sym-1318379"></a>

## FBlueprintCookedComponentInstancingData::GetCachedPropertyList

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2800 · function

```
const FCustomPropertyListNode * FBlueprintCookedComponentInstancingData::GetCachedPropertyList() const
```

AST · строки 2800–2820

```
2802 Объявляет — FCustomPropertyListNode* PropertyListRootNode = nullptr;
2805 Если (CachedPropertyListForSerialization.Num() == 0 && ChangedPropertyList.Num() > 0)
2807   Вызывает CachedPropertyListForSerialization.Reserve(ChangedPropertyList.Num())
2810   Вызывает BuildCachedPropertyList(&PropertyListRootNode, ComponentTemplateClass)
2812   Вызывает INC_MEMORY_STAT_BY(STAT_BPCompInstancingFastPathMemory, CachedPropertyListForSerialization.GetAllocatedSize())
2814 Иначе
2814   Если (CachedPropertyListForSerialization.Num() > 0)
2816     Записывает в PropertyListRootNode значение *CachedPropertyListForSerialization.GetData()
2819 Возвращает PropertyListRootNode
```

<a id="sym-1318380"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedPropertyDataFromTemplate

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2822 · function

```
void FBlueprintCookedComponentInstancingData::BuildCachedPropertyDataFromTemplate(UActorComponent * SourceTemplate)
```

AST · строки 2822–2865

```
2825 Операция — class FBlueprintComponentInstanceDataWriter : public FObjectWriter { public: FBlueprintComponentInstanceDataWriter(TArray<uint8>& InDstBytes, const FCustomPropertyListNode* InPropertyList) :FObjectWriter(InDstBytes) { ArCustomPropertyList = InPropertyList; ArUseCustomPropertyList = true; this->SetWantBinaryPropertySerialization(true); // Set this flag to emulate things that would normally happen in the SDO case when this flag is set. This is needed to ensure consistency with serialization during instancing. ArPortFlags |= PPF_Duplicate; } }
2840 Вызывает checkSlow(bHasValidCookedData)
2841 Вызывает checkSlow(SourceTemplate != nullptr)
2842 Вызывает checkSlow(!SourceTemplate->HasAnyFlags(RF_NeedLoad))
2845 Записывает в ComponentTemplateName значение SourceTemplate->GetFName()
2846 Записывает в ComponentTemplateClass значение SourceTemplate->GetClass()
2847 Записывает в ComponentTemplateFlags значение SourceTemplate->GetFlags()
2850 Объявляет — const FCustomPropertyListNode* PropertyList = GetCachedPropertyList();
2853 Если (!ensure(CachedPropertyData.Num() == 0))
2855   Вызывает DEC_MEMORY_STAT_BY(STAT_BPCompInstancingFastPathMemory, CachedPropertyData.GetAllocatedSize())
2857   Вызывает CachedPropertyData.Empty()
2861 Объявляет — FBlueprintComponentInstanceDataWriter InstanceDataWriter(CachedPropertyData, PropertyList);
2862 Вызывает SourceTemplate->Serialize(InstanceDataWriter)
2864 Вызывает INC_MEMORY_STAT_BY(STAT_BPCompInstancingFastPathMemory, CachedPropertyData.GetAllocatedSize())
```

<a id="sym-1318381"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedPropertyDataFromTemplate::FBlueprintComponentInstanceDataWriter::FBlueprintComponentInstanceDataWriter

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2828 · function

```
FBlueprintCookedComponentInstancingData::BuildCachedPropertyDataFromTemplate::FBlueprintComponentInstanceDataWriter::FBlueprintComponentInstanceDataWriter(TArray<uint8> & InDstBytes,const FCustomPropertyListNode * InPropertyList)
```

AST · строки 2828–2837

```
2829 Инициализирует — :FObjectWriter(InDstBytes)
2831 Записывает в ArCustomPropertyList значение InPropertyList
2832 Записывает в ArUseCustomPropertyList значение true
2833 Вызывает this->SetWantBinaryPropertySerialization(true)
2836 Обновляет ArPortFlags операцией |= с PPF_Duplicate
```

<a id="sym-1318382"></a>

## UBlueprintGeneratedClass::FindBlueprintPropertyNameFromGuid

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2867 · function

```
FName UBlueprintGeneratedClass::FindBlueprintPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

AST · строки 2867–2889

```
2869 Объявляет — auto FindPropertyNameFromGuidImpl = [&PropertyGuid](const TMap<FName, FGuid>& PropertyGuidsToUse) -> FName { if (const FName* Result = PropertyGuidsToUse.FindKey(PropertyGuid)) { return *Result; } return NAME_None; };
2879 Если (bCooked)
2881   Возвращает FindPropertyNameFromGuidImpl(CookedPropertyGuids)
2884 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2885   Возвращает FindPropertyNameFromGuidImpl(PropertyGuids)
2886   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
2887     Возвращает NAME_None
```

<a id="sym-1318383"></a>

## UBlueprintGeneratedClass::FindBlueprintPropertyNameFromGuid::__anone1b96d320d02

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2870 · function

```
FName UBlueprintGeneratedClass::FindBlueprintPropertyNameFromGuid::__anone1b96d320d02(const TMap<FName, FGuid>& PropertyGuidsToUse)
```

Лямбда AST · строки 2870–2877

```
2869 Захват лямбды — [&PropertyGuid]
2871 Если (const FName* Result = PropertyGuidsToUse.FindKey(PropertyGuid))
2873   Возвращает *Result
2876 Возвращает NAME_None
```

<a id="sym-1318384"></a>

## UBlueprintGeneratedClass::FindBlueprintPropertyGuidFromName

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2891 · function

```
FGuid UBlueprintGeneratedClass::FindBlueprintPropertyGuidFromName(const FName PropertyName) const
```

AST · строки 2891–2913

```
2893 Объявляет — auto FindPropertyGuidFromNameImpl = [&PropertyName](const TMap<FName, FGuid>& PropertyGuidsToUse) -> FGuid { if (const FGuid* Result = PropertyGuidsToUse.Find(PropertyName)) { return *Result; } return FGuid(); };
2903 Если (bCooked)
2905   Возвращает FindPropertyGuidFromNameImpl(CookedPropertyGuids)
2908 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2909   Возвращает FindPropertyGuidFromNameImpl(PropertyGuids)
2910   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
2911     Возвращает FGuid()
```

<a id="sym-1318385"></a>

## UBlueprintGeneratedClass::FindBlueprintPropertyGuidFromName::__anone1b96d320e02

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2894 · function

```
FGuid UBlueprintGeneratedClass::FindBlueprintPropertyGuidFromName::__anone1b96d320e02(const TMap<FName, FGuid>& PropertyGuidsToUse)
```

Лямбда AST · строки 2894–2901

```
2893 Захват лямбды — [&PropertyName]
2895 Если (const FGuid* Result = PropertyGuidsToUse.Find(PropertyName))
2897   Возвращает *Result
2900 Возвращает FGuid()
```

<a id="sym-1318386"></a>

## UBlueprintGeneratedClass::ArePropertyGuidsAvailable

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2915 · function

```
bool UBlueprintGeneratedClass::ArePropertyGuidsAvailable() const
```

AST · строки 2915–2943

```
2917 Объявляет — auto AreBlueprintPropertyGuidsAvailable = [this]() { if (bCooked) { return CookedPropertyGuids.Num() > 0; } #if WITH_EDITORONLY_DATA return PropertyGuids.Num() > 0; #else // WITH_EDITORONLY_DATA return false; #endif // WITH_EDITORONLY_DATA };
2931 Если (AreBlueprintPropertyGuidsAvailable())
2933   Возвращает true
2936 Если (UBlueprintGeneratedClass* Super = Cast<UBlueprintGeneratedClass>(GetSuperStruct()))
2939   Возвращает Super->ArePropertyGuidsAvailable()
2942 Возвращает false
```

<a id="sym-1318387"></a>

## UBlueprintGeneratedClass::ArePropertyGuidsAvailable::__anone1b96d320f02

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2918 · function

```
UBlueprintGeneratedClass::ArePropertyGuidsAvailable::__anone1b96d320f02()
```

Лямбда AST · строки 2918–2929

```
2917 Захват лямбды — [this]
2919 Если (bCooked)
2921   Возвращает CookedPropertyGuids.Num() > 0
2924 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2925   Возвращает PropertyGuids.Num() > 0
2926   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
2927     Возвращает false
```

<a id="sym-1318388"></a>

## UBlueprintGeneratedClass::FindPropertyNameFromGuid

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2945 · function

```
FName UBlueprintGeneratedClass::FindPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

AST · строки 2945–2958

```
2948 Если (UBlueprintGeneratedClass* Super = Cast<UBlueprintGeneratedClass>(GetSuperStruct()))
2950   Объявляет — FName RedirectedName = Super->FindPropertyNameFromGuid(PropertyGuid);
2951   Если (!RedirectedName.IsNone())
2953     Возвращает RedirectedName
2957 Возвращает FindBlueprintPropertyNameFromGuid(PropertyGuid)
```

<a id="sym-1318389"></a>

## UBlueprintGeneratedClass::FindPropertyGuidFromName

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2960 · function

```
FGuid UBlueprintGeneratedClass::FindPropertyGuidFromName(const FName InName) const
```

AST · строки 2960–2975

```
2962 Объявляет — const FGuid FoundPropertyGuid = FindBlueprintPropertyGuidFromName(InName);
2963 Если (FoundPropertyGuid.IsValid())
2965   Возвращает FoundPropertyGuid
2968 Если (UBlueprintGeneratedClass* Super = Cast<UBlueprintGeneratedClass>(GetSuperStruct()))
2971   Возвращает Super->FindPropertyGuidFromName(InName)
2974 Возвращает FGuid()
```

<a id="sym-1318390"></a>

## UBlueprintGeneratedClass::ForEachFieldNotify

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2977 · function

```
void UBlueprintGeneratedClass::ForEachFieldNotify(TFunctionRef<bool (::UE::FieldNotification::FFieldId FieldId)> Callback,bool bIncludeSuper) const
```

AST · строки 2977–2994

```
2979 Вызывает ensureMsgf(FieldNotifiesStartBitNumber >= 0, TEXT("The FieldNotifyStartIndex is negative. The number of field should be positive."))
2980 Цикл — for (int32 Index = 0; Index < FieldNotifies.Num(); ++Index)
2982   Если (!Callback(UE::FieldNotification::FFieldId(FieldNotifies[Index].GetFieldName(), Index + FieldNotifiesStartBitNumber)))
2984     Завершает вызов без значения
2987 Если (bIncludeSuper)
2989   Если (UBlueprintGeneratedClass* ParentClass = Cast<UBlueprintGeneratedClass>(GetSuperClass()))
2991     Вызывает ParentClass->ForEachFieldNotify(Callback, bIncludeSuper)
```

<a id="sym-1318391"></a>

## UBlueprintGeneratedClass::GetEditorTags

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 2997 · function

```
void UBlueprintGeneratedClass::GetEditorTags(FEditorTags & Tags) const
```

AST · строки 2997–3029

```
2999 Если (UBlueprint* BP = Cast<UBlueprint>(ClassGeneratedBy))
3001   Объявляет — auto AddEditorTag = [BP, &Tags](FName TagName, FName PropertyName, const uint8* PropertyValueOverride = nullptr) { const FProperty* Property = FindFieldChecked<FProperty>(UBlueprint::StaticClass(), PropertyName); const uint8* PropertyAddr = PropertyValueOverride ? PropertyValueOverride : Property->ContainerPtrToValuePtr<uint8>(BP); FString PropertyValueAsText; Property->ExportTextItem_Direct(PropertyValueAsText, PropertyAddr, PropertyAddr, nullptr, PPF_None); if (!PropertyValueAsText.IsEmpty()) { Tags.Add(TagName, MoveTemp(PropertyValueAsText)); } };
3013   Вызывает AddEditorTag(FBlueprintTags::BlueprintType, GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintType))
3014   Вызывает AddEditorTag(FBlueprintTags::BlueprintDisplayName, GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintDisplayName))
3018   Объявляет — TArray<FBPInterfaceDescription> GraphlessImplementedInterfaces;
3019   Вызывает GraphlessImplementedInterfaces.Reserve(BP->ImplementedInterfaces.Num())
3020   Перебор — for (const FBPInterfaceDescription& ImplementedInterface : BP->ImplementedInterfaces)
3022     Объявляет — FBPInterfaceDescription& GraphlessImplementedInterface = GraphlessImplementedInterfaces.Emplace_GetRef(ImplementedInterface);
3023     Вызывает GraphlessImplementedInterface.Graphs.Empty()
3026   Вызывает AddEditorTag(FBlueprintTags::ImplementedInterfaces, GET_MEMBER_NAME_CHECKED(UBlueprint, ImplementedInterfaces), (const uint8*)&GraphlessImplementedInterfaces)
```

<a id="sym-1318392"></a>

## UBlueprintGeneratedClass::GetEditorTags::__anone1b96d321002

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3002 · function

```
UBlueprintGeneratedClass::GetEditorTags::__anone1b96d321002(FName TagName, FName PropertyName, const uint8* PropertyValueOverride = nullptr)
```

Лямбда AST · строки 3002–3011

```
3001 Захват лямбды — [BP, &Tags]
3003 Объявляет — const FProperty* Property = FindFieldChecked<FProperty>(UBlueprint::StaticClass(), PropertyName);
3004 Объявляет — const uint8* PropertyAddr = PropertyValueOverride ? PropertyValueOverride : Property->ContainerPtrToValuePtr<uint8>(BP);
3005 Объявляет — FString PropertyValueAsText;
3006 Вызывает Property->ExportTextItem_Direct(PropertyValueAsText, PropertyAddr, PropertyAddr, nullptr, PPF_None)
3007 Если (!PropertyValueAsText.IsEmpty())
3009   Вызывает Tags.Add(TagName, MoveTemp(PropertyValueAsText))
```

<a id="sym-1318393"></a>

## UBlueprintGeneratedClass::GetCookedMetaDataClass

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3031 · function

```
TSubclassOf<UClassCookedMetaData> UBlueprintGeneratedClass::GetCookedMetaDataClass() const
```

Возвращает результат UClassCookedMetaData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3031–3034

```
3033 Возвращает UClassCookedMetaData::StaticClass()
```

<a id="sym-1318394"></a>

## UBlueprintGeneratedClass::NewCookedMetaData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3036 · function

```
UClassCookedMetaData * UBlueprintGeneratedClass::NewCookedMetaData()
```

AST · строки 3036–3043

```
3038 Если (!CachedCookedMetaDataPtr)
3040   Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::NewCookedMetaData<UClassCookedMetaData>(this, "CookedClassMetaData", GetCookedMetaDataClass())
3042 Возвращает CachedCookedMetaDataPtr
```

<a id="sym-1318395"></a>

## UBlueprintGeneratedClass::FindCookedMetaData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3045 · function

```
const UClassCookedMetaData * UBlueprintGeneratedClass::FindCookedMetaData()
```

AST · строки 3045–3052

```
3047 Если (!CachedCookedMetaDataPtr)
3049   Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::FindCookedMetaData<UClassCookedMetaData>(this, TEXT("CookedClassMetaData"))
3051 Возвращает CachedCookedMetaDataPtr
```

<a id="sym-1318396"></a>

## UBlueprintGeneratedClass::PurgeCookedMetaData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3054 · function

```
void UBlueprintGeneratedClass::PurgeCookedMetaData()
```

AST · строки 3054–3060

```
3056 Если (CachedCookedMetaDataPtr)
3058   Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UClassCookedMetaData>(CachedCookedMetaDataPtr)
```

<a id="sym-1318397"></a>

## FBlueprintDebugData::FBlueprintDebugData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3064 · prototype

```
FBlueprintDebugData::FBlueprintDebugData()
```

Явное объявление · строки 3064–3064

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318398"></a>

## FBlueprintDebugData::FBlueprintDebugData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3065 · prototype

```
FBlueprintDebugData::FBlueprintDebugData(FBlueprintDebugData &&)
```

Явное объявление · строки 3065–3065

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318399"></a>

## FBlueprintDebugData::FBlueprintDebugData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3066 · prototype

```
FBlueprintDebugData::FBlueprintDebugData(const FBlueprintDebugData &)
```

Явное объявление · строки 3066–3066

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318400"></a>

## FBlueprintDebugData::operator =

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3067 · prototype

```
FBlueprintDebugData & FBlueprintDebugData::operator =(FBlueprintDebugData &&)
```

Явное объявление · строки 3067–3067

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1318401"></a>

## FBlueprintDebugData::operator =

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3068 · prototype

```
FBlueprintDebugData & FBlueprintDebugData::operator =(const FBlueprintDebugData &)
```

Явное объявление · строки 3068–3068

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1318402"></a>

## FBlueprintDebugData::~FBlueprintDebugData

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3069 · prototype

```
FBlueprintDebugData::~FBlueprintDebugData()
```

Явное объявление · строки 3069–3069

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1318403"></a>

## FBlueprintDebugData::FindNodeFromUUID

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3073 · function

```
UEdGraphNode * FBlueprintDebugData::FindNodeFromUUID(int32 UUID) const
```

AST · строки 3073–3081

```
3075 Если (const TWeakObjectPtr<UEdGraphNode>* pParentNode = DebugNodesAllocatedUniqueIDsMap.Find(UUID))
3077   Возвращает pParentNode->Get()
3080 Возвращает nullptr
```

<a id="sym-1318404"></a>

## FBlueprintDebugData::IsValid

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3083 · function

```
bool FBlueprintDebugData::IsValid() const
```

AST · строки 3083–3086

```
3085 Возвращает DebugNodeLineNumbers.Num() > 0
```

<a id="sym-1318405"></a>

## FBlueprintDebugData::FindSourceNodeFromCodeLocation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3088 · function

```
UEdGraphNode * FBlueprintDebugData::FindSourceNodeFromCodeLocation(const UFunction * Function,int32 CodeOffset,bool bAllowImpreciseHit) const
```

AST · строки 3088–3106

```
3090 Если (const FDebuggingInfoForSingleFunction* pFuncInfo = PerFunctionLineNumbers.Find(Function))
3092   Объявляет — UEdGraphNode* Result = pFuncInfo->LineNumberToSourceNodeMap.FindRef(CodeOffset).Get();
3094   Если ((Result == nullptr) && bAllowImpreciseHit)
3096     Цикл — for (int32 TrialOffset = CodeOffset + 1; (Result == nullptr) && (TrialOffset < Function->Script.Num()); ++TrialOffset)
3098       Записывает в Result значение pFuncInfo->LineNumberToSourceNodeMap.FindRef(TrialOffset).Get()
3102   Возвращает Result
3105 Возвращает nullptr
```

<a id="sym-1318406"></a>

## FBlueprintDebugData::FindSourcePinFromCodeLocation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3108 · function

```
UEdGraphPin * FBlueprintDebugData::FindSourcePinFromCodeLocation(UFunction * Function,int32 CodeOffset) const
```

AST · строки 3108–3116

```
3110 Если (const FDebuggingInfoForSingleFunction* pFuncInfo = PerFunctionLineNumbers.Find(Function))
3112   Возвращает pFuncInfo->LineNumberToSourcePinMap.FindRef(CodeOffset).Get()
3115 Возвращает nullptr
```

<a id="sym-1318407"></a>

## FBlueprintDebugData::FindAllCodeLocationsFromSourcePin

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3118 · function

```
void FBlueprintDebugData::FindAllCodeLocationsFromSourcePin(UEdGraphPin const * SourcePin,UFunction * InFunction,TArray<int32> & OutPinToCodeAssociations) const
```

AST · строки 3118–3126

```
3120 Вызывает OutPinToCodeAssociations.Empty()
3122 Если (const FDebuggingInfoForSingleFunction* pFuncInfo = PerFunctionLineNumbers.Find(InFunction))
3124   Вызывает pFuncInfo->SourcePinToLineNumbersMap.MultiFind(SourcePin, OutPinToCodeAssociations, true)
```

<a id="sym-1318408"></a>

## FBlueprintDebugData::FindCodeLocationFromSourcePin

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3128 · function

```
int32 FBlueprintDebugData::FindCodeLocationFromSourcePin(UEdGraphPin const * SourcePin,UFunction * InFunction,FInt32Range InRange) const
```

AST · строки 3128–3142

```
3130 Объявляет — TArray<int32> PinToCodeAssociations;
3131 Вызывает FindAllCodeLocationsFromSourcePin(SourcePin, InFunction, PinToCodeAssociations)
3133 Цикл — for (int32 i = 0; i < PinToCodeAssociations.Num(); ++i)
3135   Если (InRange.Contains(PinToCodeAssociations[i]))
3137     Возвращает PinToCodeAssociations[i]
3141 Возвращает INDEX_NONE
```

<a id="sym-1318409"></a>

## FBlueprintDebugData::FindAllCodeLocationsFromSourceNode

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3144 · function

```
void FBlueprintDebugData::FindAllCodeLocationsFromSourceNode(UEdGraphNode * SourceNode,UFunction * InFunction,TArray<int32> & OutNodeToCodeAssociations) const
```

AST · строки 3144–3158

```
3146 Вызывает OutNodeToCodeAssociations.Empty()
3148 Если (const FDebuggingInfoForSingleFunction* pFuncInfo = PerFunctionLineNumbers.Find(InFunction))
3150   Перебор — for (auto CodeLocation : pFuncInfo->LineNumberToSourceNodeMap)
3152     Если (CodeLocation.Value == SourceNode)
3154       Вызывает OutNodeToCodeAssociations.Add(CodeLocation.Key)
```

<a id="sym-1318410"></a>

## FBlueprintDebugData::FindPureNodeScriptCodeRangeFromSourceNode

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3160 · function

```
FInt32Range FBlueprintDebugData::FindPureNodeScriptCodeRangeFromSourceNode(const UEdGraphNode * SourceNode,UFunction * InFunction) const
```

AST · строки 3160–3173

```
3162 Объявляет — FInt32Range Result = FInt32Range(INDEX_NONE);
3164 Если (const FDebuggingInfoForSingleFunction* DebugInfoPtr = PerFunctionLineNumbers.Find(InFunction))
3166   Если (const FInt32Range* ValuePtr = DebugInfoPtr->PureNodeScriptCodeRangeMap.Find(MakeWeakObjectPtr(const_cast<UEdGraphNode*>(SourceNode))))
3168     Записывает в Result значение *ValuePtr
3172 Возвращает Result
```

<a id="sym-1318411"></a>

## FBlueprintDebugData::FindExpansionSourceNodesFromCodeLocation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3175 · function

```
const TArray<TWeakObjectPtr<UEdGraphNode>> * FBlueprintDebugData::FindExpansionSourceNodesFromCodeLocation(UFunction * Function,int32 CodeOffset) const
```

AST · строки 3175–3183

```
3177 Если (const FDebuggingInfoForSingleFunction* pFuncInfo = PerFunctionLineNumbers.Find(Function))
3179   Возвращает pFuncInfo->LineNumberToTunnelInstanceSourceNodesMap.Find(CodeOffset)
3182 Возвращает nullptr
```

<a id="sym-1318412"></a>

## FBlueprintDebugData::FindBreakpointInjectionSites

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3185 · function

```
void FBlueprintDebugData::FindBreakpointInjectionSites(UEdGraphNode * Node,TArray<uint8 * > & InstallSites) const
```

AST · строки 3185–3204

```
3187 Объявляет — TArray<int32> RecordIndices;
3188 Вызывает DebugNodeIndexLookup.MultiFind(Node, RecordIndices, true)
3189 Цикл — for(int i = 0; i < RecordIndices.Num(); ++i)
3191   Объявляет — int32 RecordIndex = RecordIndices[i];
3192   Если (DebugNodeLineNumbers.IsValidIndex(RecordIndex))
3194     Объявляет — const FNodeToCodeAssociation& Record = DebugNodeLineNumbers[RecordIndex];
3195     Если (UFunction* Scope = Record.Scope.Get())
3197       Если (Scope->Script.IsValidIndex(Record.Offset))
3199         Вызывает InstallSites.Add(&(Scope->Script[Record.Offset]))
```

<a id="sym-1318413"></a>

## FBlueprintDebugData::FindClassPropertyForPin

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3206 · function

```
FProperty * FBlueprintDebugData::FindClassPropertyForPin(const UEdGraphPin * Pin) const
```

AST · строки 3206–3221

```
3208 Если (!Pin)
3210   Возвращает nullptr
3213 Объявляет — TFieldPath<FProperty> PropertyPtr = DebugPinToPropertyMap.FindRef(Pin);
3214 Если ((PropertyPtr == nullptr) && (Pin->LinkedTo.Num() > 0))
3217   Записывает в PropertyPtr значение DebugPinToPropertyMap.FindRef(Pin->LinkedTo[0])
3220 Возвращает *PropertyPtr
```

<a id="sym-1318414"></a>

## FBlueprintDebugData::FindClassPropertyForNode

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3223 · function

```
FProperty * FBlueprintDebugData::FindClassPropertyForNode(const UEdGraphNode * Node) const
```

AST · строки 3223–3226

```
3225 Возвращает *DebugObjectToPropertyMap.FindRef(MakeWeakObjectPtr(const_cast<UEdGraphNode*>(Node)))
```

<a id="sym-1318415"></a>

## FBlueprintDebugData::RegisterNodeToCodeAssociation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3228 · function

```
void FBlueprintDebugData::RegisterNodeToCodeAssociation(UEdGraphNode * SourceNode,const TArray<TWeakObjectPtr<UEdGraphNode>> & ExpansionSourceNodes,UFunction * InFunction,int32 CodeOffset,bool bBreakpointSite)
```

AST · строки 3228–3244

```
3231 Если (bBreakpointSite)
3233   Вызывает DebugNodeLineNumbers.Emplace(SourceNode, InFunction, CodeOffset)
3234   Вызывает DebugNodeIndexLookup.Add(SourceNode, DebugNodeLineNumbers.Num() - 1)
3237 Объявляет — FDebuggingInfoForSingleFunction& PerFuncInfo = PerFunctionLineNumbers.FindOrAdd(InFunction);
3238 Вызывает PerFuncInfo.LineNumberToSourceNodeMap.Add(CodeOffset, SourceNode)
3240 Если (ExpansionSourceNodes.Num() > 0)
3242   Вызывает PerFuncInfo.LineNumberToTunnelInstanceSourceNodesMap.Add(CodeOffset, ExpansionSourceNodes)
```

<a id="sym-1318416"></a>

## FBlueprintDebugData::RegisterPureNodeScriptCodeRange

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3246 · function

```
void FBlueprintDebugData::RegisterPureNodeScriptCodeRange(UEdGraphNode * SourceNode,UFunction * InFunction,FInt32Range InPureNodeScriptCodeRange)
```

AST · строки 3246–3250

```
3248 Объявляет — FDebuggingInfoForSingleFunction& PerFuncInfo = PerFunctionLineNumbers.FindOrAdd(InFunction);
3249 Вызывает PerFuncInfo.PureNodeScriptCodeRangeMap.Add(SourceNode, InPureNodeScriptCodeRange)
```

<a id="sym-1318417"></a>

## FBlueprintDebugData::RegisterPinToCodeAssociation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3252 · function

```
void FBlueprintDebugData::RegisterPinToCodeAssociation(UEdGraphPin const * SourcePin,UFunction * InFunction,int32 CodeOffset)
```

AST · строки 3252–3257

```
3254 Объявляет — FDebuggingInfoForSingleFunction& PerFuncInfo = PerFunctionLineNumbers.FindOrAdd(InFunction);
3255 Вызывает PerFuncInfo.LineNumberToSourcePinMap.Add(CodeOffset, SourcePin)
3256 Вызывает PerFuncInfo.SourcePinToLineNumbersMap.Add(SourcePin, CodeOffset)
```

<a id="sym-1318418"></a>

## FBlueprintDebugData::GetEntryPoints

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3259 · function

```
const TMap<int32,FName> & FBlueprintDebugData::GetEntryPoints() const
```

Границы Ctags · строки 3259–3262

```
3261 Возвращает EntryPoints
```

<a id="sym-1318419"></a>

## FBlueprintDebugData::IsValidEntryPoint

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3264 · function

```
bool FBlueprintDebugData::IsValidEntryPoint(const int32 LinkId) const
```

Возвращает результат EntryPoints.Contains с аргументами LinkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3264–3267

```
3266 Возвращает EntryPoints.Contains(LinkId)
```

<a id="sym-1318420"></a>

## FBlueprintDebugData::RegisterEntryPoint

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3269 · function

```
void FBlueprintDebugData::RegisterEntryPoint(const int32 ScriptOffset,const FName FunctionName)
```

Передаёт управление EntryPoints.Add с аргументами ScriptOffset, FunctionName. Сам вызов записан как отдельная инструкция.

AST · строки 3269–3272

```
3271 Вызывает EntryPoints.Add(ScriptOffset, FunctionName)
```

<a id="sym-1318421"></a>

## FBlueprintDebugData::RegisterClassPropertyAssociation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3274 · function

```
void FBlueprintDebugData::RegisterClassPropertyAssociation(class UObject * TrueSourceObject,class FProperty * AssociatedProperty)
```

Передаёт управление DebugObjectToPropertyMap.Add с аргументами TrueSourceObject, AssociatedProperty. Сам вызов записан как отдельная инструкция.

AST · строки 3274–3277

```
3276 Вызывает DebugObjectToPropertyMap.Add(TrueSourceObject, AssociatedProperty)
```

<a id="sym-1318422"></a>

## FBlueprintDebugData::RegisterClassPropertyAssociation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3279 · function

```
void FBlueprintDebugData::RegisterClassPropertyAssociation(const UEdGraphPin * TrueSourcePin,class FProperty * AssociatedProperty)
```

AST · строки 3279–3285

```
3281 Если (TrueSourcePin)
3283   Вызывает DebugPinToPropertyMap.Add(TrueSourcePin, AssociatedProperty)
```

<a id="sym-1318423"></a>

## FBlueprintDebugData::RegisterUUIDAssociation

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3287 · function

```
void FBlueprintDebugData::RegisterUUIDAssociation(UEdGraphNode * TrueSourceNode,int32 UUID)
```

Передаёт управление DebugNodesAllocatedUniqueIDsMap.Add с аргументами UUID, TrueSourceNode. Сам вызов записан как отдельная инструкция.

AST · строки 3287–3290

```
3289 Вызывает DebugNodesAllocatedUniqueIDsMap.Add(UUID, TrueSourceNode)
```

<a id="sym-1318424"></a>

## FBlueprintDebugData::FindObjectThatCreatedProperty

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3292 · function

```
UObject * FBlueprintDebugData::FindObjectThatCreatedProperty(class FProperty * AssociatedProperty) const
```

AST · строки 3292–3302

```
3294 Если (const TWeakObjectPtr<UObject>* pValue = DebugObjectToPropertyMap.FindKey(AssociatedProperty))
3296   Возвращает pValue->Get()
3298 Иначе
3300   Возвращает nullptr
```

<a id="sym-1318425"></a>

## FBlueprintDebugData::FindPinThatCreatedProperty

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3304 · function

```
UEdGraphPin * FBlueprintDebugData::FindPinThatCreatedProperty(class FProperty * AssociatedProperty) const
```

AST · строки 3304–3314

```
3306 Если (const FEdGraphPinReference* pValue = DebugPinToPropertyMap.FindKey(AssociatedProperty))
3308   Возвращает pValue->Get()
3310 Иначе
3312   Возвращает nullptr
```

<a id="sym-1318426"></a>

## FBlueprintDebugData::GenerateReversePropertyMap

Source/Runtime/Engine/Private/BlueprintGeneratedClass.cpp, строка 3316 · function

```
void FBlueprintDebugData::GenerateReversePropertyMap(TMap<FProperty *,UObject * > & PropertySourceMap)
```

AST · строки 3316–3325

```
3318 Цикл — for (TMap<TWeakObjectPtr<UObject>, TFieldPath<FProperty>>::TIterator MapIt(DebugObjectToPropertyMap); MapIt; ++MapIt)
3320   Если (UObject* SourceObj = MapIt.Key().Get())
3322     Вызывает PropertySourceMap.Add(*MapIt.Value(), SourceObj)
```

<a id="sym-1318427"></a>

## UBlueprintInstancedStructLibrary::MakeInstancedStruct

Source/Runtime/Engine/Private/BlueprintInstancedStructLibrary.cpp, строка 12 · function

```
FInstancedStruct UBlueprintInstancedStructLibrary::MakeInstancedStruct(const int32 & Value)
```

AST · строки 12–17

```
15 Вызывает checkNoEntry()
16 Возвращает {}
```

<a id="sym-1318428"></a>

## UBlueprintInstancedStructLibrary::SetInstancedStructValue

Source/Runtime/Engine/Private/BlueprintInstancedStructLibrary.cpp, строка 19 · function

```
void UBlueprintInstancedStructLibrary::SetInstancedStructValue(FInstancedStruct & InstancedStruct,const int32 & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает checkNoEntry()
```

<a id="sym-1318429"></a>

## UBlueprintInstancedStructLibrary::GetInstancedStructValue

Source/Runtime/Engine/Private/BlueprintInstancedStructLibrary.cpp, строка 25 · function

```
void UBlueprintInstancedStructLibrary::GetInstancedStructValue(EStructUtilsResult & ExecResult,const FInstancedStruct & InstancedStruct,int32 & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает checkNoEntry()
```

<a id="sym-1318430"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/BlueprintInstancedStructLibrary.cpp, строка 31 · function

```
DEFINE_FUNCTION(UBlueprintInstancedStructLibrary::execMakeInstancedStruct)
```

AST · строки 31–62

```
34 Записывает в Stack.MostRecentPropertyAddress значение nullptr
35 Записывает в Stack.MostRecentPropertyContainer значение nullptr
36 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
38 Объявляет — const FStructProperty* ValueProp = CastField<FStructProperty>(Stack.MostRecentProperty);
39 Объявляет — const void* ValuePtr = Stack.MostRecentPropertyAddress;
41 Операция — P_FINISH
43 Если (!ValueProp || !ValuePtr)
45   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("InstancedStruct_MakeInvalidValueWarning", "Failed to resolve the Value for Make Instanced Struct") );
50   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
52   Операция — P_NATIVE_BEGIN
53   Вызывает (*(FInstancedStruct*)RESULT_PARAM).Reset()
54   Операция — P_NATIVE_END
56 Иначе
58   Операция — P_NATIVE_BEGIN
59   Вызывает (*(FInstancedStruct*)RESULT_PARAM).InitializeAs(ValueProp->Struct, (const uint8*)ValuePtr)
60   Операция — P_NATIVE_END
```

<a id="sym-1318431"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/BlueprintInstancedStructLibrary.cpp, строка 64 · function

```
DEFINE_FUNCTION(UBlueprintInstancedStructLibrary::execSetInstancedStructValue)
```

AST · строки 64–97

```
66 Вызывает P_GET_STRUCT_REF(FInstancedStruct, InstancedStruct)
69 Записывает в Stack.MostRecentPropertyAddress значение nullptr
70 Записывает в Stack.MostRecentPropertyContainer значение nullptr
71 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
73 Объявляет — const FStructProperty* ValueProp = CastField<FStructProperty>(Stack.MostRecentProperty);
74 Объявляет — const void* ValuePtr = Stack.MostRecentPropertyAddress;
76 Операция — P_FINISH
78 Если (!ValueProp || !ValuePtr)
80   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("InstancedStruct_SetInvalidValueWarning", "Failed to resolve the Value for Set Instanced Struct Value") );
85   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
87   Операция — P_NATIVE_BEGIN
88   Вызывает InstancedStruct.Reset()
89   Операция — P_NATIVE_END
91 Иначе
93   Операция — P_NATIVE_BEGIN
94   Вызывает InstancedStruct.InitializeAs(ValueProp->Struct, (const uint8*)ValuePtr)
95   Операция — P_NATIVE_END
```

<a id="sym-1318432"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/BlueprintInstancedStructLibrary.cpp, строка 99 · function

```
DEFINE_FUNCTION(UBlueprintInstancedStructLibrary::execGetInstancedStructValue)
```

AST · строки 99–139

```
101 Вызывает P_GET_ENUM_REF(EStructUtilsResult, ExecResult)
102 Вызывает P_GET_STRUCT_REF(FInstancedStruct, InstancedStruct)
105 Записывает в Stack.MostRecentPropertyAddress значение nullptr
106 Записывает в Stack.MostRecentPropertyContainer значение nullptr
107 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
109 Объявляет — const FStructProperty* ValueProp = CastField<FStructProperty>(Stack.MostRecentProperty);
110 Объявляет — void* ValuePtr = Stack.MostRecentPropertyAddress;
112 Операция — P_FINISH
114 Записывает в ExecResult значение EStructUtilsResult::NotValid
116 Если (!ValueProp || !ValuePtr)
118   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("InstancedStruct_GetInvalidValueWarning", "Failed to resolve the Value for Get Instanced Struct Value") );
123   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
125 Иначе
127   Операция — P_NATIVE_BEGIN
128   Если (InstancedStruct.IsValid() && InstancedStruct.GetScriptStruct()->IsChildOf(ValueProp->Struct))
130     Вызывает ValueProp->Struct->CopyScriptStruct(ValuePtr, InstancedStruct.GetMemory())
131     Записывает в ExecResult значение EStructUtilsResult::Valid
133   Иначе
135     Записывает в ExecResult значение EStructUtilsResult::NotValid
137   Операция — P_NATIVE_END
```

<a id="sym-1318433"></a>

## UBlueprintMapLibrary::GenericMap_Add

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 9 · function

```
void UBlueprintMapLibrary::GenericMap_Add(const void * TargetMap,const FMapProperty * MapProperty,const void * KeyPtr,const void * ValuePtr)
```

AST · строки 9–23

```
11 Если (TargetMap)
13   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
14   Если (MapHelper.Num() < MaxSupportedMapSize)
16     Вызывает MapHelper.AddPair(KeyPtr, ValuePtr)
18   Иначе
18     Если (!MapHelper.FindValueFromHash(KeyPtr))
20       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted add to map '%s' beyond the maximum supported capacity!"), *MapProperty->GetName()), ELogVerbosity::Warning, UKismetArrayLibrary::ReachedMaximumContainerSizeWarning)
```

<a id="sym-1318434"></a>

## UBlueprintMapLibrary::GenericMap_Remove

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 25 · function

```
bool UBlueprintMapLibrary::GenericMap_Remove(const void * TargetMap,const FMapProperty * MapProperty,const void * KeyPtr)
```

AST · строки 25–33

```
27 Если (TargetMap)
29   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
30   Возвращает MapHelper.RemovePair(KeyPtr)
32 Возвращает false
```

<a id="sym-1318435"></a>

## UBlueprintMapLibrary::GenericMap_Find

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 35 · function

```
bool UBlueprintMapLibrary::GenericMap_Find(const void * TargetMap,const FMapProperty * MapProperty,const void * KeyPtr,void * OutValuePtr)
```

AST · строки 35–55

```
37 Если (TargetMap)
39   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
40   Объявляет — uint8* FoundValuePtr = MapHelper.FindValueFromHash(KeyPtr);
41   Если (OutValuePtr)
43     Если (FoundValuePtr)
45       Вызывает MapProperty->ValueProp->CopyCompleteValueFromScriptVM(OutValuePtr, FoundValuePtr)
47     Иначе
49       Вызывает UE::BlueprintPropertyHelpers::ResetToDefault(OutValuePtr, MapProperty->ValueProp)
52   Возвращает FoundValuePtr != nullptr
54 Возвращает false
```

<a id="sym-1318436"></a>

## UBlueprintMapLibrary::GenericMap_Keys

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 57 · function

```
void UBlueprintMapLibrary::GenericMap_Keys(const void * TargetMap,const FMapProperty * MapProperty,const void * TargetArray,const FArrayProperty * ArrayProperty)
```

AST · строки 57–72

```
59 Если (TargetMap && TargetArray && ensure(MapProperty->KeyProp->GetID() == ArrayProperty->Inner->GetID()) )
61   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
62   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, TargetArray);
63   Вызывает ArrayHelper.EmptyValues()
65   Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
66   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
68     Объявляет — const int32 LastIndex = ArrayHelper.AddValue();
69     Вызывает InnerProp->CopySingleValueToScriptVM(ArrayHelper.GetRawPtr(LastIndex), MapHelper.GetKeyPtr(It))
```

<a id="sym-1318437"></a>

## UBlueprintMapLibrary::GenericMap_Values

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 74 · function

```
void UBlueprintMapLibrary::GenericMap_Values(const void * TargetMap,const FMapProperty * MapProperty,const void * TargetArray,const FArrayProperty * ArrayProperty)
```

AST · строки 74–89

```
76 Если (TargetMap && TargetArray && ensure(MapProperty->ValueProp->GetID() == ArrayProperty->Inner->GetID()))
78   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
79   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, TargetArray);
80   Вызывает ArrayHelper.EmptyValues()
82   Объявляет — const FProperty* InnerProp = ArrayProperty->Inner;
83   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
85     Объявляет — const int32 LastIndex = ArrayHelper.AddValue();
86     Вызывает InnerProp->CopySingleValueToScriptVM(ArrayHelper.GetRawPtr(LastIndex), MapHelper.GetValuePtr(It))
```

<a id="sym-1318438"></a>

## UBlueprintMapLibrary::GenericMap_Length

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 91 · function

```
int32 UBlueprintMapLibrary::GenericMap_Length(const void * TargetMap,const FMapProperty * MapProperty)
```

AST · строки 91–99

```
93 Если (TargetMap)
95   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
96   Возвращает MapHelper.Num()
98 Возвращает 0
```

<a id="sym-1318439"></a>

## UBlueprintMapLibrary::GenericMap_IsEmpty

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 101 · function

```
bool UBlueprintMapLibrary::GenericMap_IsEmpty(const void * TargetMap,const FMapProperty * MapProperty)
```

AST · строки 101–109

```
103 Если (TargetMap)
105   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
106   Возвращает MapHelper.Num() == 0
108 Возвращает true
```

<a id="sym-1318440"></a>

## UBlueprintMapLibrary::GenericMap_IsNotEmpty

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 111 · function

```
bool UBlueprintMapLibrary::GenericMap_IsNotEmpty(const void * TargetMap,const FMapProperty * MapProperty)
```

AST · строки 111–119

```
113 Если (TargetMap)
115   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
116   Возвращает MapHelper.Num() > 0
118 Возвращает false
```

<a id="sym-1318441"></a>

## UBlueprintMapLibrary::GenericMap_Clear

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 121 · function

```
void UBlueprintMapLibrary::GenericMap_Clear(const void * TargetMap,const FMapProperty * MapProperty)
```

AST · строки 121–128

```
123 Если (TargetMap)
125   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
126   Вызывает MapHelper.EmptyValues()
```

<a id="sym-1318442"></a>

## UBlueprintMapLibrary::GenericMap_SetMapPropertyByName

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 130 · function

```
void UBlueprintMapLibrary::GenericMap_SetMapPropertyByName(UObject * OwnerObject,FName MapPropertyName,const void * SrcMapAddr)
```

AST · строки 130–140

```
132 Если (OwnerObject)
134   Если (FMapProperty* MapProp = FindFProperty<FMapProperty>(OwnerObject->GetClass(), MapPropertyName))
136     Объявляет — void* Dest = MapProp->ContainerPtrToValuePtr<void>(OwnerObject);
137     Вызывает MapProp->CopyValuesInternal(Dest, SrcMapAddr, 1)
```

<a id="sym-1318443"></a>

## UBlueprintMapLibrary::GenericMap_GetKeyValueByIndex

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 142 · function

```
void UBlueprintMapLibrary::GenericMap_GetKeyValueByIndex(const void * TargetMap,const FMapProperty * MapProperty,int32 Index,void * KeyPtr,void * ValuePtr)
```

AST · строки 142–167

```
144 Если (TargetMap)
146   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
147   Объявляет — const FProperty* KeyProp = MapProperty->KeyProp;
148   Объявляет — const FProperty* ValueProp = MapProperty->ValueProp;
149   Объявляет — const TScriptContainerIterator<FScriptMapHelper> Iterator = MapHelper.CreateIterator(Index);
151   Если (Iterator)
153     Вызывает KeyProp->CopySingleValueToScriptVM(KeyPtr, MapHelper.GetKeyPtr(Iterator))
154     Вызывает ValueProp->CopySingleValueToScriptVM(ValuePtr, MapHelper.GetValuePtr(Iterator))
156   Иначе
158     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to access index %d from map '%s' of length %d in '%s'!"), Index, *MapProperty->GetName(), MapHelper.Num(), *MapProperty->GetOwnerVariant().GetPathName()), ELogVerbosity::Warning, FName("GetOutOfBoundsWarning"))
```

<a id="sym-1318444"></a>

## UBlueprintMapLibrary::GenericMap_GetLastIndex

Source/Runtime/Engine/Private/BlueprintMapLibrary.cpp, строка 169 · function

```
int32 UBlueprintMapLibrary::GenericMap_GetLastIndex(const void * TargetMap,const FMapProperty * MapProperty)
```

AST · строки 169–178

```
171 Если (TargetMap)
173   Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetMap);
174   Возвращает MapHelper.Num() - 1
177 Возвращает 0
```

<a id="sym-1318445"></a>

## UBlueprintSetLibrary::GenericSet_Add

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 8 · function

```
void UBlueprintSetLibrary::GenericSet_Add(const void * TargetSet,const FSetProperty * SetProperty,const void * ItemPtr)
```

AST · строки 8–22

```
10 Если (TargetSet)
12   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
13   Если (SetHelper.Num() < MaxSupportedSetSize)
15     Вызывает SetHelper.AddElement(ItemPtr)
17   Иначе
17     Если (SetHelper.FindElementIndexFromHash(ItemPtr) == INDEX_NONE)
19       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted add to set '%s' beyond the maximum supported capacity!"), *SetProperty->GetName()), ELogVerbosity::Warning, UKismetArrayLibrary::ReachedMaximumContainerSizeWarning)
```

<a id="sym-1318446"></a>

## UBlueprintSetLibrary::GenericSet_AddItems

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 24 · function

```
void UBlueprintSetLibrary::GenericSet_AddItems(const void * TargetSet,const FSetProperty * SetProperty,const void * TargetArray,const FArrayProperty * ArrayProperty)
```

AST · строки 24–36

```
26 Если (TargetSet && TargetArray)
28   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, TargetArray);
30   Объявляет — const int32 Size = ArrayHelper.Num();
31   Цикл — for (int32 I = 0; I < Size; ++I)
33     Вызывает GenericSet_Add(TargetSet, SetProperty, ArrayHelper.GetRawPtr(I))
```

<a id="sym-1318447"></a>

## UBlueprintSetLibrary::GenericSet_Remove

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 38 · function

```
bool UBlueprintSetLibrary::GenericSet_Remove(const void * TargetSet,const FSetProperty * SetProperty,const void * ItemPtr)
```

AST · строки 38–46

```
40 Если (TargetSet)
42   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
43   Возвращает SetHelper.RemoveElement(ItemPtr)
45 Возвращает false
```

<a id="sym-1318448"></a>

## UBlueprintSetLibrary::GenericSet_RemoveItems

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 48 · function

```
void UBlueprintSetLibrary::GenericSet_RemoveItems(const void * TargetSet,const FSetProperty * SetProperty,const void * TargetArray,const FArrayProperty * ArrayProperty)
```

AST · строки 48–60

```
50 Если (TargetSet && TargetArray)
52   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, TargetArray);
54   Объявляет — const int32 Size = ArrayHelper.Num();
55   Цикл — for (int32 I = 0; I < Size; ++I)
57     Вызывает GenericSet_Remove(TargetSet, SetProperty, ArrayHelper.GetRawPtr(I))
```

<a id="sym-1318449"></a>

## UBlueprintSetLibrary::GenericSet_ToArray

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 62 · function

```
void UBlueprintSetLibrary::GenericSet_ToArray(const void * TargetSet,const FSetProperty * SetProperty,void * TargetArray,const FArrayProperty * ArrayProperty)
```

AST · строки 62–72

```
64 Если (TargetSet && TargetArray)
66   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
67   Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
69     Вызывает UKismetArrayLibrary::GenericArray_Add(TargetArray, ArrayProperty, SetHelper.GetElementPtr(It))
```

<a id="sym-1318450"></a>

## UBlueprintSetLibrary::GenericSet_Clear

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 74 · function

```
void UBlueprintSetLibrary::GenericSet_Clear(const void * TargetSet,const FSetProperty * SetProperty)
```

AST · строки 74–81

```
76 Если (TargetSet)
78   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
79   Вызывает SetHelper.EmptyElements()
```

<a id="sym-1318451"></a>

## UBlueprintSetLibrary::GenericSet_Length

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 83 · function

```
int32 UBlueprintSetLibrary::GenericSet_Length(const void * TargetSet,const FSetProperty * SetProperty)
```

AST · строки 83–92

```
85 Если (TargetSet)
87   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
88   Возвращает SetHelper.Num()
91 Возвращает 0
```

<a id="sym-1318452"></a>

## UBlueprintSetLibrary::GenericSet_Contains

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 94 · function

```
bool UBlueprintSetLibrary::GenericSet_Contains(const void * TargetSet,const FSetProperty * SetProperty,const void * ItemToFind)
```

AST · строки 94–105

```
96 Если (TargetSet)
98   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
99   Объявляет — FProperty* ElementProp = SetProperty->ElementProp;
101   Возвращает SetHelper.FindElementIndexFromHash(ItemToFind) != INDEX_NONE
104 Возвращает false
```

<a id="sym-1318453"></a>

## UBlueprintSetLibrary::GenericSet_IsEmpty

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 107 · function

```
bool UBlueprintSetLibrary::GenericSet_IsEmpty(const void * TargetSet,const FSetProperty * SetProperty)
```

AST · строки 107–117

```
109 Если (TargetSet)
111   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
113   Возвращает SetHelper.Num() == 0
116 Возвращает true
```

<a id="sym-1318454"></a>

## UBlueprintSetLibrary::GenericSet_IsNotEmpty

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 119 · function

```
bool UBlueprintSetLibrary::GenericSet_IsNotEmpty(const void * TargetSet,const FSetProperty * SetProperty)
```

AST · строки 119–128

```
121 Если (TargetSet)
123   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
125   Возвращает SetHelper.Num() > 0
127 Возвращает false
```

<a id="sym-1318455"></a>

## UBlueprintSetLibrary::GenericSet_Intersect

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 130 · function

```
void UBlueprintSetLibrary::GenericSet_Intersect(const void * SetA,const FSetProperty * SetPropertyA,const void * SetB,const FSetProperty * SetPropertyB,const void * SetResult,const FSetProperty * SetPropertyResult)
```

AST · строки 130–148

```
132 Если (SetA && SetB && SetResult)
134   Объявляет — FScriptSetHelper SetHelperA(SetPropertyA, SetA);
135   Объявляет — FScriptSetHelper SetHelperB(SetPropertyB, SetB);
136   Объявляет — FScriptSetHelper SetHelperResult(SetPropertyResult, SetResult);
138   Вызывает SetHelperResult.EmptyElements()
139   Цикл — for (FScriptSetHelper::FIterator It(SetHelperA); It; ++It)
141     Объявляет — const void* EntryInA = SetHelperA.GetElementPtr(It);
142     Если (SetHelperB.FindElementIndexFromHash(EntryInA) != INDEX_NONE)
144       Вызывает SetHelperResult.AddElement(EntryInA)
```

<a id="sym-1318456"></a>

## UBlueprintSetLibrary::GenericSet_Union

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 150 · function

```
void UBlueprintSetLibrary::GenericSet_Union(const void * SetA,const FSetProperty * SetPropertyA,const void * SetB,const FSetProperty * SetPropertyB,const void * SetResult,const FSetProperty * SetPropertyResult)
```

AST · строки 150–170

```
152 Если (SetA && SetB && SetResult)
154   Объявляет — FScriptSetHelper SetHelperA(SetPropertyA, SetA);
155   Объявляет — FScriptSetHelper SetHelperB(SetPropertyB, SetB);
156   Объявляет — FScriptSetHelper SetHelperResult(SetPropertyResult, SetResult);
158   Вызывает SetHelperResult.EmptyElements()
160   Цикл — for (FScriptSetHelper::FIterator It(SetHelperA); It; ++It)
162     Вызывает SetHelperResult.AddElement(SetHelperA.GetElementPtr(It))
165   Цикл — for (FScriptSetHelper::FIterator It(SetHelperB); It; ++It)
167     Вызывает SetHelperResult.AddElement(SetHelperB.GetElementPtr(It))
```

<a id="sym-1318457"></a>

## UBlueprintSetLibrary::GenericSet_Difference

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 172 · function

```
void UBlueprintSetLibrary::GenericSet_Difference(const void * SetA,const FSetProperty * SetPropertyA,const void * SetB,const FSetProperty * SetPropertyB,const void * SetResult,const FSetProperty * SetPropertyResult)
```

AST · строки 172–191

```
174 Если (SetA && SetB && SetResult)
176   Объявляет — FScriptSetHelper SetHelperA(SetPropertyA, SetA);
177   Объявляет — FScriptSetHelper SetHelperB(SetPropertyB, SetB);
178   Объявляет — FScriptSetHelper SetHelperResult(SetPropertyResult, SetResult);
180   Вызывает SetHelperResult.EmptyElements()
182   Цикл — for (FScriptSetHelper::FIterator It(SetHelperA); It; ++It)
184     Объявляет — const void* EntryInA = SetHelperA.GetElementPtr(It);
185     Если (SetHelperB.FindElementIndexFromHash(EntryInA) == INDEX_NONE)
187       Вызывает SetHelperResult.AddElement(EntryInA)
```

<a id="sym-1318458"></a>

## UBlueprintSetLibrary::GenericSet_SetSetPropertyByName

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 193 · function

```
void UBlueprintSetLibrary::GenericSet_SetSetPropertyByName(UObject * OwnerObject,FName SetPropertyName,const void * SrcSetAddr)
```

AST · строки 193–203

```
195 Если (OwnerObject)
197   Если (FSetProperty* SetProp = FindFProperty<FSetProperty>(OwnerObject->GetClass(), SetPropertyName))
199     Объявляет — void* Dest = SetProp->ContainerPtrToValuePtr<void>(OwnerObject);
200     Вызывает SetProp->CopyValuesInternal(Dest, SrcSetAddr, 1)
```

<a id="sym-1318459"></a>

## UBlueprintSetLibrary::GenericSet_GetItemByIndex

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 205 · function

```
void UBlueprintSetLibrary::GenericSet_GetItemByIndex(void * TargetSet,const FSetProperty * SetProperty,int32 Index,void * Item)
```

AST · строки 205–228

```
207 Если (TargetSet)
209   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
210   Объявляет — const FProperty* ElementProp = SetProperty->ElementProp;
211   Объявляет — const TScriptContainerIterator<FScriptSetHelper> Iterator = SetHelper.CreateIterator(Index);
213   Если (Iterator)
215     Вызывает ElementProp->CopySingleValueToScriptVM(Item, SetHelper.GetElementPtr(Iterator))
217   Иначе
219     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to access invalid index %d from set '%s' of length %d in '%s'!"), Index, *SetProperty->GetName(), SetHelper.Num(), *SetProperty->GetOwnerVariant().GetPathName()), ELogVerbosity::Warning, FName("GetOutOfBoundsWarning"))
```

<a id="sym-1318460"></a>

## UBlueprintSetLibrary::GenericSet_GetLastIndex

Source/Runtime/Engine/Private/BlueprintSetLibrary.cpp, строка 230 · function

```
int32 UBlueprintSetLibrary::GenericSet_GetLastIndex(const void * TargetSet,const FSetProperty * SetProperty)
```

AST · строки 230–239

```
232 Если (TargetSet)
234   Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetSet);
235   Возвращает SetHelper.Num() - 1
238 Возвращает 0
```

<a id="sym-1318461"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintSpingMathLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318462"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 9 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampVector(FVector & InOutX,FVector & InOutV,const FVector & TargetX,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalSpringDamper с аргументами InOutX, InOutV, TargetX, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает SpringMath::CriticalSpringDamper(InOutX, InOutV, TargetX, SmoothingTime, DeltaTime)
```

<a id="sym-1318463"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 14 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampVector2D(FVector2D & InOutX,FVector2D & InOutV,const FVector2D & TargetX,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalSpringDamper с аргументами InOutX, InOutV, TargetX, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает SpringMath::CriticalSpringDamper(InOutX, InOutV, TargetX, SmoothingTime, DeltaTime)
```

<a id="sym-1318464"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 19 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampFloat(float & InOutX,float & InOutV,const float & TargetX,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalSpringDamper с аргументами InOutX, InOutV, TargetX, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает SpringMath::CriticalSpringDamper(InOutX, InOutV, TargetX, SmoothingTime, DeltaTime)
```

<a id="sym-1318465"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 24 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampAngle(float & InOutAngle,float & InOutAngularVelocity,const float & TargetAngle,float DeltaTime,float SmoothingTime)
```

AST · строки 24–31

```
26 Объявляет — float InOutAngleRadians = FMath::DegreesToRadians(InOutAngle);
27 Объявляет — float InOutAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocity);
28 Вызывает SpringMath::CriticalSpringDamperAngle(InOutAngleRadians, InOutAngularVelocityRadians, FMath::DegreesToRadians(TargetAngle), SmoothingTime, DeltaTime)
29 Записывает в InOutAngle значение FMath::RadiansToDegrees(InOutAngleRadians)
30 Записывает в InOutAngularVelocity значение FMath::RadiansToDegrees(InOutAngularVelocityRadians)
```

<a id="sym-1318466"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 33 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampQuat(FQuat & InOutRotation,FVector & InOutAngularVelocity,const FQuat & TargetRotation,float DeltaTime,float SmoothingTime)
```

AST · строки 33–38

```
35 Объявляет — FVector InOutAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocity);
36 Вызывает SpringMath::CriticalSpringDamperQuat(InOutRotation, InOutAngularVelocityRadians, TargetRotation, SmoothingTime, DeltaTime)
37 Записывает в InOutAngularVelocity значение FMath::RadiansToDegrees(InOutAngularVelocityRadians)
```

<a id="sym-1318467"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 40 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampRotator(FRotator & InOutRotation,FVector & InOutAngularVelocity,const FRotator & TargetRotation,float DeltaTime,float SmoothingTime)
```

AST · строки 40–47

```
42 Объявляет — FQuat InOutRotationQuat = InOutRotation.Quaternion();
43 Объявляет — FVector InOutAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocity);
44 Вызывает SpringMath::CriticalSpringDamperQuat(InOutRotationQuat, InOutAngularVelocityRadians, TargetRotation.Quaternion(), SmoothingTime, DeltaTime)
45 Записывает в InOutRotation значение InOutRotationQuat.Rotator()
46 Записывает в InOutAngularVelocity значение FMath::RadiansToDegrees(InOutAngularVelocityRadians)
```

<a id="sym-1318468"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 49 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampScale(FVector & InOutScale,FVector & InOutScalarVelocity,const FVector & TargetScale,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalSpringDamperScale с аргументами InOutScale, InOutScalarVelocity, TargetScale, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает SpringMath::CriticalSpringDamperScale(InOutScale, InOutScalarVelocity, TargetScale, SmoothingTime, DeltaTime)
```

<a id="sym-1318469"></a>

## UBlueprintSpringMathLibrary::CriticalSpringDampTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 54 · function

```
void UBlueprintSpringMathLibrary::CriticalSpringDampTransform(FTransform & InOutTransform,FSpringTransformVelocity & InOutVelocity,const FTransform & TargetTransform,float DeltaTime,float SmoothingTime)
```

AST · строки 54–65

```
56 Объявляет — FVector InOutLocation = InOutTransform.GetLocation();
57 Объявляет — FQuat InOutRotation = InOutTransform.GetRotation();
58 Объявляет — FVector InOutScale = InOutTransform.GetScale3D();
60 Вызывает CriticalSpringDampVector(InOutLocation, InOutVelocity.LinearVelocity, TargetTransform.GetLocation(), DeltaTime, SmoothingTime)
61 Вызывает CriticalSpringDampQuat(InOutRotation, InOutVelocity.AngularVelocity, TargetTransform.GetRotation(), DeltaTime, SmoothingTime)
62 Вызывает CriticalSpringDampScale(InOutScale, InOutVelocity.ScalarVelocity, TargetTransform.GetScale3D(), DeltaTime, SmoothingTime)
64 Записывает в InOutTransform значение FTransform(InOutRotation, InOutLocation, InOutScale)
```

<a id="sym-1318470"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 67 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector(FVector & InOutX,FVector & InOutV,FVector & InOutXi,FVector & InOutVi,const FVector & TargetX,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalDoubleSpringDamper с аргументами InOutX, InOutV, InOutXi, InOutVi, TargetX, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает SpringMath::CriticalDoubleSpringDamper(InOutX, InOutV, InOutXi, InOutVi, TargetX, SmoothingTime, DeltaTime)
```

<a id="sym-1318471"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 72 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampVector2D(FVector2D & InOutX,FVector2D & InOutV,FVector2D & InOutXi,FVector2D & InOutVi,const FVector2D & TargetX,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalDoubleSpringDamper с аргументами InOutX, InOutV, InOutXi, InOutVi, TargetX, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает SpringMath::CriticalDoubleSpringDamper(InOutX, InOutV, InOutXi, InOutVi, TargetX, SmoothingTime, DeltaTime)
```

<a id="sym-1318472"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 77 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampFloat(float & InOutX,float & InOutV,float & InOutXi,float & InOutVi,const float & TargetX,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalDoubleSpringDamper с аргументами InOutX, InOutV, InOutXi, InOutVi, TargetX, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает SpringMath::CriticalDoubleSpringDamper(InOutX, InOutV, InOutXi, InOutVi, TargetX, SmoothingTime, DeltaTime)
```

<a id="sym-1318473"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 82 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampAngle(float & InOutAngle,float & InOutAngularVelocity,float & InOutIntermediateAngle,float & InOutIntermediateAngularVelocity,const float & TargetAngle,float DeltaTime,float SmoothingTime)
```

AST · строки 82–93

```
84 Объявляет — float InOutAngleRadians = FMath::DegreesToRadians(InOutAngle);
85 Объявляет — float InOutAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocity);
86 Объявляет — float InOutIntermediateAngleRadians = FMath::DegreesToRadians(InOutIntermediateAngle);
87 Объявляет — float InOutIntermediateAngularVelocityRadians = FMath::DegreesToRadians(InOutIntermediateAngularVelocity);
88 Вызывает SpringMath::CriticalDoubleSpringDamperAngle(InOutAngleRadians, InOutAngularVelocityRadians, InOutIntermediateAngleRadians, InOutIntermediateAngularVelocityRadians, FMath::DegreesToRadians(TargetAngle), SmoothingTime, DeltaTime)
89 Записывает в InOutAngle значение FMath::RadiansToDegrees(InOutAngleRadians)
90 Записывает в InOutAngularVelocity значение FMath::RadiansToDegrees(InOutAngularVelocityRadians)
91 Записывает в InOutIntermediateAngle значение FMath::RadiansToDegrees(InOutIntermediateAngleRadians)
92 Записывает в InOutIntermediateAngularVelocity значение FMath::RadiansToDegrees(InOutIntermediateAngularVelocityRadians)
```

<a id="sym-1318474"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 95 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampQuat(FQuat & InOutRotation,FVector & InOutAngularVelocity,FQuat & InOutIntermediateRotation,FVector & InOutIntermediateAngularVelocity,const FQuat & TargetRotation,float DeltaTime,float SmoothingTime)
```

AST · строки 95–103

```
98 Объявляет — FVector InOutAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocity);
99 Объявляет — FVector InOutIntermediateAngularVelocityRadians = FMath::DegreesToRadians(InOutIntermediateAngularVelocity);
100 Вызывает SpringMath::CriticalDoubleSpringDamperQuat(InOutRotation, InOutAngularVelocityRadians, InOutIntermediateRotation, InOutIntermediateAngularVelocityRadians, TargetRotation, SmoothingTime, DeltaTime)
101 Записывает в InOutAngularVelocity значение FMath::RadiansToDegrees(InOutAngularVelocityRadians)
102 Записывает в InOutIntermediateAngularVelocity значение FMath::RadiansToDegrees(InOutIntermediateAngularVelocityRadians)
```

<a id="sym-1318475"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 105 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampRotator(FRotator & InOutRotation,FVector & InOutAngularVelocity,FRotator & InOutIntermediateRotation,FVector & InOutIntermediateAngularVelocity,const FRotator & TargetRotation,float DeltaTime,float SmoothingTime)
```

AST · строки 105–117

```
108 Объявляет — FQuat InOutRotationQuat = InOutRotation.Quaternion();
109 Объявляет — FVector InOutAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocity);
110 Объявляет — FQuat InOutIntermediateRotationQuat = InOutIntermediateRotation.Quaternion();
111 Объявляет — FVector InOutIntermediateAngularVelocityRadians = FMath::DegreesToRadians(InOutIntermediateAngularVelocity);
112 Вызывает SpringMath::CriticalDoubleSpringDamperQuat(InOutRotationQuat, InOutAngularVelocityRadians, InOutIntermediateRotationQuat, InOutIntermediateAngularVelocityRadians, TargetRotation.Quaternion(), SmoothingTime, DeltaTime)
113 Записывает в InOutRotation значение InOutRotationQuat.Rotator()
114 Записывает в InOutAngularVelocity значение FMath::RadiansToDegrees(InOutAngularVelocityRadians)
115 Записывает в InOutIntermediateRotation значение InOutIntermediateRotationQuat.Rotator()
116 Записывает в InOutIntermediateAngularVelocity значение FMath::RadiansToDegrees(InOutIntermediateAngularVelocityRadians)
```

<a id="sym-1318476"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 119 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampScale(FVector & InOutScale,FVector & InOutScalarVelocity,FVector & InOutIntermediateScale,FVector & InOutIntermediateScalarVelocity,const FVector & TargetScale,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::CriticalDoubleSpringDamperScale с аргументами InOutScale, InOutScalarVelocity, InOutIntermediateScale, InOutIntermediateScalarVelocity, TargetScale, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает SpringMath::CriticalDoubleSpringDamperScale(InOutScale, InOutScalarVelocity, InOutIntermediateScale, InOutIntermediateScalarVelocity, TargetScale, SmoothingTime, DeltaTime)
```

<a id="sym-1318477"></a>

## UBlueprintSpringMathLibrary::CriticalDoubleSpringDampTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 124 · function

```
void UBlueprintSpringMathLibrary::CriticalDoubleSpringDampTransform(FTransform & InOutTransform,FSpringTransformVelocity & InOutVelocity,FTransform & InOutIntermediateTransform,FSpringTransformVelocity & InOutIntermediateTransformVelocity,const FTransform & TargetTransform,float DeltaTime,float SmoothingTime)
```

AST · строки 124–139

```
126 Объявляет — FVector InOutLocation = InOutTransform.GetLocation();
127 Объявляет — FQuat InOutRotation = InOutTransform.GetRotation();
128 Объявляет — FVector InOutScale = InOutTransform.GetScale3D();
129 Объявляет — FVector InOutIntermediateLocation = InOutIntermediateTransform.GetLocation();
130 Объявляет — FQuat InOutIntermediateRotation = InOutIntermediateTransform.GetRotation();
131 Объявляет — FVector InOutIntermediateScale = InOutIntermediateTransform.GetScale3D();
133 Вызывает CriticalDoubleSpringDampVector(InOutLocation, InOutVelocity.LinearVelocity, InOutIntermediateLocation, InOutIntermediateTransformVelocity.LinearVelocity, TargetTransform.GetLocation(), DeltaTime, SmoothingTime)
134 Вызывает CriticalDoubleSpringDampQuat(InOutRotation, InOutVelocity.AngularVelocity, InOutIntermediateRotation, InOutIntermediateTransformVelocity.AngularVelocity, TargetTransform.GetRotation(), DeltaTime, SmoothingTime)
135 Вызывает CriticalDoubleSpringDampScale(InOutScale, InOutVelocity.ScalarVelocity, InOutIntermediateScale, InOutIntermediateTransformVelocity.ScalarVelocity, TargetTransform.GetScale3D(), DeltaTime, SmoothingTime)
137 Записывает в InOutTransform значение FTransform(InOutRotation, InOutLocation, InOutScale)
138 Записывает в InOutIntermediateTransform значение FTransform(InOutIntermediateRotation, InOutIntermediateLocation, InOutIntermediateScale)
```

<a id="sym-1318478"></a>

## UBlueprintSpringMathLibrary::VelocitySpringDampFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 141 · function

```
void UBlueprintSpringMathLibrary::VelocitySpringDampFloat(float & InOutX,float & InOutV,float & InOutVi,float TargetX,float MaxSpeed,float DeltaTime,float SmoothingTime)
```

AST · строки 141–151

```
144 Если (MaxSpeed < 0.0f)
146   Вызывает UE_LOGF(LogBlueprintSpingMathLibrary, Warning, "UBlueprintSpringMathLibrary::VelocitySpringDampFloat TargetSpeed cannot be negative")
147   Завершает вызов без значения
150 Вызывает SpringMath::VelocitySpringDamperF(InOutX, InOutV, InOutVi, TargetX, MaxSpeed, SmoothingTime, DeltaTime)
```

<a id="sym-1318479"></a>

## UBlueprintSpringMathLibrary::VelocitySpringDampVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 153 · function

```
void UBlueprintSpringMathLibrary::VelocitySpringDampVector(FVector & InOutX,FVector & InOutV,FVector & InOutVi,const FVector & TargetX,float MaxSpeed,float DeltaTime,float SmoothingTime)
```

AST · строки 153–163

```
156 Если (MaxSpeed < 0.0f)
158   Вызывает UE_LOGF(LogBlueprintSpingMathLibrary, Warning, "UBlueprintSpringMathLibrary::VelocitySpringDampVector TargetSpeed cannot be negative")
159   Завершает вызов без значения
162 Вызывает SpringMath::VelocitySpringDamper(InOutX, InOutV, InOutVi, TargetX, MaxSpeed, SmoothingTime, DeltaTime)
```

<a id="sym-1318480"></a>

## UBlueprintSpringMathLibrary::VelocitySpringDampVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 165 · function

```
void UBlueprintSpringMathLibrary::VelocitySpringDampVector2D(FVector2D & InOutX,FVector2D & InOutV,FVector2D & InOutVi,const FVector2D & TargetX,float MaxSpeed,float DeltaTime,float SmoothingTime)
```

AST · строки 165–175

```
168 Если (MaxSpeed < 0.0f)
170   Вызывает UE_LOGF(LogBlueprintSpingMathLibrary, Warning, "UBlueprintSpringMathLibrary::VelocitySpringDampVector2D TargetSpeed cannot be negative")
171   Завершает вызов без значения
174 Вызывает SpringMath::VelocitySpringDamper(InOutX, InOutV, InOutVi, TargetX, MaxSpeed, SmoothingTime, DeltaTime)
```

<a id="sym-1318481"></a>

## UBlueprintSpringMathLibrary::DampFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 177 · function

```
float UBlueprintSpringMathLibrary::DampFloat(float Value,float Target,float DeltaTime,float SmoothingTime)
```

AST · строки 177–182

```
179 Объявляет — float DampedValue = Value;
180 Вызывает FMath::ExponentialSmoothingApprox(DampedValue, Target, DeltaTime, SmoothingTime)
181 Возвращает DampedValue
```

<a id="sym-1318482"></a>

## UBlueprintSpringMathLibrary::DampAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 184 · function

```
float UBlueprintSpringMathLibrary::DampAngle(float Angle,float TargetAngle,float DeltaTime,float SmoothingTime)
```

AST · строки 184–189

```
186 Объявляет — float DampedAngle = FMath::DegreesToRadians(Angle);
187 Вызывает SpringMath::ExponentialSmoothingApproxAngle(DampedAngle, FMath::DegreesToRadians(TargetAngle), DeltaTime, SmoothingTime)
188 Возвращает FMath::RadiansToDegrees(DampedAngle)
```

<a id="sym-1318483"></a>

## UBlueprintSpringMathLibrary::DampVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 191 · function

```
FVector UBlueprintSpringMathLibrary::DampVector(const FVector & Value,const FVector & Target,float DeltaTime,float SmoothingTime)
```

AST · строки 191–196

```
193 Объявляет — FVector DampedValue = Value;
194 Вызывает FMath::ExponentialSmoothingApprox(DampedValue, Target, DeltaTime, SmoothingTime)
195 Возвращает DampedValue
```

<a id="sym-1318484"></a>

## UBlueprintSpringMathLibrary::DampVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 198 · function

```
FVector2D UBlueprintSpringMathLibrary::DampVector2D(const FVector2D & Value,const FVector2D & Target,float DeltaTime,float SmoothingTime)
```

AST · строки 198–203

```
200 Объявляет — FVector2D DampedValue = Value;
201 Вызывает FMath::ExponentialSmoothingApprox(DampedValue, Target, DeltaTime, SmoothingTime)
202 Возвращает DampedValue
```

<a id="sym-1318485"></a>

## UBlueprintSpringMathLibrary::DampQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 205 · function

```
FQuat UBlueprintSpringMathLibrary::DampQuat(const FQuat & Rotation,const FQuat & TargetRotation,float DeltaTime,float SmoothingTime)
```

AST · строки 205–210

```
207 Объявляет — FQuat DampedRotation = Rotation;
208 Вызывает SpringMath::ExponentialSmoothingApproxQuat(DampedRotation, TargetRotation, DeltaTime, SmoothingTime)
209 Возвращает DampedRotation
```

<a id="sym-1318486"></a>

## UBlueprintSpringMathLibrary::DampRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 212 · function

```
FRotator UBlueprintSpringMathLibrary::DampRotator(const FRotator & Rotation,const FRotator & TargetRotation,float DeltaTime,float SmoothingTime)
```

AST · строки 212–217

```
214 Объявляет — FQuat DampedRotation = Rotation.Quaternion();
215 Вызывает SpringMath::ExponentialSmoothingApproxQuat(DampedRotation, TargetRotation.Quaternion(), DeltaTime, SmoothingTime)
216 Возвращает DampedRotation.Rotator()
```

<a id="sym-1318487"></a>

## UBlueprintSpringMathLibrary::DampScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 219 · function

```
FVector UBlueprintSpringMathLibrary::DampScale(const FVector & Scale,const FVector & TargetScale,float DeltaTime,float SmoothingTime)
```

AST · строки 219–224

```
221 Объявляет — FVector DampedScale = Scale;
222 Вызывает SpringMath::ExponentialSmoothingApproxScale(DampedScale, TargetScale, DeltaTime, SmoothingTime)
223 Возвращает DampedScale
```

<a id="sym-1318488"></a>

## UBlueprintSpringMathLibrary::DampTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 226 · function

```
FTransform UBlueprintSpringMathLibrary::DampTransform(const FTransform & Transform,const FTransform & TargetTransform,float DeltaTime,float SmoothingTime)
```

AST · строки 226–232

```
228 Возвращает FTransform( DampQuat(Transform.GetRotation(), TargetTransform.GetRotation(), DeltaTime, SmoothingTime), DampVector(Transform.GetLocation(), TargetTransform.GetLocation(), DeltaTime, SmoothingTime), DampScale(Transform.GetScale3D(), TargetTransform.GetScale3D(), DeltaTime, SmoothingTime))
```

<a id="sym-1318489"></a>

## UBlueprintSpringMathLibrary::SpringCharacterUpdate

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 234 · function

```
void UBlueprintSpringMathLibrary::SpringCharacterUpdate(FVector & InOutPosition,FVector & InOutVelocity,FVector & InOutAcceleration,const FVector & TargetVelocity,float DeltaTime,float SmoothingTime)
```

Передаёт управление SpringMath::SpringCharacterUpdate с аргументами InOutPosition, InOutVelocity, InOutAcceleration, TargetVelocity, SmoothingTime, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 234–238

```
237 Вызывает SpringMath::SpringCharacterUpdate(InOutPosition, InOutVelocity, InOutAcceleration, TargetVelocity, SmoothingTime, DeltaTime)
```

<a id="sym-1318490"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStoppingDistance

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 240 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterStoppingDistance(const float InitialVelocity,const float InitialAcceleration,const float SmoothingTime)
```

Возвращает результат SpringMath::SpringCharacterStoppingDistance с аргументами InitialVelocity, InitialAcceleration, SmoothingTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает SpringMath::SpringCharacterStoppingDistance(InitialVelocity, InitialAcceleration, SmoothingTime)
```

<a id="sym-1318491"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStoppingTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 245 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterStoppingTime(const float InitialVelocity,const float SmoothingTime,const float VelocityThreshold)
```

Возвращает результат SpringMath::SpringCharacterStoppingTime с аргументами InitialVelocity, SmoothingTime, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает SpringMath::SpringCharacterStoppingTime(InitialVelocity, SmoothingTime, VelocityThreshold)
```

<a id="sym-1318492"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingDistance

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 250 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingDistance(const float InitialVelocity,const float StoppingDistance)
```

Возвращает результат SpringMath::SpringCharacterSmoothingTimeFromStoppingDistance с аргументами InitialVelocity, StoppingDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает SpringMath::SpringCharacterSmoothingTimeFromStoppingDistance(InitialVelocity, StoppingDistance)
```

<a id="sym-1318493"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 255 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStoppingTime(const float InitialVelocity,const float StoppingTime,const float VelocityThreshold)
```

Возвращает результат SpringMath::SpringCharacterSmoothingTimeFromStoppingTime с аргументами InitialVelocity, StoppingTime, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает SpringMath::SpringCharacterSmoothingTimeFromStoppingTime(InitialVelocity, StoppingTime, VelocityThreshold)
```

<a id="sym-1318494"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStartingDistance

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 260 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterStartingDistance(const float TargetVelocity,const float SmoothingTime,const float VelocityThreshold)
```

Возвращает результат SpringMath::SpringCharacterStartingDistance с аргументами TargetVelocity, SmoothingTime, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает SpringMath::SpringCharacterStartingDistance(TargetVelocity, SmoothingTime, VelocityThreshold)
```

<a id="sym-1318495"></a>

## UBlueprintSpringMathLibrary::SpringCharacterStartingTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 265 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterStartingTime(const float TargetVelocity,const float SmoothingTime,const float VelocityThreshold)
```

Возвращает результат SpringMath::SpringCharacterStartingTime с аргументами TargetVelocity, SmoothingTime, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает SpringMath::SpringCharacterStartingTime(TargetVelocity, SmoothingTime, VelocityThreshold)
```

<a id="sym-1318496"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingDistance

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 270 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingDistance(const float TargetVelocity,const float StartingDistance,const float VelocityThreshold)
```

Возвращает результат SpringMath::SpringCharacterSmoothingTimeFromStartingDistance с аргументами TargetVelocity, StartingDistance, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает SpringMath::SpringCharacterSmoothingTimeFromStartingDistance(TargetVelocity, StartingDistance, VelocityThreshold)
```

<a id="sym-1318497"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 275 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromStartingTime(const float TargetVelocity,const float StartingTime,const float VelocityThreshold)
```

Возвращает результат SpringMath::SpringCharacterSmoothingTimeFromStartingTime с аргументами TargetVelocity, StartingTime, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает SpringMath::SpringCharacterSmoothingTimeFromStartingTime(TargetVelocity, StartingTime, VelocityThreshold)
```

<a id="sym-1318498"></a>

## UBlueprintSpringMathLibrary::SpringCharacterTurningTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 280 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterTurningTime(const float TargetAngle,const float SmoothingTime,const float AngleThreshold)
```

Возвращает результат SpringMath::SpringCharacterStartingTime с аргументами TargetAngle, SmoothingTime, AngleThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–284

```
283 Возвращает SpringMath::SpringCharacterStartingTime(TargetAngle, SmoothingTime, AngleThreshold)
```

<a id="sym-1318499"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromTurningTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 286 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromTurningTime(const float TargetAngle,const float TurningTime,const float AngleThreshold)
```

Возвращает результат SpringMath::SpringCharacterSmoothingTimeFromStartingTime с аргументами TargetAngle, TurningTime, AngleThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–290

```
289 Возвращает SpringMath::SpringCharacterSmoothingTimeFromStartingTime(TargetAngle, TurningTime, AngleThreshold)
```

<a id="sym-1318500"></a>

## UBlueprintSpringMathLibrary::SpringCharacterMaximumAcceleration

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 292 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterMaximumAcceleration(const float InitialVelocity,const float InitialAcceleration,const float TargetVelocity,const float SmoothingTime)
```

Возвращает результат SpringMath::SpringCharacterMaximumAcceleration с аргументами InitialVelocity, InitialAcceleration, TargetVelocity, SmoothingTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает SpringMath::SpringCharacterMaximumAcceleration(InitialVelocity, InitialAcceleration, TargetVelocity, SmoothingTime)
```

<a id="sym-1318501"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAcceleration

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 297 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAcceleration(const float InitialVelocity,const float TargetVelocity,const float MaximumAcceleration)
```

Возвращает результат SpringMath::SpringCharacterSmoothingTimeFromMaximumAcceleration с аргументами InitialVelocity, TargetVelocity, MaximumAcceleration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает SpringMath::SpringCharacterSmoothingTimeFromMaximumAcceleration(InitialVelocity, TargetVelocity, MaximumAcceleration)
```

<a id="sym-1318502"></a>

## UBlueprintSpringMathLibrary::SpringCharacterMaximumAngularVelocity

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 302 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterMaximumAngularVelocity(const float InitialAngle,const float InitialAngularVelocity,const float TargetAngle,const float SmoothingTime)
```

AST · строки 302–305

```
304 Возвращает FMath::RadiansToDegrees(SpringMath::SpringCharacterMaximumAngularVelocity(FMath::DegreesToRadians(InitialAngle), FMath::DegreesToRadians(InitialAngularVelocity), FMath::DegreesToRadians(TargetAngle), SmoothingTime))
```

<a id="sym-1318503"></a>

## UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAngularVelocity

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 307 · function

```
float UBlueprintSpringMathLibrary::SpringCharacterSmoothingTimeFromMaximumAngularVelocity(const float InitialAngle,const float TargetAngle,const float MaximumAngularVelocity)
```

AST · строки 307–310

```
309 Возвращает SpringMath::SpringCharacterSmoothingTimeFromMaximumAngularVelocity(FMath::DegreesToRadians(InitialAngle), FMath::DegreesToRadians(TargetAngle), FMath::DegreesToRadians(MaximumAngularVelocity))
```

<a id="sym-1318504"></a>

## UBlueprintSpringMathLibrary::VelocitySpringCharacterUpdate

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 312 · function

```
void UBlueprintSpringMathLibrary::VelocitySpringCharacterUpdate(FVector & InOutPosition,FVector & InOutVelocity,FVector & InOutVelocityIntermediate,FVector & InOutAcceleration,const FVector & TargetVelocity,float DeltaTime,float SmoothingTime,float MaxAcceleration)
```

Передаёт управление SpringMath::VelocitySpringCharacterUpdate с аргументами InOutPosition, InOutVelocity, InOutVelocityIntermediate, InOutAcceleration, TargetVelocity, SmoothingTime, MaxAcceleration, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 312–316

```
315 Вызывает SpringMath::VelocitySpringCharacterUpdate(InOutPosition, InOutVelocity, InOutVelocityIntermediate, InOutAcceleration, TargetVelocity, SmoothingTime, MaxAcceleration, DeltaTime)
```

<a id="sym-1318505"></a>

## UBlueprintSpringMathLibrary::ConvertSmoothingTimeToStrength

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 318 · function

```
float UBlueprintSpringMathLibrary::ConvertSmoothingTimeToStrength(float SmoothingTime)
```

Возвращает результат SpringMath::SmoothingTimeToStrength с аргументами SmoothingTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает SpringMath::SmoothingTimeToStrength(SmoothingTime)
```

<a id="sym-1318506"></a>

## UBlueprintSpringMathLibrary::ConvertStrengthToSmoothingTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 323 · function

```
float UBlueprintSpringMathLibrary::ConvertStrengthToSmoothingTime(float Strength)
```

Возвращает результат SpringMath::StrengthToSmoothingTime с аргументами Strength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает SpringMath::StrengthToSmoothingTime(Strength)
```

<a id="sym-1318507"></a>

## UBlueprintSpringMathLibrary::ConvertHalfLifeToSmoothingTime

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 328 · function

```
float UBlueprintSpringMathLibrary::ConvertHalfLifeToSmoothingTime(float HalfLife)
```

Возвращает результат SpringMath::HalfLifeToSmoothingTime с аргументами HalfLife. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает SpringMath::HalfLifeToSmoothingTime(HalfLife)
```

<a id="sym-1318508"></a>

## UBlueprintSpringMathLibrary::ConvertSmoothingTimeToHalfLife

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 333 · function

```
float UBlueprintSpringMathLibrary::ConvertSmoothingTimeToHalfLife(float SmoothingTime)
```

Возвращает результат SpringMath::SmoothingTimeToHalfLife с аргументами SmoothingTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает SpringMath::SmoothingTimeToHalfLife(SmoothingTime)
```

<a id="sym-1318509"></a>

## UBlueprintSpringMathLibrary::TrackVelocityFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 338 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityFloat(float & InOutValue,float & InOutVelocity,float InValue,float DeltaTime)
```

Передаёт управление SpringMath::TrackVelocity с аргументами InOutValue, InOutVelocity, InValue, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает SpringMath::TrackVelocity(InOutValue, InOutVelocity, InValue, DeltaTime)
```

<a id="sym-1318510"></a>

## UBlueprintSpringMathLibrary::TrackVelocityVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 343 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityVector(FVector & InOutValue,FVector & InOutVelocity,FVector InValue,float DeltaTime)
```

Передаёт управление SpringMath::TrackVelocity с аргументами InOutValue, InOutVelocity, InValue, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает SpringMath::TrackVelocity(InOutValue, InOutVelocity, InValue, DeltaTime)
```

<a id="sym-1318511"></a>

## UBlueprintSpringMathLibrary::TrackVelocityVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 348 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityVector2D(FVector2D & InOutValue,FVector2D & InOutVelocity,FVector2D InValue,float DeltaTime)
```

Передаёт управление SpringMath::TrackVelocity с аргументами InOutValue, InOutVelocity, InValue, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает SpringMath::TrackVelocity(InOutValue, InOutVelocity, InValue, DeltaTime)
```

<a id="sym-1318512"></a>

## UBlueprintSpringMathLibrary::TrackVelocityQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 353 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityQuat(FQuat & InOutValue,FVector & InOutVelocity,FQuat InValue,float DeltaTime)
```

AST · строки 353–358

```
355 Объявляет — FVector InOutVelocityRadians = FMath::DegreesToRadians(InOutVelocity);
356 Вызывает SpringMath::TrackVelocityQuat(InOutValue, InOutVelocityRadians, InValue, DeltaTime)
357 Записывает в InOutVelocity значение FMath::RadiansToDegrees(InOutVelocityRadians)
```

<a id="sym-1318513"></a>

## UBlueprintSpringMathLibrary::TrackVelocityRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 360 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityRotator(FRotator & InOutValue,FVector & InOutVelocity,FRotator InValue,float DeltaTime)
```

AST · строки 360–367

```
362 Объявляет — FQuat InOutValueQuat = InOutValue.Quaternion();
363 Объявляет — FVector InOutVelocityRadians = FMath::DegreesToRadians(InOutVelocity);
364 Вызывает SpringMath::TrackVelocityQuat(InOutValueQuat, InOutVelocityRadians, InValue.Quaternion(), DeltaTime)
365 Записывает в InOutValue значение InOutValueQuat.Rotator()
366 Записывает в InOutVelocity значение FMath::RadiansToDegrees(InOutVelocityRadians)
```

<a id="sym-1318514"></a>

## UBlueprintSpringMathLibrary::TrackVelocityAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 369 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityAngle(float & InOutValue,float & InOutVelocity,float InValue,float DeltaTime)
```

AST · строки 369–376

```
371 Объявляет — float InOutValueRadians = FMath::DegreesToRadians(InOutValue);
372 Объявляет — float InOutVelocityRadians = FMath::DegreesToRadians(InOutVelocity);
373 Вызывает SpringMath::TrackVelocityAngle(InOutValueRadians, InOutVelocityRadians, FMath::DegreesToRadians(InValue), DeltaTime)
374 Записывает в InOutValue значение FMath::RadiansToDegrees(InOutValueRadians)
375 Записывает в InOutVelocity значение FMath::RadiansToDegrees(InOutVelocityRadians)
```

<a id="sym-1318515"></a>

## UBlueprintSpringMathLibrary::TrackVelocityScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 378 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityScale(FVector & InOutValue,FVector & InOutVelocity,FVector InValue,float DeltaTime)
```

Передаёт управление SpringMath::TrackVelocityScale с аргументами InOutValue, InOutVelocity, InValue, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает SpringMath::TrackVelocityScale(InOutValue, InOutVelocity, InValue, DeltaTime)
```

<a id="sym-1318516"></a>

## UBlueprintSpringMathLibrary::TrackVelocityTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 383 · function

```
void UBlueprintSpringMathLibrary::TrackVelocityTransform(FTransform & InOutValue,FSpringTransformVelocity & InOutVelocity,FTransform InValue,float DeltaTime)
```

AST · строки 383–394

```
385 Объявляет — FVector InOutLocation = InOutValue.GetLocation();
386 Объявляет — FQuat InOutRotation = InOutValue.GetRotation();
387 Объявляет — FVector InOutScale = InOutValue.GetScale3D();
389 Вызывает TrackVelocityVector(InOutLocation, InOutVelocity.LinearVelocity, InValue.GetLocation(), DeltaTime)
390 Вызывает TrackVelocityQuat(InOutRotation, InOutVelocity.AngularVelocity, InValue.GetRotation(), DeltaTime)
391 Вызывает TrackVelocityScale(InOutScale, InOutVelocity.ScalarVelocity, InValue.GetScale3D(), DeltaTime)
393 Записывает в InOutValue значение FTransform(InOutRotation, InOutLocation, InOutScale)
```

<a id="sym-1318517"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 396 · function

```
float UBlueprintSpringMathLibrary::SpringInertializeApplyToFloat(float InValue,float InValueOffset,float InVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 396–401

```
398 Объявляет — float ValueVelocity = 0.0f;
399 Вызывает SpringMath::SpringInertializeApply(InValue, ValueVelocity, InValueOffset, InVelocityOffset, TimeSinceTransition, SmoothingTime)
400 Возвращает InValue
```

<a id="sym-1318518"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 403 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionFloat(float & InOutValueOffset,float & InOutVelocityOffset,float InSrcValue,float InSrcVelocity,float InDstValue,float InDstVelocity,float TimeSinceTransition,float SmoothingTime)
```

Передаёт управление SpringMath::SpringInertializeTransition с аргументами InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает SpringMath::SpringInertializeTransition(InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, SmoothingTime)
```

<a id="sym-1318519"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 408 · function

```
FVector UBlueprintSpringMathLibrary::SpringInertializeApplyToVector(FVector InValue,FVector InValueOffset,FVector InVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 408–413

```
410 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
411 Вызывает SpringMath::SpringInertializeApply(InValue, ValueVelocity, InValueOffset, InVelocityOffset, TimeSinceTransition, SmoothingTime)
412 Возвращает InValue
```

<a id="sym-1318520"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 415 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionVector(FVector & InOutValueOffset,FVector & InOutVelocityOffset,FVector InSrcValue,FVector InSrcVelocity,FVector InDstValue,FVector InDstVelocity,float TimeSinceTransition,float SmoothingTime)
```

Передаёт управление SpringMath::SpringInertializeTransition с аргументами InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает SpringMath::SpringInertializeTransition(InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, SmoothingTime)
```

<a id="sym-1318521"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 420 · function

```
FVector2D UBlueprintSpringMathLibrary::SpringInertializeApplyToVector2D(FVector2D InValue,FVector2D InValueOffset,FVector2D InVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 420–425

```
422 Объявляет — FVector2D ValueVelocity = FVector2D::ZeroVector;
423 Вызывает SpringMath::SpringInertializeApply(InValue, ValueVelocity, InValueOffset, InVelocityOffset, TimeSinceTransition, SmoothingTime)
424 Возвращает InValue
```

<a id="sym-1318522"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 427 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionVector2D(FVector2D & InOutValueOffset,FVector2D & InOutVelocityOffset,FVector2D InSrcValue,FVector2D InSrcVelocity,FVector2D InDstValue,FVector2D InDstVelocity,float TimeSinceTransition,float SmoothingTime)
```

Передаёт управление SpringMath::SpringInertializeTransition с аргументами InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает SpringMath::SpringInertializeTransition(InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, SmoothingTime)
```

<a id="sym-1318523"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 432 · function

```
FQuat UBlueprintSpringMathLibrary::SpringInertializeApplyToQuat(FQuat InRotation,FQuat InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 432–437

```
434 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
435 Вызывает SpringMath::SpringInertializeApplyQuat(InRotation, ValueVelocity, InRotationOffset, FMath::DegreesToRadians(InAngularVelocityOffset), TimeSinceTransition, SmoothingTime)
436 Возвращает InRotation
```

<a id="sym-1318524"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 439 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionQuat(FQuat & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FQuat InSrcRotation,FVector InSrcAngularVelocity,FQuat InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 439–444

```
441 Объявляет — FVector InOutAngularVelocityOffsetRadians = FMath::DegreesToRadians(InOutAngularVelocityOffset);
442 Вызывает SpringMath::SpringInertializeTransitionQuat(InOutRotationOffset, InOutAngularVelocityOffsetRadians, InSrcRotation, FMath::DegreesToRadians(InSrcAngularVelocity), InDstRotation, FMath::DegreesToRadians(InDstAngularVelocity), TimeSinceTransition, SmoothingTime)
443 Записывает в InOutAngularVelocityOffset значение FMath::RadiansToDegrees(InOutAngularVelocityOffsetRadians)
```

<a id="sym-1318525"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 446 · function

```
FRotator UBlueprintSpringMathLibrary::SpringInertializeApplyToRotator(FRotator InRotation,FRotator InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 446–452

```
448 Объявляет — FQuat InRotationQuat = InRotation.Quaternion();
449 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
450 Вызывает SpringMath::SpringInertializeApplyQuat(InRotationQuat, ValueVelocity, InRotationOffset.Quaternion(), FMath::DegreesToRadians(InAngularVelocityOffset), TimeSinceTransition, SmoothingTime)
451 Возвращает InRotationQuat.Rotator()
```

<a id="sym-1318526"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 454 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionRotator(FRotator & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FRotator InSrcRotation,FVector InSrcAngularVelocity,FRotator InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 454–461

```
456 Объявляет — FQuat InOutRotationOffsetQuat = InOutRotationOffset.Quaternion();
457 Объявляет — FVector InOutAngularVelocityOffsetRadians = FMath::DegreesToRadians(InOutAngularVelocityOffset);
458 Вызывает SpringMath::SpringInertializeTransitionQuat(InOutRotationOffsetQuat, InOutAngularVelocityOffsetRadians, InSrcRotation.Quaternion(), FMath::DegreesToRadians(InSrcAngularVelocity), InDstRotation.Quaternion(), FMath::DegreesToRadians(InDstAngularVelocity), TimeSinceTransition, SmoothingTime)
459 Записывает в InOutRotationOffset значение InOutRotationOffsetQuat.Rotator()
460 Записывает в InOutAngularVelocityOffset значение FMath::RadiansToDegrees(InOutAngularVelocityOffsetRadians)
```

<a id="sym-1318527"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 463 · function

```
float UBlueprintSpringMathLibrary::SpringInertializeApplyToAngle(float InAngle,float InAngleOffset,float InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 463–469

```
465 Объявляет — float InAngleRadians = FMath::DegreesToRadians(InAngle);
466 Объявляет — float ValueVelocity = 0.0f;
467 Вызывает SpringMath::SpringInertializeApplyAngle(InAngleRadians, ValueVelocity, FMath::DegreesToRadians(InAngleOffset), FMath::DegreesToRadians(InAngularVelocityOffset), TimeSinceTransition, SmoothingTime)
468 Возвращает FMath::RadiansToDegrees(InAngleRadians)
```

<a id="sym-1318528"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 471 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionAngle(float & InOutAngleOffset,float & InOutAngularVelocityOffset,float InSrcAngle,float InSrcAngularVelocity,float InDstAngle,float InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 471–478

```
473 Объявляет — float InOutAngleOffsetRadians = FMath::DegreesToRadians(InOutAngleOffset);
474 Объявляет — float InOutAngularVelocityOffsetRadians = FMath::DegreesToRadians(InOutAngularVelocityOffset);
475 Вызывает SpringMath::SpringInertializeTransitionAngle(InOutAngleOffsetRadians, InOutAngularVelocityOffsetRadians, FMath::DegreesToRadians(InSrcAngle), FMath::DegreesToRadians(InSrcAngularVelocity), FMath::DegreesToRadians(InDstAngle), FMath::DegreesToRadians(InDstAngularVelocity), TimeSinceTransition, SmoothingTime)
476 Записывает в InOutAngleOffset значение FMath::RadiansToDegrees(InOutAngleOffsetRadians)
477 Записывает в InOutAngularVelocityOffset значение FMath::RadiansToDegrees(InOutAngularVelocityOffsetRadians)
```

<a id="sym-1318529"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 480 · function

```
FVector UBlueprintSpringMathLibrary::SpringInertializeApplyToScale(FVector InScale,FVector InScaleOffset,FVector InScalarVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 480–485

```
482 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
483 Вызывает SpringMath::SpringInertializeApplyScale(InScale, ValueVelocity, InScaleOffset, InScalarVelocityOffset, TimeSinceTransition, SmoothingTime)
484 Возвращает InScale
```

<a id="sym-1318530"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 487 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionScale(FVector & InOutScaleOffset,FVector & InOutScalarVelocityOffset,FVector InSrcScale,FVector InSrcScalarVelocity,FVector InDstScale,FVector InDstScalarVelocity,float TimeSinceTransition,float SmoothingTime)
```

Передаёт управление SpringMath::SpringInertializeTransitionScale с аргументами InOutScaleOffset, InOutScalarVelocityOffset, InSrcScale, InSrcScalarVelocity, InDstScale, InDstScalarVelocity, TimeSinceTransition, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает SpringMath::SpringInertializeTransitionScale(InOutScaleOffset, InOutScalarVelocityOffset, InSrcScale, InSrcScalarVelocity, InDstScale, InDstScalarVelocity, TimeSinceTransition, SmoothingTime)
```

<a id="sym-1318531"></a>

## UBlueprintSpringMathLibrary::SpringInertializeApplyToTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 492 · function

```
FTransform UBlueprintSpringMathLibrary::SpringInertializeApplyToTransform(FTransform InTransform,FTransform InTransformOffset,FSpringTransformVelocity InVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 492–498

```
494 Возвращает FTransform( SpringInertializeApplyToQuat(InTransform.GetRotation(), InTransformOffset.GetRotation(), InVelocityOffset.AngularVelocity, TimeSinceTransition, SmoothingTime), SpringInertializeApplyToVector(InTransform.GetLocation(), InTransformOffset.GetLocation(), InVelocityOffset.LinearVelocity, TimeSinceTransition, SmoothingTime), SpringInertializeApplyToScale(InTransform.GetScale3D(), InTransformOffset.GetScale3D(), InVelocityOffset.ScalarVelocity, TimeSinceTransition, SmoothingTime))
```

<a id="sym-1318532"></a>

## UBlueprintSpringMathLibrary::SpringInertializeTransitionTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 500 · function

```
void UBlueprintSpringMathLibrary::SpringInertializeTransitionTransform(FTransform & InOutTransformOffset,FSpringTransformVelocity & InOutVelocityOffset,FTransform InSrcTransform,FSpringTransformVelocity InSrcVelocity,FTransform InDstTransform,FSpringTransformVelocity InDstVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 500–511

```
502 Объявляет — FVector InOutLocation = InOutTransformOffset.GetLocation();
503 Объявляет — FQuat InOutRotation = InOutTransformOffset.GetRotation();
504 Объявляет — FVector InOutScale = InOutTransformOffset.GetScale3D();
506 Вызывает SpringInertializeTransitionVector(InOutLocation, InOutVelocityOffset.LinearVelocity, InSrcTransform.GetLocation(), InSrcVelocity.LinearVelocity, InDstTransform.GetLocation(), InDstVelocity.LinearVelocity, TimeSinceTransition, SmoothingTime)
507 Вызывает SpringInertializeTransitionQuat(InOutRotation, InOutVelocityOffset.AngularVelocity, InSrcTransform.GetRotation(), InSrcVelocity.AngularVelocity, InDstTransform.GetRotation(), InDstVelocity.AngularVelocity, TimeSinceTransition, SmoothingTime)
508 Вызывает SpringInertializeTransitionScale(InOutScale, InOutVelocityOffset.ScalarVelocity, InSrcTransform.GetScale3D(), InSrcVelocity.ScalarVelocity, InDstTransform.GetScale3D(), InDstVelocity.ScalarVelocity, TimeSinceTransition, SmoothingTime)
510 Записывает в InOutTransformOffset значение FTransform(InOutRotation, InOutLocation, InOutScale)
```

<a id="sym-1318533"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 513 · function

```
float UBlueprintSpringMathLibrary::CubicInertializeApplyToFloat(float InValue,float InValueOffset,float InVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 513–518

```
515 Объявляет — float ValueVelocity = 0.0f;
516 Вызывает SpringMath::CubicInertializeApply(InValue, ValueVelocity, InValueOffset, InVelocityOffset, TimeSinceTransition, BlendTime)
517 Возвращает InValue
```

<a id="sym-1318534"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 520 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionFloat(float & InOutValueOffset,float & InOutVelocityOffset,float InSrcValue,float InSrcVelocity,float InDstValue,float InDstVelocity,float TimeSinceTransition,float BlendTime)
```

Передаёт управление SpringMath::CubicInertializeTransition с аргументами InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, BlendTime. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает SpringMath::CubicInertializeTransition(InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, BlendTime)
```

<a id="sym-1318535"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 525 · function

```
FVector UBlueprintSpringMathLibrary::CubicInertializeApplyToVector(FVector InValue,FVector InValueOffset,FVector InVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 525–530

```
527 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
528 Вызывает SpringMath::CubicInertializeApply(InValue, ValueVelocity, InValueOffset, InVelocityOffset, TimeSinceTransition, BlendTime)
529 Возвращает InValue
```

<a id="sym-1318536"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 532 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionVector(FVector & InOutValueOffset,FVector & InOutVelocityOffset,FVector InSrcValue,FVector InSrcVelocity,FVector InDstValue,FVector InDstVelocity,float TimeSinceTransition,float BlendTime)
```

Передаёт управление SpringMath::CubicInertializeTransition с аргументами InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, BlendTime. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает SpringMath::CubicInertializeTransition(InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, BlendTime)
```

<a id="sym-1318537"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 537 · function

```
FVector2D UBlueprintSpringMathLibrary::CubicInertializeApplyToVector2D(FVector2D InValue,FVector2D InValueOffset,FVector2D InVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 537–542

```
539 Объявляет — FVector2D ValueVelocity = FVector2D::ZeroVector;
540 Вызывает SpringMath::CubicInertializeApply(InValue, ValueVelocity, InValueOffset, InVelocityOffset, TimeSinceTransition, BlendTime)
541 Возвращает InValue
```

<a id="sym-1318538"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 544 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionVector2D(FVector2D & InOutValueOffset,FVector2D & InOutVelocityOffset,FVector2D InSrcValue,FVector2D InSrcVelocity,FVector2D InDstValue,FVector2D InDstVelocity,float TimeSinceTransition,float BlendTime)
```

Передаёт управление SpringMath::CubicInertializeTransition с аргументами InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, BlendTime. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает SpringMath::CubicInertializeTransition(InOutValueOffset, InOutVelocityOffset, InSrcValue, InSrcVelocity, InDstValue, InDstVelocity, TimeSinceTransition, BlendTime)
```

<a id="sym-1318539"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 549 · function

```
FQuat UBlueprintSpringMathLibrary::CubicInertializeApplyToQuat(FQuat InRotation,FQuat InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 549–554

```
551 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
552 Вызывает SpringMath::CubicInertializeApplyQuat(InRotation, ValueVelocity, InRotationOffset, FMath::DegreesToRadians(InAngularVelocityOffset), TimeSinceTransition, BlendTime)
553 Возвращает InRotation
```

<a id="sym-1318540"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 556 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionQuat(FQuat & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FQuat InSrcRotation,FVector InSrcAngularVelocity,FQuat InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 556–561

```
558 Объявляет — FVector InOutAngularVelocityOffsetRadians = FMath::DegreesToRadians(InOutAngularVelocityOffset);
559 Вызывает SpringMath::CubicInertializeTransitionQuat(InOutRotationOffset, InOutAngularVelocityOffsetRadians, InSrcRotation, FMath::DegreesToRadians(InSrcAngularVelocity), InDstRotation, FMath::DegreesToRadians(InDstAngularVelocity), TimeSinceTransition, BlendTime)
560 Записывает в InOutAngularVelocityOffset значение FMath::RadiansToDegrees(InOutAngularVelocityOffsetRadians)
```

<a id="sym-1318541"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 563 · function

```
FRotator UBlueprintSpringMathLibrary::CubicInertializeApplyToRotator(FRotator InRotation,FRotator InRotationOffset,FVector InAngularVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 563–569

```
565 Объявляет — FQuat InRotationQuat = InRotation.Quaternion();
566 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
567 Вызывает SpringMath::CubicInertializeApplyQuat(InRotationQuat, ValueVelocity, InRotationOffset.Quaternion(), FMath::DegreesToRadians(InAngularVelocityOffset), TimeSinceTransition, BlendTime)
568 Возвращает InRotationQuat.Rotator()
```

<a id="sym-1318542"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 571 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionRotator(FRotator & InOutRotationOffset,FVector & InOutAngularVelocityOffset,FRotator InSrcRotation,FVector InSrcAngularVelocity,FRotator InDstRotation,FVector InDstAngularVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 571–578

```
573 Объявляет — FQuat InOutRotationOffsetQuat = InOutRotationOffset.Quaternion();
574 Объявляет — FVector InOutAngularVelocityOffsetRadians = FMath::DegreesToRadians(InOutAngularVelocityOffset);
575 Вызывает SpringMath::CubicInertializeTransitionQuat(InOutRotationOffsetQuat, InOutAngularVelocityOffsetRadians, InSrcRotation.Quaternion(), FMath::DegreesToRadians(InSrcAngularVelocity), InDstRotation.Quaternion(), FMath::DegreesToRadians(InDstAngularVelocity), TimeSinceTransition, BlendTime)
576 Записывает в InOutRotationOffset значение InOutRotationOffsetQuat.Rotator()
577 Записывает в InOutAngularVelocityOffset значение FMath::RadiansToDegrees(InOutAngularVelocityOffsetRadians)
```

<a id="sym-1318543"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 580 · function

```
float UBlueprintSpringMathLibrary::CubicInertializeApplyToAngle(float InAngle,float InAngleOffset,float InAngularVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 580–586

```
582 Объявляет — float InAngleRadians = FMath::DegreesToRadians(InAngle);
583 Объявляет — float ValueVelocity = 0.0f;
584 Вызывает SpringMath::CubicInertializeApplyAngle(InAngleRadians, ValueVelocity, FMath::DegreesToRadians(InAngleOffset), FMath::DegreesToRadians(InAngularVelocityOffset), TimeSinceTransition, BlendTime)
585 Возвращает FMath::RadiansToDegrees(InAngleRadians)
```

<a id="sym-1318544"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 588 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionAngle(float & InOutAngleOffset,float & InOutAngularVelocityOffset,float InSrcAngle,float InSrcAngularVelocity,float InDstAngle,float InDstAngularVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 588–595

```
590 Объявляет — float InOutAngleOffsetRadians = FMath::DegreesToRadians(InOutAngleOffset);
591 Объявляет — float InOutAngularVelocityOffsetRadians = FMath::DegreesToRadians(InOutAngularVelocityOffset);
592 Вызывает SpringMath::CubicInertializeTransitionAngle(InOutAngleOffsetRadians, InOutAngularVelocityOffsetRadians, FMath::DegreesToRadians(InSrcAngle), FMath::DegreesToRadians(InSrcAngularVelocity), FMath::DegreesToRadians(InDstAngle), FMath::DegreesToRadians(InDstAngularVelocity), TimeSinceTransition, BlendTime)
593 Записывает в InOutAngleOffset значение FMath::RadiansToDegrees(InOutAngleOffsetRadians)
594 Записывает в InOutAngularVelocityOffset значение FMath::RadiansToDegrees(InOutAngularVelocityOffsetRadians)
```

<a id="sym-1318545"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 597 · function

```
FVector UBlueprintSpringMathLibrary::CubicInertializeApplyToScale(FVector InScale,FVector InScaleOffset,FVector InScalarVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 597–602

```
599 Объявляет — FVector ValueVelocity = FVector::ZeroVector;
600 Вызывает SpringMath::CubicInertializeApplyScale(InScale, ValueVelocity, InScaleOffset, InScalarVelocityOffset, TimeSinceTransition, BlendTime)
601 Возвращает InScale
```

<a id="sym-1318546"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 604 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionScale(FVector & InOutScaleOffset,FVector & InOutScalarVelocityOffset,FVector InSrcScale,FVector InSrcScalarVelocity,FVector InDstScale,FVector InDstScalarVelocity,float TimeSinceTransition,float BlendTime)
```

Передаёт управление SpringMath::CubicInertializeTransitionScale с аргументами InOutScaleOffset, InOutScalarVelocityOffset, InSrcScale, InSrcScalarVelocity, InDstScale, InDstScalarVelocity, TimeSinceTransition, BlendTime. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает SpringMath::CubicInertializeTransitionScale(InOutScaleOffset, InOutScalarVelocityOffset, InSrcScale, InSrcScalarVelocity, InDstScale, InDstScalarVelocity, TimeSinceTransition, BlendTime)
```

<a id="sym-1318547"></a>

## UBlueprintSpringMathLibrary::CubicInertializeApplyToTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 609 · function

```
FTransform UBlueprintSpringMathLibrary::CubicInertializeApplyToTransform(FTransform InTransform,FTransform InTransformOffset,FSpringTransformVelocity InVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 609–615

```
611 Возвращает FTransform( CubicInertializeApplyToQuat(InTransform.GetRotation(), InTransformOffset.GetRotation(), InVelocityOffset.AngularVelocity, TimeSinceTransition, BlendTime), CubicInertializeApplyToVector(InTransform.GetLocation(), InTransformOffset.GetLocation(), InVelocityOffset.LinearVelocity, TimeSinceTransition, BlendTime), CubicInertializeApplyToScale(InTransform.GetScale3D(), InTransformOffset.GetScale3D(), InVelocityOffset.ScalarVelocity, TimeSinceTransition, BlendTime))
```

<a id="sym-1318548"></a>

## UBlueprintSpringMathLibrary::CubicInertializeTransitionTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 617 · function

```
void UBlueprintSpringMathLibrary::CubicInertializeTransitionTransform(FTransform & InOutTransformOffset,FSpringTransformVelocity & InOutVelocityOffset,FTransform InSrcTransform,FSpringTransformVelocity InSrcVelocity,FTransform InDstTransform,FSpringTransformVelocity InDstVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 617–628

```
619 Объявляет — FVector InOutLocation = InOutTransformOffset.GetLocation();
620 Объявляет — FQuat InOutRotation = InOutTransformOffset.GetRotation();
621 Объявляет — FVector InOutScale = InOutTransformOffset.GetScale3D();
623 Вызывает CubicInertializeTransitionVector(InOutLocation, InOutVelocityOffset.LinearVelocity, InSrcTransform.GetLocation(), InSrcVelocity.LinearVelocity, InDstTransform.GetLocation(), InDstVelocity.LinearVelocity, TimeSinceTransition, BlendTime)
624 Вызывает CubicInertializeTransitionQuat(InOutRotation, InOutVelocityOffset.AngularVelocity, InSrcTransform.GetRotation(), InSrcVelocity.AngularVelocity, InDstTransform.GetRotation(), InDstVelocity.AngularVelocity, TimeSinceTransition, BlendTime)
625 Вызывает CubicInertializeTransitionScale(InOutScale, InOutVelocityOffset.ScalarVelocity, InSrcTransform.GetScale3D(), InSrcVelocity.ScalarVelocity, InDstTransform.GetScale3D(), InDstVelocity.ScalarVelocity, TimeSinceTransition, BlendTime)
627 Записывает в InOutTransformOffset значение FTransform(InOutRotation, InOutLocation, InOutScale)
```

<a id="sym-1318549"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 631 · function

```
float UBlueprintSpringMathLibrary::DeadBlendApplyToFloat(float InValue,float InValueTransition,float InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 631–636

```
633 Объявляет — float VelocityValue = 0.0f;
634 Вызывает SpringMath::DeadBlendApply(InValue, VelocityValue, InValueTransition, InVelocityTransition, TimeSinceTransition, BlendTime, SmoothingTime)
635 Возвращает InValue
```

<a id="sym-1318550"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionFloat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 638 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionFloat(float & InOutValueTransition,float & InOutVelocityTransition,float InSrcValue,float InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

Передаёт управление SpringMath::DeadBlendTransition с аргументами InOutValueTransition, InOutVelocityTransition, InSrcValue, InSrcVelocity, TimeSinceTransition, BlendTime, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает SpringMath::DeadBlendTransition(InOutValueTransition, InOutVelocityTransition, InSrcValue, InSrcVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
```

<a id="sym-1318551"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 643 · function

```
FVector UBlueprintSpringMathLibrary::DeadBlendApplyToVector(FVector InValue,FVector InValueTransition,FVector InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 643–648

```
645 Объявляет — FVector VelocityValue = FVector::ZeroVector;
646 Вызывает SpringMath::DeadBlendApply(InValue, VelocityValue, InValueTransition, InVelocityTransition, TimeSinceTransition, BlendTime, SmoothingTime)
647 Возвращает InValue
```

<a id="sym-1318552"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionVector

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 650 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionVector(FVector & InOutValueTransition,FVector & InOutVelocityTransition,FVector InSrcValue,FVector InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

Передаёт управление SpringMath::DeadBlendTransition с аргументами InOutValueTransition, InOutVelocityTransition, InSrcValue, InSrcVelocity, TimeSinceTransition, BlendTime, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает SpringMath::DeadBlendTransition(InOutValueTransition, InOutVelocityTransition, InSrcValue, InSrcVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
```

<a id="sym-1318553"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 655 · function

```
FVector2D UBlueprintSpringMathLibrary::DeadBlendApplyToVector2D(FVector2D InValue,FVector2D InValueTransition,FVector2D InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 655–660

```
657 Объявляет — FVector2D VelocityValue = FVector2D::ZeroVector;
658 Вызывает SpringMath::DeadBlendApply(InValue, VelocityValue, InValueTransition, InVelocityTransition, TimeSinceTransition, BlendTime, SmoothingTime)
659 Возвращает InValue
```

<a id="sym-1318554"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionVector2D

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 662 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionVector2D(FVector2D & InOutValueTransition,FVector2D & InOutVelocityTransition,FVector2D InSrcValue,FVector2D InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

Передаёт управление SpringMath::DeadBlendTransition с аргументами InOutValueTransition, InOutVelocityTransition, InSrcValue, InSrcVelocity, TimeSinceTransition, BlendTime, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 662–665

```
664 Вызывает SpringMath::DeadBlendTransition(InOutValueTransition, InOutVelocityTransition, InSrcValue, InSrcVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
```

<a id="sym-1318555"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 667 · function

```
FQuat UBlueprintSpringMathLibrary::DeadBlendApplyToQuat(FQuat InRotation,FQuat InRotationTransition,FVector InAngularVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 667–672

```
669 Объявляет — FVector VelocityValue = FVector::ZeroVector;
670 Вызывает SpringMath::DeadBlendApplyQuat(InRotation, VelocityValue, InRotationTransition, FMath::DegreesToRadians(InAngularVelocityTransition), TimeSinceTransition, BlendTime, SmoothingTime)
671 Возвращает InRotation
```

<a id="sym-1318556"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionQuat

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 674 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionQuat(FQuat & InOutRotationTransition,FVector & InOutAngularVelocityTransition,FQuat InSrcRotation,FVector InSrcAngularVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 674–679

```
676 Объявляет — FVector InOutAngularVelocityTransitionRadians = FMath::DegreesToRadians(InOutAngularVelocityTransition);
677 Вызывает SpringMath::DeadBlendTransitionQuat(InOutRotationTransition, InOutAngularVelocityTransitionRadians, InSrcRotation, FMath::DegreesToRadians(InSrcAngularVelocity), TimeSinceTransition, BlendTime, SmoothingTime)
678 Записывает в InOutAngularVelocityTransition значение FMath::RadiansToDegrees(InOutAngularVelocityTransitionRadians)
```

<a id="sym-1318557"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 681 · function

```
FRotator UBlueprintSpringMathLibrary::DeadBlendApplyToRotator(FRotator InRotation,FRotator InRotationTransition,FVector InAngularVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 681–687

```
683 Объявляет — FVector VelocityValue = FVector::ZeroVector;
684 Объявляет — FQuat InRotationQuat = InRotation.Quaternion();
685 Вызывает SpringMath::DeadBlendApplyQuat(InRotationQuat, VelocityValue, InRotationTransition.Quaternion(), FMath::DegreesToRadians(InAngularVelocityTransition), TimeSinceTransition, BlendTime, SmoothingTime)
686 Возвращает InRotationQuat.Rotator()
```

<a id="sym-1318558"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionRotator

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 689 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionRotator(FRotator & InOutRotationTransition,FVector & InOutAngularVelocityTransition,FRotator InSrcRotation,FVector InSrcAngularVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 689–696

```
691 Объявляет — FQuat InOutRotationTransitionQuat = InOutRotationTransition.Quaternion();
692 Объявляет — FVector InOutAngularVelocityTransitionRadians = FMath::DegreesToRadians(InOutAngularVelocityTransition);
693 Вызывает SpringMath::DeadBlendTransitionQuat(InOutRotationTransitionQuat, InOutAngularVelocityTransitionRadians, InSrcRotation.Quaternion(), FMath::DegreesToRadians(InSrcAngularVelocity), TimeSinceTransition, BlendTime, SmoothingTime)
694 Записывает в InOutRotationTransition значение InOutRotationTransitionQuat.Rotator()
695 Записывает в InOutAngularVelocityTransition значение FMath::RadiansToDegrees(InOutAngularVelocityTransitionRadians)
```

<a id="sym-1318559"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 698 · function

```
float UBlueprintSpringMathLibrary::DeadBlendApplyToAngle(float InAngle,float InAngleTransition,float InAngularVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 698–704

```
700 Объявляет — float InAngleRadians = FMath::DegreesToRadians(InAngle);
701 Объявляет — float VelocityValue = 0.0f;
702 Вызывает SpringMath::DeadBlendApplyAngle(InAngleRadians, VelocityValue, FMath::DegreesToRadians(InAngleTransition), FMath::DegreesToRadians(InAngularVelocityTransition), TimeSinceTransition, BlendTime, SmoothingTime)
703 Возвращает FMath::RadiansToDegrees(InAngleRadians)
```

<a id="sym-1318560"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionAngle

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 706 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionAngle(float & InOutAngleTransition,float & InOutAngularVelocityTransition,float InSrcAngle,float InSrcAngularVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 706–713

```
708 Объявляет — float InOutAngleTransitionRadians = FMath::DegreesToRadians(InOutAngleTransition);
709 Объявляет — float InOutAngularVelocityTransitionRadians = FMath::DegreesToRadians(InOutAngularVelocityTransition);
710 Вызывает SpringMath::DeadBlendTransitionAngle(InOutAngleTransitionRadians, InOutAngularVelocityTransitionRadians, FMath::DegreesToRadians(InSrcAngle), FMath::DegreesToRadians(InSrcAngularVelocity), TimeSinceTransition, BlendTime, SmoothingTime)
711 Записывает в InOutAngleTransition значение FMath::RadiansToDegrees(InOutAngleTransitionRadians)
712 Записывает в InOutAngularVelocityTransition значение FMath::RadiansToDegrees(InOutAngularVelocityTransitionRadians)
```

<a id="sym-1318561"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 715 · function

```
FVector UBlueprintSpringMathLibrary::DeadBlendApplyToScale(FVector InScale,FVector InScaleTransition,FVector InScalarVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 715–720

```
717 Объявляет — FVector VelocityValue = FVector::ZeroVector;
718 Вызывает SpringMath::DeadBlendApplyScale(InScale, VelocityValue, InScaleTransition, InScalarVelocityTransition, TimeSinceTransition, BlendTime, SmoothingTime)
719 Возвращает InScale
```

<a id="sym-1318562"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionScale

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 722 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionScale(FVector & InOutScaleTransition,FVector & InOutScalarVelocityTransition,FVector InSrcScale,FVector InSrcScalarVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

Передаёт управление SpringMath::DeadBlendTransitionScale с аргументами InOutScaleTransition, InOutScalarVelocityTransition, InSrcScale, InSrcScalarVelocity, TimeSinceTransition, BlendTime, SmoothingTime. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает SpringMath::DeadBlendTransitionScale(InOutScaleTransition, InOutScalarVelocityTransition, InSrcScale, InSrcScalarVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
```

<a id="sym-1318563"></a>

## UBlueprintSpringMathLibrary::DeadBlendApplyToTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 727 · function

```
FTransform UBlueprintSpringMathLibrary::DeadBlendApplyToTransform(FTransform InTransform,FTransform InTransformTransition,FSpringTransformVelocity InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 727–733

```
729 Возвращает FTransform( DeadBlendApplyToQuat(InTransform.GetRotation(), InTransformTransition.GetRotation(), InVelocityTransition.AngularVelocity, TimeSinceTransition, BlendTime, SmoothingTime), DeadBlendApplyToVector(InTransform.GetLocation(), InTransformTransition.GetLocation(), InVelocityTransition.LinearVelocity, TimeSinceTransition, BlendTime, SmoothingTime), DeadBlendApplyToScale(InTransform.GetScale3D(), InTransformTransition.GetScale3D(), InVelocityTransition.ScalarVelocity, TimeSinceTransition, BlendTime, SmoothingTime))
```

<a id="sym-1318564"></a>

## UBlueprintSpringMathLibrary::DeadBlendTransitionTransform

Source/Runtime/Engine/Private/BlueprintSpringMathLibrary.cpp, строка 735 · function

```
void UBlueprintSpringMathLibrary::DeadBlendTransitionTransform(FTransform & InOutTransformTransition,FSpringTransformVelocity & InOutVelocityTransition,FTransform InSrcTransform,FSpringTransformVelocity InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 735–746

```
737 Объявляет — FVector InOutLocation = InOutTransformTransition.GetLocation();
738 Объявляет — FQuat InOutRotation = InOutTransformTransition.GetRotation();
739 Объявляет — FVector InOutScale = InOutTransformTransition.GetScale3D();
741 Вызывает DeadBlendTransitionVector(InOutLocation, InOutVelocityTransition.LinearVelocity, InSrcTransform.GetLocation(), InSrcVelocity.LinearVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
742 Вызывает DeadBlendTransitionQuat(InOutRotation, InOutVelocityTransition.AngularVelocity, InSrcTransform.GetRotation(), InSrcVelocity.AngularVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
743 Вызывает DeadBlendTransitionScale(InOutScale, InOutVelocityTransition.ScalarVelocity, InSrcTransform.GetScale3D(), InSrcVelocity.ScalarVelocity, TimeSinceTransition, BlendTime, SmoothingTime)
745 Записывает в InOutTransformTransition значение FTransform(InOutRotation, InOutLocation, InOutScale)
```

<a id="sym-1318565"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 13 · prototype

```
LLM_DEFINE_TAG(BoneContainer)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1318566"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalControl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1318567"></a>

## FBoneContainer::FBoneContainer

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 20 · function

```
FBoneContainer::FBoneContainer()
```

AST · строки 20–38

```
21 Инициализирует — : Asset(nullptr) , AssetSkeletalMesh(nullptr) , AssetSkeleton(nullptr) , RefSkeleton(nullptr) , SerialNumber(0) #if DO_CHECK , CalculatedForLOD(INDEX_NONE) #endif , bDisableRetargeting(false) , bUseRAWData(false) , bUseSourceData(false)
33 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
34 Вызывает BoneIndicesArray.Empty()
35 Вызывает BoneSwitchArray.Empty()
36 Вызывает SkeletonToPoseBoneIndexArray.Empty()
37 Вызывает PoseToSkeletonBoneIndexArray.Empty()
```

<a id="sym-1318568"></a>

## FBoneContainer::FBoneContainer

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 40 · function

```
FBoneContainer::FBoneContainer(const TArrayView<const FBoneIndexType> & InRequiredBoneIndexArray,const FCurveEvaluationOption & CurveEvalOption,UObject & InAsset)
```

AST · строки 40–58

```
41 Инициализирует — : BoneIndicesArray(InRequiredBoneIndexArray) , Asset(&InAsset) , AssetSkeletalMesh(nullptr) , AssetSkeleton(nullptr) , RefSkeleton(nullptr) , SerialNumber(0) #if DO_CHECK , CalculatedForLOD(INDEX_NONE) #endif , bDisableRetargeting(false) , bUseRAWData(false) , bUseSourceData(false)
54 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
56 Объявляет — const UE::Anim::FCurveFilterSettings CurveFilterSettings(CurveEvalOption.bAllowCurveEvaluation ? UE::Anim::ECurveFilterMode::DisallowFiltered : UE::Anim::ECurveFilterMode::DisallowAll, CurveEvalOption.DisallowedList, CurveEvalOption.LODIndex);
57 Вызывает Initialize(CurveFilterSettings)
```

<a id="sym-1318569"></a>

## FBoneContainer::FBoneContainer

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 60 · function

```
FBoneContainer::FBoneContainer(const TArrayView<const FBoneIndexType> & InRequiredBoneIndexArray,const UE::Anim::FCurveFilterSettings & InCurveFilterSettings,UObject & InAsset)
```

AST · строки 60–76

```
61 Инициализирует — : BoneIndicesArray(InRequiredBoneIndexArray) , Asset(&InAsset) , AssetSkeletalMesh(nullptr) , AssetSkeleton(nullptr) , RefSkeleton(nullptr) , SerialNumber(0) #if DO_CHECK , CalculatedForLOD(INDEX_NONE) #endif , bDisableRetargeting(false) , bUseRAWData(false) , bUseSourceData(false)
74 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
75 Вызывает Initialize(InCurveFilterSettings)
```

<a id="sym-1318570"></a>

## FBoneContainer::InitializeTo

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 78 · function

```
void FBoneContainer::InitializeTo(const TArrayView<const FBoneIndexType> & InRequiredBoneIndexArray,const FCurveEvaluationOption & CurveEvalOption,const UObject & InAsset)
```

AST · строки 78–82

```
80 Объявляет — const UE::Anim::FCurveFilterSettings CurveFilterSettings(CurveEvalOption.bAllowCurveEvaluation ? UE::Anim::ECurveFilterMode::DisallowFiltered : UE::Anim::ECurveFilterMode::DisallowAll, CurveEvalOption.DisallowedList, CurveEvalOption.LODIndex);
81 Вызывает InitializeTo(InRequiredBoneIndexArray, CurveFilterSettings, InAsset)
```

<a id="sym-1318571"></a>

## FBoneContainer::InitializeTo

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 84 · function

```
void FBoneContainer::InitializeTo(const TArrayView<const FBoneIndexType> & InRequiredBoneIndexArray,const UE::Anim::FCurveFilterSettings & CurveFilterSettings,const UObject & InAsset)
```

AST · строки 84–91

```
86 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
87 Записывает в BoneIndicesArray значение InRequiredBoneIndexArray
88 Записывает в Asset значение const_cast<UObject*>(&InAsset)
90 Вызывает Initialize(CurveFilterSettings)
```

<a id="sym-1318572"></a>

## FBoneContainer::Reset

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 93 · function

```
void FBoneContainer::Reset()
```

AST · строки 93–122

```
95 Записывает в Asset значение nullptr
96 Записывает в AssetSkeletalMesh значение nullptr
97 Записывает в AssetSkeleton значение nullptr
98 Записывает в RefSkeleton значение nullptr
99 Записывает в RefPoseOverride значение nullptr
101 Ветка препроцессора — #if DO_CHECK
102   Записывает в CalculatedForLOD значение INDEX_NONE
105 Записывает в bDisableRetargeting значение false
106 Записывает в bUseRAWData значение false
107 Записывает в bUseSourceData значение false
109 Вызывает BoneIndicesArray.Empty(0)
110 Вызывает BoneSwitchArray.Empty(0)
111 Вызывает SkeletonToPoseBoneIndexArray.Empty(0)
112 Вызывает PoseToSkeletonBoneIndexArray.Empty(0)
113 Вызывает CompactPoseToSkeletonIndex.Empty(0)
114 Вызывает SkeletonToCompactPose.Empty(0)
115 Вызывает CompactPoseParentBones.Empty(0)
116 Вызывает VirtualBoneCompactPoseData.Empty(0)
117 Записывает в CurveFilter значение UE::Anim::FCurveFilter()
118 Записывает в CurveFlags значение UE::Anim::FBulkCurveFlags()
121 Вызывает RegenerateSerialNumber()
```

<a id="sym-1318573"></a>

## FBoneContainer::Initialize

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 129 · function

```
void FBoneContainer::Initialize(const UE::Anim::FCurveFilterSettings & InCurveFilterSettings)
```

AST с фрагментами · строки 129–266

```
131 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
132 Записывает в RefSkeleton значение nullptr
134 Фрагмент с неоднозначным синтаксисом — UObject* AssetObj =
135 Ветка препроцессора — #if WITH_EDITOR
136   Вызывает Asset.GetEvenIfUnreachable()
137   Ветка препроцессора — #else
138     Вызывает Asset.Get()
141 Объявляет — USkeletalMesh* AssetSkeletalMeshObj = Cast<USkeletalMesh>(AssetObj);
142 Объявляет — USkeleton* AssetSkeletonObj = nullptr;
144 Ветка препроцессора — #if DO_CHECK
145   Записывает в CalculatedForLOD значение InCurveFilterSettings.LODIndex
148 Если (AssetSkeletalMeshObj)
150   Записывает в RefSkeleton значение &AssetSkeletalMeshObj->GetRefSkeleton()
151   Записывает в AssetSkeletonObj значение AssetSkeletalMeshObj->GetSkeleton()
153 Иначе
155   Записывает в AssetSkeletonObj значение Cast<USkeleton>(AssetObj)
156   Если (AssetSkeletonObj)
158     Записывает в RefSkeleton значение &AssetSkeletonObj->GetReferenceSkeleton()
163 Вызывает check( AssetSkeletalMeshObj || AssetSkeletonObj )
165 Вызывает checkf( AssetSkeletonObj, TEXT("%s missing skeleton"), *GetNameSafe(AssetSkeletalMeshObj))
166 Вызывает check( RefSkeleton )
168 Записывает в AssetSkeleton значение AssetSkeletonObj
169 Записывает в AssetSkeletalMesh значение AssetSkeletalMeshObj
173 Объявляет — const int32 MaxBones = AssetSkeletonObj ? FMath::Max<int32>(RefSkeleton->GetNum(), AssetSkeletonObj->GetReferenceSkeleton().GetNum()) : RefSkeleton->GetNum();
176 Вызывает BoneSwitchArray.Init(false, MaxBones)
177 Объявляет — const int32 NumRequiredBones = BoneIndicesArray.Num();
178 Цикл — for(int32 Index=0; Index<NumRequiredBones; Index++)
180   Объявляет — const FBoneIndexType BoneIndex = BoneIndicesArray[Index];
181   Вызывает checkSlow( BoneIndex < MaxBones )
182   Записывает в BoneSwitchArray[BoneIndex] значение true
186 Вызывает SkeletonToPoseBoneIndexArray.Reset()
191 Если (AssetSkeletalMeshObj)
193   Вызывает RemapFromSkelMesh(*AssetSkeletalMeshObj, *AssetSkeletonObj)
196 Иначе
199   Вызывает RemapFromSkeleton(*AssetSkeletonObj)
203 Объявляет — int32 NumReqBones = BoneIndicesArray.Num();
204 Вызывает CompactPoseParentBones.Reset(NumReqBones)
206 Вызывает CompactPoseToSkeletonIndex.Reset(NumReqBones)
207 Вызывает CompactPoseToSkeletonIndex.AddUninitialized(NumReqBones)
209 Вызывает SkeletonToCompactPose.Reset(SkeletonToPoseBoneIndexArray.Num())
211 Вызывает VirtualBoneCompactPoseData.Reset(RefSkeleton->GetVirtualBoneRefData().Num())
213 Объявляет — TArray<int32>& MeshIndexToCompactPoseIndex = FBoneContainerScratchArea::Get().MeshIndexToCompactPoseIndex;
214 Вызывает MeshIndexToCompactPoseIndex.Reset(PoseToSkeletonBoneIndexArray.Num())
215 Вызывает MeshIndexToCompactPoseIndex.AddUninitialized(PoseToSkeletonBoneIndexArray.Num())
217 Перебор — for (int32& Item : MeshIndexToCompactPoseIndex)
219   Записывает в Item значение -1
222 Цикл — for (int32 CompactBoneIndex = 0; CompactBoneIndex < NumReqBones; ++CompactBoneIndex)
224   Объявляет — FBoneIndexType MeshPoseIndex = BoneIndicesArray[CompactBoneIndex];
225   Записывает в MeshIndexToCompactPoseIndex[MeshPoseIndex] значение CompactBoneIndex
228   Объявляет — const int32 ParentIndex = GetParentBoneIndex(MeshPoseIndex);
229   Объявляет — const int32 CompactParentIndex = ParentIndex == INDEX_NONE ? INDEX_NONE : MeshIndexToCompactPoseIndex[ParentIndex];
231   Вызывает CompactPoseParentBones.Add(FCompactPoseBoneIndex(CompactParentIndex))
234 Цикл — for (int32 CompactBoneIndex = 0; CompactBoneIndex < NumReqBones; ++CompactBoneIndex)
236   Объявляет — FBoneIndexType MeshPoseIndex = BoneIndicesArray[CompactBoneIndex];
237   Записывает в CompactPoseToSkeletonIndex[CompactBoneIndex] значение PoseToSkeletonBoneIndexArray[MeshPoseIndex]
241 Цикл — for (int32 SkeletonBoneIndex = 0; SkeletonBoneIndex < SkeletonToPoseBoneIndexArray.Num(); ++SkeletonBoneIndex)
243   Объявляет — int32 PoseBoneIndex = SkeletonToPoseBoneIndexArray[SkeletonBoneIndex];
244   Объявляет — int32 CompactIndex = (PoseBoneIndex != INDEX_NONE) ? MeshIndexToCompactPoseIndex[PoseBoneIndex] : INDEX_NONE;
245   Вызывает SkeletonToCompactPose.Add(FCompactPoseBoneIndex(CompactIndex))
248 Перебор — for (const FVirtualBoneRefData& VBRefBone : RefSkeleton->GetVirtualBoneRefData())
250   Объявляет — const int32 VBInd = MeshIndexToCompactPoseIndex[VBRefBone.VBRefSkelIndex];
251   Объявляет — const int32 SourceInd = MeshIndexToCompactPoseIndex[VBRefBone.SourceRefSkelIndex];
252   Объявляет — const int32 TargetInd = MeshIndexToCompactPoseIndex[VBRefBone.TargetRefSkelIndex];
254   Если ((VBInd != INDEX_NONE) && (SourceInd != INDEX_NONE) && (TargetInd != INDEX_NONE))
256     Вызывает VirtualBoneCompactPoseData.Add(FVirtualBoneCompactPoseData(FCompactPoseBoneIndex(VBInd), FCompactPoseBoneIndex(SourceInd), FCompactPoseBoneIndex(TargetInd)))
260 Вызывает CacheRequiredAnimCurves(InCurveFilterSettings)
263 Вызывает RetargetSourceCachedDataLUT.Reset()
265 Вызывает RegenerateSerialNumber()
```

<a id="sym-1318574"></a>

## FBoneContainer::CacheRequiredAnimCurves

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 268 · function

```
void FBoneContainer::CacheRequiredAnimCurves(const UE::Anim::FCurveFilterSettings & InCurveFilterSettings)
```

AST · строки 268–390

```
270 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
272 Вызывает CurveFilter.Empty()
273 Вызывает CurveFilter.SetFilterMode(InCurveFilterSettings.FilterMode)
275 Вызывает CurveFlags.Empty()
277 Если (USkeleton* Skeleton = AssetSkeleton.GetEvenIfUnreachable())
280   Объявляет — TArray<FName, TInlineAllocator<32>> FilterCurves;
281   Если (InCurveFilterSettings.FilterCurves)
283     Записывает в FilterCurves значение *InCurveFilterSettings.FilterCurves
286   Если (InCurveFilterSettings.FilterMode != UE::Anim::ECurveFilterMode::DisallowAll)
289     Вызывает Skeleton->ForEachCurveMetaData([this, &InCurveFilterSettings, &FilterCurves](const FName& InCurveName, const FCurveMetaData& InMetaData) { bool bBeingUsed = true; UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None; UE::Anim::ECurveFilterFlags FilterFlags = UE::Anim::ECurveFilterFlags::None; if(InMetaData.Type.bMaterial) { Flags |= UE::Anim::ECurveElementFlags::Material; } if(InMetaData.Type.bMorphtarget) { Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } const int32 Index = FilterCurves.IndexOfByKey(InCurveName); if(Index != INDEX_NONE) { FilterFlags |= UE::Anim::ECurveFilterFlags::Filtered; FilterCurves.RemoveAtSwap(Index, EAllowShrinking::No); } if (InMetaData.MaxLOD < InCurveFilterSettings.LODIndex) { bBeingUsed = false; } else if (InMetaData.LinkedBones.Num() > 0) { bBeingUsed = false; for (const FBoneReference& LinkedBoneReference : InMetaData.LinkedBones) { // when you enter first time, sometimes it does not have all info yet if (LinkedBoneReference.BoneIndex != INDEX_NONE && LinkedBoneReference.BoneName != NAME_None) { // this linked bone always use skeleton index ensure(LinkedBoneReference.bUseSkeletonIndex); // we want to make sure all the joints are removed from RequiredBones before removing this curve if (GetCompactPoseIndexFromSkeletonIndex(LinkedBoneReference.BoneIndex) != INDEX_NONE) { // still has some joint that matters, do not remove bBeingUsed = true; break; } } } } if (!bBeingUsed) { FilterFlags |= UE::Anim::ECurveFilterFlags::Disallowed; } if (FilterFlags != UE::Anim::ECurveFilterFlags::None) { // Add curve with any relevant flags to filter CurveFilter.Add(InCurveName, FilterFlags); } if(Flags != UE::Anim::ECurveElementFlags::None) { // Add curve with any relevant flags to bulk flags CurveFlags.Add(InCurveName, Flags); } })
355     Вызывает CurveFilter.AppendNames(FilterCurves)
359 Если (USkeletalMesh* SkeletalMesh = AssetSkeletalMesh.Get())
362   Если (const UAnimCurveMetaData* MetaDataUserData = SkeletalMesh->GetAssetUserData<UAnimCurveMetaData>())
364     Объявляет — UE::Anim::FBulkCurveFlags MeshCurveFlags;
367     Вызывает MetaDataUserData->ForEachCurveMetaData([&MeshCurveFlags](FName InCurveName, const FCurveMetaData& InCurveMetaData) { UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None; if(InCurveMetaData.Type.bMaterial) { Flags |= UE::Anim::ECurveElementFlags::Material; } if(InCurveMetaData.Type.bMorphtarget) { Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } if(Flags != UE::Anim::ECurveElementFlags::None) { MeshCurveFlags.Add(InCurveName, Flags); } })
385     Вызывает UE::Anim::FNamedValueArrayUtils::Union(CurveFlags, MeshCurveFlags)
389 Вызывает RegenerateSerialNumber()
```

<a id="sym-1318575"></a>

## FBoneContainer::CacheRequiredAnimCurves::__anonb49cc3df0102

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 290 · function

```
FBoneContainer::CacheRequiredAnimCurves::__anonb49cc3df0102(const FName& InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 290–352

```
289 Захват лямбды — [this, &InCurveFilterSettings, &FilterCurves]
291 Объявляет — bool bBeingUsed = true;
292 Объявляет — UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None;
293 Объявляет — UE::Anim::ECurveFilterFlags FilterFlags = UE::Anim::ECurveFilterFlags::None;
294 Если (InMetaData.Type.bMaterial)
296   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::Material
299 Если (InMetaData.Type.bMorphtarget)
301   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
304 Объявляет — const int32 Index = FilterCurves.IndexOfByKey(InCurveName);
305 Если (Index != INDEX_NONE)
307   Обновляет FilterFlags операцией |= с UE::Anim::ECurveFilterFlags::Filtered
308   Вызывает FilterCurves.RemoveAtSwap(Index, EAllowShrinking::No)
311 Если (InMetaData.MaxLOD < InCurveFilterSettings.LODIndex)
313   Записывает в bBeingUsed значение false
315 Иначе
315   Если (InMetaData.LinkedBones.Num() > 0)
317     Записывает в bBeingUsed значение false
318     Перебор — for (const FBoneReference& LinkedBoneReference : InMetaData.LinkedBones)
321       Если (LinkedBoneReference.BoneIndex != INDEX_NONE && LinkedBoneReference.BoneName != NAME_None)
324         Вызывает ensure(LinkedBoneReference.bUseSkeletonIndex)
326         Если (GetCompactPoseIndexFromSkeletonIndex(LinkedBoneReference.BoneIndex) != INDEX_NONE)
329           Записывает в bBeingUsed значение true
330           Выходит из ближайшего цикла или switch — break;
336 Если (!bBeingUsed)
338   Обновляет FilterFlags операцией |= с UE::Anim::ECurveFilterFlags::Disallowed
341 Если (FilterFlags != UE::Anim::ECurveFilterFlags::None)
344   Вызывает CurveFilter.Add(InCurveName, FilterFlags)
347 Если (Flags != UE::Anim::ECurveElementFlags::None)
350   Вызывает CurveFlags.Add(InCurveName, Flags)
```

<a id="sym-1318576"></a>

## FBoneContainer::CacheRequiredAnimCurves::__anonb49cc3df0202

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 368 · function

```
FBoneContainer::CacheRequiredAnimCurves::__anonb49cc3df0202(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 368–383

```
367 Захват лямбды — [&MeshCurveFlags]
369 Объявляет — UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None;
370 Если (InCurveMetaData.Type.bMaterial)
372   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::Material
374 Если (InCurveMetaData.Type.bMorphtarget)
376   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
379 Если (Flags != UE::Anim::ECurveElementFlags::None)
381   Вызывает MeshCurveFlags.Add(InCurveName, Flags)
```

<a id="sym-1318577"></a>

## FBoneContainer::RegenerateSerialNumber

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 392 · function

```
void FBoneContainer::RegenerateSerialNumber()
```

AST · строки 392–402

```
395 Операция — SerialNumber++
398 Если (SerialNumber == 0)
400   Операция — SerialNumber++
```

<a id="sym-1318578"></a>

## FBoneContainer::GetRetargetSourceCachedData

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 404 · function

```
const FRetargetSourceCachedData & FBoneContainer::GetRetargetSourceCachedData(const FName & InRetargetSourceName) const
```

Границы Ctags · строки 404–409

```
406 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
407 Объявляет — const TArray<FTransform>& RetargetTransforms = AssetSkeleton.GetEvenIfUnreachable()->GetRefLocalPoses(InRetargetSourceName);
408 Возвращает GetRetargetSourceCachedData(InRetargetSourceName, FSkeletonRemapping(), RetargetTransforms)
```

<a id="sym-1318579"></a>

## FBoneContainer::GetRetargetSourceCachedData

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 411 · function

```
const FRetargetSourceCachedData & FBoneContainer::GetRetargetSourceCachedData(const FName & InSourceName,const FSkeletonRemapping & InRemapping,const TArray<FTransform> & InRetargetTransforms) const
```

Границы Ctags · строки 411–504

```
416 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
418 Объявляет — const USkeleton* SourceSkeleton = InRemapping.IsValid() ? InRemapping.GetSourceSkeleton().Get() : AssetSkeleton.Get();
419 Вызывает check(SourceSkeleton)
422 Объявляет — FName RetargetSourceKey = InSourceName;
423 Если (!SourceSkeleton->AnimRetargetSources.Contains(InSourceName))
425   Записывает в RetargetSourceKey значение NAME_None
429 Объявляет — FRetargetSourceCachedDataKey LUTKey(Cast<UObject>(SourceSkeleton), RetargetSourceKey);
430 Объявляет — FRetargetSourceCachedData* RetargetSourceCachedData = RetargetSourceCachedDataLUT.Find(LUTKey);
431 Если (!RetargetSourceCachedData)
433   Записывает в RetargetSourceCachedData значение &RetargetSourceCachedDataLUT.Add(LUTKey)
437   Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = InRetargetTransforms;
438   Объявляет — const TArray<FTransform>& PlayingOnRefSkeleton = GetRefPoseArray();
439   Объявляет — const int32 CompactPoseNumBones = GetCompactPoseNumBones();
441   Вызывает RetargetSourceCachedData->CompactPoseIndexToOrientAndScaleIndex.Reset()
443   Цикл — for (int32 CompactBoneIndex = 0; CompactBoneIndex < CompactPoseNumBones; CompactBoneIndex++)
445     Объявляет — const int32 TargetSkeletonBoneIndex = CompactPoseToSkeletonIndex[CompactBoneIndex];
446     Объявляет — const int32 SourceSkeletonBoneIndex = InRemapping.IsValid() ? InRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex) : TargetSkeletonBoneIndex;
449     Объявляет — const bool bUseSourceRetargetModes = AssetSkeleton.GetEvenIfUnreachable()->GetUseRetargetModesFromCompatibleSkeleton();
450     Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, AssetSkeleton.GetEvenIfUnreachable(), bDisableRetargeting);
458     Если (RetargetMode == EBoneTranslationRetargetingMode::OrientAndScale)
460       Если (AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
462         Объявляет — const FVector SourceSkelTrans = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation();
463         Объявляет — FVector TargetSkelTrans;
464         Если (RefPoseOverride.IsValid())
466           Записывает в TargetSkelTrans значение RefPoseOverride->RefBonePoses[BoneIndicesArray[CompactBoneIndex]].GetTranslation()
468         Иначе
470           Записывает в TargetSkelTrans значение PlayingOnRefSkeleton[BoneIndicesArray[CompactBoneIndex]].GetTranslation()
474         Если (!SourceSkelTrans.Equals(TargetSkelTrans, BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION))
476           Объявляет — const float SourceSkelTransLength = SourceSkelTrans.Size();
477           Объявляет — const float TargetSkelTransLength = TargetSkelTrans.Size();
480           Если (!FMath::IsNearlyZero(SourceSkelTransLength * TargetSkelTransLength))
482             Объявляет — const FVector SourceSkelTransDir = SourceSkelTrans / SourceSkelTransLength;
483             Объявляет — const FVector TargetSkelTransDir = TargetSkelTrans / TargetSkelTransLength;
485             Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(SourceSkelTransDir, TargetSkelTransDir);
486             Объявляет — const float Scale = TargetSkelTransLength / SourceSkelTransLength;
487             Объявляет — const int32 OrientAndScaleIndex = RetargetSourceCachedData->OrientAndScaleData.Add(FOrientAndScaleRetargetingCachedData(DeltaRotation, Scale, SourceSkelTrans, TargetSkelTrans));
490             Если (RetargetSourceCachedData->CompactPoseIndexToOrientAndScaleIndex.Num() == 0)
492               Вызывает RetargetSourceCachedData->CompactPoseIndexToOrientAndScaleIndex.Init(INDEX_NONE, CompactPoseNumBones)
495             Записывает в RetargetSourceCachedData->CompactPoseIndexToOrientAndScaleIndex[CompactBoneIndex] значение OrientAndScaleIndex
503 Возвращает *RetargetSourceCachedData
```

<a id="sym-1318580"></a>

## FBoneContainer::GetPoseBoneIndexForBoneName

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 506 · function

```
int32 FBoneContainer::GetPoseBoneIndexForBoneName(const FName & BoneName) const
```

AST · строки 506–510

```
508 Вызывает checkSlow( IsValid() )
509 Возвращает RefSkeleton->FindBoneIndex(BoneName)
```

<a id="sym-1318581"></a>

## FBoneContainer::GetParentBoneIndex

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 512 · function

```
int32 FBoneContainer::GetParentBoneIndex(const int32 BoneIndex) const
```

AST · строки 512–517

```
514 Вызывает checkSlow( IsValid() )
515 Вызывает checkSlow(BoneIndex != INDEX_NONE)
516 Возвращает RefSkeleton->GetParentIndex(BoneIndex)
```

<a id="sym-1318582"></a>

## FBoneContainer::GetParentBoneIndex

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 519 · function

```
FCompactPoseBoneIndex FBoneContainer::GetParentBoneIndex(const FCompactPoseBoneIndex & BoneIndex) const
```

AST · строки 519–524

```
521 Вызывает checkSlow(IsValid())
522 Вызывает checkSlow(BoneIndex != INDEX_NONE)
523 Возвращает CompactPoseParentBones[BoneIndex.GetInt()]
```

<a id="sym-1318583"></a>

## FBoneContainer::GetDepthBetweenBones

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 526 · function

```
int32 FBoneContainer::GetDepthBetweenBones(const int32 BoneIndex,const int32 ParentBoneIndex) const
```

AST · строки 526–531

```
528 Вызывает checkSlow( IsValid() )
529 Вызывает checkSlow( BoneIndex != INDEX_NONE )
530 Возвращает RefSkeleton->GetDepthBetweenBones(BoneIndex, ParentBoneIndex)
```

<a id="sym-1318584"></a>

## FBoneContainer::BoneIsChildOf

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 533 · function

```
bool FBoneContainer::BoneIsChildOf(const int32 BoneIndex,const int32 ParentBoneIndex) const
```

AST · строки 533–538

```
535 Вызывает checkSlow( IsValid() )
536 Вызывает checkSlow( (BoneIndex != INDEX_NONE) && (ParentBoneIndex != INDEX_NONE) )
537 Возвращает RefSkeleton->BoneIsChildOf(BoneIndex, ParentBoneIndex)
```

<a id="sym-1318585"></a>

## FBoneContainer::BoneIsChildOf

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 540 · function

```
bool FBoneContainer::BoneIsChildOf(const FCompactPoseBoneIndex & BoneIndex,const FCompactPoseBoneIndex & ParentBoneIndex) const
```

AST · строки 540–562

```
542 Вызывает checkSlow(IsValid())
543 Вызывает checkSlow((BoneIndex != INDEX_NONE) && (ParentBoneIndex != INDEX_NONE))
547 Если (BoneIndex > ParentBoneIndex)
549   Объявляет — FCompactPoseBoneIndex SearchBoneIndex = GetParentBoneIndex(BoneIndex);
550   Тело цикла — do
552     Если (SearchBoneIndex == ParentBoneIndex)
554       Возвращает true
556     Записывает в SearchBoneIndex значение GetParentBoneIndex(SearchBoneIndex)
550   Условие продолжения — (SearchBoneIndex != INDEX_NONE)
561 Возвращает false
```

<a id="sym-1318586"></a>

## FBoneContainer::RemapFromSkelMesh

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 564 · function

```
void FBoneContainer::RemapFromSkelMesh(USkeletalMesh const & SourceSkeletalMesh,USkeleton & TargetSkeleton)
```

AST · строки 564–574

```
566 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
568 Объявляет — const FSkeletonToMeshLinkup& LinkupTable = TargetSkeleton.FindOrAddMeshLinkupData(&SourceSkeletalMesh);
572 Записывает в SkeletonToPoseBoneIndexArray значение LinkupTable.SkeletonToMeshTable
573 Записывает в PoseToSkeletonBoneIndexArray значение LinkupTable.MeshToSkeletonTable
```

<a id="sym-1318587"></a>

## FBoneContainer::RemapFromSkeleton

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 576 · function

```
void FBoneContainer::RemapFromSkeleton(USkeleton const & SourceSkeleton)
```

AST · строки 576–589

```
578 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/BoneContainer"))
580 Вызывает SkeletonToPoseBoneIndexArray.Init(INDEX_NONE, SourceSkeleton.GetRefLocalPoses().Num())
581 Цикл — for(int32 Index=0; Index<BoneIndicesArray.Num(); Index++)
583   Объявляет — int32 const & PoseBoneIndex = BoneIndicesArray[Index];
584   Записывает в SkeletonToPoseBoneIndexArray[PoseBoneIndex] значение PoseBoneIndex
588 Записывает в PoseToSkeletonBoneIndexArray значение SkeletonToPoseBoneIndexArray
```

<a id="sym-1318588"></a>

## FBoneContainer::GetUIDToArrayLookupTable

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 591 · function

```
TArray<uint16> const & FBoneContainer::GetUIDToArrayLookupTable() const
```

Границы Ctags · строки 591–595

```
593 Объявляет — static TArray<uint16> Dummy;
594 Возвращает Dummy
```

<a id="sym-1318589"></a>

## FBoneContainer::GetUIDToArrayIndexLookupTableValidCount

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 597 · function

```
int32 FBoneContainer::GetUIDToArrayIndexLookupTableValidCount() const
```

AST · строки 597–600

```
599 Возвращает 0
```

<a id="sym-1318590"></a>

## FBoneContainer::GetUIDToCurveTypeLookupTable

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 602 · function

```
TArray<FAnimCurveType> const & FBoneContainer::GetUIDToCurveTypeLookupTable() const
```

Границы Ctags · строки 602–606

```
604 Объявляет — static TArray<FAnimCurveType> Dummy;
605 Возвращает Dummy
```

<a id="sym-1318591"></a>

## FBoneContainer::GetUIDToArrayLookupTableBackup

Source/Runtime/Engine/Private/BoneContainer.cpp, строка 608 · function

```
TArray<SmartName::UID_Type> const & FBoneContainer::GetUIDToArrayLookupTableBackup() const
```

Границы Ctags · строки 608–612

```
610 Объявляет — static TArray<SmartName::UID_Type> Dummy;
611 Возвращает Dummy
```

<a id="sym-1318592"></a>

## UBookMark::UBookMark

Source/Runtime/Engine/Private/BookMark.cpp, строка 8 · function

```
UBookMark::UBookMark(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1318593"></a>

## UBookMark2D::UBookMark2D

Source/Runtime/Engine/Private/BookMark.cpp, строка 13 · function

```
UBookMark2D::UBookMark2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1318594"></a>

## BrushUtils::CanDeleteOrReplaceCommon

Source/Runtime/Engine/Private/Brush.cpp, строка 42 · function

```
bool BrushUtils::CanDeleteOrReplaceCommon(const ABrush * InActor,FText & OutReason)
```

AST · строки 42–51

```
44 Если (FActorEditorUtils::IsABuilderBrush(InActor))
46   Записывает в OutReason значение NSLOCTEXT("Brush", "CanDeleteOrReplace_Error_BuilderBrush", "Can't delete or replace a builder brush.")
47   Возвращает false
50 Возвращает true
```

<a id="sym-1318595"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Brush.cpp, строка 65 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBrush,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318596"></a>

## ABrush::ABrush

Source/Runtime/Engine/Private/Brush.cpp, строка 67 · function

```
ABrush::ABrush(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–82

```
68 Инициализирует — : Super(ObjectInitializer)
70 Записывает в BrushComponent значение CreateDefaultSubobject<UBrushComponent>(TEXT("BrushComponent0"))
71 Записывает в BrushComponent->Mobility значение EComponentMobility::Static
72 Вызывает BrushComponent->SetGenerateOverlapEvents(false)
73 Вызывает BrushComponent->SetCanEverAffectNavigation(false)
75 Записывает в RootComponent значение BrushComponent
77 Вызывает SetHidden(true)
78 Записывает в bNotForClientOrServer значение false
79 Вызывает SetCanBeDamaged(false)
80 Записывает в bCollideWhenPlacing значение true
81 Записывает в SpawnCollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding
```

<a id="sym-1318597"></a>

## ABrush::PostEditMove

Source/Runtime/Engine/Private/Brush.cpp, строка 85 · function

```
void ABrush::PostEditMove(bool bFinished)
```

AST · строки 85–95

```
87 Записывает в bInManipulation значение !bFinished
89 Если ( BrushComponent )
91   Вызывает BrushComponent->ReregisterComponent()
94 Вызывает Super::PostEditMove(bFinished)
```

<a id="sym-1318598"></a>

## ABrush::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Brush.cpp, строка 97 · function

```
void ABrush::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 97–107

```
101 Если (BrushComponent && PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetName() == TEXT("RelativeScale3D"))
103   Вызывает BrushComponent->RequestUpdateBrushCollision()
106 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1318599"></a>

## ABrush::GetCustomIconName

Source/Runtime/Engine/Private/Brush.cpp, строка 109 · function

```
FName ABrush::GetCustomIconName() const
```

AST · строки 109–123

```
111 Если (BrushType == Brush_Add)
113   Объявляет — static const FName AdditiveIconName("ClassIcon.BrushAdditive");
114   Возвращает AdditiveIconName
116 Иначе
116   Если (BrushType == Brush_Subtract)
118     Объявляет — static const FName SubtactiveIconName("ClassIcon.BrushSubtractive");
119     Возвращает SubtactiveIconName
122 Возвращает NAME_None
```

<a id="sym-1318600"></a>

## ABrush::PostEditChangeProperty

Source/Runtime/Engine/Private/Brush.cpp, строка 125 · function

```
void ABrush::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 125–156

```
127 Если (Brush)
129   Вызывает Brush->BuildBound()
132 Объявляет — bool bIsBuilderBrush = FActorEditorUtils::IsABuilderBrush( this );
133 Если (!bIsBuilderBrush && (BrushType == Brush_Default))
136   Записывает в BrushType значение Brush_Add
138 Иначе
138   Если (bIsBuilderBrush && (BrushType != Brush_Default))
141     Записывает в BrushType значение Brush_Default
144 Если (!bSuppressBSPRegeneration && IsStaticBrush() && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive && GUndo)
147   Объявляет — static const FName ActorLabelName("ActorLabel");
148   Если (!PropertyChangedEvent.Property || PropertyChangedEvent.Property->GetFName() != ActorLabelName)
151     Вызывает GEditor->RebuildAlteredBSP()
155 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1318601"></a>

## ABrush::CopyPosRotScaleFrom

Source/Runtime/Engine/Private/Brush.cpp, строка 158 · function

```
void ABrush::CopyPosRotScaleFrom(ABrush * Other)
```

AST · строки 158–176

```
160 Вызывает check(BrushComponent)
161 Вызывает check(Other)
162 Вызывает check(Other->BrushComponent)
164 Вызывает SetActorLocationAndRotation(Other->GetActorLocation(), Other->GetActorRotation(), false)
165 Если ( GetRootComponent() != NULL )
167   Вызывает SetPivotOffset(Other->GetPivotOffset())
170 Если (Brush)
172   Вызывает Brush->BuildBound()
175 Вызывает ReregisterAllComponents()
```

<a id="sym-1318602"></a>

## ABrush::NeedsRebuild

Source/Runtime/Engine/Private/Brush.cpp, строка 178 · function

```
bool ABrush::NeedsRebuild(TArray<TWeakObjectPtr<ULevel>> * OutLevels)
```

AST · строки 178–188

```
180 Вызывает LevelsToRebuild.RemoveAllSwap([](const TWeakObjectPtr<ULevel>& Level) { return !Level.IsValid(); })
182 Если (OutLevels)
184   Записывает в *OutLevels значение LevelsToRebuild
187 Возвращает (LevelsToRebuild.Num() > 0)
```

<a id="sym-1318603"></a>

## ABrush::NeedsRebuild::__anon2b5c51bc0102

Source/Runtime/Engine/Private/Brush.cpp, строка 180 · function

```
ABrush::NeedsRebuild::__anon2b5c51bc0102(const TWeakObjectPtr<ULevel>& Level)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — []
180 Возвращает !Level.IsValid()
```

<a id="sym-1318604"></a>

## ABrush::SetNeedRebuild

Source/Runtime/Engine/Private/Brush.cpp, строка 190 · function

```
void ABrush::SetNeedRebuild(ULevel * InLevel)
```

AST · строки 190–196

```
192 Если (InLevel)
194   Вызывает LevelsToRebuild.AddUnique(InLevel)
```

<a id="sym-1318605"></a>

## ABrush::CanEverAffectBSP

Source/Runtime/Engine/Private/Brush.cpp, строка 198 · function

```
bool ABrush::CanEverAffectBSP() const
```

AST · строки 198–201

```
200 Возвращает !(IsVolumeBrush() || FActorEditorUtils::IsABuilderBrush(this))
```

<a id="sym-1318606"></a>

## ABrush::ShouldExportStaticNavigableGeometry

Source/Runtime/Engine/Private/Brush.cpp, строка 203 · function

```
bool ABrush::ShouldExportStaticNavigableGeometry() const
```

AST · строки 203–231

```
205 Если (BrushComponent)
207   Если (!CanEverAffectBSP())
209     Возвращает false
216   Если (!IsStaticBrush())
218     Возвращает false
222   Если (!(BrushNavmeshGenerationCVars::bForceNavmeshGenerationOnStaticBrush || BrushComponent->CanEverAffectNavigation()))
224     Возвращает false
227   Возвращает true
230 Возвращает false
```

<a id="sym-1318607"></a>

## ABrush::InitPosRotScale

Source/Runtime/Engine/Private/Brush.cpp, строка 233 · function

```
void ABrush::InitPosRotScale()
```

AST · строки 233–239

```
235 Вызывает check(BrushComponent)
237 Вызывает SetActorLocationAndRotation(FVector::ZeroVector, FQuat::Identity, false)
238 Вызывает SetPivotOffset( FVector::ZeroVector )
```

<a id="sym-1318608"></a>

## ABrush::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/Brush.cpp, строка 241 · function

```
void ABrush::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 241–272

```
243 Если (IsTemporarilyHiddenInEditor() != bIsHidden)
245   Вызывает Super::SetIsTemporarilyHiddenInEditor(bIsHidden)
247   Объявляет — ULevel* Level = GetLevel();
248   Объявляет — UModel* Model = Level ? ToRawPtr(Level->Model) : nullptr;
250   Если (Level && Model)
252     Объявляет — bool bAnySurfaceWasFound = false;
253     Цикл — for (int32 SurfIndex = 0; SurfIndex < Model->Surfs.Num(); ++SurfIndex)
255       Объявляет — FBspSurf &Surf = Model->Surfs[SurfIndex ];
257       Если (Surf.Actor == this)
259         Вызывает Model->ModifySurf( SurfIndex , false )
260         Записывает в bAnySurfaceWasFound значение true
261         Записывает в Surf.bHiddenEdTemporary значение bIsHidden
265     Если (bAnySurfaceWasFound)
267       Вызывает Level->UpdateModelComponents()
268       Вызывает Level->InvalidateModelSurface()
```

<a id="sym-1318609"></a>

## ABrush::SetIsHiddenEdLayer

Source/Runtime/Engine/Private/Brush.cpp, строка 274 · function

```
bool ABrush::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

AST · строки 274–301

```
276 Если (Super::SetIsHiddenEdLayer(bIsHiddenEdLayer))
278   Объявляет — ULevel* Level = GetLevel();
279   Объявляет — UModel* Model = Level ? ToRawPtr(Level->Model) : nullptr;
280   Если (Level && Model)
282     Объявляет — bool bAnySurfaceWasFound = false;
283     Перебор — for (FBspSurf& Surf : Model->Surfs)
285       Если (Surf.Actor == this)
287         Записывает в Surf.bHiddenEdLayer значение bIsHiddenEdLayer
288         Записывает в bAnySurfaceWasFound значение true
292     Если (bAnySurfaceWasFound)
294       Вызывает Level->UpdateModelComponents()
295       Записывает в Model->InvalidSurfaces значение true
298   Возвращает true
300 Возвращает false
```

<a id="sym-1318610"></a>

## ABrush::SupportsLayers

Source/Runtime/Engine/Private/Brush.cpp, строка 303 · function

```
bool ABrush::SupportsLayers() const
```

AST · строки 303–306

```
305 Возвращает !FActorEditorUtils::IsABuilderBrush(this) && Super::SupportsLayers()
```

<a id="sym-1318611"></a>

## ABrush::SupportsExternalPackaging

Source/Runtime/Engine/Private/Brush.cpp, строка 308 · function

```
bool ABrush::SupportsExternalPackaging() const
```

AST · строки 308–312

```
311 Возвращает GetClass() != ABrush::StaticClass() && Super::SupportsExternalPackaging()
```

<a id="sym-1318612"></a>

## ABrush::CanDeleteSelectedActor

Source/Runtime/Engine/Private/Brush.cpp, строка 314 · function

```
bool ABrush::CanDeleteSelectedActor(FText & OutReason) const
```

AST · строки 314–322

```
316 Если (!Super::CanDeleteSelectedActor(OutReason))
318   Возвращает false
321 Возвращает BrushUtils::CanDeleteOrReplaceCommon(this, OutReason)
```

<a id="sym-1318613"></a>

## ABrush::CanReplaceSelectedActor

Source/Runtime/Engine/Private/Brush.cpp, строка 324 · function

```
bool ABrush::CanReplaceSelectedActor(FText & OutReason) const
```

AST · строки 324–332

```
326 Если (!Super::CanReplaceSelectedActor(OutReason))
328   Возвращает false
331 Возвращает BrushUtils::CanDeleteOrReplaceCommon(this, OutReason)
```

<a id="sym-1318614"></a>

## ABrush::IsActorLabelEditable

Source/Runtime/Engine/Private/Brush.cpp, строка 334 · function

```
bool ABrush::IsActorLabelEditable() const
```

AST · строки 334–342

```
336 Если (!Super::IsActorLabelEditable())
338   Возвращает false
341 Возвращает !FActorEditorUtils::IsABuilderBrush(this)
```

<a id="sym-1318615"></a>

## ABrush::PostLoad

Source/Runtime/Engine/Private/Brush.cpp, строка 344 · function

```
void ABrush::PostLoad()
```

AST · строки 344–417

```
346 Вызывает Super::PostLoad()
348 Если (BrushBuilder && BrushBuilder->GetOuter() != this)
350   Записывает в BrushBuilder значение DuplicateObject<UBrushBuilder>(BrushBuilder, this)
354 Если ( Brush && Brush->Polys )
356   Если ( IsStaticBrush() )
358     Цикл — for( int32 PolyIndex = 0 ; PolyIndex < Brush->Polys->Element.Num() ; ++PolyIndex )
360       Объявляет — FPoly& CurrentPoly = Brush->Polys->Element[PolyIndex];
361       Если ( !CurrentPoly.Material )
363         Записывает в CurrentPoly.Material значение UMaterial::GetDefaultMaterial(MD_Surface)
368   Ветка препроцессора — #if WITH_EDITOR
370     Если (BrushComponent)
372       Если (!BrushComponent->Brush)
374         Вызывает UE_LOGF(LogBrush, Warning, "Component inside %ls had missing brush, but actor had it. " "This should not happen. Resave package '%ls' to remove this warning.", *GetNameSafe(this), *GetNameSafe(GetPackage()))
377         Записывает в BrushComponent->Brush значение Brush
383     Перебор — for(FPoly& Poly : Brush->Polys->Element)
385       Объявляет — FVector3f Normal = Poly.Normal;
386       Если (!Poly.CalcNormal())
388         Если (!Poly.Normal.Equals(Normal))
390           Вызывает UE_LOGF(LogBrush, Log, "%ls had invalid poly normals which have been fixed. Resave the level '%ls' to remove this warning.", *Brush->GetName(), *GetLevel()->GetOuter()->GetName())
391           Если (IsStaticBrush())
393             Вызывает UE_LOGF(LogBrush, Log, "%ls had invalid poly normals which have been fixed. Resave the level '%ls' to remove this warning.", *Brush->GetName(), *GetLevel()->GetOuter()->GetName())
396             Вызывает SetNeedRebuild(GetLevel())
405   Если (Brush->Polys->GetOuter() == this)
408     Вызывает Brush->Polys->ConditionalPostLoad()
409     Вызывает Brush->Polys->Rename(*Brush->Polys->GetName(), Brush)
413 Если ( BrushComponent && !BrushComponent->BrushBodySetup )
415   Вызывает UE_LOGF(LogPhysics, Log, "%ls does not have BrushBodySetup. No collision.", *GetName())
```

<a id="sym-1318616"></a>

## ABrush::Destroyed

Source/Runtime/Engine/Private/Brush.cpp, строка 419 · function

```
void ABrush::Destroyed()
```

AST · строки 419–428

```
421 Вызывает Super::Destroyed()
423 Если (GIsEditor && IsStaticBrush() && !GetWorld()->IsGameWorld())
426   Вызывает SetNeedRebuild(GetLevel())
```

<a id="sym-1318617"></a>

## ABrush::PostRegisterAllComponents

Source/Runtime/Engine/Private/Brush.cpp, строка 430 · function

```
void ABrush::PostRegisterAllComponents()
```

AST · строки 430–438

```
432 Вызывает Super::PostRegisterAllComponents()
434 Если ( GIsEditor )
436   Вызывает OnBrushRegistered.Broadcast(this)
```

<a id="sym-1318618"></a>

## ABrush::IsLevelBoundsRelevant

Source/Runtime/Engine/Private/Brush.cpp, строка 441 · function

```
bool ABrush::IsLevelBoundsRelevant() const
```

AST · строки 441–446

```
444 Объявляет — ULevel* Level = GetLevel();
445 Возвращает (Level && this != Level->Actors[1].Get())
```

<a id="sym-1318619"></a>

## ABrush::IsComponentRelevantForNavigation

Source/Runtime/Engine/Private/Brush.cpp, строка 448 · function

```
bool ABrush::IsComponentRelevantForNavigation(UActorComponent * Component) const
```

AST · строки 448–462

```
450 Если (BrushComponent && BrushComponent == Component)
455   Если (IsStaticBrush())
457     Возвращает false
461 Возвращает Super::IsComponentRelevantForNavigation(Component)
```

<a id="sym-1318620"></a>

## ABrush::RebuildNavigationData

Source/Runtime/Engine/Private/Brush.cpp, строка 464 · function

```
void ABrush::RebuildNavigationData()
```

AST · строки 464–467

```
465 Пустое тело функции.
```

<a id="sym-1318621"></a>

## ABrush::GetWireColor

Source/Runtime/Engine/Private/Brush.cpp, строка 469 · function

```
FColor ABrush::GetWireColor() const
```

AST · строки 469–493

```
471 Объявляет — FColor Color = GEngine->C_BrushWire;
473 Если ( IsStaticBrush() )
475   Записывает в Color значение bColored ? BrushColor : BrushType == Brush_Subtract ? GEngine->C_SubtractWire : BrushType != Brush_Add ? GEngine->C_BrushWire : (PolyFlags & PF_Portal) ? GEngine->C_SemiSolidWire : (PolyFlags & PF_NotSolid) ? GEngine->C_NonSolidWire : (PolyFlags & PF_Semisolid) ? GEngine->C_ScaleBoxHi : GEngine->C_AddWire
483 Иначе
483   Если ( IsVolumeBrush() )
485     Записывает в Color значение bColored ? BrushColor : GEngine->C_Volume
487   Иначе
487     Если ( IsBrushShape() )
489       Записывает в Color значение bColored ? BrushColor : GEngine->C_BrushShape
492 Возвращает Color
```

<a id="sym-1318622"></a>

## ABrush::IsStaticBrush

Source/Runtime/Engine/Private/Brush.cpp, строка 495 · function

```
bool ABrush::IsStaticBrush() const
```

AST · строки 495–498

```
497 Возвращает BrushComponent && (BrushComponent->Mobility == EComponentMobility::Static)
```

<a id="sym-1318623"></a>

## ABrush::Modify

Source/Runtime/Engine/Private/Brush.cpp, строка 501 · function

```
bool ABrush::Modify(bool bAlwaysMarkDirty)
```

AST · строки 501–510

```
503 Объявляет — bool bSavedToTransactionBuffer = Super::Modify(bAlwaysMarkDirty);
505 Если (Brush)
507   Записывает в bSavedToTransactionBuffer значение Brush->Modify(bAlwaysMarkDirty) || bSavedToTransactionBuffer
509 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1318624"></a>

## UBrushBuilder::UBrushBuilder

Source/Runtime/Engine/Private/BrushBuilder.cpp, строка 14 · function

```
UBrushBuilder::UBrushBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в BitmapFilename значение TEXT("BBGeneric")
18 Записывает в ToolTip значение TEXT("BrushBuilderName_Generic")
19 Записывает в NotifyBadParams значение true
```

<a id="sym-1318625"></a>

## ABrushShape::ABrushShape

Source/Runtime/Engine/Private/BrushShape.cpp, строка 10 · function

```
ABrushShape::ABrushShape(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
14 Записывает в GetBrushComponent()->AlwaysLoadOnClient значение true
15 Записывает в GetBrushComponent()->AlwaysLoadOnServer значение false
```

<a id="sym-1318626"></a>

## FBufferVisualizationData::Initialize

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 29 · function

```
void FBufferVisualizationData::Initialize()
```

AST · строки 29–89

```
31 Если (!bIsInitialized)
33   Если (AllowDebugViewmodes())
35     Вызывает check(MaterialMap.Num() == 0)
36     Вызывает check(MaterialMapFromMaterialName.Num() == 0)
38     Объявляет — const FConfigSection* MaterialSection = GConfig->GetSection( TEXT("Engine.BufferVisualizationMaterials"), false, GEngineIni );
40     Если (MaterialSection != NULL)
42       Цикл — for (FConfigSection::TConstIterator It(*MaterialSection); It; ++It)
44         Объявляет — FString EnabledCVar;
45         Если (FParse::Value(*It.Value().GetValue(), TEXT("Display="), EnabledCVar, true))
47           Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*EnabledCVar);
48           Если (CVar && !CVar->GetBool())
50             Переходит к следующей итерации — continue;
54         Объявляет — FString MaterialName;
55         Если ( FParse::Value( *It.Value().GetValue(), TEXT("Material="), MaterialName, true ) )
57           Объявляет — UMaterialInterface* Material = LoadObject<UMaterialInterface>(NULL, *MaterialName);
59           Если (Material)
61             Объявляет — FText DisplayName;
62             Вызывает FParse::Value(*It.Value().GetValue(), TEXT("Name="), DisplayName, TEXT("Engine.BufferVisualizationMaterials"))
64             Объявляет — bool bApplyAutoExposure = false;
65             Вызывает FParse::Bool(*It.Value().GetValue(), TEXT("ApplyAutoExposure="), bApplyAutoExposure)
67             Объявляет — bool bEnableOnMobile = true;
68             Вызывает FParse::Bool(*It.Value().GetValue(), TEXT("EnableOnMobile="), bEnableOnMobile)
70             Вызывает Material->AddToRoot()
71             Объявляет — Record& Rec = MaterialMap.Add(It.Key(), Record());
72             Записывает в Rec.Name значение It.Key().GetPlainNameString()
73             Записывает в Rec.Material значение Material
74             Записывает в Rec.bApplyAutoExposure значение bApplyAutoExposure
75             Записывает в Rec.DisplayName значение DisplayName
76             Записывает в Rec.bEnableOnMobile значение bEnableOnMobile
78             Вызывает MaterialMapFromMaterialName.Add(Material->GetFName(), Rec)
84     Вызывает ConfigureConsoleCommand()
87   Записывает в bIsInitialized значение true
```

<a id="sym-1318627"></a>

## FBufferVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 91 · function

```
void FBufferVisualizationData::ConfigureConsoleCommand()
```

AST · строки 91–131

```
93 Операция — struct Local { FString& Message; Local(FString& OutString) : Message(OutString) { } void ProcessValue(const FString& InMaterialName, const UMaterialInterface* InMaterial, const FText& InDisplayName) { Message += FString("\n  "); Message += InMaterialName; } }
109 Объявляет — FString AvailableVisualizationMaterials;
110 Объявляет — Local It(AvailableVisualizationMaterials);
111 Вызывает IterateOverAvailableMaterials(It)
113 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("When the viewport view-mode is set to 'Buffer Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
114 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationMaterials
116 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetVisualizationTargetConsoleCommandName(), TEXT(""), *ConsoleDocumentationVisualizationMode, ECVF_Cheat)
122 Записывает в ConsoleDocumentationOverviewTargets значение TEXT("Specify the list of post process materials that can be used in the buffer visualization overview. Put nothing between the commas to leave a gap.\n\n\tChoose from:\n")
123 Обновляет ConsoleDocumentationOverviewTargets операцией += с AvailableVisualizationMaterials
125 Вызывает IConsoleManager::Get().RegisterConsoleVariable( TEXT("r.BufferVisualizationOverviewTargets"), TEXT("BaseColor,Specular,SubsurfaceColor,WorldNormal,SeparateTranslucencyRGB,,,WorldTangent,SeparateTranslucencyA,,,Opacity,SceneDepth,Roughness,Metallic,ShadingModel,,SceneDepthWorldUnits,SceneColor,PreTonemapHDRColor,PostTonemapHDRColor"), *ConsoleDocumentationOverviewTargets, ECVF_Default )
```

<a id="sym-1318628"></a>

## FBufferVisualizationData::ConfigureConsoleCommand::Local::Local

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 97 · function

```
FBufferVisualizationData::ConfigureConsoleCommand::Local::Local(FString & OutString)
```

AST · строки 97–100

```
98 Инициализирует — : Message(OutString)
99 Пустое тело функции.
```

<a id="sym-1318629"></a>

## FBufferVisualizationData::ConfigureConsoleCommand::Local::ProcessValue

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 102 · function

```
void FBufferVisualizationData::ConfigureConsoleCommand::Local::ProcessValue(const FString & InMaterialName,const UMaterialInterface * InMaterial,const FText & InDisplayName)
```

AST · строки 102–106

```
104 Обновляет Message операцией += с FString("\n  ")
105 Обновляет Message операцией += с InMaterialName
```

<a id="sym-1318630"></a>

## FBufferVisualizationData::GetRecord

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 133 · function

```
const FBufferVisualizationData::Record * FBufferVisualizationData::GetRecord(FName InMaterialName) const
```

AST · строки 133–153

```
136 Если (const Record* Result = MaterialMap.Find(InMaterialName))
138   Возвращает Result
144 Иначе
144   Если (const Record* ResultFromMaterialName = MaterialMapFromMaterialName.Find(InMaterialName))
146     Возвращает ResultFromMaterialName
149   Иначе
151     Возвращает nullptr
```

<a id="sym-1318631"></a>

## FBufferVisualizationData::GetMaterial

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 155 · function

```
UMaterialInterface * FBufferVisualizationData::GetMaterial(FName InMaterialName) const
```

AST · строки 155–165

```
157 Если (const Record* Result = GetRecord(InMaterialName))
159   Возвращает Result->Material
161 Иначе
163   Возвращает nullptr
```

<a id="sym-1318632"></a>

## FBufferVisualizationData::GetMaterialApplyAutoExposure

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 167 · function

```
bool FBufferVisualizationData::GetMaterialApplyAutoExposure(FName InMaterialName) const
```

AST · строки 167–177

```
169 Если (const Record* Result = GetRecord(InMaterialName))
171   Возвращает Result->bApplyAutoExposure
173 Иначе
175   Возвращает false
```

<a id="sym-1318633"></a>

## FBufferVisualizationData::GetMaterialEnableOnMobile

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 179 · function

```
bool FBufferVisualizationData::GetMaterialEnableOnMobile(FName InMaterialName) const
```

AST · строки 179–189

```
181 Если (const Record* Result = GetRecord(InMaterialName))
183   Возвращает Result->bEnableOnMobile
185 Иначе
187   Возвращает false
```

<a id="sym-1318634"></a>

## FBufferVisualizationData::GetMaterialDisplayName

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 191 · function

```
FText FBufferVisualizationData::GetMaterialDisplayName(FName InMaterialName) const
```

AST · строки 191–201

```
193 Если (const Record* Result = GetRecord(InMaterialName))
195   Возвращает Result->DisplayName
197 Иначе
199   Возвращает FText::GetEmpty()
```

<a id="sym-1318635"></a>

## FBufferVisualizationData::GetMaterialDefaultDisplayName

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 203 · function

```
FText FBufferVisualizationData::GetMaterialDefaultDisplayName()
```

Возвращает результат LOCTEXT с аргументами "BufferVisualization", "Overview". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает LOCTEXT("BufferVisualization", "Overview")
```

<a id="sym-1318636"></a>

## FBufferVisualizationData::SetCurrentOverviewMaterialNames

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 208 · function

```
void FBufferVisualizationData::SetCurrentOverviewMaterialNames(const FString & InNameList)
```

Выполняет присваивание CurrentOverviewMaterialNames из InNameList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в CurrentOverviewMaterialNames значение InNameList
```

<a id="sym-1318637"></a>

## FBufferVisualizationData::IsDifferentToCurrentOverviewMaterialNames

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 213 · function

```
bool FBufferVisualizationData::IsDifferentToCurrentOverviewMaterialNames(const FString & InNameList)
```

Результат определяет оператор != для левого операнда InNameList и правого операнда CurrentOverviewMaterialNames.

AST · строки 213–216

```
215 Возвращает InNameList != CurrentOverviewMaterialNames
```

<a id="sym-1318638"></a>

## FBufferVisualizationData::GetOverviewMaterials

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 218 · function

```
TArray<UMaterialInterface * > & FBufferVisualizationData::GetOverviewMaterials()
```

Границы Ctags · строки 218–221

```
220 Возвращает OverviewMaterials
```

<a id="sym-1318639"></a>

## GetBufferVisualizationData

Source/Runtime/Engine/Private/BufferVisualizationData.cpp, строка 223 · function

```
FBufferVisualizationData & GetBufferVisualizationData()
```

Границы Ctags · строки 223–231

```
225 Если (!GBufferVisualizationData.IsInitialized())
227   Вызывает GBufferVisualizationData.Initialize()
230 Возвращает GBufferVisualizationData
```

<a id="sym-1318640"></a>

## GetCDKeyHash

Source/Runtime/Engine/Private/CDKey.cpp, строка 21 · function

```
FString GetCDKeyHash()
```

Возвращает результат FMD5::HashAnsiString с аргументами CDKEY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FMD5::HashAnsiString(CDKEY)
```

<a id="sym-1318641"></a>

## GetCDKeyResponse

Source/Runtime/Engine/Private/CDKey.cpp, строка 26 · function

```
FString GetCDKeyResponse(const TCHAR * Challenge)
```

AST · строки 26–38

```
28 Объявляет — FString CDKey;
31 Записывает в CDKey значение CDKEY
34 Обновляет CDKey операцией += с Challenge
37 Возвращает FMD5::HashAnsiString( *CDKey )
```

<a id="sym-1318642"></a>

## ACameraActor::ACameraActor

Source/Runtime/Engine/Private/Camera/CameraActor.cpp, строка 16 · function

```
ACameraActor::ACameraActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–39

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SceneComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"))
22 Записывает в RootComponent значение SceneComponent
25 Записывает в CameraComponent значение CreateDefaultSubobject<UCameraComponent>(TEXT("CameraComponent"))
26 Записывает в CameraComponent->FieldOfView значение 90.0f
27 Записывает в CameraComponent->bConstrainAspectRatio значение true
28 Записывает в CameraComponent->AspectRatio значение 1.777778f
29 Записывает в CameraComponent->PostProcessBlendWeight значение 1.0f
31 Вызывает CameraComponent->SetupAttachment(SceneComponent)
34 Записывает в FOVAngle_DEPRECATED значение 90.0f
35 Записывает в bConstrainAspectRatio_DEPRECATED значение true
36 Записывает в AspectRatio_DEPRECATED значение 1.777778f
37 Записывает в PostProcessBlendWeight_DEPRECATED значение 1.0f
```

<a id="sym-1318643"></a>

## ACameraActor::Serialize

Source/Runtime/Engine/Private/Camera/CameraActor.cpp, строка 41 · function

```
void ACameraActor::Serialize(FArchive & Ar)
```

AST · строки 41–54

```
43 Вызывает Super::Serialize(Ar)
45 Если ((Ar.UEVer() < VER_UE4_CAMERA_ACTOR_USING_CAMERA_COMPONENT) && Ar.IsLoading())
47   Записывает в CameraComponent->bConstrainAspectRatio значение bConstrainAspectRatio_DEPRECATED
48   Записывает в CameraComponent->ProjectionMode значение ECameraProjectionMode::Perspective
49   Записывает в CameraComponent->AspectRatio значение AspectRatio_DEPRECATED
50   Записывает в CameraComponent->FieldOfView значение FOVAngle_DEPRECATED
51   Записывает в CameraComponent->PostProcessBlendWeight значение PostProcessBlendWeight_DEPRECATED
52   Записывает в CameraComponent->PostProcessSettings значение PostProcessSettings_DEPRECATED
```

<a id="sym-1318644"></a>

## ACameraActor::PostLoadSubobjects

Source/Runtime/Engine/Private/Camera/CameraActor.cpp, строка 57 · function

```
void ACameraActor::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

AST · строки 57–80

```
59 Объявляет — USceneComponent* OldRoot = RootComponent;
60 Объявляет — USceneComponent* OldAttachParent = OldRoot ? OldRoot->GetAttachParent() : nullptr;
61 Объявляет — const FName OldSocketName = OldRoot ? OldRoot->GetAttachSocketName() : FName();
63 Вызывает Super::PostLoadSubobjects(OuterInstanceGraph)
65 Если (GetLinkerUEVersion() < VER_UE4_CAMERA_ACTOR_USING_CAMERA_COMPONENT)
67   Вызывает CameraComponent->SetupAttachment(OldAttachParent, OldSocketName)
68   Вызывает OldRoot->SetupAttachment(nullptr)
71 Если (GetLinkerUEVersion() < VER_UE4_CAMERA_COMPONENT_ATTACH_TO_ROOT)
73   Записывает в RootComponent значение SceneComponent
74   Если (OldAttachParent != SceneComponent)
76     Вызывает CameraComponent->SetupAttachment(RootComponent)
77     Вызывает RootComponent->SetupAttachment(OldAttachParent, OldSocketName)
```

<a id="sym-1318645"></a>

## ACameraActor::GetDefaultAttachComponent

Source/Runtime/Engine/Private/Camera/CameraActor.cpp, строка 84 · function

```
USceneComponent * ACameraActor::GetDefaultAttachComponent() const
```

AST · строки 84–87

```
86 Возвращает CameraComponent
```

<a id="sym-1318646"></a>

## ACameraActor::GetAutoActivatePlayerIndex

Source/Runtime/Engine/Private/Camera/CameraActor.cpp, строка 89 · function

```
int32 ACameraActor::GetAutoActivatePlayerIndex() const
```

AST · строки 89–100

```
91 Если (AutoActivateForPlayer != EAutoReceiveInput::Disabled)
93   Объявляет — const int32 PlayerIndex = int32(AutoActivateForPlayer.GetValue()) - 1;
94   Возвращает PlayerIndex
96 Иначе
98   Возвращает INDEX_NONE
```

<a id="sym-1318647"></a>

## ACameraActor::BeginPlay

Source/Runtime/Engine/Private/Camera/CameraActor.cpp, строка 102 · function

```
void ACameraActor::BeginPlay()
```

AST · строки 102–120

```
104 Если (AutoActivateForPlayer != EAutoReceiveInput::Disabled && GetNetMode() != NM_Client)
106   Объявляет — const int32 PlayerIndex = GetAutoActivatePlayerIndex();
109   Вызывает GetWorld()->RegisterAutoActivateCamera(this, PlayerIndex)
112   Объявляет — APlayerController* PC = UGameplayStatics::GetPlayerController(this, PlayerIndex);
113   Если (PC)
115     Вызывает PC->SetViewTarget(this)
119 Вызывает Super::BeginPlay()
```

<a id="sym-1318648"></a>

## FCameraAnimationHelper::ApplyOffset

Source/Runtime/Engine/Private/Camera/CameraAnimationHelper.cpp, строка 8 · function

```
void FCameraAnimationHelper::ApplyOffset(const FMinimalViewInfo & InPOV,const FCameraAnimationHelperOffset & InOffset,FVector & OutLocation,FRotator & OutRotation)
```

AST · строки 8–18

```
10 Объявляет — const FRotationMatrix CameraRot(InPOV.Rotation);
11 Объявляет — const FRotationMatrix OffsetRot(InOffset.Rotation);
14 Записывает в OutLocation значение InPOV.Location + CameraRot.TransformVector(InOffset.Location)
17 Записывает в OutRotation значение (OffsetRot * CameraRot).Rotator()
```

<a id="sym-1318649"></a>

## FCameraAnimationHelper::ApplyOffset

Source/Runtime/Engine/Private/Camera/CameraAnimationHelper.cpp, строка 20 · function

```
void FCameraAnimationHelper::ApplyOffset(const FMatrix & UserPlaySpaceMatrix,const FMinimalViewInfo & InPOV,const FCameraAnimationHelperOffset & InOffset,FVector & OutLocation,FRotator & OutRotation)
```

AST · строки 20–52

```
22 Объявляет — const FRotationMatrix CameraRot(InPOV.Rotation);
23 Объявляет — const FRotationMatrix OffsetRot(InOffset.Rotation);
27 Записывает в OutLocation значение InPOV.Location + UserPlaySpaceMatrix.TransformVector(InOffset.Location)
32 Объявляет — FMatrix const CameraToPlaySpace = CameraRot * UserPlaySpaceMatrix.Inverse();
35 Объявляет — FMatrix const ShakeToCamera = OffsetRot * CameraToPlaySpace.Inverse();
40 Объявляет — FMatrix const RCSToCamera = CameraToPlaySpace * ShakeToCamera;
43 Записывает в OutRotation значение (RCSToCamera * CameraRot).Rotator()
```

<a id="sym-1318650"></a>

## UCameraProxyMeshComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 34 · function

```
FPrimitiveSceneProxy * UCameraProxyMeshComponent::CreateSceneProxy()
```

AST · строки 34–59

```
36 Операция — class FCameraProxyMeshProxy : public FStaticMeshSceneProxy { public: FCameraProxyMeshProxy(UCameraProxyMeshComponent* Component) : FStaticMeshSceneProxy(Component, false) { } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { if (View->Family->EngineShowFlags.Cameras) { return FStaticMeshSceneProxy::GetViewRelevance(View); } FPrimitiveViewRelevance Result; Result.bDrawRelevance = false; return Result; } }
58 Возвращает new FCameraProxyMeshProxy(this)
```

<a id="sym-1318651"></a>

## UCameraProxyMeshComponent::CreateSceneProxy::FCameraProxyMeshProxy::FCameraProxyMeshProxy

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 39 · function

```
UCameraProxyMeshComponent::CreateSceneProxy::FCameraProxyMeshProxy::FCameraProxyMeshProxy(UCameraProxyMeshComponent * Component)
```

AST · строки 39–42

```
40 Инициализирует — : FStaticMeshSceneProxy(Component, false)
41 Пустое тело функции.
```

<a id="sym-1318652"></a>

## UCameraProxyMeshComponent::CreateSceneProxy::FCameraProxyMeshProxy::GetViewRelevance

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 44 · function

```
FPrimitiveViewRelevance UCameraProxyMeshComponent::CreateSceneProxy::FCameraProxyMeshProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 44–55

```
46 Если (View->Family->EngineShowFlags.Cameras)
48   Возвращает FStaticMeshSceneProxy::GetViewRelevance(View)
51 Объявляет — FPrimitiveViewRelevance Result;
52 Записывает в Result.bDrawRelevance значение false
54 Возвращает Result
```

<a id="sym-1318653"></a>

## UCameraComponent::UCameraComponent

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 64 · function

```
UCameraComponent::UCameraComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–104

```
65 Инициализирует — : Super(ObjectInitializer)
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
68   Если (!IsRunningCommandlet())
70     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> EditorCameraMesh(TEXT("/Engine/EditorMeshes/MatineeCam_SM"));
71     Записывает в CameraMesh значение EditorCameraMesh.Object
74   Записывает в bUseControllerViewRotation_DEPRECATED значение true
75   Записывает в bCameraMeshHiddenInGame значение true
78 Записывает в FieldOfView значение 90.0f
79 Записывает в FirstPersonFieldOfView значение 90.0f
80 Записывает в FirstPersonScale значение 1.0f
81 Записывает в AspectRatio значение 1.777778f
82 Записывает в OrthoWidth значение DEFAULT_ORTHOWIDTH
83 Записывает в bAutoCalculateOrthoPlanes значение true
84 Записывает в AutoPlaneShift значение 0.0f
85 Записывает в bUpdateOrthoPlanes значение true
86 Записывает в bUseCameraHeightAsViewTarget значение true
87 Записывает в OrthoNearClipPlane значение DEFAULT_ORTHONEARPLANE
88 Записывает в OrthoFarClipPlane значение DEFAULT_ORTHOFARPLANE
89 Записывает в bConstrainAspectRatio значение false
90 Записывает в bOverrideAspectRatioAxisConstraint значение false
91 Записывает в Overscan значение 0.0f
92 Записывает в bUseFieldOfViewForLOD значение true
93 Записывает в PostProcessBlendWeight значение 1.0f
94 Записывает в bUsePawnControlRotation значение false
95 Записывает в bAutoActivate значение true
96 Записывает в bLockToHmd значение true
97 Записывает в bEnableFirstPersonFieldOfView значение false
98 Записывает в bEnableFirstPersonScale значение false
100 Ветка препроцессора — #if WITH_EDITORONLY_DATA
101   Записывает в bTickInEditor значение true
102   Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-1318654"></a>

## UCameraComponent::OnUpdateTransform

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 106 · function

```
void UCameraComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 106–113

```
108 Ветка препроцессора — #if WITH_EDITORONLY_DATA
109   Вызывает UpdateProxyMeshTransform()
112 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
```

<a id="sym-1318655"></a>

## UCameraComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 116 · function

```
void UCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 116–127

```
118 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
120 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : FName();
121 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCameraComponent, bCameraMeshHiddenInGame))
123   Вызывает OnCameraMeshHiddenChanged()
126 Вызывает RefreshVisualRepresentation()
```

<a id="sym-1318656"></a>

## UCameraComponent::AddReferencedObjects

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 129 · function

```
void UCameraComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 129–136

```
131 Объявляет — UCameraComponent* This = CastChecked<UCameraComponent>(InThis);
132 Вызывает Collector.AddReferencedObject(This->ProxyMeshComponent)
133 Вызывает Collector.AddReferencedObject(This->DrawFrustum)
135 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1318657"></a>

## UCameraComponent::OnComponentDestroyed

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 138 · function

```
void UCameraComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 138–150

```
140 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
142 Если (ProxyMeshComponent)
144   Вызывает ProxyMeshComponent->DestroyComponent()
146 Если (DrawFrustum)
148   Вызывает DrawFrustum->DestroyComponent()
```

<a id="sym-1318658"></a>

## UCameraComponent::GetFilmbackText

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 154 · function

```
FText UCameraComponent::GetFilmbackText() const
```

AST · строки 154–157

```
156 Возвращает FText::FromString(LexToString(FNumericUnit<float>(FieldOfView, EUnit::Degrees)))
```

<a id="sym-1318659"></a>

## UCameraComponent::OnRegister

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 160 · function

```
void UCameraComponent::OnRegister()
```

AST · строки 160–195

```
162 Ветка препроцессора — #if WITH_EDITORONLY_DATA
163   Объявляет — AActor* MyOwner = GetOwner();
164   Если ((MyOwner != nullptr) && !IsRunningCommandlet())
166     Если (ProxyMeshComponent == nullptr)
168       Записывает в ProxyMeshComponent значение NewObject<UCameraProxyMeshComponent>(MyOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
169       Вызывает ProxyMeshComponent->SetupAttachment(this)
170       Вызывает ProxyMeshComponent->SetIsVisualizationComponent(true)
171       Вызывает ProxyMeshComponent->SetCanEverAffectNavigation(false)
172       Вызывает ProxyMeshComponent->SetStaticMesh(CameraMesh)
173       Вызывает ProxyMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
174       Записывает в ProxyMeshComponent->bHiddenInGame значение bCameraMeshHiddenInGame
175       Записывает в ProxyMeshComponent->CastShadow значение false
176       Записывает в ProxyMeshComponent->CreationMethod значение CreationMethod
177       Вызывает ProxyMeshComponent->RegisterComponentWithWorld(GetWorld())
180     Если (DrawFrustum == nullptr)
182       Записывает в DrawFrustum значение NewObject<UDrawFrustumComponent>(MyOwner, NAME_None, RF_Transactional | RF_TextExportTransient)
183       Вызывает DrawFrustum->SetupAttachment(this)
184       Вызывает DrawFrustum->SetIsVisualizationComponent(true)
185       Записывает в DrawFrustum->CreationMethod значение CreationMethod
186       Записывает в DrawFrustum->bFrustumEnabled значение bDrawFrustumAllowed
187       Вызывает DrawFrustum->RegisterComponentWithWorld(GetWorld())
191   Вызывает RefreshVisualRepresentation()
194 Вызывает Super::OnRegister()
```

<a id="sym-1318660"></a>

## UCameraComponent::TickComponent

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 198 · function

```
void UCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 198–203

```
200 Вызывает UpdateDrawFrustum()
202 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-1318661"></a>

## UCameraComponent::PostLoad

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 208 · function

```
void UCameraComponent::PostLoad()
```

AST · строки 208–218

```
210 Вызывает Super::PostLoad()
212 Объявляет — const FPackageFileVersion LinkerUEVer = GetLinkerUEVersion();
214 Если (LinkerUEVer < VER_UE4_RENAME_CAMERA_COMPONENT_VIEW_ROTATION)
216   Записывает в bUsePawnControlRotation значение bUseControllerViewRotation_DEPRECATED
```

<a id="sym-1318662"></a>

## UCameraComponent::SetCameraMesh

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 220 · function

```
void UCameraComponent::SetCameraMesh(UStaticMesh * Mesh)
```

AST · строки 220–231

```
222 Если (Mesh != CameraMesh)
224   Записывает в CameraMesh значение Mesh
226   Если (ProxyMeshComponent)
228     Вызывает ProxyMeshComponent->SetStaticMesh(Mesh)
```

<a id="sym-1318663"></a>

## UCameraComponent::ResetProxyMeshTransform

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 233 · function

```
void UCameraComponent::ResetProxyMeshTransform()
```

AST · строки 233–239

```
235 Если (ProxyMeshComponent != nullptr)
237   Вызывает ProxyMeshComponent->ResetRelativeTransform()
```

<a id="sym-1318664"></a>

## UCameraComponent::UpdateDrawFrustum

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 241 · function

```
void UCameraComponent::UpdateDrawFrustum()
```

AST · строки 241–283

```
243 Если (DrawFrustum != nullptr)
245   Объявляет — bool bAnythingChanged = false;
246   Объявляет — const float FrustumDrawDistance = 1000.0f;
247   Если (ProjectionMode == ECameraProjectionMode::Perspective)
249     Если (DrawFrustum->FrustumAngle != FieldOfView || DrawFrustum->FrustumStartDist != 10.f || DrawFrustum->FrustumEndDist != DrawFrustum->FrustumStartDist + FrustumDrawDistance)
253       Записывает в DrawFrustum->FrustumAngle значение FieldOfView
254       Записывает в DrawFrustum->FrustumStartDist значение 10.f
255       Записывает в DrawFrustum->FrustumEndDist значение DrawFrustum->FrustumStartDist + FrustumDrawDistance
256       Записывает в bAnythingChanged значение true
259   Иначе
261     Если (DrawFrustum->FrustumAngle != -OrthoWidth || DrawFrustum->FrustumStartDist != OrthoNearClipPlane || DrawFrustum->FrustumEndDist != FMath::Min(OrthoFarClipPlane - OrthoNearClipPlane, FrustumDrawDistance))
265       Записывает в DrawFrustum->FrustumAngle значение -OrthoWidth
266       Записывает в DrawFrustum->FrustumStartDist значение OrthoNearClipPlane
267       Записывает в DrawFrustum->FrustumEndDist значение FMath::Min(OrthoFarClipPlane - OrthoNearClipPlane, FrustumDrawDistance)
268       Записывает в bAnythingChanged значение true
272   Если (DrawFrustum->FrustumAspectRatio != AspectRatio)
274     Записывает в DrawFrustum->FrustumAspectRatio значение AspectRatio
275     Записывает в bAnythingChanged значение true
278   Если (bAnythingChanged)
280     Вызывает DrawFrustum->MarkRenderStateDirty()
```

<a id="sym-1318665"></a>

## UCameraComponent::RefreshVisualRepresentation

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 285 · function

```
void UCameraComponent::RefreshVisualRepresentation()
```

AST · строки 285–296

```
287 Вызывает UpdateDrawFrustum()
290 Если (ProxyMeshComponent && ProxyMeshComponent->GetStaticMesh() != CameraMesh)
292   Вызывает ProxyMeshComponent->SetStaticMesh(CameraMesh)
295 Вызывает ResetProxyMeshTransform()
```

<a id="sym-1318666"></a>

## UCameraComponent::UpdateProxyMeshTransform

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 298 · function

```
void UCameraComponent::UpdateProxyMeshTransform()
```

AST · строки 298–311

```
300 Если (ProxyMeshComponent)
302   Объявляет — FTransform OffsetCamToWorld = AdditiveOffset * GetComponentToWorld();
304   Вызывает ResetProxyMeshTransform()
306   Объявляет — FTransform LocalTransform = ProxyMeshComponent->GetRelativeTransform();
307   Объявляет — FTransform WorldTransform = LocalTransform * OffsetCamToWorld;
309   Вызывает ProxyMeshComponent->SetWorldTransform(WorldTransform)
```

<a id="sym-1318667"></a>

## UCameraComponent::OverrideFrustumColor

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 313 · function

```
void UCameraComponent::OverrideFrustumColor(FColor OverrideColor)
```

AST · строки 313–319

```
315 Если (DrawFrustum != nullptr)
317   Записывает в DrawFrustum->FrustumColor значение OverrideColor
```

<a id="sym-1318668"></a>

## UCameraComponent::RestoreFrustumColor

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 321 · function

```
void UCameraComponent::RestoreFrustumColor()
```

AST · строки 321–331

```
323 Если (DrawFrustum != nullptr)
326   Объявляет — const FColor DefaultFrustumColor(255, 0, 255, 255);
327   Записывает в DrawFrustum->FrustumColor значение DefaultFrustumColor
```

<a id="sym-1318669"></a>

## UCameraComponent::Serialize

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 333 · function

```
void UCameraComponent::Serialize(FArchive & Ar)
```

AST · строки 333–355

```
335 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
336 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::OrthographicCameraDefaultSettings)
338   Записывает в OrthoWidth значение 512.0f
339   Записывает в OrthoNearClipPlane значение 0.0f
340   Записывает в OrthoFarClipPlane значение UE_OLD_WORLD_MAX
343 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
344 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::OrthographicAutoNearFarPlane)
346   Записывает в bAutoCalculateOrthoPlanes значение false
349 Вызывает Super::Serialize(Ar)
351 Если (Ar.IsLoading())
353   Вызывает PostProcessSettings.OnAfterLoad()
```

<a id="sym-1318670"></a>

## UCameraComponent::OnCameraMeshHiddenChanged

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 358 · function

```
void UCameraComponent::OnCameraMeshHiddenChanged()
```

AST · строки 358–366

```
360 Ветка препроцессора — #if WITH_EDITORONLY_DATA
361   Если (ProxyMeshComponent)
363     Записывает в ProxyMeshComponent->bHiddenInGame значение bCameraMeshHiddenInGame
```

<a id="sym-1318671"></a>

## UCameraComponent::IsXRHeadTrackedCamera

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 368 · function

```
bool UCameraComponent::IsXRHeadTrackedCamera() const
```

AST · строки 368–385

```
370 Если (GEngine && GEngine->XRSystem.IsValid() && GetWorld() && GetWorld()->WorldType != EWorldType::Editor)
372   Объявляет — IXRTrackingSystem* XRSystem = GEngine->XRSystem.Get();
373   Объявляет — auto XRCamera = XRSystem->GetXRCamera();
375   Если (XRCamera.IsValid())
377     Если (XRSystem->IsHeadTrackingAllowedForWorld(*GetWorld()))
379       Возвращает true
384 Возвращает false
```

<a id="sym-1318672"></a>

## UCameraComponent::HandleXRCamera

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 387 · function

```
void UCameraComponent::HandleXRCamera(float DeltaTime)
```

AST · строки 387–416

```
389 Объявляет — IXRTrackingSystem* XRSystem = GEngine->XRSystem.Get();
390 Объявляет — auto XRCamera = XRSystem->GetXRCamera();
392 Если (!XRCamera.IsValid())
394   Завершает вызов без значения
397 Объявляет — const FTransform ParentWorld = CalcNewComponentToWorld(FTransform());
399 Вызывает XRCamera->SetupLateUpdate(ParentWorld, this, bLockToHmd == 0)
401 Если (bLockToHmd)
403   Объявляет — FQuat Orientation;
404   Объявляет — FVector Position;
405   Если (XRCamera->UpdatePlayerCamera(Orientation, Position, DeltaTime))
407     Вызывает SetRelativeTransform(FTransform(Orientation, Position))
409   Иначе
411     Вызывает ResetRelativeTransform()
415 Вызывает XRCamera->OverrideFOV(this->FieldOfView)
```

<a id="sym-1318673"></a>

## UCameraComponent::GetCameraView

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 418 · function

```
void UCameraComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & DesiredView)
```

AST · строки 418–504

```
420 Если (IsXRHeadTrackedCamera())
422   Вызывает HandleXRCamera(DeltaTime)
425 Если (bUsePawnControlRotation)
427   Объявляет — const APawn* OwningPawn = Cast<APawn>(GetOwner());
428   Объявляет — const AController* OwningController = OwningPawn ? OwningPawn->GetController() : nullptr;
429   Если (OwningController && OwningController->IsLocalPlayerController())
431     Объявляет — const FRotator PawnViewRotation = OwningPawn->GetViewRotation();
432     Если (!PawnViewRotation.Equals(GetComponentRotation()))
434       Вызывает SetWorldRotation(PawnViewRotation)
438 Иначе
438   Если (TObjectPtr<ACineCameraActor> Cam = Cast<ACineCameraActor>(GetOwner()))
442     Если (Cam->LookatTrackingSettings.LastLookatTrackingRotationFrame == GFrameNumber)
444       Вызывает SetWorldRotation(Cam->LookatTrackingSettings.LastLookatTrackingRotation)
448 Если (bUseAdditiveOffset)
450   Объявляет — FTransform OffsetCamToBaseCam = AdditiveOffset;
451   Объявляет — FTransform BaseCamToWorld = GetComponentToWorld();
452   Объявляет — FTransform OffsetCamToWorld = OffsetCamToBaseCam * BaseCamToWorld;
454   Записывает в DesiredView.Location значение OffsetCamToWorld.GetLocation()
455   Записывает в DesiredView.Rotation значение OffsetCamToWorld.Rotator()
457 Иначе
459   Записывает в DesiredView.Location значение GetComponentLocation()
460   Записывает в DesiredView.Rotation значение GetComponentRotation()
463 Записывает в DesiredView.FOV значение bUseAdditiveOffset ? (FieldOfView + AdditiveFOVOffset) : FieldOfView
464 Записывает в DesiredView.AspectRatio значение AspectRatio
465 Записывает в DesiredView.bConstrainAspectRatio значение bConstrainAspectRatio
466 Записывает в DesiredView.bUseFieldOfViewForLOD значение bUseFieldOfViewForLOD
467 Записывает в DesiredView.ProjectionMode значение ProjectionMode
468 Записывает в DesiredView.OrthoWidth значение OrthoWidth
469 Записывает в DesiredView.OrthoNearClipPlane значение OrthoNearClipPlane
470 Записывает в DesiredView.OrthoFarClipPlane значение OrthoFarClipPlane
471 Записывает в DesiredView.bAutoCalculateOrthoPlanes значение bAutoCalculateOrthoPlanes
472 Записывает в DesiredView.AutoPlaneShift значение AutoPlaneShift
473 Записывает в DesiredView.bUpdateOrthoPlanes значение bUpdateOrthoPlanes
474 Записывает в DesiredView.bUseCameraHeightAsViewTarget значение bUseCameraHeightAsViewTarget
475 Записывает в DesiredView.FirstPersonFOV значение bEnableFirstPersonFieldOfView ? FirstPersonFieldOfView : DesiredView.FOV
476 Записывает в DesiredView.FirstPersonScale значение bEnableFirstPersonScale ? FirstPersonScale : 1.0f
477 Записывает в DesiredView.bUseFirstPersonParameters значение bEnableFirstPersonFieldOfView || bEnableFirstPersonScale
479 Вызывает DesiredView.ApplyOverscan(Overscan, bScaleResolutionWithOverscan, bCropOverscan)
480 Вызывает DesiredView.ApplyAsymmetricOverscan(AsymmetricOverscan, bScaleResolutionWithOverscan, bCropOverscan)
482 Если (bAutoCalculateOrthoPlanes)
484   Если (const AActor* ViewTarget = GetOwner())
486     Вызывает DesiredView.SetCameraToViewTarget(ViewTarget->GetActorLocation())
490 Если (bOverrideAspectRatioAxisConstraint)
492   Записывает в DesiredView.AspectRatioAxisConstraint значение AspectRatioAxisConstraint
496 Записывает в DesiredView.PostProcessBlendWeight значение PostProcessBlendWeight
497 Если (PostProcessBlendWeight > 0.0f)
499   Записывает в DesiredView.PostProcessSettings значение PostProcessSettings
503 Записывает в DesiredView.PreviousViewTransform значение FMotionVectorSimulation::Get().GetPreviousTransform(this)
```

<a id="sym-1318674"></a>

## UCameraComponent::CheckForErrors

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 507 · function

```
void UCameraComponent::CheckForErrors()
```

AST · строки 507–518

```
509 Вызывает Super::CheckForErrors()
511 Если (AspectRatio <= 0.0f)
513   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_CameraAspectRatioIsZero", "Camera has AspectRatio=0 - please set this to something non-zero" ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::CameraAspectRatioIsZero))
```

<a id="sym-1318675"></a>

## UCameraComponent::GetEditorPreviewInfo

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 520 · function

```
bool UCameraComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

AST · строки 520–527

```
522 Если (IsActive())
524   Вызывает GetCameraView(DeltaTime, ViewOut)
526 Возвращает IsActive()
```

<a id="sym-1318676"></a>

## UCameraComponent::NotifyCameraCut

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 530 · function

```
void UCameraComponent::NotifyCameraCut()
```

AST · строки 530–540

```
535 Объявляет — ACameraActor* const OwningCamera = Cast<ACameraActor>(GetOwner());
536 Если (OwningCamera)
538   Вызывает OwningCamera->NotifyCameraCut()
```

<a id="sym-1318677"></a>

## UCameraComponent::AddAdditiveOffset

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 542 · function

```
void UCameraComponent::AddAdditiveOffset(FTransform const & Transform,float FOV)
```

AST · строки 542–551

```
544 Записывает в bUseAdditiveOffset значение true
545 Записывает в AdditiveOffset значение AdditiveOffset * Transform
546 Обновляет AdditiveFOVOffset операцией += с FOV
548 Ветка препроцессора — #if WITH_EDITORONLY_DATA
549   Вызывает UpdateProxyMeshTransform()
```

<a id="sym-1318678"></a>

## UCameraComponent::ClearAdditiveOffset

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 554 · function

```
void UCameraComponent::ClearAdditiveOffset()
```

AST · строки 554–563

```
556 Записывает в bUseAdditiveOffset значение false
557 Записывает в AdditiveOffset значение FTransform::Identity
558 Записывает в AdditiveFOVOffset значение 0.f
560 Ветка препроцессора — #if WITH_EDITORONLY_DATA
561   Вызывает UpdateProxyMeshTransform()
```

<a id="sym-1318679"></a>

## UCameraComponent::GetAdditiveOffset

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 565 · function

```
void UCameraComponent::GetAdditiveOffset(FTransform & OutAdditiveOffset,float & OutAdditiveFOVOffset) const
```

AST · строки 565–569

```
567 Записывает в OutAdditiveOffset значение AdditiveOffset
568 Записывает в OutAdditiveFOVOffset значение AdditiveFOVOffset
```

<a id="sym-1318680"></a>

## UCameraComponent::AddExtraPostProcessBlend

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 571 · function

```
void UCameraComponent::AddExtraPostProcessBlend(FPostProcessSettings const & PPSettings,float PPBlendWeight)
```

AST · строки 571–576

```
573 Вызывает checkSlow(ExtraPostProcessBlends.Num() == ExtraPostProcessBlendWeights.Num())
574 Вызывает ExtraPostProcessBlends.Add(PPSettings)
575 Вызывает ExtraPostProcessBlendWeights.Add(PPBlendWeight)
```

<a id="sym-1318681"></a>

## UCameraComponent::ClearExtraPostProcessBlends

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 578 · function

```
void UCameraComponent::ClearExtraPostProcessBlends()
```

AST · строки 578–582

```
580 Вызывает ExtraPostProcessBlends.Empty()
581 Вызывает ExtraPostProcessBlendWeights.Empty()
```

<a id="sym-1318682"></a>

## UCameraComponent::GetExtraPostProcessBlends

Source/Runtime/Engine/Private/Camera/CameraComponent.cpp, строка 584 · function

```
void UCameraComponent::GetExtraPostProcessBlends(TArray<FPostProcessSettings> & OutSettings,TArray<float> & OutWeights) const
```

AST · строки 584–588

```
586 Записывает в OutSettings значение ExtraPostProcessBlends
587 Записывает в OutWeights значение ExtraPostProcessBlendWeights
```

<a id="sym-1318683"></a>

## ICameraLensEffectInterface::GetParticleComponents

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 23 · function

```
TArray<UFXSystemComponent * > ICameraLensEffectInterface::GetParticleComponents() const
```

AST · строки 23–30

```
25 Объявляет — const AActor* const ConstActorThis = Cast<AActor>(this);
26 Объявляет — AActor* const ActorThis = const_cast<AActor*>(ConstActorThis);
27 Объявляет — TArray<UFXSystemComponent*> ParticleComps;
28 Вызывает ActorThis->GetComponents(ParticleComps, true)
29 Возвращает ParticleComps
```

<a id="sym-1318684"></a>

## ICameraLensEffectInterface::GetPrimaryParticleComponent

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 32 · function

```
UFXSystemComponent * ICameraLensEffectInterface::GetPrimaryParticleComponent() const
```

AST · строки 32–37

```
34 Объявляет — TArray<UFXSystemComponent*> AllComps = GetParticleComponents();
36 Возвращает AllComps.Num() != 0 ? AllComps[0] : nullptr
```

<a id="sym-1318685"></a>

## ICameraLensEffectInterface::UpdateLocation

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 39 · function

```
void ICameraLensEffectInterface::UpdateLocation(const FVector & CamLoc,const FRotator & CamRot,float CamFOVDeg)
```

AST · строки 39–45

```
41 Если (AActor* ActorThis = Cast<AActor>(this))
43   Вызывает ActorThis->SetActorTransform(GetAttachedEmitterTransform(ActorThis, CamLoc, CamRot, CamFOVDeg))
```

<a id="sym-1318686"></a>

## ICameraLensEffectInterface::GetAttachedEmitterTransform

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 47 · function

```
FTransform ICameraLensEffectInterface::GetAttachedEmitterTransform(const AActor * Emitter,const FVector & CamLoc,const FRotator & CamRot,float CamFOVDeg)
```

AST · строки 47–73

```
49 Если (const ICameraLensEffectInterface* InterfaceEmitter = Cast<ICameraLensEffectInterface>(Emitter))
53   Объявляет — FTransform RelativeTransformAdjustedForFOV = InterfaceEmitter->GetRelativeTransform();
54   Объявляет — FVector AdjustedRelativeLoc = RelativeTransformAdjustedForFOV.GetLocation();
56   Объявляет — const float BaseFOV = InterfaceEmitter->GetBaseFOV();
57   Если (!CameraLensEffectCVars::bAttachedEmitterTransformOptimizationEnabled || !FMath::IsNearlyEqual(BaseFOV, CamFOVDeg))
59     Объявляет — constexpr float HalfFovDegreesToRadians = 0.5f * UE_PI / 180.f;
60     Обновляет AdjustedRelativeLoc.X операцией *= с FMath::Tan(BaseFOV * HalfFovDegreesToRadians) / FMath::Tan(CamFOVDeg * HalfFovDegreesToRadians)
61     Вызывает RelativeTransformAdjustedForFOV.SetLocation(AdjustedRelativeLoc)
64   Объявляет — FTransform const CameraToWorld(CamRot, CamLoc);
67   Объявляет — FTransform const EffectToWorld = RelativeTransformAdjustedForFOV * CameraToWorld;
69   Возвращает EffectToWorld
72 Возвращает FTransform::Identity
```

<a id="sym-1318687"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::GetInterfaceClass

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 75 · function

```
TSubclassOf<AActor> UCameraLensEffectInterfaceClassSupportLibrary::GetInterfaceClass(const FCameraLensInterfaceClassSupport & CameraLens)
```

AST · строки 75–91

```
77 Если (CameraLens.Class && CameraLens.Class->ImplementsInterface(UCameraLensEffectInterface::StaticClass()))
79   Возвращает CameraLens.Class
82 Если (CameraLens.Class)
84   Объявляет — FText ConstructedText = FText::Format(NSLOCTEXT("CameraLensEffectInterfaceClassSupportLibrary", "GetInterfaceClass_ClassSetWithoutInterface", "{0} found within wrapper passed to UCameraLensEffectInterfaceClassSupportLibrary::GetInterfaceClass, but does not implement CameraLensEffectInterface!"), FText::FromString(CameraLens.Class->GetName()));
85   Вызывает FFrame::KismetExecutionMessage(*ConstructedText.ToString(), ELogVerbosity::Error, TEXT("CameraLensEffectInterfaceClassSupportLibraryxxGetInterfaceClass_ClassSetWithoutInterface"))
86   Вызывает FMessageLog("PIE").Error(ConstructedText)
90 Возвращает nullptr
```

<a id="sym-1318688"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceClassValid

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 93 · function

```
void UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceClassValid(const FCameraLensInterfaceClassSupport & CameraLens,EInterfaceValidResult & Result)
```

AST · строки 93–101

```
96 Если (TSubclassOf<AActor> Check = GetInterfaceClass(CameraLens))
98   Записывает в Result значение EInterfaceValidResult::Valid
100 Записывает в Result значение EInterfaceValidResult::Invalid
```

<a id="sym-1318689"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceValid

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 103 · function

```
void UCameraLensEffectInterfaceClassSupportLibrary::IsInterfaceValid(const TScriptInterface<ICameraLensEffectInterface> & CameraLens,EInterfaceValidResult & Result)
```

AST · строки 103–111

```
106 Если (CameraLens)
108   Записывает в Result значение EInterfaceValidResult::Valid
110 Записывает в Result значение EInterfaceValidResult::Invalid
```

<a id="sym-1318690"></a>

## UCameraLensEffectInterfaceClassSupportLibrary::SetInterfaceClass

Source/Runtime/Engine/Private/Camera/CameraLensEffectInterface.cpp, строка 113 · function

```
void UCameraLensEffectInterfaceClassSupportLibrary::SetInterfaceClass(TSubclassOf<AActor> Class,FCameraLensInterfaceClassSupport & Var,EInterfaceValidResult & Result)
```

AST · строки 113–131

```
115 Если (Class && Class->ImplementsInterface(UCameraLensEffectInterface::StaticClass()))
117   Записывает в Var.Class значение Class
118   Записывает в Result значение EInterfaceValidResult::Valid
120 Иначе
122   Записывает в Result значение EInterfaceValidResult::Invalid
124   Если (Class)
126     Объявляет — FText ConstructedText = FText::Format(NSLOCTEXT("CameraLensEffectInterfaceClassSupportLibrary", "SetInterfaceClass_ClassSetWithoutInterface", "{0} passed to UCameraLensEffectInterfaceClassSupportLibrary::SetInterfaceClass, but does not implement CameraLensEffectInterface!"), FText::FromString(GetNameSafe(Class)));
127     Вызывает FFrame::KismetExecutionMessage(*ConstructedText.ToString(), ELogVerbosity::Error, TEXT("CameraLensEffectInterfaceClassSupportLibraryxxSetInterfaceClass_ClassSetWithoutInterface"))
128     Вызывает FMessageLog("PIE").Error(ConstructedText)
```

<a id="sym-1318691"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCamera,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318692"></a>

## UCameraModifier::UCameraModifier

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 15 · function

```
UCameraModifier::UCameraModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в Priority значение 127
```

<a id="sym-1318693"></a>

## UCameraModifier::ModifyCamera

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 21 · function

```
bool UCameraModifier::ModifyCamera(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

AST · строки 21–61

```
24 Вызывает UpdateAlpha(DeltaTime)
27 Вызывает ModifyCamera(DeltaTime, InOutPOV.Location, InOutPOV.Rotation, InOutPOV.FOV, InOutPOV.Location, InOutPOV.Rotation, InOutPOV.FOV)
29 Вызывает BlueprintModifyCamera(DeltaTime, InOutPOV.Location, InOutPOV.Rotation, InOutPOV.FOV, InOutPOV.Location, InOutPOV.Rotation, InOutPOV.FOV)
31 Если (CameraOwner)
37   Объявляет — float PPBlendWeight = 0.f;
38   Объявляет — FPostProcessSettings PPSettings;
41   Вызывает ModifyPostProcess(DeltaTime, PPBlendWeight, PPSettings)
44   Вызывает BlueprintModifyPostProcess(DeltaTime, PPBlendWeight, PPSettings)
46   Если (PPBlendWeight > 0.f)
48     Вызывает CameraOwner->AddCachedPPBlend(PPSettings, PPBlendWeight)
54 Если (bPendingDisable && (Alpha <= 0.f))
56   Вызывает DisableModifier(true)
60 Возвращает false
```

<a id="sym-1318694"></a>

## UCameraModifier::GetTargetAlpha

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 63 · function

```
float UCameraModifier::GetTargetAlpha()
```

AST · строки 63–66

```
65 Возвращает bPendingDisable ? 0.0f : 1.f
```

<a id="sym-1318695"></a>

## UCameraModifier::UpdateAlpha

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 68 · function

```
void UCameraModifier::UpdateAlpha(float DeltaTime)
```

AST · строки 68–89

```
70 Объявляет — float const TargetAlpha = GetTargetAlpha();
71 Объявляет — float const BlendTime = (TargetAlpha == 0.f) ? AlphaOutTime : AlphaInTime;
74 Если (BlendTime <= 0.f)
77   Записывает в Alpha значение TargetAlpha
79 Иначе
79   Если (Alpha > TargetAlpha)
82     Записывает в Alpha значение FMath::Max<float>(Alpha - DeltaTime / BlendTime, TargetAlpha)
84   Иначе
87     Записывает в Alpha значение FMath::Min<float>(Alpha + DeltaTime / BlendTime, TargetAlpha)
```

<a id="sym-1318696"></a>

## UCameraModifier::IsDisabled

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 91 · function

```
bool UCameraModifier::IsDisabled() const
```

AST · строки 91–94

```
93 Возвращает bDisabled
```

<a id="sym-1318697"></a>

## UCameraModifier::IsPendingDisable

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 96 · function

```
bool UCameraModifier::IsPendingDisable() const
```

AST · строки 96–99

```
98 Возвращает bPendingDisable
```

<a id="sym-1318698"></a>

## UCameraModifier::GetViewTarget

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 101 · function

```
AActor * UCameraModifier::GetViewTarget() const
```

AST · строки 101–104

```
103 Возвращает CameraOwner ? CameraOwner->GetViewTarget() : nullptr
```

<a id="sym-1318699"></a>

## UCameraModifier::AddedToCamera

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 106 · function

```
void UCameraModifier::AddedToCamera(APlayerCameraManager * Camera)
```

AST · строки 106–117

```
108 Если (CameraOwner)
110   Вызывает CameraOwner->OnDestroyed.RemoveDynamic(this, &UCameraModifier::OnCameraOwnerDestroyed)
112 Записывает в CameraOwner значение Camera
113 Если (CameraOwner)
115   Вызывает CameraOwner->OnDestroyed.AddDynamic(this, &UCameraModifier::OnCameraOwnerDestroyed)
```

<a id="sym-1318700"></a>

## UCameraModifier::OnCameraOwnerDestroyed

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 119 · function

```
void UCameraModifier::OnCameraOwnerDestroyed(AActor * InOwner)
```

AST · строки 119–125

```
121 Если (InOwner == CameraOwner)
123   Записывает в CameraOwner значение nullptr
```

<a id="sym-1318701"></a>

## UCameraModifier::GetWorld

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 127 · function

```
UWorld * UCameraModifier::GetWorld() const
```

AST · строки 127–130

```
129 Возвращает CameraOwner ? CameraOwner->GetWorld() : nullptr
```

<a id="sym-1318702"></a>

## UCameraModifier::DisableModifier

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 132 · function

```
void UCameraModifier::DisableModifier(bool bImmediate)
```

AST · строки 132–143

```
134 Если (bImmediate)
136   Записывает в bDisabled значение true
137   Записывает в bPendingDisable значение false
139 Иначе
139   Если (!bDisabled)
141     Записывает в bPendingDisable значение true
```

<a id="sym-1318703"></a>

## UCameraModifier::EnableModifier

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 145 · function

```
void UCameraModifier::EnableModifier()
```

AST · строки 145–149

```
147 Записывает в bDisabled значение false
148 Записывает в bPendingDisable значение false
```

<a id="sym-1318704"></a>

## UCameraModifier::ToggleModifier

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 151 · function

```
void UCameraModifier::ToggleModifier()
```

AST · строки 151–161

```
153 Если ( bDisabled )
155   Вызывает EnableModifier()
157 Иначе
159   Вызывает DisableModifier()
```

<a id="sym-1318705"></a>

## UCameraModifier::ProcessViewRotation

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 163 · function

```
bool UCameraModifier::ProcessViewRotation(AActor * ViewTarget,float DeltaTime,FRotator & OutViewRotation,FRotator & OutDeltaRot)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–166

```
165 Возвращает false
```

<a id="sym-1318706"></a>

## UCameraModifier::ModifyCamera

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 168 · function

```
void UCameraModifier::ModifyCamera(float DeltaTime,FVector ViewLocation,FRotator ViewRotation,float FOV,FVector & NewViewLocation,FRotator & NewViewRotation,float & NewFOV)
```

AST · строки 168–171

```
169 Пустое тело функции.
```

<a id="sym-1318707"></a>

## UCameraModifier::ModifyPostProcess

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 173 · function

```
void UCameraModifier::ModifyPostProcess(float DeltaTime,float & PostProcessBlendWeight,FPostProcessSettings & PostProcessSettings)
```

AST · строки 173–176

```
174 Пустое тело функции.
```

<a id="sym-1318708"></a>

## UCameraModifier::DisplayDebug

Source/Runtime/Engine/Private/Camera/CameraModifier.cpp, строка 178 · function

```
void UCameraModifier::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 178–181

```
179 Пустое тело функции.
```

<a id="sym-1318709"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCameraShake,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318710"></a>

## UCameraModifier_CameraShake::UCameraModifier_CameraShake

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 45 · function

```
UCameraModifier_CameraShake::UCameraModifier_CameraShake(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–53

```
46 Инициализирует — : Super(ObjectInitializer) #if UE_ENABLE_DEBUG_DRAWING , bRecordDebugData(false)
51 Записывает в SplitScreenShakeScale значение 0.5f
52 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &UCameraModifier_CameraShake::OnPreGarbageCollect)
```

<a id="sym-1318711"></a>

## UCameraModifier_CameraShake::BeginDestroy

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 55 · function

```
void UCameraModifier_CameraShake::BeginDestroy()
```

AST · строки 55–59

```
57 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
58 Вызывает Super::BeginDestroy()
```

<a id="sym-1318712"></a>

## UCameraModifier_CameraShake::OnPreGarbageCollect

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 61 · function

```
void UCameraModifier_CameraShake::OnPreGarbageCollect()
```

Передаёт управление RemoveInvalidObjectsFromExpiredPool без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает RemoveInvalidObjectsFromExpiredPool()
```

<a id="sym-1318713"></a>

## UCameraModifier_CameraShake::ModifyCamera

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 66 · function

```
bool UCameraModifier_CameraShake::ModifyCamera(float DeltaTime,FMinimalViewInfo & InOutPOV)
```

AST · строки 66–203

```
69 Вызывает Super::ModifyCamera(DeltaTime, InOutPOV)
72 Если ( Alpha <= 0.f )
74   Возвращает false
77 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
78   Объявляет — const float DebugDataLimit = GCameraShakeDebugInfoRecordLimitCVar.GetValueOnGameThread();
82 Если ( ActiveShakes.Num() > 0 )
84   Перебор — for (FActiveCameraShakeInfo& ShakeInfo : ActiveShakes)
86     Если (ShakeInfo.ShakeInstance != nullptr)
88       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
89         Объявляет — const FVector OrigLocation = InOutPOV.Location;
90         Объявляет — const FRotator OrigRotation = InOutPOV.Rotation;
95       Объявляет — float CurShakeAlpha = Alpha;
96       Если (ShakeInfo.ShakeSource.IsValid())
98         Объявляет — const UCameraShakeSourceComponent* SourceComponent = ShakeInfo.ShakeSource.Get();
99         Объявляет — const float AttenuationFactor = SourceComponent->GetAttenuationFactor(InOutPOV.Location);
100         Обновляет CurShakeAlpha операцией *= с AttenuationFactor
103       Вызывает ShakeInfo.ShakeInstance->UpdateAndApplyCameraShake(DeltaTime, CurShakeAlpha, InOutPOV)
105       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
106         Если (bRecordDebugData && ShakeInfo.DebugDataIndex != INDEX_NONE)
110           Вызывает check(DebugShakes.IsValidIndex(ShakeInfo.DebugDataIndex))
111           Объявляет — FCameraShakeDebugData& DebugShake = DebugShakes[ShakeInfo.DebugDataIndex];
112           Объявляет — const float PreviousAccumulatedTime = (DebugShake.DataPoints.Num() > 0) ? DebugShake.DataPoints.Last().AccumulatedTime : 0.f;
115           Объявляет — const FVector DeltaLocation = InOutPOV.Location - OrigLocation;
116           Объявляет — const FRotator DeltaRotation = (InOutPOV.Rotation - OrigRotation).GetNormalized();
117           Объявляет — const float AccumulatedTime = PreviousAccumulatedTime + DeltaTime;
118           Объявляет — const FCameraShakeDebugDataPoint FrameData { AccumulatedTime, DeltaLocation, DeltaRotation };
119           Вызывает DebugShake.DataPoints.Add(FrameData)
126   Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; i--)
128     Объявляет — FActiveCameraShakeInfo ShakeInfo = ActiveShakes[i];
129     Если (ShakeInfo.ShakeInstance == nullptr || ShakeInfo.ShakeInstance->IsFinished() || ShakeInfo.ShakeSource.IsStale())
131       Если (ShakeInfo.ShakeInstance != nullptr)
133         Вызывает ShakeInfo.ShakeInstance->TeardownShake()
136       Вызывает ActiveShakes.RemoveAt(i, 1)
137       Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::ModifyCamera Removing obsolete shake %ls", *GetNameSafe(ShakeInfo.ShakeInstance))
139       Вызывает SaveShakeInExpiredPoolIfPossible(ShakeInfo)
144 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
146   Цикл — for (int32 Index = DebugShakes.Num() - 1; Index >= 0; --Index)
148     Объявляет — FCameraShakeDebugData& DebugShake = DebugShakes[Index];
149     Если (DebugShake.bIsInactive)
151       Обновляет DebugShake.TimeInactive операцией += с DeltaTime
152       Если (DebugShake.TimeInactive >= DebugDataLimit)
155         Вызывает DebugShakes.RemoveAt(Index)
158         Перебор — for (FActiveCameraShakeInfo& ShakeInfo : ActiveShakes)
160           Вызывает check(ShakeInfo.DebugDataIndex != Index)
161           Если (ShakeInfo.DebugDataIndex > Index)
163             Операция — --ShakeInfo.DebugDataIndex
167       Иначе
170         Объявляет — const float PreviousAccumulatedTime = (DebugShake.DataPoints.Num() > 0) ? DebugShake.DataPoints.Last().AccumulatedTime : 0.f;
172         Объявляет — const float AccumulatedTime = PreviousAccumulatedTime + DeltaTime;
173         Объявляет — const FCameraShakeDebugDataPoint FrameData{ AccumulatedTime, FVector::ZeroVector, FRotator::ZeroRotator };
174         Вызывает DebugShake.DataPoints.Add(FrameData)
180   Перебор — for (FCameraShakeDebugData& DebugShake : DebugShakes)
182     Если (DebugShake.DataPoints.Num() > 0)
184       Объявляет — const float CutoffTime = DebugShake.DataPoints.Last().AccumulatedTime - DebugDataLimit;
185       Цикл — for (int32 Index = 0; Index < DebugShake.DataPoints.Num(); ++Index)
187         Если (DebugShake.DataPoints[Index].AccumulatedTime > CutoffTime)
189           Вызывает DebugShake.DataPoints.RemoveAt(0, Index)
190           Выходит из ближайшего цикла или switch — break;
202 Возвращает false
```

<a id="sym-1318714"></a>

## UCameraModifier_CameraShake::AddCameraShake

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 205 · function

```
UCameraShakeBase * UCameraModifier_CameraShake::AddCameraShake(TSubclassOf<UCameraShakeBase> ShakeClass,const FAddCameraShakeParams & Params)
```

AST · строки 205–327

```
207 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddCameraShake)
209 Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::AddCameraShake %ls", *GetNameSafe(ShakeClass))
211 Если (ShakeClass != nullptr)
213   Объявляет — float Scale = Params.Scale;
214   Объявляет — const UCameraShakeSourceComponent* SourceComponent = Params.SourceComponent;
215   Объявляет — const bool bIsCustomInitialized = Params.Initializer.IsBound();
218   Если (CameraOwner != nullptr && CameraOwner->PCOwner != nullptr)
220     Объявляет — const ULocalPlayer* LocalPlayer = CameraOwner->PCOwner->GetLocalPlayer();
221     Если (LocalPlayer != nullptr && LocalPlayer->ViewportClient != nullptr)
223       Если (LocalPlayer->ViewportClient->GetCurrentSplitscreenConfiguration() != ESplitScreenType::None)
225         Обновляет Scale операцией *= с SplitScreenShakeScale
230   Объявляет — UCameraShakeBase const* const ShakeCDO = GetDefault<UCameraShakeBase>(ShakeClass);
231   Объявляет — const bool bIsSingleInstance = ShakeCDO && ShakeCDO->bSingleInstance;
232   Если (bIsSingleInstance)
235     Перебор — for (FActiveCameraShakeInfo& ShakeInfo : ActiveShakes)
237       Объявляет — UCameraShakeBase* ShakeInst = ShakeInfo.ShakeInstance;
238       Если (ShakeInst && (ShakeClass == ShakeInst->GetClass()))
240         Если (!ShakeInfo.bIsCustomInitialized && !bIsCustomInitialized)
245           Записывает в ShakeInfo.ShakeSource значение SourceComponent
246           Вызывает ShakeInst->StartShake(CameraOwner, Scale, Params.PlaySpace, Params.UserPlaySpaceRot)
247           Возвращает ShakeInst
249         Иначе
254           Вызывает ShakeInst->StopShake(true)
255           Вызывает ShakeInst->TeardownShake()
257           Записывает в ShakeInfo.ShakeInstance значение nullptr
264   Объявляет — UCameraShakeBase* NewInst = ReclaimShakeFromExpiredPool(ShakeClass);
267   Если (NewInst == nullptr)
269     Записывает в NewInst значение NewObject<UCameraShakeBase>(this, ShakeClass)
272   Если (NewInst)
275     Если (bIsCustomInitialized)
277       Вызывает Params.Initializer.Execute(NewInst)
281     Объявляет — FCameraShakeBaseStartParams StartParams;
282     Записывает в StartParams.CameraManager значение CameraOwner
283     Записывает в StartParams.Scale значение Scale
284     Записывает в StartParams.PlaySpace значение Params.PlaySpace
285     Записывает в StartParams.UserPlaySpaceRot значение Params.UserPlaySpaceRot
286     Записывает в StartParams.DurationOverride значение Params.DurationOverride
287     Вызывает NewInst->StartShake(StartParams)
290     Объявляет — bool bReplacedNull = false;
291     Цикл — for (int32 Idx = 0; Idx < ActiveShakes.Num(); ++Idx)
293       Объявляет — FActiveCameraShakeInfo& ShakeInfo = ActiveShakes[Idx];
294       Если (ShakeInfo.ShakeInstance == nullptr)
296         Записывает в ShakeInfo.ShakeInstance значение NewInst
297         Записывает в ShakeInfo.ShakeSource значение SourceComponent
298         Записывает в ShakeInfo.bIsCustomInitialized значение bIsCustomInitialized
299         Записывает в bReplacedNull значение true
301         Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
302           Вызывает AddCameraShakeDebugData(ShakeInfo)
308     Если (bReplacedNull == false)
310       Объявляет — FActiveCameraShakeInfo ShakeInfo;
311       Записывает в ShakeInfo.ShakeInstance значение NewInst
312       Записывает в ShakeInfo.ShakeSource значение SourceComponent
313       Записывает в ShakeInfo.bIsCustomInitialized значение bIsCustomInitialized
314       Вызывает ActiveShakes.Emplace(ShakeInfo)
315       Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::AddCameraShake %ls Active Instance Added", *GetNameSafe(ShakeInfo.ShakeInstance))
317       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
318         Вызывает AddCameraShakeDebugData(ActiveShakes.Last())
323   Возвращает NewInst
326 Возвращает nullptr
```

<a id="sym-1318715"></a>

## UCameraModifier_CameraShake::SaveShakeInExpiredPool

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 329 · function

```
void UCameraModifier_CameraShake::SaveShakeInExpiredPool(UCameraShakeBase * ShakeInst)
```

AST · строки 329–336

```
331 Объявляет — FPooledCameraShakes& PooledCameraShakes = ExpiredPooledShakesMap.FindOrAdd(ShakeInst->GetClass());
332 Если (PooledCameraShakes.PooledShakes.Num() < 5)
334   Вызывает PooledCameraShakes.PooledShakes.Emplace(ShakeInst)
```

<a id="sym-1318716"></a>

## UCameraModifier_CameraShake::SaveShakeInExpiredPoolIfPossible

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 338 · function

```
void UCameraModifier_CameraShake::SaveShakeInExpiredPoolIfPossible(const FActiveCameraShakeInfo & ShakeInfo)
```

AST · строки 338–348

```
340 Если (ShakeInfo.ShakeInstance && !ShakeInfo.bIsCustomInitialized)
342   Вызывает SaveShakeInExpiredPool(ShakeInfo.ShakeInstance)
345 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
346   Вызывает RemoveCameraShakeDebugData(ShakeInfo)
```

<a id="sym-1318717"></a>

## UCameraModifier_CameraShake::ReclaimShakeFromExpiredPool

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 350 · function

```
UCameraShakeBase * UCameraModifier_CameraShake::ReclaimShakeFromExpiredPool(TSubclassOf<UCameraShakeBase> CameraShakeClass)
```

AST · строки 350–363

```
352 Если (FPooledCameraShakes* PooledCameraShakes = ExpiredPooledShakesMap.Find(CameraShakeClass))
354   Если (PooledCameraShakes->PooledShakes.Num() > 0)
356     Объявляет — UCameraShakeBase* OldShake = PooledCameraShakes->PooledShakes.Pop();
358     Записывает в OldShake значение NewObject<UCameraShakeBase>(this, CameraShakeClass, OldShake->GetFName())
359     Возвращает OldShake
362 Возвращает nullptr
```

<a id="sym-1318718"></a>

## UCameraModifier_CameraShake::RemoveInvalidObjectsFromExpiredPool

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 365 · function

```
void UCameraModifier_CameraShake::RemoveInvalidObjectsFromExpiredPool()
```

AST · строки 365–383

```
367 Цикл — for (auto CamShakeItr = ExpiredPooledShakesMap.CreateIterator(); CamShakeItr; ++CamShakeItr)
369   Если (!IsValid(CamShakeItr.Key()))
371     Вызывает CamShakeItr.RemoveCurrent()
372     Переходит к следующей итерации — continue;
374   Объявляет — TArray<TObjectPtr<UCameraShakeBase>>& PooledShakes = CamShakeItr.Value().PooledShakes;
375   Цикл — for (int32 i = PooledShakes.Num() - 1; i >= 0; --i)
377     Если (!IsValid(PooledShakes[i]))
379       Вызывает PooledShakes.RemoveAtSwap(i)
```

<a id="sym-1318719"></a>

## UCameraModifier_CameraShake::GetActiveCameraShakes

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 385 · function

```
void UCameraModifier_CameraShake::GetActiveCameraShakes(TArray<FActiveCameraShakeInfo> & ActiveCameraShakes) const
```

Передаёт управление ActiveCameraShakes.Append с аргументами ActiveShakes. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает ActiveCameraShakes.Append(ActiveShakes)
```

<a id="sym-1318720"></a>

## UCameraModifier_CameraShake::RemoveCameraShake

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 390 · function

```
void UCameraModifier_CameraShake::RemoveCameraShake(UCameraShakeBase * ShakeInst,bool bImmediately)
```

AST · строки 390–408

```
392 Цикл — for (int32 i = 0; i < ActiveShakes.Num(); ++i)
394   Объявляет — FActiveCameraShakeInfo& ShakeInfo = ActiveShakes[i];
395   Если (ShakeInfo.ShakeInstance == ShakeInst)
397     Вызывает ShakeInst->StopShake(bImmediately)
398     Если (bImmediately)
400       Вызывает ShakeInst->TeardownShake()
401       Вызывает SaveShakeInExpiredPoolIfPossible(ShakeInfo)
402       Вызывает ActiveShakes.RemoveAt(i, 1)
403       Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::RemoveCameraShake %ls", *GetNameSafe(ShakeInfo.ShakeInstance))
405     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1318721"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakesOfClass

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 410 · function

```
void UCameraModifier_CameraShake::RemoveAllCameraShakesOfClass(TSubclassOf<UCameraShakeBase> ShakeClass,bool bImmediately)
```

AST · строки 410–428

```
412 Цикл — for (int32 i = ActiveShakes.Num()- 1; i >= 0; --i)
414   Объявляет — FActiveCameraShakeInfo& ShakeInfo = ActiveShakes[i];
415   Объявляет — UCameraShakeBase* ShakeInst = ShakeInfo.ShakeInstance;
416   Если (ShakeInst != nullptr && (ShakeInst->GetClass()->IsChildOf(ShakeClass)))
418     Вызывает ShakeInst->StopShake(bImmediately)
419     Если (bImmediately)
421       Вызывает ShakeInst->TeardownShake()
422       Вызывает SaveShakeInExpiredPoolIfPossible(ShakeInfo)
423       Вызывает ActiveShakes.RemoveAt(i, 1)
424       Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::RemoveAllCameraShakesOfClass %ls", *GetNameSafe(ShakeInfo.ShakeInstance))
```

<a id="sym-1318722"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakesFromSource

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 430 · function

```
void UCameraModifier_CameraShake::RemoveAllCameraShakesFromSource(const UCameraShakeSourceComponent * SourceComponent,bool bImmediately)
```

AST · строки 430–447

```
432 Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; --i)
434   Объявляет — FActiveCameraShakeInfo& ShakeInfo = ActiveShakes[i];
435   Если (ShakeInfo.ShakeSource.Get() == SourceComponent && ShakeInfo.ShakeInstance != nullptr)
437     Вызывает ShakeInfo.ShakeInstance->StopShake(bImmediately)
438     Если (bImmediately)
440       Вызывает ShakeInfo.ShakeInstance->TeardownShake()
441       Вызывает SaveShakeInExpiredPoolIfPossible(ShakeInfo)
442       Вызывает ActiveShakes.RemoveAt(i, 1)
443       Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::RemoveAllCameraShakesFromSource %ls", *GetNameSafe(ShakeInfo.ShakeInstance))
```

<a id="sym-1318723"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakesOfClassFromSource

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 449 · function

```
void UCameraModifier_CameraShake::RemoveAllCameraShakesOfClassFromSource(TSubclassOf<UCameraShakeBase> ShakeClass,const UCameraShakeSourceComponent * SourceComponent,bool bImmediately)
```

AST · строки 449–468

```
451 Цикл — for (int32 i = ActiveShakes.Num() - 1; i >= 0; --i)
453   Объявляет — FActiveCameraShakeInfo& ShakeInfo = ActiveShakes[i];
454   Если (ShakeInfo.ShakeSource.Get() == SourceComponent && ShakeInfo.ShakeInstance != nullptr && ShakeInfo.ShakeInstance->GetClass()->IsChildOf(ShakeClass))
458     Вызывает ShakeInfo.ShakeInstance->StopShake(bImmediately)
459     Если (bImmediately)
461       Вызывает ShakeInfo.ShakeInstance->TeardownShake()
462       Вызывает SaveShakeInExpiredPoolIfPossible(ShakeInfo)
463       Вызывает ActiveShakes.RemoveAt(i, 1)
464       Вызывает UE_LOGF(LogCameraShake, Verbose, "UCameraModifier_CameraShake::RemoveAllCameraShakesOfClassFromSource %ls", *GetNameSafe(ShakeInfo.ShakeInstance))
```

<a id="sym-1318724"></a>

## UCameraModifier_CameraShake::RemoveAllCameraShakes

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 470 · function

```
void UCameraModifier_CameraShake::RemoveAllCameraShakes(bool bImmediately)
```

AST · строки 470–489

```
473 Перебор — for (FActiveCameraShakeInfo& ShakeInfo : ActiveShakes)
475   Вызывает ShakeInfo.ShakeInstance->StopShake(bImmediately)
478 Если (bImmediately)
480   Перебор — for (FActiveCameraShakeInfo& ShakeInfo : ActiveShakes)
482     Вызывает ShakeInfo.ShakeInstance->TeardownShake()
483     Вызывает SaveShakeInExpiredPoolIfPossible(ShakeInfo)
487   Вызывает ActiveShakes.Empty()
```

<a id="sym-1318725"></a>

## UCameraModifier_CameraShake::DisplayDebug

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 491 · function

```
void UCameraModifier_CameraShake::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 491–524

```
493 Вызывает Canvas->SetDrawColor(FColor::Yellow)
494 Объявляет — UFont* DrawFont = GEngine->GetSmallFont();
496 Объявляет — int Indentation = 1;
497 Объявляет — int LineNumber = FMath::CeilToInt(YPos / YL);
499 Вызывает Canvas->DrawText(DrawFont, FString::Printf(TEXT("Modifier_CameraShake %s, Alpha:%f"), *GetNameSafe(this), Alpha), Indentation * YL, (LineNumber++) * YL)
501 Записывает в Indentation значение 2
502 Цикл — for (int i = 0; i < ActiveShakes.Num(); i++)
504   Объявляет — FActiveCameraShakeInfo& ShakeInfo = ActiveShakes[i];
506   Если (ShakeInfo.ShakeInstance != nullptr)
508     Объявляет — const FString DurationString = !ShakeInfo.ShakeInstance->GetCameraShakeDuration().IsInfinite() ? FString::SanitizeFloat(ShakeInfo.ShakeInstance->GetCameraShakeDuration().Get()) : TEXT("Infinite");
510     Вызывает Canvas->DrawText(DrawFont, FString::Printf(TEXT("[%d] %s Source:%s"), i, *GetNameSafe(ShakeInfo.ShakeInstance), *GetNameSafe(ShakeInfo.ShakeSource.Get())), Indentation * YL, (LineNumber++) * YL)
517 Записывает в YPos значение LineNumber * YL
519 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
520   Вызывает DisplayDebugGraphs(Canvas, DebugDisplay)
523 Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
```

<a id="sym-1318726"></a>

## UCameraModifier_CameraShake::AddCameraShakeDebugData

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 528 · function

```
void UCameraModifier_CameraShake::AddCameraShakeDebugData(FActiveCameraShakeInfo & ShakeInfo)
```

AST · строки 528–553

```
530 Объявляет — FString ShakeInstanceName = GetNameSafe(ShakeInfo.ShakeInstance);
531 Объявляет — TSubclassOf<UCameraShakeBase> ShakeClass = ShakeInfo.ShakeInstance->GetClass();
533 Цикл — for (int32 Index = 0; Index < DebugShakes.Num(); ++Index)
535   Объявляет — FCameraShakeDebugData& DebugShake = DebugShakes[Index];
537   Если (DebugShake.bIsInactive && DebugShake.ShakeClass == ShakeClass && DebugShake.ShakeInstanceName == ShakeInstanceName)
542     Записывает в ShakeInfo.DebugDataIndex значение Index
543     Записывает в DebugShake.bIsInactive значение false
544     Записывает в DebugShake.TimeInactive значение 0.f
545     Завершает вызов без значения
549 Объявляет — FCameraShakeDebugData NewDebugShake;
550 Записывает в NewDebugShake.ShakeClass значение ShakeClass
551 Записывает в NewDebugShake.ShakeInstanceName значение ShakeInstanceName
552 Записывает в ShakeInfo.DebugDataIndex значение DebugShakes.Emplace(NewDebugShake)
```

<a id="sym-1318727"></a>

## UCameraModifier_CameraShake::RemoveCameraShakeDebugData

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 555 · function

```
void UCameraModifier_CameraShake::RemoveCameraShakeDebugData(const FActiveCameraShakeInfo & ShakeInfo)
```

AST · строки 555–566

```
557 Если (ShakeInfo.DebugDataIndex != INDEX_NONE)
561   Вызывает ensure(DebugShakes.IsValidIndex(ShakeInfo.DebugDataIndex))
562   Вызывает ensure(DebugShakes[ShakeInfo.DebugDataIndex].bIsInactive == false)
563   Записывает в DebugShakes[ShakeInfo.DebugDataIndex].bIsInactive значение true
564   Записывает в DebugShakes[ShakeInfo.DebugDataIndex].TimeInactive значение 0.f
```

<a id="sym-1318728"></a>

## UCameraModifier_CameraShake::DisplayDebugGraphs

Source/Runtime/Engine/Private/Camera/CameraModifier_CameraShake.cpp, строка 568 · function

```
void UCameraModifier_CameraShake::DisplayDebugGraphs(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay)
```

AST · строки 568–788

```
570 Объявляет — const bool bPreviousRecordDebugData = bRecordDebugData;
573 Объявляет — const bool bShowLocationDebug = GShowCameraShakeDebugCVar.GetValueOnGameThread() && GShowCameraShakeDebugLocationCVar.GetValueOnGameThread();
575 Объявляет — const bool bShowRotationDebug = GShowCameraShakeDebugCVar.GetValueOnGameThread() && GShowCameraShakeDebugRotationCVar.GetValueOnGameThread();
577 Записывает в bRecordDebugData значение bShowLocationDebug || bShowRotationDebug
579 Если (!bRecordDebugData)
581   Завершает вызов без значения
584 Если (!bPreviousRecordDebugData)
588   Перебор — for (FActiveCameraShakeInfo& ShakeInfo : ActiveShakes)
590     Если (ShakeInfo.DebugDataIndex == INDEX_NONE)
592       Вызывает AddCameraShakeDebugData(ShakeInfo)
597 Вызывает Canvas->SetDrawColor(FColor::Yellow)
598 Объявляет — UFont* DrawFont = GEngine->GetSmallFont();
599 Объявляет — const float FontHeight = DrawFont->GetMaxCharHeight();
601 Объявляет — const bool bDrawLargeGraphs = GCameraShakeDebugLargeGraphCVar.GetValueOnGameThread();
603 Объявляет — const float GraphWidth = bDrawLargeGraphs ? 320.f : 160.f;
604 Объявляет — const float GraphHeight = bDrawLargeGraphs ? 120.f : 60.0f;
605 Объявляет — const float GraphRightXPos = Canvas->SizeX - 20;
606 Объявляет — const float GraphLeftXPos = GraphRightXPos - GraphWidth;
608 Объявляет — const float DebugDataLimit = GCameraShakeDebugInfoRecordLimitCVar.GetValueOnGameThread();
609 Объявляет — const float PixelsPerSecond = GraphWidth / (DebugDataLimit > 0 ? DebugDataLimit : 3.f);
611 Цикл — for (int i = 0; i < DebugShakes.Num(); i++)
613   Объявляет — const FCameraShakeDebugData& DebugShake = DebugShakes[i];
614   Если (DebugShake.DataPoints.IsEmpty())
616     Переходит к следующей итерации — continue;
619   Объявляет — const float GraphTopYPos = 20 + (i * (GraphHeight + FontHeight + 20));
622   Объявляет — FLinearColor BackgroundColor = FLinearColor(0.0f, 0.0f, 0.0f, 0.7f);
623   Объявляет — FCanvasTileItem BackgroundTile( FVector2D(GraphLeftXPos, GraphTopYPos), FVector2D(GraphWidth, GraphHeight), BackgroundColor);
627   Записывает в BackgroundTile.BlendMode значение SE_BLEND_AlphaBlend
628   Вызывает Canvas->DrawItem(BackgroundTile)
631   Вызывает Canvas->DrawText(DrawFont, *DebugShake.ShakeInstanceName, GraphLeftXPos, GraphTopYPos + GraphHeight + 10)
633   Объявляет — FBatchedElements* BatchedElements = Canvas->Canvas->GetBatchedElements(FCanvas::ET_Line);
634   Объявляет — FHitProxyId HitProxyId = Canvas->Canvas->GetHitProxyId();
635   Объявляет — const float GraphBottomYPos = GraphTopYPos + GraphHeight;
638   Объявляет — float MaxLocationValue = 0.f;
639   Объявляет — float MinLocationValue = 0.f;
640   Объявляет — float MaxRotationValue = 0.f;
641   Объявляет — float MinRotationValue = 0.f;
643   Цикл — for (int32 DataIndex = 0; DataIndex < DebugShake.DataPoints.Num(); ++DataIndex)
645     Объявляет — const FCameraShakeDebugDataPoint& DataPoint = DebugShake.DataPoints[DataIndex];
647     Записывает в MaxLocationValue значение FMath::Max(MaxLocationValue, DataPoint.DeltaLocation.X)
648     Записывает в MaxLocationValue значение FMath::Max(MaxLocationValue, DataPoint.DeltaLocation.Y)
649     Записывает в MaxLocationValue значение FMath::Max(MaxLocationValue, DataPoint.DeltaLocation.Z)
650     Записывает в MinLocationValue значение FMath::Min(MinLocationValue, DataPoint.DeltaLocation.X)
651     Записывает в MinLocationValue значение FMath::Min(MinLocationValue, DataPoint.DeltaLocation.Y)
652     Записывает в MinLocationValue значение FMath::Min(MinLocationValue, DataPoint.DeltaLocation.Z)
654     Записывает в MaxRotationValue значение FMath::Max(MaxRotationValue, DataPoint.DeltaRotation.Yaw)
655     Записывает в MaxRotationValue значение FMath::Max(MaxRotationValue, DataPoint.DeltaRotation.Pitch)
656     Записывает в MaxRotationValue значение FMath::Max(MaxRotationValue, DataPoint.DeltaRotation.Roll)
657     Записывает в MinRotationValue значение FMath::Min(MinRotationValue, DataPoint.DeltaRotation.Yaw)
658     Записывает в MinRotationValue значение FMath::Min(MinRotationValue, DataPoint.DeltaRotation.Pitch)
659     Записывает в MinRotationValue значение FMath::Min(MinRotationValue, DataPoint.DeltaRotation.Roll)
662   Объявляет — const float Threshold = 0.005f;
663   Если (MaxLocationValue - MinLocationValue < Threshold * 2.f)
665     Обновляет MaxLocationValue операцией += с Threshold
666     Обновляет MinLocationValue операцией -= с Threshold
668   Если (MaxRotationValue - MinRotationValue < Threshold * 2.f)
670     Обновляет MaxRotationValue операцией += с Threshold
671     Обновляет MinRotationValue операцией -= с Threshold
675   Если (bShowLocationDebug && bShowRotationDebug)
677     Объявляет — int MaxLabelHeight, MaxLabelWidth;
678     Объявляет — FString MaxLabel = FString::Printf(TEXT("L=%.02f R=%.02f"), MaxLocationValue, MaxRotationValue);
679     Вызывает DrawFont->GetStringHeightAndWidth(MaxLabel, MaxLabelHeight, MaxLabelWidth)
681     Объявляет — int MinLabelHeight, MinLabelWidth;
682     Объявляет — FString MinLabel = FString::Printf(TEXT("L=%.02f R=%.02f"), MinLocationValue, MinRotationValue);
683     Вызывает DrawFont->GetStringHeightAndWidth(MinLabel, MinLabelHeight, MinLabelWidth)
685     Вызывает Canvas->DrawText(DrawFont, MaxLabel, GraphLeftXPos - MaxLabelWidth - 10, GraphTopYPos)
686     Вызывает Canvas->DrawText(DrawFont, MinLabel, GraphLeftXPos - MinLabelWidth - 10, GraphTopYPos + GraphHeight - MinLabelHeight)
688   Иначе
688     Если (bShowLocationDebug)
690       Объявляет — int MaxLabelHeight, MaxLabelWidth;
691       Объявляет — FString MaxLabel = FString::Printf(TEXT("%.02f"), MaxLocationValue);
692       Вызывает DrawFont->GetStringHeightAndWidth(MaxLabel, MaxLabelHeight, MaxLabelWidth)
694       Объявляет — int MinLabelHeight, MinLabelWidth;
695       Объявляет — FString MinLabel = FString::Printf(TEXT("%.02f"), MinLocationValue);
696       Вызывает DrawFont->GetStringHeightAndWidth(MinLabel, MinLabelHeight, MinLabelWidth)
698       Вызывает Canvas->DrawText(DrawFont, MaxLabel, GraphLeftXPos - MaxLabelWidth - 10, GraphTopYPos)
699       Вызывает Canvas->DrawText(DrawFont, MinLabel, GraphLeftXPos - MinLabelWidth - 10, GraphTopYPos + GraphHeight - MinLabelHeight)
701     Иначе
701       Если (bShowRotationDebug)
703         Объявляет — int MaxLabelHeight, MaxLabelWidth;
704         Объявляет — FString MaxLabel = FString::Printf(TEXT("%.02f"), MaxRotationValue);
705         Вызывает DrawFont->GetStringHeightAndWidth(MaxLabel, MaxLabelHeight, MaxLabelWidth)
707         Объявляет — int MinLabelHeight, MinLabelWidth;
708         Объявляет — FString MinLabel = FString::Printf(TEXT("%.02f"), MinRotationValue);
709         Вызывает DrawFont->GetStringHeightAndWidth(MinLabel, MinLabelHeight, MinLabelWidth)
711         Вызывает Canvas->DrawText(DrawFont, MaxLabel, GraphLeftXPos - MaxLabelWidth - 10, GraphTopYPos)
712         Вызывает Canvas->DrawText(DrawFont, MinLabel, GraphLeftXPos - MinLabelWidth - 10, GraphTopYPos + GraphHeight - MinLabelHeight)
716   Объявляет — const float LocationUnitsPerPixel = (MaxLocationValue - MinLocationValue) / GraphHeight;
717   Объявляет — const float RotationUnitsPerPixel = (MaxRotationValue - MinRotationValue) / GraphHeight;
719   Объявляет — FLinearColor LocationXStatColor(1.0f, 0.1f, 0.1f);
720   Объявляет — FLinearColor LocationYStatColor(0.1f, 1.0f, 0.1f);
721   Объявляет — FLinearColor LocationZStatColor(0.1f, 0.1f, 1.0f);
723   Объявляет — FLinearColor RotationXStatColor(1.0f, 1.0f, 0.1f);
724   Объявляет — FLinearColor RotationYStatColor(1.0f, 0.5f, 0.1f);
725   Объявляет — FLinearColor RotationZStatColor(0.1f, 0.8f, 0.8f);
727   Объявляет — const float TimeOffset = DebugShake.DataPoints[0].AccumulatedTime;
729   Цикл — for (int32 DataIndex = 1; DataIndex < DebugShake.DataPoints.Num(); ++DataIndex)
731     Объявляет — const FCameraShakeDebugDataPoint& PrevDataPoint = DebugShake.DataPoints[DataIndex - 1];
732     Объявляет — const float PrevOffsetX = (PrevDataPoint.AccumulatedTime - TimeOffset) * PixelsPerSecond;
734     Объявляет — const FCameraShakeDebugDataPoint& NextDataPoint = DebugShake.DataPoints[DataIndex];
735     Объявляет — const float NextOffsetX = (NextDataPoint.AccumulatedTime - TimeOffset) * PixelsPerSecond;
737     Если (bShowLocationDebug)
739       Объявляет — const FVector PrevLocationPixels( (PrevDataPoint.DeltaLocation.X - MinLocationValue) / LocationUnitsPerPixel, (PrevDataPoint.DeltaLocation.Y - MinLocationValue) / LocationUnitsPerPixel, (PrevDataPoint.DeltaLocation.Z - MinLocationValue) / LocationUnitsPerPixel);
744       Объявляет — const FVector NextLocationPixels( (NextDataPoint.DeltaLocation.X - MinLocationValue) / LocationUnitsPerPixel, (NextDataPoint.DeltaLocation.Y - MinLocationValue) / LocationUnitsPerPixel, (NextDataPoint.DeltaLocation.Z - MinLocationValue) / LocationUnitsPerPixel);
749       Объявляет — const FVector LineStartLocationX(GraphLeftXPos + PrevOffsetX, GraphBottomYPos - PrevLocationPixels.X, 0.0f);
750       Объявляет — const FVector LineStartLocationY(GraphLeftXPos + PrevOffsetX, GraphBottomYPos - PrevLocationPixels.Y, 0.0f);
751       Объявляет — const FVector LineStartLocationZ(GraphLeftXPos + PrevOffsetX, GraphBottomYPos - PrevLocationPixels.Z, 0.0f);
753       Объявляет — const FVector LineEndLocationX(GraphLeftXPos + NextOffsetX, GraphBottomYPos - NextLocationPixels.X, 0.0f);
754       Объявляет — const FVector LineEndLocationY(GraphLeftXPos + NextOffsetX, GraphBottomYPos - NextLocationPixels.Y, 0.0f);
755       Объявляет — const FVector LineEndLocationZ(GraphLeftXPos + NextOffsetX, GraphBottomYPos - NextLocationPixels.Z, 0.0f);
757       Вызывает BatchedElements->AddLine(LineStartLocationX, LineEndLocationX, LocationXStatColor, HitProxyId)
758       Вызывает BatchedElements->AddLine(LineStartLocationY, LineEndLocationY, LocationYStatColor, HitProxyId)
759       Вызывает BatchedElements->AddLine(LineStartLocationZ, LineEndLocationZ, LocationZStatColor, HitProxyId)
762     Если (bShowRotationDebug)
764       Объявляет — const FVector PrevRotationPixels( (PrevDataPoint.DeltaRotation.Yaw - MinRotationValue) / RotationUnitsPerPixel, (PrevDataPoint.DeltaRotation.Pitch - MinRotationValue) / RotationUnitsPerPixel, (PrevDataPoint.DeltaRotation.Roll - MinRotationValue) / RotationUnitsPerPixel);
769       Объявляет — const FVector NextRotationPixels( (NextDataPoint.DeltaRotation.Yaw - MinRotationValue) / RotationUnitsPerPixel, (NextDataPoint.DeltaRotation.Pitch - MinRotationValue) / RotationUnitsPerPixel, (NextDataPoint.DeltaRotation.Roll - MinRotationValue) / RotationUnitsPerPixel);
774       Объявляет — const FVector LineStartRotationX(GraphLeftXPos + PrevOffsetX, GraphBottomYPos - PrevRotationPixels.X, 0.0f);
775       Объявляет — const FVector LineStartRotationY(GraphLeftXPos + PrevOffsetX, GraphBottomYPos - PrevRotationPixels.Y, 0.0f);
776       Объявляет — const FVector LineStartRotationZ(GraphLeftXPos + PrevOffsetX, GraphBottomYPos - PrevRotationPixels.Z, 0.0f);
778       Объявляет — const FVector LineEndRotationX(GraphLeftXPos + NextOffsetX, GraphBottomYPos - NextRotationPixels.X, 0.0f);
779       Объявляет — const FVector LineEndRotationY(GraphLeftXPos + NextOffsetX, GraphBottomYPos - NextRotationPixels.Y, 0.0f);
780       Объявляет — const FVector LineEndRotationZ(GraphLeftXPos + NextOffsetX, GraphBottomYPos - NextRotationPixels.Z, 0.0f);
782       Вызывает BatchedElements->AddLine(LineStartRotationX, LineEndRotationX, RotationXStatColor, HitProxyId)
783       Вызывает BatchedElements->AddLine(LineStartRotationY, LineEndRotationY, RotationYStatColor, HitProxyId)
784       Вызывает BatchedElements->AddLine(LineStartRotationZ, LineEndRotationZ, RotationZStatColor, HitProxyId)
```

<a id="sym-1318729"></a>

## ICameraModularFeature::GetModularFeatureName

Source/Runtime/Engine/Private/Camera/CameraModularFeature.cpp, строка 6 · function

```
FName ICameraModularFeature::GetModularFeatureName()
```

AST · строки 6–10

```
8 Объявляет — static FName FeatureName = FName("Camera");
9 Возвращает FeatureName
```

<a id="sym-1318730"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCameraPhotography,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318731"></a>

## FCameraPhotographyManager::FCameraPhotographyManager

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 24 · function

```
FCameraPhotographyManager::FCameraPhotographyManager()
```

AST · строки 24–45

```
25 Инициализирует — : ActiveImpl(nullptr)
27 Объявляет — bool bIsSupported = false;
30 Объявляет — TArray<ICameraPhotographyModule*> PluginImplementations = IModularFeatures::Get().GetModularFeatureImplementations<ICameraPhotographyModule>(ICameraPhotographyModule::GetModularFeatureName());
33 Цикл — for (auto CameraPhotoIt = PluginImplementations.CreateIterator(); CameraPhotoIt && !ActiveImpl.IsValid(); ++CameraPhotoIt)
35   Записывает в ActiveImpl значение (*CameraPhotoIt)->CreateCameraPhotography()
38 Если (ActiveImpl.IsValid())
40   Вызывает UE_LOGF(LogCameraPhotography, Log, "Photography camera created.  Provider=%ls, Supported=%d", ActiveImpl->GetProviderName(), ActiveImpl->IsSupported())
41   Записывает в bIsSupported значение ActiveImpl->IsSupported()
44 Вызывает CVarPhotographyAvailable->Set(bIsSupported ? 1 : 0)
```

<a id="sym-1318732"></a>

## FCameraPhotographyManager::~FCameraPhotographyManager

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 47 · function

```
FCameraPhotographyManager::~FCameraPhotographyManager()
```

AST · строки 47–54

```
49 Если (ActiveImpl.IsValid())
51   Вызывает UE_LOGF(LogCameraPhotography, Log, "Photography camera destroyed.  Provider=%ls, Supported=%d", ActiveImpl->GetProviderName(), ActiveImpl->IsSupported())
52   Вызывает ActiveImpl.Reset()
```

<a id="sym-1318733"></a>

## FCameraPhotographyManager::IsSupported

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 62 · function

```
bool FCameraPhotographyManager::IsSupported(UWorld * InWorld)
```

AST · строки 62–73

```
65 Если (InWorld && InWorld->GetNetMode() != NM_DedicatedServer)
67   Если (ICameraPhotography* Impl = Get().ActiveImpl.Get())
69     Возвращает Impl->IsSupported()
72 Возвращает false
```

<a id="sym-1318734"></a>

## FCameraPhotographyManager::Get

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 76 · function

```
FCameraPhotographyManager & FCameraPhotographyManager::Get()
```

Границы Ctags · строки 76–85

```
78 Если (nullptr == Singleton)
80   Записывает в Singleton значение new FCameraPhotographyManager()
81   Вызывает FCoreDelegates::OnExit.AddStatic(Destroy)
84 Возвращает *Singleton
```

<a id="sym-1318735"></a>

## FCameraPhotographyManager::Destroy

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 87 · function

```
void FCameraPhotographyManager::Destroy()
```

AST · строки 87–91

```
89 Операция — delete Singleton
90 Записывает в Singleton значение nullptr
```

<a id="sym-1318736"></a>

## FCameraPhotographyManager::UpdateCamera

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 93 · function

```
bool FCameraPhotographyManager::UpdateCamera(FMinimalViewInfo & InOutPOV,APlayerCameraManager * PCMgr)
```

AST · строки 93–100

```
95 Если (ActiveImpl.IsValid())
97   Возвращает ActiveImpl->UpdateCamera(InOutPOV, PCMgr)
99 Возвращает false
```

<a id="sym-1318737"></a>

## FCameraPhotographyManager::UpdatePostProcessing

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 102 · function

```
void FCameraPhotographyManager::UpdatePostProcessing(FPostProcessSettings & InOutPostProcessingSettings)
```

AST · строки 102–108

```
104 Если (ActiveImpl.IsValid())
106   Вызывает ActiveImpl->UpdatePostProcessing(InOutPostProcessingSettings)
```

<a id="sym-1318738"></a>

## FCameraPhotographyManager::StartSession

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 110 · function

```
void FCameraPhotographyManager::StartSession()
```

AST · строки 110–116

```
112 Если (ActiveImpl.IsValid())
114   Вызывает ActiveImpl->StartSession()
```

<a id="sym-1318739"></a>

## FCameraPhotographyManager::StopSession

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 118 · function

```
void FCameraPhotographyManager::StopSession()
```

AST · строки 118–124

```
120 Если (ActiveImpl.IsValid())
122   Вызывает ActiveImpl->StopSession()
```

<a id="sym-1318740"></a>

## FCameraPhotographyManager::SetUIControlVisibility

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 126 · function

```
void FCameraPhotographyManager::SetUIControlVisibility(uint8 UIControlTarget,bool bIsVisible)
```

AST · строки 126–132

```
128 Если (ActiveImpl.IsValid())
130   Вызывает ActiveImpl->SetUIControlVisibility(UIControlTarget, bIsVisible)
```

<a id="sym-1318741"></a>

## FCameraPhotographyManager::DefaultConstrainCamera

Source/Runtime/Engine/Private/Camera/CameraPhotography.cpp, строка 134 · function

```
void FCameraPhotographyManager::DefaultConstrainCamera(const FVector NewCameraLocation,const FVector PreviousCameraLocation,const FVector OriginalCameraLocation,FVector & OutCameraLocation,APlayerCameraManager * PCMgr)
```

AST · строки 134–143

```
137 Записывает в OutCameraLocation значение NewCameraLocation
139 Если (ActiveImpl.IsValid())
141   Вызывает ActiveImpl->DefaultConstrainCamera(NewCameraLocation, PreviousCameraLocation, OriginalCameraLocation, OutCameraLocation, PCMgr)
```

<a id="sym-1318742"></a>

## UCameraShakeBase::UCameraShakeBase

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 23 · function

```
UCameraShakeBase::UCameraShakeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–38

```
24 Инициализирует — : Super(ObjectInitializer) , bSingleInstance(false) , ShakeScale(1.f) , PlaySpace(ECameraShakePlaySpace::CameraLocal) , bIsActive(false)
30 Записывает в RootShakePattern значение static_cast<UCameraShakePattern*>(ObjectInitializer.CreateDefaultSubobject( this, TEXT("RootShakePattern"), UCameraShakePattern::StaticClass(), nullptr, // No class to create by default false, // Not required false // Not transient ))
```

<a id="sym-1318743"></a>

## UCameraShakeBase::GetCameraShakeDuration

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 40 · function

```
FCameraShakeDuration UCameraShakeBase::GetCameraShakeDuration() const
```

AST · строки 40–45

```
42 Объявляет — FCameraShakeInfo TempInfo;
43 Вызывает GetShakeInfo(TempInfo)
44 Возвращает TempInfo.Duration
```

<a id="sym-1318744"></a>

## FCameraShakeState::FCameraShakeState

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 47 · function

```
FCameraShakeState::FCameraShakeState()
```

AST · строки 47–57

```
48 Инициализирует — : ElapsedTime(0.f) , CurrentBlendInTime(0.f) , CurrentBlendOutTime(0.f) , bIsBlendingIn(false) , bIsBlendingOut(false) , bIsPlaying(false) , bHasBlendIn(false) , bHasBlendOut(false)
56 Пустое тело функции.
```

<a id="sym-1318745"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 59 · function

```
void FCameraShakeState::Start(const FCameraShakeInfo & InShakeInfo)
```

AST · строки 59–62

```
61 Вызывает Start(InShakeInfo, TOptional<float>())
```

<a id="sym-1318746"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 64 · function

```
void FCameraShakeState::Start(const FCameraShakeInfo & InShakeInfo,TOptional<float> InDurationOverride)
```

AST · строки 64–97

```
66 Объявляет — const FCameraShakeState PrevState(*this);
69 Записывает в ShakeInfo значение InShakeInfo
70 Записывает в bHasBlendIn значение ShakeInfo.BlendIn > 0.f
71 Записывает в bHasBlendOut значение ShakeInfo.BlendOut > 0.f
73 Если (InDurationOverride.IsSet())
75   Записывает в ShakeInfo.Duration значение FCameraShakeDuration(InDurationOverride.GetValue())
79 Вызывает InitializePlaying()
81 Если (PrevState.bIsPlaying)
85   Если (bHasBlendIn && PrevState.bHasBlendOut && PrevState.bIsBlendingOut)
88     Записывает в CurrentBlendInTime значение ShakeInfo.BlendIn * (1.f - PrevState.CurrentBlendOutTime / PrevState.ShakeInfo.BlendOut)
90   Иначе
90     Если (bHasBlendIn && !PrevState.bHasBlendOut)
94       Записывает в bIsBlendingIn значение false
```

<a id="sym-1318747"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 99 · function

```
void FCameraShakeState::Start(const UCameraShakePattern * InShakePattern)
```

AST · строки 99–105

```
101 Вызывает check(InShakePattern)
102 Объявляет — FCameraShakeInfo Info;
103 Вызывает InShakePattern->GetShakePatternInfo(Info)
104 Вызывает Start(Info)
```

<a id="sym-1318748"></a>

## FCameraShakeState::Start

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 107 · function

```
void FCameraShakeState::Start(const UCameraShakePattern * InShakePattern,const FCameraShakePatternStartParams & InParams)
```

AST · строки 107–118

```
109 Вызывает check(InShakePattern)
110 Объявляет — FCameraShakeInfo Info;
111 Вызывает InShakePattern->GetShakePatternInfo(Info)
112 Объявляет — TOptional<float> DurationOverride;
113 Если (InParams.bOverrideDuration)
115   Записывает в DurationOverride значение InParams.DurationOverride
117 Вызывает Start(Info, DurationOverride)
```

<a id="sym-1318749"></a>

## FCameraShakeState::InitializePlaying

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 120 · function

```
void FCameraShakeState::InitializePlaying()
```

AST · строки 120–128

```
122 Записывает в ElapsedTime значение 0.f
123 Записывает в CurrentBlendInTime значение 0.f
124 Записывает в CurrentBlendOutTime значение 0.f
125 Записывает в bIsBlendingIn значение bHasBlendIn
126 Записывает в bIsBlendingOut значение false
127 Записывает в bIsPlaying значение true
```

<a id="sym-1318750"></a>

## FCameraShakeState::Update

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 130 · function

```
float FCameraShakeState::Update(float DeltaTime)
```

AST · строки 130–201

```
135 Объявляет — float BlendingWeight = 1.f;
138 Обновляет ElapsedTime операцией += с DeltaTime
139 Если (bIsBlendingIn)
141   Обновляет CurrentBlendInTime операцией += с DeltaTime
143 Если (bIsBlendingOut)
145   Обновляет CurrentBlendOutTime операцией += с DeltaTime
149 Если (HasDuration())
151   Объявляет — const float ShakeDuration = ShakeInfo.Duration.Get();
152   Если (ElapsedTime < 0.f || ElapsedTime >= ShakeDuration)
155     Записывает в bIsPlaying значение false
156     Возвращает 0.f
159   Объявляет — const float DurationRemaining = (ShakeDuration - ElapsedTime);
160   Если (bHasBlendOut && !bIsBlendingOut && DurationRemaining < ShakeInfo.BlendOut)
163     Записывает в bIsBlendingOut значение true
164     Записывает в CurrentBlendOutTime значение (ShakeInfo.BlendOut - DurationRemaining)
169 Если (bHasBlendIn && bIsBlendingIn)
171   Если (CurrentBlendInTime < ShakeInfo.BlendIn)
173     Обновляет BlendingWeight операцией *= с (CurrentBlendInTime / ShakeInfo.BlendIn)
175   Иначе
178     Записывает в bIsBlendingIn значение false
179     Записывает в CurrentBlendInTime значение ShakeInfo.BlendIn
182 Если (bHasBlendOut && bIsBlendingOut)
184   Если (CurrentBlendOutTime < ShakeInfo.BlendOut)
186     Обновляет BlendingWeight операцией *= с (1.f - CurrentBlendOutTime / ShakeInfo.BlendOut)
188   Иначе
191     Записывает в bIsBlendingOut значение false
192     Записывает в CurrentBlendOutTime значение ShakeInfo.BlendOut
196     Записывает в bIsPlaying значение false
197     Возвращает 0.f
200 Возвращает BlendingWeight
```

<a id="sym-1318751"></a>

## FCameraShakeState::Scrub

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 203 · function

```
float FCameraShakeState::Scrub(float AbsoluteTime)
```

AST · строки 203–208

```
206 Вызывает InitializePlaying()
207 Возвращает Update(AbsoluteTime)
```

<a id="sym-1318752"></a>

## FCameraShakeState::Stop

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 210 · function

```
void FCameraShakeState::Stop(bool bImmediately)
```

AST · строки 210–225

```
213 Если (bImmediately || !bHasBlendOut)
215   Записывает в bIsPlaying значение false
220 Иначе
220   Если (bHasBlendOut && !bIsBlendingOut)
222     Записывает в bIsBlendingOut значение true
223     Записывает в CurrentBlendOutTime значение 0.f
```

<a id="sym-1318753"></a>

## FCameraShakePatternScrubParams::ToUpdateParams

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 227 · function

```
FCameraShakePatternUpdateParams FCameraShakePatternScrubParams::ToUpdateParams() const
```

AST · строки 227–234

```
229 Объявляет — FCameraShakePatternUpdateParams UpdateParams(POV);
230 Записывает в UpdateParams.DeltaTime значение AbsoluteTime
231 Записывает в UpdateParams.ShakeScale значение ShakeScale
232 Записывает в UpdateParams.DynamicScale значение DynamicScale
233 Возвращает UpdateParams
```

<a id="sym-1318754"></a>

## FCameraShakePatternUpdateResult::ApplyScale

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 236 · function

```
void FCameraShakePatternUpdateResult::ApplyScale(float InScale)
```

AST · строки 236–246

```
238 Если (ensureMsgf(!EnumHasAnyFlags(Flags, ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute), TEXT("Can't scale absolute shake result")))
241   Обновляет Location операцией *= с InScale
242   Обновляет Rotation операцией *= с InScale
243   Обновляет FOV операцией *= с InScale
244   Обновляет PostProcessBlendWeight операцией *= с InScale
```

<a id="sym-1318755"></a>

## UCameraShakeBase::GetCameraShakeBlendTimes

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 248 · function

```
void UCameraShakeBase::GetCameraShakeBlendTimes(float & OutBlendIn,float & OutBlendOut) const
```

AST · строки 248–254

```
250 Объявляет — FCameraShakeInfo TempInfo;
251 Вызывает GetShakeInfo(TempInfo)
252 Записывает в OutBlendIn значение TempInfo.BlendIn
253 Записывает в OutBlendOut значение TempInfo.BlendOut
```

<a id="sym-1318756"></a>

## UCameraShakeBase::SetRootShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 256 · function

```
void UCameraShakeBase::SetRootShakePattern(UCameraShakePattern * InPattern)
```

AST · строки 256–262

```
258 Если (ensureMsgf(!bIsActive, TEXT("Can't change the root shake pattern while the shake is running!")))
260   Записывает в RootShakePattern значение InPattern
```

<a id="sym-1318757"></a>

## UCameraShakeBase::GetShakeInfo

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 264 · function

```
void UCameraShakeBase::GetShakeInfo(FCameraShakeInfo & OutInfo) const
```

AST · строки 264–270

```
266 Если (RootShakePattern)
268   Вызывает RootShakePattern->GetShakePatternInfo(OutInfo)
```

<a id="sym-1318758"></a>

## UCameraShakeBase::StartShake

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 272 · function

```
void UCameraShakeBase::StartShake(APlayerCameraManager * Camera,float Scale,ECameraShakePlaySpace InPlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 272–280

```
274 Объявляет — FCameraShakeBaseStartParams Params;
275 Записывает в Params.CameraManager значение Camera
276 Записывает в Params.Scale значение Scale
277 Записывает в Params.PlaySpace значение InPlaySpace
278 Записывает в Params.UserPlaySpaceRot значение UserPlaySpaceRot
279 Вызывает StartShake(Params)
```

<a id="sym-1318759"></a>

## UCameraShakeBase::StartShake

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 282 · function

```
void UCameraShakeBase::StartShake(const FCameraShakeBaseStartParams & Params)
```

AST · строки 282–313

```
284 Вызывает SCOPE_CYCLE_COUNTER(STAT_StartShake)
288 Если (!ensureMsgf(!bIsActive || bSingleInstance, TEXT("Starting to play a shake that was already playing.")))
290   Завершает вызов без значения
295 Записывает в CameraManager значение Params.CameraManager
296 Записывает в ShakeScale значение Params.Scale
297 Записывает в PlaySpace значение Params.PlaySpace
298 Записывает в UserPlaySpaceMatrix значение (Params.PlaySpace == ECameraShakePlaySpace::UserDefined) ? FRotationMatrix(Params.UserPlaySpaceRot) : FRotationMatrix::Identity
301 Объявляет — const bool bIsRestarting = bIsActive;
302 Записывает в bIsActive значение true
305 Если (RootShakePattern)
307   Объявляет — FCameraShakePatternStartParams StartParams;
308   Записывает в StartParams.bIsRestarting значение bIsRestarting
309   Записывает в StartParams.bOverrideDuration значение Params.DurationOverride.IsSet()
310   Записывает в StartParams.DurationOverride значение Params.DurationOverride.Get(0.f)
311   Вызывает RootShakePattern->StartShakePattern(StartParams)
```

<a id="sym-1318760"></a>

## UCameraShakeBase::UpdateAndApplyCameraShake

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 315 · function

```
void UCameraShakeBase::UpdateAndApplyCameraShake(float DeltaTime,float Alpha,FMinimalViewInfo & InOutPOV)
```

AST · строки 315–350

```
317 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateShake)
318 Вызывает SCOPE_CYCLE_UOBJECT(This, this)
320 Если (!ensureMsgf(bIsActive, TEXT("Updating a camera shake that wasn't started with a call to StartShake!")))
322   Завершает вызов без значения
325 Если (RootShakePattern)
328   Объявляет — FCameraShakePatternUpdateParams Params(InOutPOV);
329   Записывает в Params.DeltaTime значение DeltaTime
330   Записывает в Params.ShakeScale значение ShakeScale
331   Записывает в Params.DynamicScale значение Alpha
335   Объявляет — FCameraShakePatternUpdateResult Result;
337   Вызывает RootShakePattern->UpdateShakePattern(Params, Result)
339   Если (!RootShakePattern->IsFinished())
342     Объявляет — FCameraShakeApplyResultParams ApplyParams;
343     Записывает в ApplyParams.Scale значение Params.GetTotalScale()
344     Записывает в ApplyParams.PlaySpace значение PlaySpace
345     Записывает в ApplyParams.UserPlaySpaceMatrix значение UserPlaySpaceMatrix
346     Записывает в ApplyParams.CameraManager значение CameraManager
347     Вызывает ApplyResult(ApplyParams, Result, InOutPOV)
```

<a id="sym-1318761"></a>

## UCameraShakeBase::ScrubAndApplyCameraShake

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 352 · function

```
void UCameraShakeBase::ScrubAndApplyCameraShake(float AbsoluteTime,float Alpha,FMinimalViewInfo & InOutPOV)
```

AST · строки 352–390

```
357 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateShake)
358 Вызывает SCOPE_CYCLE_UOBJECT(This, this)
360 Если (!ensureMsgf(bIsActive, TEXT("Updating a camera shake that wasn't started with a call to StartShake!")))
362   Завершает вызов без значения
365 Если (RootShakePattern)
368   Объявляет — FCameraShakePatternScrubParams Params(InOutPOV);
369   Записывает в Params.AbsoluteTime значение AbsoluteTime
370   Записывает в Params.ShakeScale значение ShakeScale
371   Записывает в Params.DynamicScale значение Alpha
375   Объявляет — FCameraShakePatternUpdateResult Result;
377   Вызывает RootShakePattern->ScrubShakePattern(Params, Result)
379   Если (!RootShakePattern->IsFinished())
382     Объявляет — FCameraShakeApplyResultParams ApplyParams;
383     Записывает в ApplyParams.Scale значение Params.GetTotalScale()
384     Записывает в ApplyParams.PlaySpace значение PlaySpace
385     Записывает в ApplyParams.UserPlaySpaceMatrix значение UserPlaySpaceMatrix
386     Записывает в ApplyParams.CameraManager значение CameraManager
387     Вызывает ApplyResult(ApplyParams, Result, InOutPOV)
```

<a id="sym-1318762"></a>

## UCameraShakeBase::IsFinished

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 392 · function

```
bool UCameraShakeBase::IsFinished() const
```

AST · строки 392–404

```
394 Если (RootShakePattern)
397   Возвращает RootShakePattern->IsFinished()
399 Иначе
402   Возвращает true
```

<a id="sym-1318763"></a>

## UCameraShakeBase::StopShake

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 406 · function

```
void UCameraShakeBase::StopShake(bool bImmediately)
```

AST · строки 406–420

```
408 Если (!ensureMsgf(bIsActive, TEXT("Stopping a shake that wasn't active")))
410   Завершает вызов без значения
414 Если (RootShakePattern)
416   Объявляет — FCameraShakePatternStopParams StopParams;
417   Записывает в StopParams.bImmediately значение bImmediately
418   Вызывает RootShakePattern->StopShakePattern(StopParams)
```

<a id="sym-1318764"></a>

## UCameraShakeBase::TeardownShake

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 422 · function

```
void UCameraShakeBase::TeardownShake()
```

AST · строки 422–430

```
424 Если (RootShakePattern)
426   Вызывает RootShakePattern->TeardownShakePattern()
429 Записывает в bIsActive значение false
```

<a id="sym-1318765"></a>

## UCameraShakeBase::ApplyResult

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 432 · function

```
void UCameraShakeBase::ApplyResult(const FCameraShakeApplyResultParams & ApplyParams,const FCameraShakePatternUpdateResult & InResult,FMinimalViewInfo & InOutPOV)
```

AST · строки 432–482

```
434 Объявляет — FCameraShakePatternUpdateResult TempResult(InResult);
438 Если (!EnumHasAnyFlags(TempResult.Flags, ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute))
440   Если (!EnumHasAnyFlags(TempResult.Flags, ECameraShakePatternUpdateResultFlags::SkipAutoScale))
442     Вызывает ApplyScale(ApplyParams.Scale, TempResult)
445   Вызывает ApplyLimits(InOutPOV, TempResult)
447   Если (!EnumHasAnyFlags(TempResult.Flags, ECameraShakePatternUpdateResultFlags::SkipAutoPlaySpace))
449     Вызывает ApplyPlaySpace(ApplyParams.PlaySpace, ApplyParams.UserPlaySpaceMatrix, InOutPOV, TempResult)
454 Если (EnumHasAnyFlags(TempResult.Flags, ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute))
456   Записывает в InOutPOV.Location значение TempResult.Location
457   Записывает в InOutPOV.Rotation значение TempResult.Rotation
458   Записывает в InOutPOV.FOV значение TempResult.FOV
460 Иначе
462   Обновляет InOutPOV.Location операцией += с TempResult.Location
463   Обновляет InOutPOV.Rotation операцией += с TempResult.Rotation
464   Обновляет InOutPOV.FOV операцией += с TempResult.FOV
467 Если (TempResult.PostProcessBlendWeight > 0.f)
471   Если (ApplyParams.CameraManager.IsValid())
473     Объявляет — EViewTargetBlendOrder CameraShakeBlendOrder = GCameraShakeLegacyPostProcessBlending.GetValueOnGameThread() ? VTBlendOrder_Base : VTBlendOrder_Override;
474     Вызывает ApplyParams.CameraManager->AddCachedPPBlend(TempResult.PostProcessSettings, TempResult.PostProcessBlendWeight, CameraShakeBlendOrder)
476   Иначе
478     Записывает в InOutPOV.PostProcessSettings значение TempResult.PostProcessSettings
479     Записывает в InOutPOV.PostProcessBlendWeight значение TempResult.PostProcessBlendWeight
```

<a id="sym-1318766"></a>

## UCameraShakeBase::ApplyScale

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 484 · function

```
void UCameraShakeBase::ApplyScale(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & InOutResult)
```

AST · строки 484–487

```
486 Вызывает InOutResult.ApplyScale(Params.GetTotalScale())
```

<a id="sym-1318767"></a>

## UCameraShakeBase::ApplyScale

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 489 · function

```
void UCameraShakeBase::ApplyScale(float Scale,FCameraShakePatternUpdateResult & InOutResult)
```

Передаёт управление InOutResult.ApplyScale с аргументами Scale. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает InOutResult.ApplyScale(Scale)
```

<a id="sym-1318768"></a>

## UCameraShakeBase::ApplyLimits

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 494 · function

```
void UCameraShakeBase::ApplyLimits(const FMinimalViewInfo & InPOV,FCameraShakePatternUpdateResult & InOutResult)
```

AST · строки 494–505

```
498 Если (!GEngine->XRSystem.IsValid() || !GEngine->XRSystem->IsHeadTrackingAllowed())
501   Объявляет — const float NormalizedInputPitch = FRotator::NormalizeAxis(InPOV.Rotation.Pitch);
502   Объявляет — const float NormalizedOutputPitchOffset = FRotator::NormalizeAxis(InOutResult.Rotation.Pitch);
503   Записывает в InOutResult.Rotation.Pitch значение FMath::ClampAngle(NormalizedInputPitch + NormalizedOutputPitchOffset, -89.9f, 89.9f) - NormalizedInputPitch
```

<a id="sym-1318769"></a>

## UCameraShakeBase::ApplyPlaySpace

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 507 · function

```
void UCameraShakeBase::ApplyPlaySpace(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & InOutResult) const
```

Передаёт управление ApplyPlaySpace с аргументами PlaySpace, UserPlaySpaceMatrix, Params.POV, InOutResult. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает ApplyPlaySpace(PlaySpace, UserPlaySpaceMatrix, Params.POV, InOutResult)
```

<a id="sym-1318770"></a>

## UCameraShakeBase::ApplyPlaySpace

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 512 · function

```
void UCameraShakeBase::ApplyPlaySpace(ECameraShakePlaySpace PlaySpace,FMatrix UserPlaySpaceMatrix,const FMinimalViewInfo & InPOV,FCameraShakePatternUpdateResult & InOutResult)
```

AST · строки 512–531

```
515 Объявляет — const bool bIsCameraLocal = (PlaySpace == ECameraShakePlaySpace::CameraLocal);
516 Объявляет — const FCameraAnimationHelperOffset CameraOffset { InOutResult.Location, InOutResult.Rotation };
517 Если (bIsCameraLocal)
519   Вызывает FCameraAnimationHelper::ApplyOffset(InPOV, CameraOffset, InOutResult.Location, InOutResult.Rotation)
521 Иначе
523   Вызывает FCameraAnimationHelper::ApplyOffset(UserPlaySpaceMatrix, InPOV, CameraOffset, InOutResult.Location, InOutResult.Rotation)
527 Записывает в InOutResult.Flags значение (InOutResult.Flags | ECameraShakePatternUpdateResultFlags::ApplyAsAbsolute)
530 Записывает в InOutResult.FOV значение InPOV.FOV + InOutResult.FOV
```

<a id="sym-1318771"></a>

## UCameraShakePattern::UCameraShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 533 · function

```
UCameraShakePattern::UCameraShakePattern(const FObjectInitializer & ObjectInitializer)
```

AST · строки 533–536

```
534 Инициализирует — : Super(ObjectInitializer)
535 Пустое тело функции.
```

<a id="sym-1318772"></a>

## UCameraShakePattern::GetShakeInstance

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 538 · function

```
UCameraShakeBase * UCameraShakePattern::GetShakeInstance() const
```

AST · строки 538–541

```
540 Возвращает GetTypedOuter<UCameraShakeBase>()
```

<a id="sym-1318773"></a>

## UCameraShakePattern::GetShakePatternInfo

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 543 · function

```
void UCameraShakePattern::GetShakePatternInfo(FCameraShakeInfo & OutInfo) const
```

Передаёт управление GetShakePatternInfoImpl с аргументами OutInfo. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает GetShakePatternInfoImpl(OutInfo)
```

<a id="sym-1318774"></a>

## UCameraShakePattern::StartShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 548 · function

```
void UCameraShakePattern::StartShakePattern(const FCameraShakePatternStartParams & Params)
```

Передаёт управление StartShakePatternImpl с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает StartShakePatternImpl(Params)
```

<a id="sym-1318775"></a>

## UCameraShakePattern::UpdateShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 553 · function

```
void UCameraShakePattern::UpdateShakePattern(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

Передаёт управление UpdateShakePatternImpl с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает UpdateShakePatternImpl(Params, OutResult)
```

<a id="sym-1318776"></a>

## UCameraShakePattern::ScrubShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 558 · function

```
void UCameraShakePattern::ScrubShakePattern(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

Передаёт управление ScrubShakePatternImpl с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает ScrubShakePatternImpl(Params, OutResult)
```

<a id="sym-1318777"></a>

## UCameraShakePattern::IsFinished

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 563 · function

```
bool UCameraShakePattern::IsFinished() const
```

Возвращает результат IsFinishedImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает IsFinishedImpl()
```

<a id="sym-1318778"></a>

## UCameraShakePattern::StopShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 568 · function

```
void UCameraShakePattern::StopShakePattern(const FCameraShakePatternStopParams & Params)
```

Передаёт управление StopShakePatternImpl с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает StopShakePatternImpl(Params)
```

<a id="sym-1318779"></a>

## UCameraShakePattern::TeardownShakePattern

Source/Runtime/Engine/Private/Camera/CameraShakeBase.cpp, строка 573 · function

```
void UCameraShakePattern::TeardownShakePattern()
```

Передаёт управление TeardownShakePatternImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает TeardownShakePatternImpl()
```

<a id="sym-1318780"></a>

## ACameraShakeSourceActor::ACameraShakeSourceActor

Source/Runtime/Engine/Private/Camera/CameraShakeSourceActor.cpp, строка 9 · function

```
ACameraShakeSourceActor::ACameraShakeSourceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в CameraShakeSourceComponent значение ObjectInitializer.CreateDefaultSubobject<UCameraShakeSourceComponent>(this, TEXT("CameraShakeSourceComponent"))
13 Записывает в RootComponent значение CameraShakeSourceComponent
```

<a id="sym-1318781"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCameraShakeSourceComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318782"></a>

## UCameraShakeSourceComponent::UCameraShakeSourceComponent

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 22 · function

```
UCameraShakeSourceComponent::UCameraShakeSourceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–40

```
23 Инициализирует — : Super(ObjectInitializer) , Attenuation(ECameraShakeAttenuation::Quadratic) , InnerAttenuationRadius(100.f) , OuterAttenuationRadius(1000.f) , bAutoStart(false)
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в bVisualizeComponent значение true
32   Если (!IsRunningCommandlet())
34     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> StaticTexture(TEXT("/Engine/EditorResources/S_CameraShakeSource"));
36     Записывает в EditorSpriteTexture значение StaticTexture.Object
37     Записывает в EditorSpriteTextureScale значение .5f
```

<a id="sym-1318783"></a>

## UCameraShakeSourceComponent::OnRegister

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 42 · function

```
void UCameraShakeSourceComponent::OnRegister()
```

AST · строки 42–46

```
44 Вызывает Super::OnRegister()
45 Вызывает UpdateEditorSpriteTexture()
```

<a id="sym-1318784"></a>

## UCameraShakeSourceComponent::UpdateEditorSpriteTexture

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 48 · function

```
void UCameraShakeSourceComponent::UpdateEditorSpriteTexture()
```

AST · строки 48–57

```
50 Ветка препроцессора — #if WITH_EDITORONLY_DATA
51   Если (SpriteComponent != nullptr)
53     Вызывает SpriteComponent->SetSprite(EditorSpriteTexture)
54     Вызывает SpriteComponent->SetRelativeScale3D(FVector(EditorSpriteTextureScale))
```

<a id="sym-1318785"></a>

## UCameraShakeSourceComponent::BeginPlay

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 59 · function

```
void UCameraShakeSourceComponent::BeginPlay()
```

AST · строки 59–67

```
61 Вызывает Super::BeginPlay()
63 Если (bAutoStart)
65   Вызывает Start()
```

<a id="sym-1318786"></a>

## UCameraShakeSourceComponent::EndPlay

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 69 · function

```
void UCameraShakeSourceComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 69–74

```
71 Вызывает StopAllCameraShakes()
73 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-1318787"></a>

## UCameraShakeSourceComponent::Start

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 76 · function

```
void UCameraShakeSourceComponent::Start()
```

AST · строки 76–86

```
78 Если (CameraShake.Get() != nullptr)
80   Вызывает StartCameraShake(CameraShake)
82 Иначе
84   Вызывает UE_LOGF(LogCameraShakeSourceComponent, Error, "%ls: No camera shake was specified on this source. Me = %ls, Owner = %ls", ANSI_TO_TCHAR(__FUNCTION__), *this->GetFullName(), *GetOwner()->GetFullName())
```

<a id="sym-1318788"></a>

## UCameraShakeSourceComponent::StartCameraShake

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 88 · function

```
void UCameraShakeSourceComponent::StartCameraShake(TSubclassOf<UCameraShakeBase> InCameraShake,float Scale,ECameraShakePlaySpace PlaySpace,FRotator UserPlaySpaceRot)
```

AST · строки 88–96

```
90 Объявляет — FCameraShakeSourceComponentStartParams Params;
91 Записывает в Params.ShakeClass значение InCameraShake
92 Записывает в Params.Scale значение Scale
93 Записывает в Params.PlaySpace значение PlaySpace
94 Записывает в Params.UserPlaySpaceRot значение UserPlaySpaceRot
95 Вызывает StartCameraShake(Params)
```

<a id="sym-1318789"></a>

## UCameraShakeSourceComponent::StartCameraShake

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 98 · function

```
void UCameraShakeSourceComponent::StartCameraShake(const FCameraShakeSourceComponentStartParams & Params)
```

AST · строки 98–118

```
100 Если (UWorld* World = GetWorld())
102   Объявляет — FAddCameraShakeParams ModParams;
103   Записывает в ModParams.SourceComponent значение this
104   Записывает в ModParams.Scale значение Params.Scale
105   Записывает в ModParams.PlaySpace значение Params.PlaySpace
106   Записывает в ModParams.UserPlaySpaceRot значение Params.UserPlaySpaceRot
107   Записывает в ModParams.DurationOverride значение Params.DurationOverride
109   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
111     Объявляет — APlayerController* PlayerController = Iterator->Get();
112     Если (PlayerController != nullptr && PlayerController->PlayerCameraManager != nullptr)
114       Вызывает PlayerController->PlayerCameraManager->StartCameraShake(Params.ShakeClass, ModParams)
```

<a id="sym-1318790"></a>

## UCameraShakeSourceComponent::StopAllCameraShakesOfType

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 120 · function

```
void UCameraShakeSourceComponent::StopAllCameraShakesOfType(TSubclassOf<UCameraShakeBase> InCameraShake,bool bImmediately)
```

AST · строки 120–133

```
122 Если (UWorld* World = GetWorld())
124   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
126     Объявляет — APlayerController* PlayerController = Iterator->Get();
127     Если (PlayerController != nullptr && PlayerController->PlayerCameraManager != nullptr)
129       Вызывает PlayerController->PlayerCameraManager->StopAllInstancesOfCameraShakeFromSource(InCameraShake, this, bImmediately)
```

<a id="sym-1318791"></a>

## UCameraShakeSourceComponent::StopAllCameraShakes

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 135 · function

```
void UCameraShakeSourceComponent::StopAllCameraShakes(bool bImmediately)
```

AST · строки 135–148

```
137 Если (UWorld* World = GetWorld())
139   Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
141     Объявляет — APlayerController* PlayerController = Iterator->Get();
142     Если (PlayerController != nullptr && PlayerController->PlayerCameraManager != nullptr)
144       Вызывает PlayerController->PlayerCameraManager->StopAllCameraShakesFromSource(this, bImmediately)
```

<a id="sym-1318792"></a>

## UCameraShakeSourceComponent::GetAttenuationFactor

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 150 · function

```
float UCameraShakeSourceComponent::GetAttenuationFactor(const FVector & Location) const
```

AST · строки 150–177

```
152 Объявляет — const FTransform& SourceTransform = GetComponentTransform();
153 Объявляет — const FVector LocationToSource = SourceTransform.GetTranslation() - Location;
155 Объявляет — float AttFactor = 1.0f;
156 Выбор ветви — switch (Attenuation)
158   Ветка ECameraShakeAttenuation::Quadratic
159     Записывает в AttFactor значение 2.0f
160     Выходит из ближайшего цикла или switch — break;
161   Ветка default
162     Выходит из ближайшего цикла или switch — break;
165 Если (InnerAttenuationRadius < OuterAttenuationRadius)
167   Объявляет — float DistFactor = (LocationToSource.Size() - InnerAttenuationRadius) / (OuterAttenuationRadius - InnerAttenuationRadius);
168   Записывает в DistFactor значение 1.f - FMath::Clamp(DistFactor, 0.f, 1.f)
169   Возвращает FMath::Pow(DistFactor, AttFactor)
171 Иначе
171   Если (OuterAttenuationRadius > 0)
174     Возвращает (LocationToSource.SizeSquared() < FMath::Square(OuterAttenuationRadius)) ? 1.f : 0.f
176 Возвращает 1.f
```

<a id="sym-1318793"></a>

## UCameraShakeSourceComponent::PreEditChange

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 181 · function

```
void UCameraShakeSourceComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 181–189

```
183 Если (PropertyAboutToChange != nullptr && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UCameraShakeSourceComponent, CameraShake))
185   Записывает в PreviousCameraShake значение CameraShake
188 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-1318794"></a>

## UCameraShakeSourceComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Camera/CameraShakeSourceComponent.cpp, строка 191 · function

```
void UCameraShakeSourceComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 191–215

```
193 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
195 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCameraShakeSourceComponent, CameraShake))
197   Если (CameraShake != nullptr)
201     Объявляет — const UCameraShakeBase* const CameraShakeCDO = GetDefault<UCameraShakeBase>(CameraShake);
202     Если (CameraShakeCDO != nullptr && CameraShakeCDO->bSingleInstance)
204       Объявляет — FText NotificationText = FText::Format( NSLOCTEXT("CameraShakeSourceComponent", "SingleInstanceCameraShakeNotAllowed", "{0} is a single instance shake, and therefore can't be localized to a source actor."), FText::FromName(CameraShake->GetFName()));
207       Объявляет — FNotificationInfo NotificationInfo(NotificationText);
208       Записывает в NotificationInfo.ExpireDuration значение 5.f
209       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
211       Записывает в CameraShake значение PreviousCameraShake
```

<a id="sym-1318795"></a>

## FMinimalViewInfo::Equals

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 102 · function

```
bool FMinimalViewInfo::Equals(const FMinimalViewInfo & OtherInfo) const
```

AST · строки 102–121

```
104 Возвращает (Location == OtherInfo.Location) && (Rotation == OtherInfo.Rotation) && (FOV == OtherInfo.FOV) && (FirstPersonFOV == OtherInfo.FirstPersonFOV) && (FirstPersonScale == OtherInfo.FirstPersonScale) && (OrthoWidth == OtherInfo.OrthoWidth) && (OrthoNearClipPlane == OtherInfo.OrthoNearClipPlane) && (OrthoFarClipPlane == OtherInfo.OrthoFarClipPlane) && ((PerspectiveNearClipPlane == OtherInfo.PerspectiveNearClipPlane) || //either they are the same or both don't override (PerspectiveNearClipPlane <= 0.f && OtherInfo.PerspectiveNearClipPlane <= 0.f)) && (AspectRatio == OtherInfo.AspectRatio) && (bConstrainAspectRatio == OtherInfo.bConstrainAspectRatio) && (bUseFirstPersonParameters == OtherInfo.bUseFirstPersonParameters) && (bUseFieldOfViewForLOD == OtherInfo.bUseFieldOfViewForLOD) && (ProjectionMode == OtherInfo.ProjectionMode) && (OffCenterProjectionOffset == OtherInfo.OffCenterProjectionOffset)
```

<a id="sym-1318796"></a>

## FMinimalViewInfo::BlendViewInfo

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 123 · function

```
void FMinimalViewInfo::BlendViewInfo(FMinimalViewInfo & OtherInfo,float OtherWeight)
```

AST · строки 123–143

```
125 Записывает в Location значение FMath::Lerp(Location, OtherInfo.Location, OtherWeight)
127 Объявляет — const FRotator DeltaAng = (OtherInfo.Rotation - Rotation).GetNormalized();
128 Записывает в Rotation значение Rotation + OtherWeight * DeltaAng
130 Записывает в FOV значение FMath::Lerp(FOV, OtherInfo.FOV, OtherWeight)
131 Записывает в FirstPersonFOV значение FMath::Lerp(FirstPersonFOV, OtherInfo.FirstPersonFOV, OtherWeight)
132 Записывает в FirstPersonScale значение FMath::Lerp(FirstPersonScale, OtherInfo.FirstPersonScale, OtherWeight)
133 Записывает в OrthoWidth значение FMath::Lerp(OrthoWidth, OtherInfo.OrthoWidth, OtherWeight)
134 Записывает в OrthoNearClipPlane значение FMath::Lerp(OrthoNearClipPlane, OtherInfo.OrthoNearClipPlane, OtherWeight)
135 Записывает в OrthoFarClipPlane значение FMath::Lerp(OrthoFarClipPlane, OtherInfo.OrthoFarClipPlane, OtherWeight)
136 Записывает в PerspectiveNearClipPlane значение FMath::Lerp(PerspectiveNearClipPlane, OtherInfo.PerspectiveNearClipPlane, OtherWeight)
137 Записывает в OffCenterProjectionOffset значение FMath::Lerp(OffCenterProjectionOffset, OtherInfo.OffCenterProjectionOffset, OtherWeight)
139 Записывает в AspectRatio значение FMath::Lerp(AspectRatio, OtherInfo.AspectRatio, OtherWeight)
140 Обновляет bConstrainAspectRatio операцией |= с OtherInfo.bConstrainAspectRatio
141 Обновляет bUseFirstPersonParameters операцией |= с OtherInfo.bUseFirstPersonParameters
142 Обновляет bUseFieldOfViewForLOD операцией |= с OtherInfo.bUseFieldOfViewForLOD
```

<a id="sym-1318797"></a>

## FMinimalViewInfo::ApplyBlendWeight

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 145 · function

```
void FMinimalViewInfo::ApplyBlendWeight(const float & Weight)
```

AST · строки 145–159

```
147 Обновляет Location операцией *= с Weight
148 Вызывает Rotation.Normalize()
149 Обновляет Rotation операцией *= с Weight
150 Обновляет FOV операцией *= с Weight
151 Обновляет FirstPersonFOV операцией *= с Weight
152 Обновляет FirstPersonScale операцией *= с Weight
153 Обновляет OrthoWidth операцией *= с Weight
154 Обновляет OrthoNearClipPlane операцией *= с Weight
155 Обновляет OrthoFarClipPlane операцией *= с Weight
156 Обновляет PerspectiveNearClipPlane операцией *= с Weight
157 Обновляет AspectRatio операцией *= с Weight
158 Обновляет OffCenterProjectionOffset операцией *= с Weight
```

<a id="sym-1318798"></a>

## FMinimalViewInfo::AddWeightedViewInfo

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 161 · function

```
void FMinimalViewInfo::AddWeightedViewInfo(const FMinimalViewInfo & OtherView,const float & Weight)
```

AST · строки 161–181

```
163 Объявляет — FMinimalViewInfo OtherViewWeighted = OtherView;
164 Вызывает OtherViewWeighted.ApplyBlendWeight(Weight)
166 Обновляет Location операцией += с OtherViewWeighted.Location
167 Обновляет Rotation операцией += с OtherViewWeighted.Rotation
168 Обновляет FOV операцией += с OtherViewWeighted.FOV
169 Обновляет FirstPersonFOV операцией += с OtherViewWeighted.FirstPersonFOV
170 Обновляет FirstPersonScale операцией += с OtherViewWeighted.FirstPersonScale
171 Обновляет OrthoWidth операцией += с OtherViewWeighted.OrthoWidth
172 Обновляет OrthoNearClipPlane операцией += с OtherViewWeighted.OrthoNearClipPlane
173 Обновляет OrthoFarClipPlane операцией += с OtherViewWeighted.OrthoFarClipPlane
174 Обновляет PerspectiveNearClipPlane операцией += с OtherViewWeighted.PerspectiveNearClipPlane
175 Обновляет AspectRatio операцией += с OtherViewWeighted.AspectRatio
176 Обновляет OffCenterProjectionOffset операцией += с OtherViewWeighted.OffCenterProjectionOffset
178 Обновляет bConstrainAspectRatio операцией |= с OtherViewWeighted.bConstrainAspectRatio
179 Обновляет bUseFirstPersonParameters операцией |= с OtherViewWeighted.bUseFirstPersonParameters
180 Обновляет bUseFieldOfViewForLOD операцией |= с OtherViewWeighted.bUseFieldOfViewForLOD
```

<a id="sym-1318799"></a>

## FMinimalViewInfo::CalculateProjectionMatrix

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 183 · function

```
FMatrix FMinimalViewInfo::CalculateProjectionMatrix() const
```

AST · строки 183–241

```
185 Объявляет — FMatrix ProjectionMatrix;
187 Объявляет — const bool bOrthographic = ProjectionMode == ECameraProjectionMode::Orthographic;
188 Если (bOrthographic)
190   Объявляет — const float YScale = 1.0f / AspectRatio;
192   Объявляет — const float HalfOrthoWidth = OrthoWidth / 2.0f;
193   Объявляет — const float ScaledOrthoHeight = OrthoWidth / 2.0f * YScale;
195   Объявляет — const float NearPlane = OrthoNearClipPlane;
196   Объявляет — const float FarPlane = OrthoFarClipPlane;
198   Объявляет — const float ZScale = 1.0f / (FarPlane - NearPlane);
199   Объявляет — const float ZOffset = -NearPlane;
201   Записывает в ProjectionMatrix значение FReversedZOrthoMatrix( HalfOrthoWidth, ScaledOrthoHeight, ZScale, ZOffset )
208 Иначе
210   Объявляет — const float ClippingPlane = GetFinalPerspectiveNearClipPlane();
212   Записывает в ProjectionMatrix значение FReversedZPerspectiveMatrix( FMath::Max(0.001f, FOV) * (float)UE_PI / 360.0f, AspectRatio, 1.0f, ClippingPlane)
219 Если (!OffCenterProjectionOffset.IsZero())
221   Объявляет — const float Left = -1.0f + OffCenterProjectionOffset.X;
222   Объявляет — const float Right = Left + 2.0f;
223   Объявляет — const float Bottom = -1.0f + OffCenterProjectionOffset.Y;
224   Объявляет — const float Top = Bottom + 2.0f;
228   Если (bOrthographic)
230     Записывает в ProjectionMatrix.M[3][0] значение (Left + Right) / (Left - Right)
231     Записывает в ProjectionMatrix.M[3][1] значение (Bottom + Top) / (Bottom - Top)
233   Иначе
235     Записывает в ProjectionMatrix.M[2][0] значение (Left + Right) / (Left - Right)
236     Записывает в ProjectionMatrix.M[2][1] значение (Bottom + Top) / (Bottom - Top)
240 Возвращает ProjectionMatrix
```

<a id="sym-1318800"></a>

## FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 243 · function

```
void FMinimalViewInfo::CalculateProjectionMatrixGivenViewRectangle(FMinimalViewInfo & ViewInfo,TEnumAsByte<enum EAspectRatioAxisConstraint> AspectRatioAxisConstraint,const FIntRect & ConstrainedViewRectangle,FSceneViewProjectionData & InOutProjectionData)
```

AST · строки 243–374

```
245 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
246   Если (CVarDebugForceAllCamerasToOrtho.GetValueOnAnyThread())
248     Записывает в ViewInfo.ProjectionMode значение ECameraProjectionMode::Orthographic
249     Записывает в ViewInfo.OrthoWidth значение CVarDebugForceCameraOrthoWidth.GetValueOnAnyThread()
250     Записывает в ViewInfo.bAutoCalculateOrthoPlanes значение CVarDebugForceUseOrthoAutoPlanes.GetValueOnAnyThread()
251     Записывает в ViewInfo.OrthoNearClipPlane значение CVarDebugForceCameraOrthoNearPlane.GetValueOnAnyThread()
252     Записывает в ViewInfo.OrthoFarClipPlane значение CVarDebugForceCameraOrthoFarPlane.GetValueOnAnyThread()
256 Объявляет — bool bOrthographic = ViewInfo.ProjectionMode == ECameraProjectionMode::Orthographic;
257 Если (bOrthographic)
259   Вызывает ViewInfo.AutoCalculateOrthoPlanes(InOutProjectionData)
263 Если (ViewInfo.bConstrainAspectRatio)
267   Вызывает InOutProjectionData.SetConstrainedViewRectangle(ConstrainedViewRectangle)
268   Если (bOrthographic)
270     Вызывает InOutProjectionData.UpdateOrthoPlanes(ViewInfo)
272   Записывает в InOutProjectionData.ProjectionMatrix значение ViewInfo.CalculateProjectionMatrix()
274 Иначе
276   Объявляет — float XAxisMultiplier;
277   Объявляет — float YAxisMultiplier;
279   Объявляет — const FIntRect& ViewRect = InOutProjectionData.GetViewRect();
280   Объявляет — const int32 SizeX = ViewRect.Width();
281   Объявляет — const int32 SizeY = ViewRect.Height();
284   Записывает в AspectRatioAxisConstraint значение ViewInfo.AspectRatioAxisConstraint.Get(AspectRatioAxisConstraint)
287   Объявляет — const bool bMaintainXFOV = ((SizeX > SizeY) && (AspectRatioAxisConstraint == AspectRatio_MajorAxisFOV)) || (AspectRatioAxisConstraint == AspectRatio_MaintainXFOV);
290   Если (bMaintainXFOV)
293     Записывает в XAxisMultiplier значение 1.0f
294     Записывает в YAxisMultiplier значение SizeX / (float)SizeY
296   Иначе
299     Записывает в XAxisMultiplier значение SizeY / (float)SizeX
300     Записывает в YAxisMultiplier значение 1.0f
303   Если (bOrthographic)
305     Объявляет — const float OrthoWidth = (ViewInfo.OrthoWidth / 2.0f) / XAxisMultiplier;
306     Объявляет — const float OrthoHeight = (ViewInfo.OrthoWidth / 2.0f) / YAxisMultiplier;
308     Объявляет — float FarPlane = ViewInfo.OrthoFarClipPlane;
309     Объявляет — float NearPlane = ViewInfo.OrthoNearClipPlane;
311     Вызывает InOutProjectionData.UpdateOrthoPlanes(NearPlane, FarPlane, OrthoWidth, ViewInfo.bUseCameraHeightAsViewTarget)
313     Объявляет — const float ZScale = 1.0f / (FarPlane - NearPlane);
314     Объявляет — const float ZOffset = -NearPlane;
316     Записывает в InOutProjectionData.ProjectionMatrix значение FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, ZScale, ZOffset )
323   Иначе
325     Объявляет — float MatrixHalfFOV;
326     Если (!bMaintainXFOV && ViewInfo.AspectRatio != 0.f && !CVarUseLegacyMaintainYFOV.GetValueOnGameThread())
331       Объявляет — const float HalfXFOV = FMath::DegreesToRadians(FMath::Max(0.001f, ViewInfo.FOV) / 2.f);
332       Объявляет — const float HalfYFOV = FMath::Atan(FMath::Tan(HalfXFOV) / ViewInfo.AspectRatio);
333       Записывает в MatrixHalfFOV значение HalfYFOV
335     Иначе
339       Записывает в MatrixHalfFOV значение FMath::Max(0.001f, ViewInfo.FOV) * (float)UE_PI / 360.0f
342     Объявляет — const float ClippingPlane = ViewInfo.GetFinalPerspectiveNearClipPlane();
343     Записывает в InOutProjectionData.ProjectionMatrix значение FReversedZPerspectiveMatrix( MatrixHalfFOV, MatrixHalfFOV, XAxisMultiplier, YAxisMultiplier, ClippingPlane, ClippingPlane )
354 Если (!ViewInfo.OffCenterProjectionOffset.IsZero())
356   Объявляет — const float Left = -1.0f + ViewInfo.OffCenterProjectionOffset.X;
357   Объявляет — const float Right = Left + 2.0f;
358   Объявляет — const float Bottom = -1.0f + ViewInfo.OffCenterProjectionOffset.Y;
359   Объявляет — const float Top = Bottom + 2.0f;
363   Если (bOrthographic)
365     Записывает в InOutProjectionData.ProjectionMatrix.M[3][0] значение (Left + Right) / (Left - Right)
366     Записывает в InOutProjectionData.ProjectionMatrix.M[3][1] значение (Bottom + Top) / (Bottom - Top)
368   Иначе
370     Записывает в InOutProjectionData.ProjectionMatrix.M[2][0] значение (Left + Right) / (Left - Right)
371     Записывает в InOutProjectionData.ProjectionMatrix.M[2][1] значение (Bottom + Top) / (Bottom - Top)
```

<a id="sym-1318801"></a>

## FMinimalViewInfo::CalculateProjectionMatrixGivenView

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 376 · function

```
void FMinimalViewInfo::CalculateProjectionMatrixGivenView(FMinimalViewInfo & ViewInfo,TEnumAsByte<enum EAspectRatioAxisConstraint> AspectRatioAxisConstraint,FViewport * Viewport,FSceneViewProjectionData & InOutProjectionData)
```

AST · строки 376–384

```
379 Объявляет — const float CropAspectRatio = (ViewInfo.AsymmetricCropFraction.X + ViewInfo.AsymmetricCropFraction.Y) / (ViewInfo.AsymmetricCropFraction.Z + ViewInfo.AsymmetricCropFraction.W);
380 Объявляет — const float AspectRatio = ViewInfo.AspectRatio * CropAspectRatio;
382 Объявляет — FIntRect ViewExtents = Viewport->CalculateViewExtents(AspectRatio, InOutProjectionData.GetViewRect());
383 Вызывает CalculateProjectionMatrixGivenViewRectangle(ViewInfo, AspectRatioAxisConstraint, ViewExtents, InOutProjectionData)
```

<a id="sym-1318802"></a>

## FMinimalViewInfo::AutoCalculateOrthoPlanes

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 386 · function

```
bool FMinimalViewInfo::AutoCalculateOrthoPlanes(FSceneViewProjectionData & InOutProjectionData)
```

AST · строки 386–473

```
388 Если (ProjectionMode == ECameraProjectionMode::Orthographic && CVarOrthoAllowAutoPlanes.GetValueOnAnyThread() && bAutoCalculateOrthoPlanes)
391   Объявляет — const bool bUse16bitDepth = CVarOrthoClampToMaxFPBuffer.GetValueOnAnyThread() == 1;
392   Объявляет — const bool bScaleIncrementingUnits = CVarOrthoScaleIncrementingUnits.GetValueOnAnyThread() && bUse16bitDepth;
393   Объявляет — const float MaxFPValue = bScaleIncrementingUnits ? UE_LARGE_WORLD_MAX : UE_OLD_WORLD_MAX;
394   Объявляет — float FPScale = bUse16bitDepth ? 65504.0f : UE_OLD_WORLD_MAX;
396   Объявляет — const float AutoDepthScale = CVarOrthoAutoDepthScale.GetValueOnAnyThread();
397   Если (AutoDepthScale > 0.0f)
400     Записывает в FPScale значение FMath::Clamp(AutoDepthScale, 1.0f, FPScale)
404   Объявляет — const float OrthoHeight = OrthoWidth / (AspectRatio == 0.0f ? UE_DELTA : AspectRatio);
407   Объявляет — const FRotationMatrix RotMat(Rotation);
408   Объявляет — FVector ViewForward = RotMat.GetColumn(2);
409   Вызывает ViewForward.Normalize()
416   Объявляет — float CosAngle = FMath::Abs(ViewForward.Z);
423   Объявляет — float FarPlane;
424   Объявляет — float UnitPerPixelRatio = 1.0f;
425   Объявляет — const FIntRect& ViewportSize = InOutProjectionData.GetViewRect();
426   Если (bUse16bitDepth && OrthoHeight > 0 && ViewportSize.Area() > 0)
429     Записывает в UnitPerPixelRatio значение FMath::FloorToFloat(OrthoHeight / (float)ViewportSize.Height())
430     Если (bScaleIncrementingUnits)
433       Записывает в UnitPerPixelRatio значение FMath::Log2(UnitPerPixelRatio)
436     Записывает в FarPlane значение FMath::Clamp(FPScale * UnitPerPixelRatio, FPScale, MaxFPValue)
438   Иначе
444     Записывает в FarPlane значение OrthoHeight / (CosAngle == 0.0f ? UE_DELTA : CosAngle)
450   Объявляет — float CameraArmLength = static_cast<float>(CameraToViewTarget.Length()) * CosAngle;
461   Объявляет — float SinAngle = FMath::Clamp(1.0f - CosAngle, 0.707107f, 1.0f);
462   Объявляет — float NearPlane = FMath::Max(OrthoWidth, OrthoHeight) * FMath::Max((FMath::Clamp(CosAngle, 0.707107f, 1.0f) - (1.0f/SinAngle)), -0.5f) - CameraArmLength;
463   Записывает в FarPlane значение FMath::Clamp(FarPlane, OrthoHeight, MaxFPValue + NearPlane)
466   Объявляет — const float GlobalAutoPlaneShift = CVarOrthoAutoPlaneShift.GetValueOnAnyThread();
467   Записывает в OrthoNearClipPlane значение NearPlane + AutoPlaneShift + GlobalAutoPlaneShift
468   Записывает в OrthoFarClipPlane значение FarPlane + AutoPlaneShift + GlobalAutoPlaneShift
469   Записывает в InOutProjectionData.CameraToViewTarget значение CameraToViewTarget
470   Возвращает true
472 Возвращает false
```

<a id="sym-1318803"></a>

## FMinimalViewInfo::TransformWorldToFirstPerson

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 475 · function

```
FVector FMinimalViewInfo::TransformWorldToFirstPerson(const FVector & WorldPosition,bool bIgnoreFirstPersonScale) const
```

AST · строки 475–490

```
477 Если (ProjectionMode == ECameraProjectionMode::Perspective)
479   Объявляет — const FVector Forward = Rotation.Vector();
480   Объявляет — const FVector CameraRelativePosition = WorldPosition - Location;
481   Объявляет — const FVector ProjectedPosition = FVector::DotProduct(Forward, CameraRelativePosition) * Forward;
482   Объявляет — const FVector Rejection = CameraRelativePosition - ProjectedPosition;
483   Объявляет — const float FOVCorrectionFactor = CalculateFirstPersonFOVCorrectionFactor();
484   Объявляет — const FVector FOVCorrectedPosition = ProjectedPosition + Rejection * FOVCorrectionFactor;
485   Объявляет — const FVector ScaledPosition = FOVCorrectedPosition * FirstPersonScale;
486   Объявляет — const FVector Result = (bIgnoreFirstPersonScale ? FOVCorrectedPosition : ScaledPosition) + Location;
487   Возвращает Result
489 Возвращает WorldPosition
```

<a id="sym-1318804"></a>

## FMinimalViewInfo::TransformFirstPersonToWorld

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 492 · function

```
FVector FMinimalViewInfo::TransformFirstPersonToWorld(const FVector & FirstPersonPosition,bool bScaleWasIgnoredOnInput) const
```

AST · строки 492–507

```
494 Если (ProjectionMode == ECameraProjectionMode::Perspective)
496   Объявляет — const FVector Forward = Rotation.Vector();
497   Объявляет — const FVector CameraRelativePosition = FirstPersonPosition - Location;
498   Объявляет — const FVector UnscaledPosition = bScaleWasIgnoredOnInput || FMath::Abs(FirstPersonScale) < UE_SMALL_NUMBER ? CameraRelativePosition : CameraRelativePosition / FirstPersonScale;
499   Объявляет — const FVector ProjectedPosition = FVector::DotProduct(Forward, UnscaledPosition) * Forward;
500   Объявляет — const FVector Rejection = UnscaledPosition - ProjectedPosition;
501   Объявляет — const float FOVCorrectionFactor = CalculateFirstPersonFOVCorrectionFactor();
502   Объявляет — const FVector FOVUncorrectedPosition = FMath::Abs(FOVCorrectionFactor) > UE_SMALL_NUMBER ? (ProjectedPosition + (Rejection / FOVCorrectionFactor)) : UnscaledPosition;
503   Объявляет — const FVector Result = FOVUncorrectedPosition + Location;
504   Возвращает Result
506 Возвращает FirstPersonPosition
```

<a id="sym-1318805"></a>

## FMinimalViewInfo::CalculateFirstPersonFOVCorrectionFactor

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 509 · function

```
float FMinimalViewInfo::CalculateFirstPersonFOVCorrectionFactor() const
```

AST · строки 509–515

```
511 Объявляет — const float HalfTanSceneFOV = FMath::Tan(FMath::DegreesToRadians(FOV) * 0.5f);
512 Объявляет — const float HalfTanFirstPersonFOV = FMath::Tan(FMath::DegreesToRadians(FirstPersonFOV * 0.5f));
513 Объявляет — const float FOVCorrectionFactor = HalfTanSceneFOV / HalfTanFirstPersonFOV;
514 Возвращает FOVCorrectionFactor
```

<a id="sym-1318806"></a>

## FMinimalViewInfo::ApplyOverscan

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 517 · function

```
void FMinimalViewInfo::ApplyOverscan(float InOverscan,bool bScaleResolutionWithOverscan,bool bCropOverscan)
```

AST · строки 517–547

```
519 Если (!FMath::IsNearlyZero(InOverscan))
522   Объявляет — const float ClampedOverscan = FMath::Max(InOverscan, -Overscan / (1 + Overscan));
526   Записывает в Overscan значение Overscan * (1.0f + ClampedOverscan) + ClampedOverscan
529   Объявляет — const float OverscanScalar = 1.0f + ClampedOverscan;
533   Объявляет — const float HalfFOVInRadians = FMath::DegreesToRadians(0.5f * FOV);
534   Объявляет — const float OverscannedFOV = FMath::Atan(OverscanScalar * FMath::Tan(HalfFOVInRadians));
535   Записывает в FOV значение 2.0f * FMath::RadiansToDegrees(OverscannedFOV)
537   Обновляет OrthoWidth операцией *= с OverscanScalar
539   Если (bScaleResolutionWithOverscan)
542     Записывает в OverscanResolutionFraction значение FMath::Clamp(OverscanResolutionFraction * OverscanScalar, 1.0f, 2.0f)
545   Обновляет CropFraction операцией *= с bCropOverscan ? 1.0f / OverscanScalar : 1.0f
```

<a id="sym-1318807"></a>

## FMinimalViewInfo::ApplyAsymmetricOverscan

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 549 · function

```
void FMinimalViewInfo::ApplyAsymmetricOverscan(const FVector4f & InAsymmetricOverscan,bool bScaleResolutionWithOverscan,bool bCropOverscan)
```

AST · строки 549–599

```
551 Если (!FMath::IsNearlyZero(InAsymmetricOverscan.Size()))
554   Объявляет — const FVector4f InverseAsymmetricOverscan = FVector4f( (AsymmetricOverscan.Y - AsymmetricOverscan.X + 2.0f) / (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f) - 1.0f, (AsymmetricOverscan.X - AsymmetricOverscan.Y + 2.0f) / (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f) - 1.0f, (AsymmetricOverscan.W - AsymmetricOverscan.Z + 2.0f) / (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f) - 1.0f, (AsymmetricOverscan.Z - AsymmetricOverscan.W + 2.0f) / (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f) - 1.0f);
560   Объявляет — const FVector4f ClampedAsymmetricOverscan = FVector4f( FMath::Max(InAsymmetricOverscan.X, InverseAsymmetricOverscan.X), FMath::Max(InAsymmetricOverscan.Y, InverseAsymmetricOverscan.Y), FMath::Max(InAsymmetricOverscan.Z, InverseAsymmetricOverscan.Z), FMath::Max(InAsymmetricOverscan.W, InverseAsymmetricOverscan.W));
568   Записывает в AsymmetricOverscan значение AsymmetricOverscan * (ClampedAsymmetricOverscan + 1.0f) + ClampedAsymmetricOverscan
571   Объявляет — FVector4f AsymmetricOverscanScalar = ClampedAsymmetricOverscan + 1.0f;
575   Объявляет — const float HalfFOVInRadians = FMath::DegreesToRadians(0.5f * FOV);
576   Объявляет — const float OverscannedFOV = FMath::Atan(0.5f * (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y) * FMath::Tan(HalfFOVInRadians));
577   Записывает в FOV значение 2.0f * FMath::RadiansToDegrees(OverscannedFOV)
579   Обновляет OrthoWidth операцией *= с 0.5f * (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y)
581   Обновляет AspectRatio операцией *= с (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y) / (AsymmetricOverscanScalar.Z + AsymmetricOverscanScalar.W)
582   Обновляет OffCenterProjectionOffset.X операцией += с (AsymmetricOverscanScalar.Y - AsymmetricOverscanScalar.X) / (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y)
583   Обновляет OffCenterProjectionOffset.Y операцией += с (AsymmetricOverscanScalar.Z - AsymmetricOverscanScalar.W) / (AsymmetricOverscanScalar.Z + AsymmetricOverscanScalar.W)
585   Объявляет — FVector4f InvAsymmetricOverscanScalar = FVector4f( (AsymmetricOverscanScalar.Y - AsymmetricOverscanScalar.X + 2.0f) / (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y), (AsymmetricOverscanScalar.X - AsymmetricOverscanScalar.Y + 2.0f) / (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y), (AsymmetricOverscanScalar.W - AsymmetricOverscanScalar.Z + 2.0f) / (AsymmetricOverscanScalar.Z + AsymmetricOverscanScalar.W), (AsymmetricOverscanScalar.Z - AsymmetricOverscanScalar.W + 2.0f) / (AsymmetricOverscanScalar.Z + AsymmetricOverscanScalar.W));
591   Если (bScaleResolutionWithOverscan)
594     Объявляет — const float MaxResScale = FMath::Max(0.5f * (AsymmetricOverscanScalar.X + AsymmetricOverscanScalar.Y), 0.5f * (AsymmetricOverscanScalar.Z + AsymmetricOverscanScalar.W));
595     Записывает в OverscanResolutionFraction значение FMath::Clamp(OverscanResolutionFraction * MaxResScale, 1.0f, 2.0f)
597   Обновляет AsymmetricCropFraction операцией *= с bCropOverscan ? InvAsymmetricOverscanScalar : FVector4f::One()
```

<a id="sym-1318808"></a>

## FMinimalViewInfo::ClearOverscan

Source/Runtime/Engine/Private/Camera/CameraStackTypes.cpp, строка 601 · function

```
void FMinimalViewInfo::ClearOverscan()
```

AST · строки 601–626

```
603 Если (Overscan > 0.0f)
607   Объявляет — const float InverseOverscan = - Overscan / (1.0f + Overscan);
608   Вызывает ApplyOverscan(InverseOverscan)
611 Если (AsymmetricOverscan.Size() > 0)
614   Объявляет — const FVector4f InverseAsymmetricOverscan = FVector4f( (AsymmetricOverscan.Y - AsymmetricOverscan.X + 2.0f) / (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f) - 1.0f, (AsymmetricOverscan.X - AsymmetricOverscan.Y + 2.0f) / (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f) - 1.0f, (AsymmetricOverscan.W - AsymmetricOverscan.Z + 2.0f) / (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f) - 1.0f, (AsymmetricOverscan.Z - AsymmetricOverscan.W + 2.0f) / (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f) - 1.0f);
620   Вызывает ApplyAsymmetricOverscan(InverseAsymmetricOverscan)
623 Записывает в OverscanResolutionFraction значение 1.0f
624 Записывает в CropFraction значение 1.0f
625 Записывает в AsymmetricCropFraction значение FVector4f::One()
```

<a id="sym-1318809"></a>

## ACameraBlockingVolume::ACameraBlockingVolume

Source/Runtime/Engine/Private/CameraBlockingVolume.cpp, строка 9 · function

```
ACameraBlockingVolume::ACameraBlockingVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Вызывает GetBrushComponent()->SetCollisionResponseToChannel(ECC_Camera, ECR_Block)
```

<a id="sym-1318810"></a>

## UCanvasRenderTarget2D::UCanvasRenderTarget2D

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 16 · function

```
UCanvasRenderTarget2D::UCanvasRenderTarget2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–24

```
17 Инициализирует — : Super(ObjectInitializer) , World( nullptr ) , SampleCount(ETextureRenderTargetSampleCount::RTSC_1)
21 Записывает в bNeedsTwoCopies значение false
22 Записывает в bShouldClearRenderTargetOnReceiveUpdate значение true
23 Записывает в bCanCreateUAV значение true
```

<a id="sym-1318811"></a>

## UCanvasRenderTarget2D::UpdateResourceWithParams

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 27 · function

```
void UCanvasRenderTarget2D::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

AST · строки 27–44

```
29 Если (SampleCount != ETextureRenderTargetSampleCount::RTSC_1)
31   Записывает в bCanCreateUAV значение false
35 Вызывает Super::UpdateResourceWithParams(InFlags)
38 Если (IsTemplate() || FUObjectThreadContext::Get().IsRoutingPostLoad)
40   Завершает вызов без значения
43 Вызывает RepaintCanvas()
```

<a id="sym-1318812"></a>

## UCanvasRenderTarget2D::FastUpdateResource

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 46 · function

```
void UCanvasRenderTarget2D::FastUpdateResource()
```

AST · строки 46–63

```
48 Если (GetResource() == nullptr)
51   Вызывает UpdateResource()
53 Иначе
56   Если (IsTemplate())
58     Завершает вызов без значения
61   Вызывает RepaintCanvas()
```

<a id="sym-1318813"></a>

## UCanvasRenderTarget2D::GetSampleCount

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 65 · function

```
ETextureRenderTargetSampleCount UCanvasRenderTarget2D::GetSampleCount() const
```

AST · строки 65–68

```
67 Возвращает SampleCount
```

<a id="sym-1318814"></a>

## UCanvasRenderTarget2D::SetSampleCount

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 70 · function

```
void UCanvasRenderTarget2D::SetSampleCount(ETextureRenderTargetSampleCount InSampleCount)
```

AST · строки 70–78

```
72 Если (SampleCount != InSampleCount)
74   Записывает в SampleCount значение InSampleCount
76   Вызывает OnSampleCountChanged()
```

<a id="sym-1318815"></a>

## UCanvasRenderTarget2D::CanEditChange

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 81 · function

```
bool UCanvasRenderTarget2D::CanEditChange(const FProperty * InProperty) const
```

AST · строки 81–100

```
83 Если (!Super::CanEditChange(InProperty))
85   Возвращает false
88 Объявляет — const FName& Name = InProperty->GetFName();
90 Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, SampleCount))
92   Возвращает !bAutoGenerateMips
94 Иначе
94   Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, bAutoGenerateMips))
96     Возвращает SampleCount == ETextureRenderTargetSampleCount::RTSC_1
99 Возвращает true
```

<a id="sym-1318816"></a>

## UCanvasRenderTarget2D::PostEditChangeProperty

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 102 · function

```
void UCanvasRenderTarget2D::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 102–112

```
104 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
106 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, SampleCount))
108   Вызывает OnSampleCountChanged()
111 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1318817"></a>

## UCanvasRenderTarget2D::RepaintCanvas

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 115 · function

```
void UCanvasRenderTarget2D::RepaintCanvas()
```

AST · строки 115–170

```
118 Объявляет — static const FName CanvasName("CanvasRenderTarget2DCanvas");
119 Объявляет — UCanvas* Canvas = (UCanvas*)StaticFindObjectFast(UCanvas::StaticClass(), GetTransientPackage(), CanvasName);
120 Если (Canvas == nullptr)
122   Записывает в Canvas значение NewObject<UCanvas>(GetTransientPackage(), CanvasName)
123   Вызывает Canvas->AddToRoot()
127 Объявляет — const UWorld* WorldPtr = World.Get();
128 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = WorldPtr != nullptr ? World->GetFeatureLevel() : GMaxRHIFeatureLevel;
131 Объявляет — FTextureRenderTarget2DResource* TextureRenderTarget = (FTextureRenderTarget2DResource*) GameThread_GetRenderTargetResource();
133 Объявляет — FCanvas RenderCanvas(TextureRenderTarget, nullptr, FGameTime::GetTimeSinceAppStart(), FeatureLevel);
134 Вызывает Canvas->Init(GetSurfaceWidth(), GetSurfaceHeight(), nullptr, &RenderCanvas)
136 Если (TextureRenderTarget)
139   Объявляет — bool bClearRenderTarget = bShouldClearRenderTargetOnReceiveUpdate;
140   Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetMakeCurrentCommand)( [TextureRenderTarget, bClearRenderTarget](FRHICommandListImmediate& RHICmdList) { RHICmdList.Transition(FRHITransitionInfo(TextureRenderTarget->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV)); if (bClearRenderTarget) { FRHIRenderPassInfo RPInfo(TextureRenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Clear_Store); RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearUCanvas")); RHICmdList.EndRenderPass(); } })
154 Если (IsValidChecked(this) && OnCanvasRenderTargetUpdate.IsBound())
156   Вызывает OnCanvasRenderTargetUpdate.Broadcast(Canvas, GetSurfaceWidth(), GetSurfaceHeight())
159 Вызывает ReceiveUpdate(Canvas, GetSurfaceWidth(), GetSurfaceHeight())
162 Записывает в Canvas->Canvas значение nullptr
164 Если (TextureRenderTarget)
166   Вызывает RenderCanvas.Flush_GameThread()
169 Вызывает UpdateResourceImmediate(false)
```

<a id="sym-1318818"></a>

## UCanvasRenderTarget2D::RepaintCanvas::__anonb66ffc910102

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 142 · function

```
UCanvasRenderTarget2D::RepaintCanvas::__anonb66ffc910102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 142–151

```
141 Захват лямбды — [TextureRenderTarget, bClearRenderTarget]
143 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRenderTarget->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV))
145 Если (bClearRenderTarget)
147   Объявляет — FRHIRenderPassInfo RPInfo(TextureRenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Clear_Store);
148   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearUCanvas"))
149   Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-1318819"></a>

## UCanvasRenderTarget2D::OnSampleCountChanged

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 172 · function

```
void UCanvasRenderTarget2D::OnSampleCountChanged()
```

AST · строки 172–182

```
175 Записывает в bCanCreateUAV значение (SampleCount == ETextureRenderTargetSampleCount::RTSC_1)
177 Если (bAutoGenerateMips && SampleCount != ETextureRenderTargetSampleCount::RTSC_1)
179   Вызывает UE_LOGF(LogTexture, Warning, "Auto-generate mips is not supported with sample counts above 1, disabling.")
180   Записывает в bAutoGenerateMips значение false
```

<a id="sym-1318820"></a>

## UCanvasRenderTarget2D::CreateCanvasRenderTarget2D

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 184 · function

```
UCanvasRenderTarget2D * UCanvasRenderTarget2D::CreateCanvasRenderTarget2D(UObject * WorldContextObject,TSubclassOf<UCanvasRenderTarget2D> CanvasRenderTarget2DClass,int32 Width,int32 Height)
```

AST · строки 184–198

```
186 Если ((Width > 0) && (Height > 0) && (CanvasRenderTarget2DClass != NULL))
188   Объявляет — UCanvasRenderTarget2D* NewCanvasRenderTarget = NewObject<UCanvasRenderTarget2D>(GetTransientPackage(), CanvasRenderTarget2DClass);
189   Если (NewCanvasRenderTarget)
191     Записывает в NewCanvasRenderTarget->World значение GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull)
192     Вызывает NewCanvasRenderTarget->InitAutoFormat(Width, Height)
193     Возвращает NewCanvasRenderTarget
197 Возвращает nullptr
```

<a id="sym-1318821"></a>

## UCanvasRenderTarget2D::GetSize

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 200 · function

```
void UCanvasRenderTarget2D::GetSize(int32 & Width,int32 & Height)
```

AST · строки 200–204

```
202 Записывает в Width значение GetSurfaceWidth()
203 Записывает в Height значение GetSurfaceHeight()
```

<a id="sym-1318822"></a>

## UCanvasRenderTarget2D::GetWorld

Source/Runtime/Engine/Private/CanvasRenderTarget2D.cpp, строка 207 · function

```
UWorld * UCanvasRenderTarget2D::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает World.Get()
```

<a id="sym-1318823"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Character.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCharacter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1318824"></a>

## ACharacter::ACharacter

Source/Runtime/Engine/Private/Character.cpp, строка 55 · function

```
ACharacter::ACharacter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–138

```
56 Инициализирует — : Super(ObjectInitializer)
59 Операция — struct FConstructorStatics { FName ID_Characters; FText NAME_Characters; FConstructorStatics() : ID_Characters(TEXT("Characters")) , NAME_Characters(NSLOCTEXT("SpriteCategory", "Characters", "Characters")) { } }
69 Объявляет — static FConstructorStatics ConstructorStatics;
73 Записывает в bUseControllerRotationPitch значение false
74 Записывает в bUseControllerRotationRoll значение false
75 Записывает в bUseControllerRotationYaw значение true
77 Записывает в CapsuleComponent значение CreateDefaultSubobject<UCapsuleComponent>(ACharacter::CapsuleComponentName)
78 Вызывает CapsuleComponent->InitCapsuleSize(34.0f, 88.0f)
79 Вызывает CapsuleComponent->SetCollisionProfileName(UCollisionProfile::Pawn_ProfileName)
81 Записывает в CapsuleComponent->CanCharacterStepUpOn значение ECB_No
82 Вызывает CapsuleComponent->SetShouldUpdatePhysicsVolume(true)
83 Вызывает CapsuleComponent->SetCanEverAffectNavigation(false)
84 Записывает в CapsuleComponent->bDynamicObstacle значение true
85 Записывает в RootComponent значение CapsuleComponent
87 Записывает в bClientCheckEncroachmentOnNetUpdate значение true
88 Записывает в JumpKeyHoldTime значение 0.0f
89 Записывает в JumpMaxHoldTime значение 0.0f
90 Записывает в JumpMaxCount значение 1
91 Записывает в JumpCurrentCount значение 0
92 Записывает в JumpCurrentCountPreJump значение 0
93 Записывает в bWasJumping значение false
95 Вызывает SetAnimRootMotionTranslationScale(1.0f)
97 Ветка препроцессора — #if WITH_EDITORONLY_DATA
98   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("Arrow"))
99   Если (ArrowComponent)
101     Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
102     Записывает в ArrowComponent->bTreatAsASprite значение true
103     Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Characters
104     Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Characters
105     Вызывает ArrowComponent->SetupAttachment(CapsuleComponent)
106     Записывает в ArrowComponent->bIsScreenSizeScaled значение true
107     Вызывает ArrowComponent->SetSimulatePhysics(false)
111 Записывает в CharacterMovement значение CreateDefaultSubobject<UCharacterMovementComponent>(ACharacter::CharacterMovementComponentName)
112 Если (CharacterMovement)
114   Записывает в CharacterMovement->UpdatedComponent значение CapsuleComponent
117 Вызывает RecalculateCrouchedEyeHeight()
119 Записывает в Mesh значение CreateOptionalDefaultSubobject<USkeletalMeshComponent>(ACharacter::MeshComponentName)
120 Если (Mesh)
122   Записывает в Mesh->AlwaysLoadOnClient значение true
123   Записывает в Mesh->AlwaysLoadOnServer значение true
124   Записывает в Mesh->bOwnerNoSee значение false
125   Записывает в Mesh->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPose
126   Записывает в Mesh->bCastDynamicShadow значение true
127   Записывает в Mesh->bAffectDynamicIndirectLighting значение true
128   Записывает в Mesh->PrimaryComponentTick.TickGroup значение TG_PrePhysics
129   Вызывает Mesh->SetupAttachment(CapsuleComponent)
130   Объявляет — static FName MeshCollisionProfileName("CharacterMesh");
131   Вызывает Mesh->SetCollisionProfileName(MeshCollisionProfileName)
132   Вызывает Mesh->SetGenerateOverlapEvents(false)
133   Вызывает Mesh->SetCanEverAffectNavigation(false)
136 Записывает в BaseRotationOffset значение FQuat::Identity
137 Вызывает SetReplicatedGravityDirection(UCharacterMovementComponent::DefaultGravityDirection)
```

<a id="sym-1318825"></a>

## ACharacter::ACharacter::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Character.cpp, строка 63 · function

```
ACharacter::ACharacter::FConstructorStatics::FConstructorStatics()
```

AST · строки 63–67

```
64 Инициализирует — : ID_Characters(TEXT("Characters")) , NAME_Characters(NSLOCTEXT("SpriteCategory", "Characters", "Characters"))
66 Пустое тело функции.
```

<a id="sym-1318826"></a>

## ACharacter::PostInitializeComponents

Source/Runtime/Engine/Private/Character.cpp, строка 140 · function

```
void ACharacter::PostInitializeComponents()
```

AST · строки 140–172

```
142 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Character_PostInitComponents)
144 Вызывает Super::PostInitializeComponents()
146 Если (IsValidChecked(this))
148   Если (Mesh)
150     Вызывает CacheInitialMeshOffset(Mesh->GetRelativeLocation(), Mesh->GetRelativeRotation())
153     Если (Mesh->PrimaryComponentTick.bCanEverTick && CharacterMovement)
155       Вызывает Mesh->PrimaryComponentTick.AddPrerequisite(CharacterMovement, CharacterMovement->PrimaryComponentTick)
159   Если (CharacterMovement && CapsuleComponent)
161     Вызывает CharacterMovement->UpdateNavAgent(*CapsuleComponent)
164   Если (GetController() == nullptr && GetNetMode() != NM_Client)
166     Если (CharacterMovement && CharacterMovement->bRunPhysicsWithNoController)
168       Вызывает CharacterMovement->SetDefaultMovementMode()
```

<a id="sym-1318827"></a>

## ACharacter::PostLoad

Source/Runtime/Engine/Private/Character.cpp, строка 174 · function

```
void ACharacter::PostLoad()
```

AST · строки 174–184

```
176 Вызывает Super::PostLoad()
178 Ветка препроцессора — #if WITH_EDITORONLY_DATA
179   Если (ArrowComponent)
181     Вызывает ArrowComponent->SetSimulatePhysics(false)
```

<a id="sym-1318828"></a>

## ACharacter::BeginPlay

Source/Runtime/Engine/Private/Character.cpp, строка 186 · function

```
void ACharacter::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Super::BeginPlay()
```

<a id="sym-1318829"></a>

## ACharacter::CacheInitialMeshOffset

Source/Runtime/Engine/Private/Character.cpp, строка 192 · function

```
void ACharacter::CacheInitialMeshOffset(FVector MeshRelativeLocation,FRotator MeshRelativeRotation)
```

AST · строки 192–209

```
194 Записывает в BaseTranslationOffset значение MeshRelativeLocation
195 Записывает в BaseRotationOffset значение MeshRelativeRotation.Quaternion()
197 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
198   Если (BaseRotationOffset.ContainsNaN())
200     Вызывает logOrEnsureNanError(TEXT("ACharacter::PostInitializeComponents detected NaN in BaseRotationOffset! (%s)"), *BaseRotationOffset.ToString())
203   Объявляет — const FRotator LocalRotation = Mesh->GetRelativeRotation();
204   Если (LocalRotation.ContainsNaN())
206     Вызывает logOrEnsureNanError(TEXT("ACharacter::PostInitializeComponents detected NaN in Mesh->RelativeRotation! (%s)"), *LocalRotation.ToString())
```

<a id="sym-1318830"></a>

## ACharacter::GetMovementComponent

Source/Runtime/Engine/Private/Character.cpp, строка 212 · function

```
UPawnMovementComponent * ACharacter::GetMovementComponent() const
```

AST · строки 212–215

```
214 Возвращает CharacterMovement
```

<a id="sym-1318831"></a>

## ACharacter::GetMovementBaseInterfaceData

Source/Runtime/Engine/Private/Character.cpp, строка 217 · function

```
const FMovementBaseInterfaceData * ACharacter::GetMovementBaseInterfaceData() const
```

Применяет унарный оператор & к BasedMovement.MovementBaseInterfaceData и возвращает результат.

AST · строки 217–220

```
219 Возвращает &BasedMovement.MovementBaseInterfaceData
```

<a id="sym-1318832"></a>

## ACharacter::GetMovementBaseInterfaceData_Mutable

Source/Runtime/Engine/Private/Character.cpp, строка 222 · function

```
FMovementBaseInterfaceData * ACharacter::GetMovementBaseInterfaceData_Mutable()
```

Применяет унарный оператор & к BasedMovement.MovementBaseInterfaceData и возвращает результат.

AST · строки 222–225

```
224 Возвращает &BasedMovement.MovementBaseInterfaceData
```

<a id="sym-1318833"></a>

## ACharacter::SetupPlayerInputComponent

Source/Runtime/Engine/Private/Character.cpp, строка 228 · function

```
void ACharacter::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

Передаёт управление check с аргументами PlayerInputComponent. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает check(PlayerInputComponent)
```

<a id="sym-1318834"></a>

## ACharacter::GetSimpleCollisionCylinder

Source/Runtime/Engine/Private/Character.cpp, строка 234 · function

```
void ACharacter::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

AST · строки 234–253

```
236 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
237   Если (IsTemplate())
239     Вызывает UE_LOGF(LogCharacter, Log, "WARNING ACharacter::GetSimpleCollisionCylinder : Called on default object '%ls'. Will likely return zero size. Consider using GetDefaultHalfHeight() instead.", *this->GetPathName())
243 Если (RootComponent == CapsuleComponent && IsRootComponentCollisionRegistered())
247   Вызывает CapsuleComponent->GetScaledCapsuleSize(CollisionRadius, CollisionHalfHeight)
249 Иначе
251   Вызывает Super::GetSimpleCollisionCylinder(CollisionRadius, CollisionHalfHeight)
```

<a id="sym-1318835"></a>

## ACharacter::UpdateNavigationRelevance

Source/Runtime/Engine/Private/Character.cpp, строка 255 · function

```
void ACharacter::UpdateNavigationRelevance()
```

AST · строки 255–261

```
257 Если (CapsuleComponent)
259   Вызывает CapsuleComponent->SetCanEverAffectNavigation(bCanAffectNavigationGeneration)
```

<a id="sym-1318836"></a>

## ACharacter::GetDefaultHalfHeight

Source/Runtime/Engine/Private/Character.cpp, строка 263 · function

```
float ACharacter::GetDefaultHalfHeight() const
```

AST · строки 263–274

```
265 Объявляет — UCapsuleComponent* DefaultCapsule = GetClass()->GetDefaultObject<ACharacter>()->CapsuleComponent;
266 Если (DefaultCapsule)
268   Возвращает DefaultCapsule->GetScaledCapsuleHalfHeight()
270 Иначе
272   Возвращает Super::GetDefaultHalfHeight()
```

<a id="sym-1318837"></a>

## ACharacter::FindComponentByClass

Source/Runtime/Engine/Private/Character.cpp, строка 277 · function

```
UActorComponent * ACharacter::FindComponentByClass(const TSubclassOf<UActorComponent> ComponentClass) const
```

AST · строки 277–286

```
280 Если (Mesh && ComponentClass && Mesh->IsA(ComponentClass))
282   Возвращает Mesh
285 Возвращает Super::FindComponentByClass(ComponentClass)
```

<a id="sym-1318838"></a>

## ACharacter::OnWalkingOffLedge_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 288 · function

```
void ACharacter::OnWalkingOffLedge_Implementation(const FVector & PreviousFloorImpactNormal,const FVector & PreviousFloorContactNormal,const FVector & PreviousLocation,float TimeDelta)
```

AST · строки 288–290

```
289 Пустое тело функции.
```

<a id="sym-1318839"></a>

## ACharacter::NotifyJumpApex

Source/Runtime/Engine/Private/Character.cpp, строка 292 · function

```
void ACharacter::NotifyJumpApex()
```

AST · строки 292–299

```
295 Если (OnReachedJumpApex.IsBound())
297   Вызывает OnReachedJumpApex.Broadcast()
```

<a id="sym-1318840"></a>

## ACharacter::Landed

Source/Runtime/Engine/Private/Character.cpp, строка 301 · function

```
void ACharacter::Landed(const FHitResult & Hit)
```

AST · строки 301–306

```
303 Вызывает OnLanded(Hit)
305 Вызывает LandedDelegate.Broadcast(Hit)
```

<a id="sym-1318841"></a>

## ACharacter::CanJump

Source/Runtime/Engine/Private/Character.cpp, строка 308 · function

```
bool ACharacter::CanJump() const
```

Возвращает результат CanJumpInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает CanJumpInternal()
```

<a id="sym-1318842"></a>

## ACharacter::CanJumpInternal_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 313 · function

```
bool ACharacter::CanJumpInternal_Implementation() const
```

AST · строки 313–316

```
315 Возвращает !IsCrouched() && JumpIsAllowedInternal()
```

<a id="sym-1318843"></a>

## ACharacter::JumpIsAllowedInternal

Source/Runtime/Engine/Private/Character.cpp, строка 318 · function

```
bool ACharacter::JumpIsAllowedInternal() const
```

AST · строки 318–351

```
321 Объявляет — bool bJumpIsAllowed = CharacterMovement->CanAttemptJump();
323 Если (bJumpIsAllowed)
326   Если (!bWasJumping || GetJumpMaxHoldTime() <= 0.0f)
330     Если (JumpCurrentCount == 0 && CharacterMovement->IsFalling() && !CanJumpWhileFalling())
332       Записывает в bJumpIsAllowed значение JumpCurrentCount + 1 < JumpMaxCount
334     Иначе
336       Записывает в bJumpIsAllowed значение JumpCurrentCount < JumpMaxCount
339   Иначе
344     Объявляет — const bool bJumpKeyHeld = (bPressedJump && JumpKeyHoldTime < GetJumpMaxHoldTime());
345     Записывает в bJumpIsAllowed значение bJumpKeyHeld && ((JumpCurrentCount < JumpMaxCount) || (bWasJumping && JumpCurrentCount == JumpMaxCount))
350 Возвращает bJumpIsAllowed
```

<a id="sym-1318844"></a>

## ACharacter::SetProxyIsJumpForceApplied

Source/Runtime/Engine/Private/Character.cpp, строка 353 · function

```
void ACharacter::SetProxyIsJumpForceApplied(const bool bInProxyIsJumpForceApplied)
```

Выполняет присваивание bProxyIsJumpForceApplied из bInProxyIsJumpForceApplied. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 353–356

```
355 Записывает в bProxyIsJumpForceApplied значение bInProxyIsJumpForceApplied
```

<a id="sym-1318845"></a>

## ACharacter::IsCrouched

Source/Runtime/Engine/Private/Character.cpp, строка 358 · function

```
bool ACharacter::IsCrouched() const
```

AST · строки 358–361

```
360 Возвращает bIsCrouched
```

<a id="sym-1318846"></a>

## ACharacter::SetIsCrouched

Source/Runtime/Engine/Private/Character.cpp, строка 363 · function

```
void ACharacter::SetIsCrouched(const bool bInIsCrouched)
```

Выполняет присваивание bIsCrouched из bInIsCrouched. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 363–366

```
365 Записывает в bIsCrouched значение bInIsCrouched
```

<a id="sym-1318847"></a>

## ACharacter::ResetJumpState

Source/Runtime/Engine/Private/Character.cpp, строка 368 · function

```
void ACharacter::ResetJumpState()
```

AST · строки 368–380

```
370 Записывает в bPressedJump значение false
371 Записывает в bWasJumping значение false
372 Записывает в JumpKeyHoldTime значение 0.0f
373 Записывает в JumpForceTimeRemaining значение 0.0f
375 Если (CharacterMovement && !CharacterMovement->IsFalling())
377   Записывает в JumpCurrentCount значение 0
378   Записывает в JumpCurrentCountPreJump значение 0
```

<a id="sym-1318848"></a>

## ACharacter::OnJumped_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 382 · function

```
void ACharacter::OnJumped_Implementation()
```

AST · строки 382–384

```
383 Пустое тело функции.
```

<a id="sym-1318849"></a>

## ACharacter::IsJumpProvidingForce

Source/Runtime/Engine/Private/Character.cpp, строка 386 · function

```
bool ACharacter::IsJumpProvidingForce() const
```

AST · строки 386–398

```
388 Если (JumpForceTimeRemaining > 0.0f)
390   Возвращает true
392 Иначе
392   Если (GetProxyIsJumpForceApplied() && (GetLocalRole() == ROLE_SimulatedProxy))
394     Возвращает GetWorld()->TimeSince(ProxyJumpForceStartedTime) <= GetJumpMaxHoldTime()
397 Возвращает false
```

<a id="sym-1318850"></a>

## ACharacter::RecalculateBaseEyeHeight

Source/Runtime/Engine/Private/Character.cpp, строка 400 · function

```
void ACharacter::RecalculateBaseEyeHeight()
```

AST · строки 400–410

```
402 Если (!IsCrouched())
404   Вызывает Super::RecalculateBaseEyeHeight()
406 Иначе
408   Записывает в BaseEyeHeight значение CrouchedEyeHeight
```

<a id="sym-1318851"></a>

## ACharacter::OnRep_IsCrouched

Source/Runtime/Engine/Private/Character.cpp, строка 413 · function

```
void ACharacter::OnRep_IsCrouched()
```

AST · строки 413–429

```
415 Если (CharacterMovement)
417   Если (IsCrouched())
419     Записывает в CharacterMovement->bWantsToCrouch значение true
420     Вызывает CharacterMovement->Crouch(true)
422   Иначе
424     Записывает в CharacterMovement->bWantsToCrouch значение false
425     Вызывает CharacterMovement->UnCrouch(true)
427   Записывает в CharacterMovement->bNetworkUpdateReceived значение true
```

<a id="sym-1318852"></a>

## ACharacter::SetProxyCharacterMovementActive

Source/Runtime/Engine/Private/Character.cpp, строка 431 · function

```
void ACharacter::SetProxyCharacterMovementActive(bool bInActive)
```

Выполняет присваивание bProxyIsCharacterMovementActive из bInActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в bProxyIsCharacterMovementActive значение bInActive
```

<a id="sym-1318853"></a>

## ACharacter::OnRep_IsCharacterMovementActive

Source/Runtime/Engine/Private/Character.cpp, строка 436 · function

```
void ACharacter::OnRep_IsCharacterMovementActive()
```

AST · строки 436–443

```
438 Если (CharacterMovement)
440   Вызывает CharacterMovement->SetActiveFlag(bProxyIsCharacterMovementActive)
441   Вызывает CharacterMovement->OnRep_IsActive()
```

<a id="sym-1318854"></a>

## ACharacter::SetReplicateMovement

Source/Runtime/Engine/Private/Character.cpp, строка 445 · function

```
void ACharacter::SetReplicateMovement(bool bInReplicateMovement)
```

AST · строки 445–462

```
447 Вызывает Super::SetReplicateMovement(bInReplicateMovement)
449 Если (CharacterMovement != nullptr && GetLocalRole() == ROLE_Authority)
453   Объявляет — FNetworkPredictionData_Server* NetworkPrediction = CharacterMovement->HasPredictionData_Server() ? CharacterMovement->GetPredictionData_Server() : nullptr;
455   Если (NetworkPrediction != nullptr)
457     Записывает в NetworkPrediction->ServerTimeStamp значение GetWorld()->GetTimeSeconds()
461 Вызывает UpdateMeshAllowAutonomousTickPose()
```

<a id="sym-1318855"></a>

## ACharacter::CanCrouch

Source/Runtime/Engine/Private/Character.cpp, строка 464 · function

```
bool ACharacter::CanCrouch() const
```

AST · строки 464–467

```
466 Возвращает !IsCrouched() && CharacterMovement && CharacterMovement->CanEverCrouch() && GetRootComponent() && !GetRootComponent()->IsSimulatingPhysics()
```

<a id="sym-1318856"></a>

## ACharacter::Crouch

Source/Runtime/Engine/Private/Character.cpp, строка 469 · function

```
void ACharacter::Crouch(bool bClientSimulation)
```

AST с фрагментами · строки 469–484

```
471 Если (CharacterMovement)
473   Если (CanCrouch())
475     Записывает в CharacterMovement->bWantsToCrouch значение true
477   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
478     Объявляет — else if (!CharacterMovement->CanEverCrouch())
480     Вызывает UE_LOGF(LogCharacter, Log, "%ls is trying to crouch, but crouching is disabled on this character! (check CharacterMovement NavAgentSettings)", *GetName())
```

<a id="sym-1318857"></a>

## ACharacter::UnCrouch

Source/Runtime/Engine/Private/Character.cpp, строка 486 · function

```
void ACharacter::UnCrouch(bool bClientSimulation)
```

AST · строки 486–492

```
488 Если (CharacterMovement)
490   Записывает в CharacterMovement->bWantsToCrouch значение false
```

<a id="sym-1318858"></a>

## ACharacter::OnEndCrouch

Source/Runtime/Engine/Private/Character.cpp, строка 495 · function

```
void ACharacter::OnEndCrouch(float HeightAdjust,float ScaledHeightAdjust)
```

AST · строки 495–512

```
497 Вызывает RecalculateBaseEyeHeight()
499 Объявляет — const ACharacter* DefaultChar = GetDefault<ACharacter>(GetClass());
500 Если (Mesh && DefaultChar->Mesh)
502   Объявляет — FVector& MeshRelativeLocation = Mesh->GetRelativeLocation_DirectMutable();
503   Записывает в MeshRelativeLocation.Z значение DefaultChar->Mesh->GetRelativeLocation().Z
504   Записывает в BaseTranslationOffset.Z значение MeshRelativeLocation.Z
506 Иначе
508   Записывает в BaseTranslationOffset.Z значение DefaultChar->BaseTranslationOffset.Z
511 Вызывает K2_OnEndCrouch(HeightAdjust, ScaledHeightAdjust)
```

<a id="sym-1318859"></a>

## ACharacter::OnStartCrouch

Source/Runtime/Engine/Private/Character.cpp, строка 514 · function

```
void ACharacter::OnStartCrouch(float HeightAdjust,float ScaledHeightAdjust)
```

AST · строки 514–531

```
516 Вызывает RecalculateBaseEyeHeight()
518 Объявляет — const ACharacter* DefaultChar = GetDefault<ACharacter>(GetClass());
519 Если (Mesh && DefaultChar->Mesh)
521   Объявляет — FVector& MeshRelativeLocation = Mesh->GetRelativeLocation_DirectMutable();
522   Записывает в MeshRelativeLocation.Z значение DefaultChar->Mesh->GetRelativeLocation().Z + HeightAdjust
523   Записывает в BaseTranslationOffset.Z значение MeshRelativeLocation.Z
525 Иначе
527   Записывает в BaseTranslationOffset.Z значение DefaultChar->BaseTranslationOffset.Z + HeightAdjust
530 Вызывает K2_OnStartCrouch(HeightAdjust, ScaledHeightAdjust)
```

<a id="sym-1318860"></a>

## ACharacter::RecalculateCrouchedEyeHeight

Source/Runtime/Engine/Private/Character.cpp, строка 533 · function

```
void ACharacter::RecalculateCrouchedEyeHeight()
```

AST · строки 533–541

```
535 Если (CharacterMovement != nullptr)
537   Объявляет — constexpr float EyeHeightRatio = 0.8f;
539   Записывает в CrouchedEyeHeight значение CharacterMovement->GetCrouchedHalfHeight() * EyeHeightRatio
```

<a id="sym-1318861"></a>

## ACharacter::ApplyDamageMomentum

Source/Runtime/Engine/Private/Character.cpp, строка 543 · function

```
void ACharacter::ApplyDamageMomentum(float DamageTaken,FDamageEvent const & DamageEvent,APawn * PawnInstigator,AActor * DamageCauser)
```

AST · строки 543–573

```
545 Объявляет — UDamageType const* const DmgTypeCDO = DamageEvent.DamageTypeClass->GetDefaultObject<UDamageType>();
546 Объявляет — float const ImpulseScale = DmgTypeCDO->DamageImpulse;
548 Если ( (ImpulseScale > 3.f) && (CharacterMovement != nullptr) )
550   Объявляет — FHitResult HitInfo;
551   Объявляет — FVector ImpulseDir;
552   Вызывает DamageEvent.GetBestHitInfo(this, PawnInstigator, HitInfo, ImpulseDir)
554   Объявляет — FVector Impulse = ImpulseDir * ImpulseScale;
555   Объявляет — bool const bMassIndependentImpulse = !DmgTypeCDO->bScaleMomentumByMass;
559   Объявляет — FVector MassScaledImpulse = Impulse;
560   Если (!bMassIndependentImpulse && CharacterMovement->Mass > UE_SMALL_NUMBER)
562     Записывает в MassScaledImpulse значение MassScaledImpulse / CharacterMovement->Mass
565   Если ( (CharacterMovement->Velocity.Z > GetDefault<UCharacterMovementComponent>(CharacterMovement->GetClass())->JumpZVelocity) && (MassScaledImpulse.Z > 0.f) )
567     Обновляет Impulse.Z операцией *= с 0.5f
571   Вызывает CharacterMovement->AddImpulse(Impulse, bMassIndependentImpulse)
```

<a id="sym-1318862"></a>

## ACharacter::ClearCrossLevelReferences

Source/Runtime/Engine/Private/Character.cpp, строка 575 · function

```
void ACharacter::ClearCrossLevelReferences()
```

AST · строки 575–589

```
577 Если (BasedMovement.MovementBaseInterfaceData.IsValid())
579   Объявляет — const UObject* BodyInstanceOwnerSourceObject = BasedMovement.MovementBaseInterfaceData.GetMovementBaseObject();
580   Объявляет — const UPackage* BodyInstanceOwnerOuterMost = BodyInstanceOwnerSourceObject ? BodyInstanceOwnerSourceObject->GetOutermost() : nullptr;
581   Если (GetOutermost() != BodyInstanceOwnerOuterMost)
583     Объявляет — FMovementBaseInterfaceData* DummyMovementBasePointer = nullptr;
584     Вызывает SetBase(DummyMovementBasePointer)
588 Вызывает Super::ClearCrossLevelReferences()
```

<a id="sym-1318863"></a>

## MovementBaseUtility::IsDynamicBase

Source/Runtime/Engine/Private/Character.cpp, строка 593 · function

```
bool MovementBaseUtility::IsDynamicBase(const UPrimitiveComponent * MovementBase)
```

AST · строки 593–596

```
595 Возвращает (MovementBase && MovementBase->Mobility == EComponentMobility::Movable)
```

<a id="sym-1318864"></a>

## MovementBaseUtility::IsSimulatedBase

Source/Runtime/Engine/Private/Character.cpp, строка 598 · function

```
bool MovementBaseUtility::IsSimulatedBase(const UPrimitiveComponent * MovementBase)
```

AST · строки 598–608

```
600 Объявляет — bool bBaseIsSimulatingPhysics = false;
601 Объявляет — const USceneComponent* AttachParent = MovementBase;
602 Цикл с условием — while (!bBaseIsSimulatingPhysics && AttachParent)
604   Записывает в bBaseIsSimulatingPhysics значение AttachParent->IsSimulatingPhysics()
605   Записывает в AttachParent значение AttachParent->GetAttachParent()
607 Возвращает bBaseIsSimulatingPhysics
```

<a id="sym-1318865"></a>

## MovementBaseUtility::AddTickDependency

Source/Runtime/Engine/Private/Character.cpp, строка 610 · function

```
void MovementBaseUtility::AddTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * NewBase)
```

AST с фрагментами · строки 610–643

```
612 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
642 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1318866"></a>

## MovementBaseUtility::RemoveTickDependency

Source/Runtime/Engine/Private/Character.cpp, строка 645 · function

```
void MovementBaseUtility::RemoveTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * OldBase)
```

AST с фрагментами · строки 645–667

```
647 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
666 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1318867"></a>

## MovementBaseUtility::GetMovementBaseVelocity

Source/Runtime/Engine/Private/Character.cpp, строка 669 · function

```
FVector MovementBaseUtility::GetMovementBaseVelocity(const UPrimitiveComponent * MovementBase,const FName BoneName)
```

AST с фрагментами · строки 669–709

```
671 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector BaseVelocity = FVector::ZeroVector;
673 Если (MovementBaseUtility::IsDynamicBase(MovementBase))
675   Если (BoneName != NAME_None)
677     Объявляет — const FBodyInstance* BodyInstance = MovementBase->GetBodyInstance(BoneName);
678     Если (BodyInstance)
680       Записывает в BaseVelocity значение BodyInstance->GetUnrealWorldVelocity()
681       Возвращает BaseVelocity
685   Записывает в BaseVelocity значение MovementBase->GetComponentVelocity()
686   Если (BaseVelocity.IsZero())
689     Объявляет — const AActor* Owner = MovementBase->GetOwner();
690     Если (Owner)
693       Записывает в BaseVelocity значение MovementBase->GetOwner()->GetVelocity()
698   Если (BaseVelocity.IsZero())
700     Если (FBodyInstance* BaseBodyInstance = MovementBase->GetBodyInstance())
702       Записывает в BaseVelocity значение BaseBodyInstance->GetUnrealWorldVelocity()
707 Возвращает BaseVelocity
708 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1318868"></a>

## MovementBaseUtility::GetMovementBaseTangentialVelocity

Source/Runtime/Engine/Private/Character.cpp, строка 711 · function

```
FVector MovementBaseUtility::GetMovementBaseTangentialVelocity(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & WorldLocation)
```

AST с фрагментами · строки 711–735

```
713 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
732 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FVector::ZeroVector;
```

<a id="sym-1318869"></a>

## MovementBaseUtility::GetMovementBaseTransform

Source/Runtime/Engine/Private/Character.cpp, строка 737 · function

```
bool MovementBaseUtility::GetMovementBaseTransform(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector & OutLocation,FQuat & OutQuat)
```

AST · строки 737–768

```
739 Если (MovementBase)
741   Объявляет — bool bGotTransformOfIntendedBone = true;
743   Если (BoneName != NAME_None)
746     Если (MovementBase->DoesSocketExist(BoneName))
748       Вызывает MovementBase->GetSocketWorldLocationAndRotation(BoneName, OutLocation, OutQuat)
749       Возвращает true
751     Иначе
753       Вызывает UE_LOGF(LogCharacter, Warning, "GetMovementBaseTransform(): Invalid bone or socket '%ls' for PrimitiveComponent base %ls. Falling back to base's root transform.", *BoneName.ToString(), *GetPathNameSafe(MovementBase))
754       Записывает в bGotTransformOfIntendedBone значение false
759   Записывает в OutLocation значение MovementBase->GetComponentLocation()
760   Записывает в OutQuat значение MovementBase->GetComponentQuat()
761   Возвращает bGotTransformOfIntendedBone
765 Записывает в OutLocation значение FVector::ZeroVector
766 Записывает в OutQuat значение FQuat::Identity
767 Возвращает false
```

<a id="sym-1318870"></a>

## MovementBaseUtility::TransformLocationToWorld

Source/Runtime/Engine/Private/Character.cpp, строка 770 · function

```
bool MovementBaseUtility::TransformLocationToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & LocalLocation,FVector & OutLocationWorldSpace)
```

AST с фрагментами · строки 770–779

```
772 Объявляет — FVector OutLocation;
773 Объявляет — FQuat OutQuat;
774 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, OutLocation, OutQuat);
776 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutLocationWorldSpace = FTransform(OutQuat, OutLocation).TransformPositionNoScale(LocalLocation);
778 Возвращает bResult
```

<a id="sym-1318871"></a>

## MovementBaseUtility::TransformLocationToLocal

Source/Runtime/Engine/Private/Character.cpp, строка 781 · function

```
bool MovementBaseUtility::TransformLocationToLocal(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & WorldSpaceLocation,FVector & OutLocalLocation)
```

AST с фрагментами · строки 781–790

```
783 Объявляет — FVector OutLocation;
784 Объявляет — FQuat OutQuat;
785 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, OutLocation, OutQuat);
787 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutLocalLocation = FTransform(OutQuat, OutLocation).InverseTransformPositionNoScale(WorldSpaceLocation);
789 Возвращает bResult
```

<a id="sym-1318872"></a>

## MovementBaseUtility::TransformDirectionToWorld

Source/Runtime/Engine/Private/Character.cpp, строка 792 · function

```
bool MovementBaseUtility::TransformDirectionToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & LocalDirection,FVector & OutDirectionWorldSpace)
```

AST с фрагментами · строки 792–801

```
794 Объявляет — FVector IgnoredLocation;
795 Объявляет — FQuat OutQuat;
796 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, IgnoredLocation, OutQuat);
798 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutDirectionWorldSpace = OutQuat.RotateVector(LocalDirection);
800 Возвращает bResult
```

<a id="sym-1318873"></a>

## MovementBaseUtility::TransformDirectionToLocal

Source/Runtime/Engine/Private/Character.cpp, строка 803 · function

```
bool MovementBaseUtility::TransformDirectionToLocal(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & WorldSpaceDirection,FVector & OutLocalDirection)
```

AST с фрагментами · строки 803–812

```
805 Объявляет — FVector IgnoredLocation;
806 Объявляет — FQuat OutQuat;
807 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, IgnoredLocation, OutQuat);
809 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutLocalDirection = OutQuat.UnrotateVector(WorldSpaceDirection);
811 Возвращает bResult
```

<a id="sym-1318874"></a>

## MovementBaseUtility::IsDynamicBase

Source/Runtime/Engine/Private/Character.cpp, строка 814 · function

```
bool MovementBaseUtility::IsDynamicBase(const FMovementBaseInterfaceData * MovementBase)
```

AST · строки 814–817

```
816 Возвращает (MovementBase && MovementBase->IsValid() && MovementBase->GetBodyInstanceOwner()->IsPhysicsOwnerMovable())
```

<a id="sym-1318875"></a>

## MovementBaseUtility::IsSimulatedBase

Source/Runtime/Engine/Private/Character.cpp, строка 819 · function

```
bool MovementBaseUtility::IsSimulatedBase(const FMovementBaseInterfaceData * MovementBase)
```

AST · строки 819–822

```
821 Возвращает (MovementBase && MovementBase->IsValid() && MovementBase->GetBodyInstanceOwner()->IsPhysicsOwnerSimulatingPhysics())
```

<a id="sym-1318876"></a>

## MovementBaseUtility::AddTickDependency

Source/Runtime/Engine/Private/Character.cpp, строка 824 · function

```
void MovementBaseUtility::AddTickDependency(FTickFunction & BasedObjectTick,FMovementBaseInterfaceData * MovementBase)
```

AST · строки 824–861

```
827 Если (MovementBase)
829   Объявляет — UPrimitiveComponent* NewBase = Cast<UPrimitiveComponent>(MovementBase->PhysicsObjectOwner.Get());
831   Если (NewBase && MovementBaseUtility::UseRelativeLocation(MovementBase))
833     Если (NewBase->PrimaryComponentTick.bCanEverTick)
835       Вызывает BasedObjectTick.AddPrerequisite(NewBase, NewBase->PrimaryComponentTick)
838     Объявляет — AActor* NewBaseOwner = NewBase->GetOwner();
839     Если (NewBaseOwner)
841       Если (NewBaseOwner->PrimaryActorTick.bCanEverTick)
843         Вызывает BasedObjectTick.AddPrerequisite(NewBaseOwner, NewBaseOwner->PrimaryActorTick)
847       Перебор — for (UActorComponent* Component : NewBaseOwner->GetComponents())
850         Если (Component && Component->PrimaryComponentTick.bCanEverTick && Component->PrimaryComponentTick.TickGroup <= BasedObjectTick.TickGroup && Component->PrimaryComponentTick.EndTickGroup <= BasedObjectTick.TickGroup)
855           Вызывает BasedObjectTick.AddPrerequisite(Component, Component->PrimaryComponentTick)
```

<a id="sym-1318877"></a>

## MovementBaseUtility::RemoveTickDependency

Source/Runtime/Engine/Private/Character.cpp, строка 863 · function

```
void MovementBaseUtility::RemoveTickDependency(FTickFunction & BasedObjectTick,FMovementBaseInterfaceData * MovementBase)
```

AST · строки 863–889

```
866 Если (MovementBase)
868   Объявляет — UPrimitiveComponent* OldBase = Cast<UPrimitiveComponent>(MovementBase->PhysicsObjectOwner.Get());
870   Если (OldBase && MovementBaseUtility::UseRelativeLocation(MovementBase))
872     Вызывает BasedObjectTick.RemovePrerequisite(OldBase, OldBase->PrimaryComponentTick)
873     Объявляет — AActor* OldBaseOwner = OldBase->GetOwner();
874     Если (OldBaseOwner)
876       Вызывает BasedObjectTick.RemovePrerequisite(OldBaseOwner, OldBaseOwner->PrimaryActorTick)
879       Перебор — for (UActorComponent* Component : OldBaseOwner->GetComponents())
881         Если (Component && Component->PrimaryComponentTick.bCanEverTick)
883           Вызывает BasedObjectTick.RemovePrerequisite(Component, Component->PrimaryComponentTick)
```

<a id="sym-1318878"></a>

## MovementBaseUtility::GetMovementBaseVelocity

Source/Runtime/Engine/Private/Character.cpp, строка 891 · function

```
FVector MovementBaseUtility::GetMovementBaseVelocity(const FMovementBaseInterfaceData * MovementBase,const FName BoneName)
```

AST · строки 891–928

```
893 Объявляет — FVector BaseVelocity = FVector::ZeroVector;
894 Если (IsDynamicBase(MovementBase))
896   Если (BoneName != NAME_None)
898     Если (const FBodyInstance* BodyInstance = MovementBase->GetBodyInstanceOwner()->GetBodyInstance(BoneName))
900       Записывает в BaseVelocity значение BodyInstance->GetUnrealWorldVelocity()
901       Возвращает BaseVelocity
905   Записывает в BaseVelocity значение MovementBase->GetBodyInstanceOwner()->GetPhysicsOwnerVelocity()
906   Если (BaseVelocity.IsZero())
909     Объявляет — const AActor* Owner = Cast<const AActor>(MovementBase->GetMovementBaseObjectOwner());
910     Если (Owner)
913       Записывает в BaseVelocity значение Owner->GetVelocity()
918   Если (BaseVelocity.IsZero())
920     Если (const FBodyInstance* BodyInstance = MovementBase->GetBodyInstanceOwner()->GetBodyInstance())
922       Записывает в BaseVelocity значение BodyInstance->GetUnrealWorldVelocity()
927 Возвращает BaseVelocity
```

<a id="sym-1318879"></a>

## MovementBaseUtility::GetMovementBaseTangentialVelocity

Source/Runtime/Engine/Private/Character.cpp, строка 930 · function

```
FVector MovementBaseUtility::GetMovementBaseTangentialVelocity(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & WorldLocation)
```

AST · строки 930–966

```
932 Если (IsDynamicBase(MovementBase))
934   Если (const FBodyInstance* BodyInstance = MovementBase->GetBodyInstanceOwner()->GetBodyInstance(BoneName))
936     Объявляет — const FVector BaseAngVelInRad = BodyInstance->GetUnrealWorldAngularVelocityInRadians();
937     Если (!BaseAngVelInRad.IsNearlyZero())
939       Объявляет — FVector BaseLocation;
940       Объявляет — FQuat BaseRotation;
941       Если (GetMovementBaseTransform(MovementBase, BoneName, BaseLocation, BaseRotation))
943         Объявляет — const FVector RadialDistanceToBase = WorldLocation - BaseLocation;
944         Объявляет — const FVector TangentialVel = BaseAngVelInRad ^ RadialDistanceToBase;
945         Возвращает TangentialVel
950   Объявляет — const FBodyInstance* BodyInstance = MovementBase->GetBodyInstanceOwner()->GetBodyInstance();
951   Объявляет — const FVector BaseAngVelInRad = BodyInstance ? BodyInstance->GetUnrealWorldAngularVelocityInRadians() : FVector::ZeroVector;
952   Если (!BaseAngVelInRad.IsNearlyZero())
954     Объявляет — FVector BaseLocation;
955     Объявляет — FQuat BaseRotation;
956     Если (GetMovementBaseTransform(MovementBase, BoneName, BaseLocation, BaseRotation))
958       Объявляет — const FVector RadialDistanceToBase = WorldLocation - BaseLocation;
959       Объявляет — const FVector TangentialVel = BaseAngVelInRad ^ RadialDistanceToBase;
960       Возвращает TangentialVel
965 Возвращает FVector::ZeroVector
```

<a id="sym-1318880"></a>

## MovementBaseUtility::GetMovementBaseTransform

Source/Runtime/Engine/Private/Character.cpp, строка 968 · function

```
bool MovementBaseUtility::GetMovementBaseTransform(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,FVector & OutLocation,FQuat & OutQuat)
```

AST · строки 968–1001

```
970 Если (MovementBase && MovementBase->IsValid())
972   Объявляет — bool bGotTransformOfIntendedBone = true;
974   Если (BoneName != NAME_None)
977     Если (MovementBase->GetBodyInstanceOwner()->DoesSocketExistOnPhysicsOwner(BoneName))
979       Объявляет — const FTransform BodyOwnerSocketTransform = MovementBase->GetBodyInstanceOwner()->GetPhysicsOwnerSocketTransform(BoneName);
980       Записывает в OutLocation значение BodyOwnerSocketTransform.GetLocation()
981       Записывает в OutQuat значение BodyOwnerSocketTransform.GetRotation()
982       Возвращает true
984     Иначе
986       Вызывает UE_LOGF(LogCharacter, Warning, "GetMovementBaseTransform(): Invalid bone or socket '%ls' for PrimitiveComponent base %ls. Falling back to base's root transform.", *BoneName.ToString(), *GetPathNameSafe(MovementBase->GetMovementBaseObject()))
987       Записывает в bGotTransformOfIntendedBone значение false
992   Записывает в OutLocation значение MovementBase->GetBodyInstanceOwner()->GetPhysicsOwnerTransform().GetLocation()
993   Записывает в OutQuat значение MovementBase->GetBodyInstanceOwner()->GetPhysicsOwnerTransform().GetRotation()
994   Возвращает bGotTransformOfIntendedBone
998 Записывает в OutLocation значение FVector::ZeroVector
999 Записывает в OutQuat значение FQuat::Identity
1000 Возвращает false
```

<a id="sym-1318881"></a>

## MovementBaseUtility::TransformLocationToWorld

Source/Runtime/Engine/Private/Character.cpp, строка 1003 · function

```
bool MovementBaseUtility::TransformLocationToWorld(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & LocalLocation,FVector & OutLocationWorldSpace)
```

AST · строки 1003–1010

```
1005 Объявляет — FVector OutLocation;
1006 Объявляет — FQuat OutQuat;
1007 Объявляет — const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, OutLocation, OutQuat);
1008 Записывает в OutLocationWorldSpace значение FTransform(OutQuat, OutLocation).TransformPositionNoScale(LocalLocation)
1009 Возвращает bResult
```

<a id="sym-1318882"></a>

## MovementBaseUtility::TransformLocationToLocal

Source/Runtime/Engine/Private/Character.cpp, строка 1012 · function

```
bool MovementBaseUtility::TransformLocationToLocal(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & WorldSpaceLocation,FVector & OutLocalLocation)
```

AST · строки 1012–1019

```
1014 Объявляет — FVector OutLocation;
1015 Объявляет — FQuat OutQuat;
1016 Объявляет — const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, OutLocation, OutQuat);
1017 Записывает в OutLocalLocation значение FTransform(OutQuat, OutLocation).InverseTransformPositionNoScale(WorldSpaceLocation)
1018 Возвращает bResult
```

<a id="sym-1318883"></a>

## MovementBaseUtility::TransformDirectionToWorld

Source/Runtime/Engine/Private/Character.cpp, строка 1021 · function

```
bool MovementBaseUtility::TransformDirectionToWorld(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & LocalDirection,FVector & OutDirectionWorldSpace)
```

AST · строки 1021–1028

```
1023 Объявляет — FVector IgnoredLocation;
1024 Объявляет — FQuat OutQuat;
1025 Объявляет — const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, IgnoredLocation, OutQuat);
1026 Записывает в OutDirectionWorldSpace значение OutQuat.RotateVector(LocalDirection)
1027 Возвращает bResult
```

<a id="sym-1318884"></a>

## MovementBaseUtility::TransformDirectionToLocal

Source/Runtime/Engine/Private/Character.cpp, строка 1030 · function

```
bool MovementBaseUtility::TransformDirectionToLocal(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & WorldSpaceDirection,FVector & OutLocalDirection)
```

AST · строки 1030–1037

```
1032 Объявляет — FVector IgnoredLocation;
1033 Объявляет — FQuat OutQuat;
1034 Объявляет — const bool bResult = GetMovementBaseTransform(MovementBase, BoneName, IgnoredLocation, OutQuat);
1035 Записывает в OutLocalDirection значение OutQuat.UnrotateVector(WorldSpaceDirection)
1036 Возвращает bResult
```

<a id="sym-1318885"></a>

## MovementBaseUtility::DoesMovementBaseDataMatch

Source/Runtime/Engine/Private/Character.cpp, строка 1039 · function

```
bool MovementBaseUtility::DoesMovementBaseDataMatch(const FMovementBaseInterfaceData * MovementBaseDataA,const FMovementBaseInterfaceData * MovementBaseDataB)
```

AST · строки 1039–1060

```
1042 Если (MovementBaseDataA == nullptr && MovementBaseDataB == nullptr)
1044   Возвращает true
1048 Если (MovementBaseDataA == nullptr || MovementBaseDataB == nullptr)
1050   Возвращает false
1054 Если (MovementBaseDataA && MovementBaseDataB)
1056   Возвращает *MovementBaseDataA == *MovementBaseDataB
1059 Возвращает false
```

<a id="sym-1318886"></a>

## MovementBaseUtility::IsMovementBaseDataValid

Source/Runtime/Engine/Private/Character.cpp, строка 1062 · function

```
bool MovementBaseUtility::IsMovementBaseDataValid(const FMovementBaseInterfaceData * MovementBaseData)
```

AST · строки 1062–1065

```
1064 Возвращает MovementBaseData && MovementBaseData->IsValid()
```

<a id="sym-1318887"></a>

## MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner

Source/Runtime/Engine/Private/Character.cpp, строка 1067 · function

```
FMovementBaseInterfaceData MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner(UObject * PhysicsObjectOwner)
```

AST · строки 1067–1111

```
1084 Объявляет — FMovementBaseInterfaceData ReturnMovementBaseData;
1086 Если (PhysicsObjectOwner)
1088   Объявляет — IPhysicsBodyInstanceOwner* BodyInstanceOwner = nullptr;
1090   Если (UPrimitiveComponent* PhysicsObjectOwnerAsPrimitiveComponent = Cast<UPrimitiveComponent>(PhysicsObjectOwner))
1092     Записывает в BodyInstanceOwner значение PhysicsObjectOwnerAsPrimitiveComponent
1095   Если (IPhysicsBodyInstanceOwnerResolver* PhysicsObjectOwnerResolver = Cast<IPhysicsBodyInstanceOwnerResolver>(PhysicsObjectOwner))
1097     Объявляет — Chaos::FConstPhysicsObjectHandle PhysicsObject = nullptr;
1098     Если (const IPhysicsComponent* PhysicsComponent = Cast<IPhysicsComponent>(PhysicsObjectOwner))
1101       Записывает в PhysicsObject значение PhysicsComponent->GetPhysicsObjectById(0)
1104     Записывает в BodyInstanceOwner значение PhysicsObjectOwnerResolver->ResolvePhysicsBodyInstanceOwner(PhysicsObject)
1107   Вызывает ReturnMovementBaseData.Set(PhysicsObjectOwner, BodyInstanceOwner)
1110 Возвращает ReturnMovementBaseData
```

<a id="sym-1318888"></a>

## MovementBaseUtility::GetMovementBaseDataFromHitResult

Source/Runtime/Engine/Private/Character.cpp, строка 1113 · function

```
FMovementBaseInterfaceData MovementBaseUtility::GetMovementBaseDataFromHitResult(const FHitResult * HitResult)
```

AST · строки 1113–1141

```
1115 Объявляет — FMovementBaseInterfaceData ReturnMovementBaseData;
1117 Если (HitResult)
1119   Объявляет — const IPhysicsBodyInstanceOwner* BodyInstanceOwner = nullptr;
1121   Если (UPrimitiveComponent* PhysicsObjectOwnerAsPrimitiveComponent = Cast<UPrimitiveComponent>(HitResult->PhysicsObjectOwner.Get()))
1123     Записывает в BodyInstanceOwner значение PhysicsObjectOwnerAsPrimitiveComponent
1126   Если (!BodyInstanceOwner)
1128     Записывает в BodyInstanceOwner значение IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromHitResult(*HitResult)
1131   Вызывает ReturnMovementBaseData.Set(HitResult->PhysicsObjectOwner.Get(), BodyInstanceOwner)
1134   Если (!ReturnMovementBaseData.IsValid() && HitResult->Component.IsValid())
1136     Записывает в ReturnMovementBaseData значение FMovementBaseInterfaceData(HitResult->Component.Get())
1140 Возвращает ReturnMovementBaseData
```

<a id="sym-1318889"></a>

## ACharacter::SetBase

Source/Runtime/Engine/Private/Character.cpp, строка 1146 · function

```
void ACharacter::SetBase(UPrimitiveComponent * NewBaseComponent,const FName InBoneName,bool bNotifyPawn)
```

AST · строки 1146–1150

```
1148 Объявляет — FMovementBaseInterfaceData MovementBaseInterfaceData(NewBaseComponent);
1149 Вызывает SetBase(&MovementBaseInterfaceData, InBoneName, bNotifyPawn)
```

<a id="sym-1318890"></a>

## ACharacter::SetBase

Source/Runtime/Engine/Private/Character.cpp, строка 1152 · function

```
void ACharacter::SetBase(FMovementBaseInterfaceData * MovementBaseInterfaceData,const FName InBoneName,bool bNotifyPawn)
```

AST с фрагментами · строки 1152–1268

```
1155 Объявляет — const FName BoneName = (MovementBaseInterfaceData ? InBoneName : NAME_None);
1158 Объявляет — const bool bBaseChanged = MovementBaseInterfaceData ? (MovementBaseInterfaceData->GetBodyInstanceOwner() != BasedMovement.MovementBaseInterfaceData.GetBodyInstanceOwner()) : BasedMovement.MovementBaseInterfaceData.IsValid();
1159 Объявляет — const bool bBoneChanged = (BoneName != BasedMovement.BoneName);
1161 Если (bBaseChanged || bBoneChanged)
1164   Если (MovementBaseInterfaceData && MovementBaseInterfaceData->IsValid())
1166     Объявляет — APawn* Loop = Cast<APawn>(MovementBaseInterfaceData->GetMovementBaseObjectOwner());
1167     Цикл с условием — while (Loop)
1169       Если (Loop == this)
1171         Вызывает UE_LOGF(LogCharacter, Warning, " SetBase failed! Recursion detected. Pawn %ls already based on %ls.", *GetName(), *MovementBaseInterfaceData->PhysicsObjectOwner->GetName())
1172         Завершает вызов без значения
1175       Объявляет — bool bValidMovementBase = false;
1176       Если (const FMovementBaseInterfaceData* LoopMovementBaseData = Loop->GetMovementBaseInterfaceData())
1178         Если (LoopMovementBaseData->IsValid())
1180           Записывает в Loop значение Cast<APawn>(LoopMovementBaseData->GetMovementBaseObjectOwner())
1181           Записывает в bValidMovementBase значение true
1185       Если (!bValidMovementBase)
1187         Выходит из ближайшего цикла или switch — break;
1193   Объявляет — FMovementBaseInterfaceData OldMovementBaseInterfaceData = BasedMovement.MovementBaseInterfaceData;
1194   Записывает в BasedMovement.BoneName значение BoneName
1195   Если (MovementBaseInterfaceData)
1197     Записывает в BasedMovement.MovementBaseInterfaceData значение *MovementBaseInterfaceData
1199   Иначе
1201     Вызывает BasedMovement.MovementBaseInterfaceData.Clear()
1204   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BasedMovement.MovementBase = MovementBaseInterfaceData ? Cast<UPrimitiveComponent>(BasedMovement.MovementBaseInterfaceData.PhysicsObjectOwner) : nullptr;
1206   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1214   Если (CharacterMovement)
1216     Объявляет — const bool bBaseIsSimulating = MovementBaseUtility::IsSimulatedBase(&BasedMovement.MovementBaseInterfaceData);
1217     Если (bBaseChanged)
1219       Вызывает MovementBaseUtility::RemoveTickDependency(CharacterMovement->PrimaryComponentTick, &OldMovementBaseInterfaceData)
1221       Если (!bBaseIsSimulating)
1223         Вызывает MovementBaseUtility::AddTickDependency(CharacterMovement->PrimaryComponentTick, &BasedMovement.MovementBaseInterfaceData)
1227     Если (BasedMovement.MovementBaseInterfaceData.IsValid())
1231       Если (!bInBaseReplication)
1234         Вызывает CharacterMovement->SaveBaseLocation()
1238       Вызывает CharacterMovement->PostPhysicsTickFunction.SetTickFunctionEnable(bBaseIsSimulating)
1240     Иначе
1242       Записывает в BasedMovement.BoneName значение NAME_None
1243       Записывает в BasedMovement.bRelativeRotation значение false
1244       Вызывает CharacterMovement->CurrentFloor.Clear()
1245       Вызывает CharacterMovement->PostPhysicsTickFunction.SetTickFunctionEnable(false)
1248     Объявляет — const ENetRole LocalRole = GetLocalRole();
1249     Объявляет — const UObject* MovementBaseSourceObject = BasedMovement.MovementBaseInterfaceData.GetMovementBaseObject();
1250     Если (LocalRole == ROLE_Authority || LocalRole == ROLE_AutonomousProxy)
1252       Записывает в BasedMovement.bServerHasBaseComponent значение (BasedMovement.MovementBaseInterfaceData.GetBodyInstanceOwner() != nullptr)
1253       Вызывает UE_LOGF(LogCharacter, Verbose, "Setting base on %ls for '%ls' to '%ls'", LocalRole == ROLE_Authority ? TEXT("Server") : TEXT("AutoProxy"), *GetName(), *GetFullNameSafe(MovementBaseSourceObject))
1255     Иначе
1257       Вызывает UE_LOGF(LogCharacter, Verbose, "Setting base on Client for '%ls' to '%ls'", *GetName(), *GetFullNameSafe(MovementBaseSourceObject))
1263   Если ( bNotifyPawn )
1265     Вызывает BaseChange()
```

<a id="sym-1318891"></a>

## ACharacter::SetReplicatedServerLastTransformUpdateTimeStamp

Source/Runtime/Engine/Private/Character.cpp, строка 1270 · function

```
void ACharacter::SetReplicatedServerLastTransformUpdateTimeStamp(float InReplicatedServerLastTransformUpdateTimeStamp)
```

Выполняет присваивание ReplicatedServerLastTransformUpdateTimeStamp из InReplicatedServerLastTransformUpdateTimeStamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1270–1273

```
1272 Записывает в ReplicatedServerLastTransformUpdateTimeStamp значение InReplicatedServerLastTransformUpdateTimeStamp
```

<a id="sym-1318892"></a>

## ACharacter::SetReplayLastTransformUpdateTimeStamp

Source/Runtime/Engine/Private/Character.cpp, строка 1275 · function

```
void ACharacter::SetReplayLastTransformUpdateTimeStamp(float InReplayLastTransformUpdateTimeStamp)
```

Выполняет присваивание ReplayLastTransformUpdateTimeStamp из InReplayLastTransformUpdateTimeStamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1275–1278

```
1277 Записывает в ReplayLastTransformUpdateTimeStamp значение InReplayLastTransformUpdateTimeStamp
```

<a id="sym-1318893"></a>

## ACharacter::GetReplicatedBasedMovement_Mutable

Source/Runtime/Engine/Private/Character.cpp, строка 1280 · function

```
FBasedMovementInfo & ACharacter::GetReplicatedBasedMovement_Mutable()
```

Границы Ctags · строки 1280–1283

```
1282 Возвращает ReplicatedBasedMovement
```

<a id="sym-1318894"></a>

## ACharacter::SetReplicatedBasedMovement

Source/Runtime/Engine/Private/Character.cpp, строка 1285 · function

```
void ACharacter::SetReplicatedBasedMovement(const FBasedMovementInfo & InReplicatedBasedMovement)
```

Выполняет присваивание ReplicatedBasedMovement из InReplicatedBasedMovement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1285–1288

```
1287 Записывает в ReplicatedBasedMovement значение InReplicatedBasedMovement
```

<a id="sym-1318895"></a>

## ACharacter::SetReplicatedMovementMode

Source/Runtime/Engine/Private/Character.cpp, строка 1290 · function

```
void ACharacter::SetReplicatedMovementMode(const uint8 InReplicatedMovementMode)
```

Выполняет присваивание ReplicatedMovementMode из InReplicatedMovementMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1290–1293

```
1292 Записывает в ReplicatedMovementMode значение InReplicatedMovementMode
```

<a id="sym-1318896"></a>

## ACharacter::SaveRelativeBasedMovement

Source/Runtime/Engine/Private/Character.cpp, строка 1295 · function

```
void ACharacter::SaveRelativeBasedMovement(const FVector & NewRelativeLocation,const FRotator & NewRotation,bool bRelativeRotation)
```

AST · строки 1295–1301

```
1297 Вызывает checkSlow(BasedMovement.HasRelativeLocation())
1298 Записывает в BasedMovement.Location значение NewRelativeLocation
1299 Записывает в BasedMovement.Rotation значение NewRotation
1300 Записывает в BasedMovement.bRelativeRotation значение bRelativeRotation
```

<a id="sym-1318897"></a>

## ACharacter::GetGravityDirection

Source/Runtime/Engine/Private/Character.cpp, строка 1303 · function

```
FVector ACharacter::GetGravityDirection() const
```

AST · строки 1303–1313

```
1305 Объявляет — FVector GravityDirection = UCharacterMovementComponent::DefaultGravityDirection;
1306 Объявляет — const UCharacterMovementComponent* const MovementComponent = GetCharacterMovement();
1307 Если (MovementComponent)
1309   Записывает в GravityDirection значение MovementComponent->GetGravityDirection()
1312 Возвращает GravityDirection
```

<a id="sym-1318898"></a>

## ACharacter::GetGravityTransform

Source/Runtime/Engine/Private/Character.cpp, строка 1315 · function

```
FQuat ACharacter::GetGravityTransform() const
```

AST · строки 1315–1325

```
1317 Объявляет — FQuat GravityTransform = FQuat::Identity;
1318 Объявляет — const UCharacterMovementComponent* const MovementComponent = GetCharacterMovement();
1319 Если (MovementComponent)
1321   Записывает в GravityTransform значение MovementComponent->GetWorldToGravityTransform()
1324 Возвращает GravityTransform
```

<a id="sym-1318899"></a>

## ACharacter::GetReplicatedGravityDirection

Source/Runtime/Engine/Private/Character.cpp, строка 1327 · function

```
FVector ACharacter::GetReplicatedGravityDirection() const
```

AST · строки 1327–1330

```
1329 Возвращает ReplicatedGravityDirection
```

<a id="sym-1318900"></a>

## ACharacter::SetReplicatedGravityDirection

Source/Runtime/Engine/Private/Character.cpp, строка 1332 · function

```
void ACharacter::SetReplicatedGravityDirection(const FVector & InReplicatedGravityDirection)
```

Выполняет присваивание ReplicatedGravityDirection из InReplicatedGravityDirection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1332–1335

```
1334 Записывает в ReplicatedGravityDirection значение InReplicatedGravityDirection
```

<a id="sym-1318901"></a>

## ACharacter::GetNavAgentLocation

Source/Runtime/Engine/Private/Character.cpp, строка 1337 · function

```
FVector ACharacter::GetNavAgentLocation() const
```

AST · строки 1337–1352

```
1339 Объявляет — FVector AgentLocation = FNavigationSystem::InvalidLocation;
1341 Если (GetCharacterMovement() != nullptr)
1343   Записывает в AgentLocation значение GetCharacterMovement()->GetActorFeetLocation()
1346 Если (FNavigationSystem::IsValidLocation(AgentLocation) == false && CapsuleComponent != nullptr)
1348   Записывает в AgentLocation значение GetActorLocation() - FVector(0, 0, CapsuleComponent->GetScaledCapsuleHalfHeight())
1351 Возвращает AgentLocation
```

<a id="sym-1318902"></a>

## ACharacter::TurnOff

Source/Runtime/Engine/Private/Character.cpp, строка 1354 · function

```
void ACharacter::TurnOff()
```

AST · строки 1354–1373

```
1356 Если (CharacterMovement != nullptr)
1358   Вызывает CharacterMovement->StopMovementImmediately()
1359   Вызывает CharacterMovement->DisableMovement()
1362 Если (GetNetMode() != NM_DedicatedServer && Mesh != nullptr)
1364   Записывает в Mesh->bPauseAnims значение true
1365   Если (Mesh->IsSimulatingPhysics())
1367     Записывает в Mesh->bBlendPhysics значение true
1368     Записывает в Mesh->KinematicBonesUpdateType значение EKinematicBonesUpdateToPhysics::SkipAllBones
1372 Вызывает Super::TurnOff()
```

<a id="sym-1318903"></a>

## ACharacter::Restart

Source/Runtime/Engine/Private/Character.cpp, строка 1375 · function

```
void ACharacter::Restart()
```

AST · строки 1375–1390

```
1377 Вызывает Super::Restart()
1379 Записывает в JumpCurrentCount значение 0
1380 Записывает в JumpCurrentCountPreJump значение 0
1382 Записывает в bPressedJump значение false
1383 Вызывает ResetJumpState()
1384 Вызывает UnCrouch(true)
1386 Если (CharacterMovement)
1388   Вызывает CharacterMovement->SetDefaultMovementMode()
```

<a id="sym-1318904"></a>

## ACharacter::PawnClientRestart

Source/Runtime/Engine/Private/Character.cpp, строка 1392 · function

```
void ACharacter::PawnClientRestart()
```

AST · строки 1392–1401

```
1394 Если (CharacterMovement != nullptr)
1396   Вызывает CharacterMovement->StopMovementImmediately()
1397   Вызывает CharacterMovement->ResetPredictionData_Client()
1400 Вызывает Super::PawnClientRestart()
```

<a id="sym-1318905"></a>

## ACharacter::PossessedBy

Source/Runtime/Engine/Private/Character.cpp, строка 1403 · function

```
void ACharacter::PossessedBy(AController * NewController)
```

AST · строки 1403–1408

```
1405 Вызывает Super::PossessedBy(NewController)
1407 Вызывает UpdateMeshAllowAutonomousTickPose()
```

<a id="sym-1318906"></a>

## ACharacter::UnPossessed

Source/Runtime/Engine/Private/Character.cpp, строка 1410 · function

```
void ACharacter::UnPossessed()
```

AST · строки 1410–1422

```
1412 Вызывает Super::UnPossessed()
1414 Если (CharacterMovement)
1416   Вызывает CharacterMovement->ResetPredictionData_Client()
1417   Вызывает CharacterMovement->ResetPredictionData_Server()
1421 Вызывает UpdateMeshAllowAutonomousTickPose()
```

<a id="sym-1318907"></a>

## ACharacter::TornOff

Source/Runtime/Engine/Private/Character.cpp, строка 1425 · function

```
void ACharacter::TornOff()
```

AST · строки 1425–1437

```
1427 Вызывает Super::TornOff()
1429 Если (CharacterMovement)
1431   Вызывает CharacterMovement->ResetPredictionData_Client()
1432   Вызывает CharacterMovement->ResetPredictionData_Server()
1436 Вызывает UpdateMeshAllowAutonomousTickPose()
```

<a id="sym-1318908"></a>

## ACharacter::NotifyActorBeginOverlap

Source/Runtime/Engine/Private/Character.cpp, строка 1440 · function

```
void ACharacter::NotifyActorBeginOverlap(AActor * OtherActor)
```

AST · строки 1440–1444

```
1442 Операция — NumActorOverlapEventsCounter++
1443 Вызывает Super::NotifyActorBeginOverlap(OtherActor)
```

<a id="sym-1318909"></a>

## ACharacter::NotifyActorEndOverlap

Source/Runtime/Engine/Private/Character.cpp, строка 1446 · function

```
void ACharacter::NotifyActorEndOverlap(AActor * OtherActor)
```

AST · строки 1446–1450

```
1448 Операция — NumActorOverlapEventsCounter++
1449 Вызывает Super::NotifyActorEndOverlap(OtherActor)
```

<a id="sym-1318910"></a>

## ACharacter::BaseChange

Source/Runtime/Engine/Private/Character.cpp, строка 1452 · function

```
void ACharacter::BaseChange()
```

AST · строки 1452–1462

```
1454 Если (CharacterMovement && CharacterMovement->MovementMode != MOVE_None)
1456   Объявляет — AActor* ActualMovementBase = GetMovementBaseActor(this);
1457   Если ((ActualMovementBase != nullptr) && !ActualMovementBase->CanBeBaseForCharacter(this))
1459     Вызывает CharacterMovement->JumpOff(ActualMovementBase)
```

<a id="sym-1318911"></a>

## ACharacter::DisplayDebug

Source/Runtime/Engine/Private/Character.cpp, строка 1464 · function

```
void ACharacter::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 1464–1497

```
1466 Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
1468 Объявляет — float Indent = 0.f;
1470 Объявляет — static FName NAME_Physics = FName("Physics");
1471 Если (DebugDisplay.IsDisplayOn(NAME_Physics) )
1473   Объявляет — FIndenter PhysicsIndent(Indent);
1475   Объявляет — FString BaseString;
1476   Если ( CharacterMovement == nullptr || !BasedMovement.MovementBaseInterfaceData.IsValid() )
1478     Записывает в BaseString значение "Not Based"
1480   Иначе
1482     Записывает в BaseString значение BasedMovement.MovementBaseInterfaceData.GetBodyInstanceOwner()->IsPhysicsObjectWorldGeometry() ? "World Geometry" : BasedMovement.MovementBaseInterfaceData.GetMovementBaseObject()->GetName()
1483     Записывает в BaseString значение FString::Printf(TEXT("Based On %s"), *BaseString)
1486   Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1487   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("RelativeLoc: %s Rot: %s %s"), *BasedMovement.Location.ToCompactString(), *BasedMovement.Rotation.ToCompactString(), *BaseString), Indent)
1489   Если ( CharacterMovement != nullptr )
1491     Вызывает CharacterMovement->DisplayDebug(Canvas, DebugDisplay, YL, YPos)
1493   Объявляет — const bool Crouched = CharacterMovement && CharacterMovement->IsCrouching();
1494   Объявляет — FString T = FString::Printf(TEXT("Crouched %i"), Crouched);
1495   Вызывает DisplayDebugManager.DrawString(T, Indent)
```

<a id="sym-1318912"></a>

## ACharacter::LaunchCharacter

Source/Runtime/Engine/Private/Character.cpp, строка 1499 · function

```
void ACharacter::LaunchCharacter(FVector LaunchVelocity,bool bXYOverride,bool bZOverride)
```

AST · строки 1499–1522

```
1501 Вызывает UE_LOGF(LogCharacter, Verbose, "ACharacter::LaunchCharacter '%ls' (%f,%f,%f)", *GetName(), LaunchVelocity.X, LaunchVelocity.Y, LaunchVelocity.Z)
1503 Если (CharacterMovement)
1505   Объявляет — FVector FinalVel = LaunchVelocity;
1506   Объявляет — const FVector Velocity = GetVelocity();
1508   Если (!bXYOverride)
1510     Обновляет FinalVel.X операцией += с Velocity.X
1511     Обновляет FinalVel.Y операцией += с Velocity.Y
1513   Если (!bZOverride)
1515     Обновляет FinalVel.Z операцией += с Velocity.Z
1518   Вызывает CharacterMovement->Launch(FinalVel)
1520   Вызывает OnLaunched(LaunchVelocity, bXYOverride, bZOverride)
```

<a id="sym-1318913"></a>

## ACharacter::OnMovementModeChanged

Source/Runtime/Engine/Private/Character.cpp, строка 1525 · function

```
void ACharacter::OnMovementModeChanged(EMovementMode PrevMovementMode,uint8 PrevCustomMode)
```

AST · строки 1525–1540

```
1527 Если (!bPressedJump || !CharacterMovement->IsFalling())
1529   Вызывает ResetJumpState()
1533 Если (GetProxyIsJumpForceApplied() && CharacterMovement->IsFalling())
1535   Записывает в ProxyJumpForceStartedTime значение GetWorld()->GetTimeSeconds()
1538 Вызывает K2_OnMovementModeChanged(PrevMovementMode, CharacterMovement->MovementMode, PrevCustomMode, CharacterMovement->CustomMovementMode)
1539 Вызывает MovementModeChangedDelegate.Broadcast(this, PrevMovementMode, PrevCustomMode)
```

<a id="sym-1318914"></a>

## ACharacter::ShouldNotifyLanded

Source/Runtime/Engine/Private/Character.cpp, строка 1546 · function

```
bool ACharacter::ShouldNotifyLanded(const FHitResult & Hit)
```

AST · строки 1546–1556

```
1548 Если (bClientUpdating && !bClientWasFalling)
1550   Возвращает false
1554 Записывает в bClientWasFalling значение false
1555 Возвращает true
```

<a id="sym-1318915"></a>

## ACharacter::Jump

Source/Runtime/Engine/Private/Character.cpp, строка 1558 · function

```
void ACharacter::Jump()
```

AST · строки 1558–1562

```
1560 Записывает в bPressedJump значение true
1561 Записывает в JumpKeyHoldTime значение 0.0f
```

<a id="sym-1318916"></a>

## ACharacter::StopJumping

Source/Runtime/Engine/Private/Character.cpp, строка 1564 · function

```
void ACharacter::StopJumping()
```

AST · строки 1564–1568

```
1566 Записывает в bPressedJump значение false
1567 Вызывает ResetJumpState()
```

<a id="sym-1318917"></a>

## ACharacter::CanJumpWhileFalling

Source/Runtime/Engine/Private/Character.cpp, строка 1570 · function

```
bool ACharacter::CanJumpWhileFalling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1570–1573

```
1572 Возвращает false
```

<a id="sym-1318918"></a>

## ACharacter::CheckJumpInput

Source/Runtime/Engine/Private/Character.cpp, строка 1575 · function

```
void ACharacter::CheckJumpInput(float DeltaTime)
```

AST · строки 1575–1606

```
1577 Записывает в JumpCurrentCountPreJump значение JumpCurrentCount
1579 Если (CharacterMovement)
1581   Если (bPressedJump)
1585     Объявляет — const bool bFirstJump = JumpCurrentCount == 0;
1586     Если (bFirstJump && CharacterMovement->IsFalling() && !CanJumpWhileFalling())
1588       Операция — JumpCurrentCount++
1591     Объявляет — const bool bDidJump = CanJump() && (CharacterCVars::UseLegacyDoJump)? CharacterMovement->DoJump(bClientUpdating) : CharacterMovement->DoJump(bClientUpdating, DeltaTime);
1592     Если (bDidJump)
1595       Если (!bWasJumping)
1597         Операция — JumpCurrentCount++
1598         Записывает в JumpForceTimeRemaining значение GetJumpMaxHoldTime()
1599         Вызывает OnJumped()
1603     Записывает в bWasJumping значение bDidJump
```

<a id="sym-1318919"></a>

## ACharacter::ClearJumpInput

Source/Runtime/Engine/Private/Character.cpp, строка 1609 · function

```
void ACharacter::ClearJumpInput(float DeltaTime)
```

AST · строки 1609–1627

```
1611 Если (bPressedJump)
1613   Обновляет JumpKeyHoldTime операцией += с DeltaTime
1617   Если (JumpKeyHoldTime >= GetJumpMaxHoldTime())
1619     Записывает в bPressedJump значение false
1622 Иначе
1624   Записывает в JumpForceTimeRemaining значение 0.0f
1625   Записывает в bWasJumping значение false
```

<a id="sym-1318920"></a>

## ACharacter::GetJumpMaxHoldTime

Source/Runtime/Engine/Private/Character.cpp, строка 1629 · function

```
float ACharacter::GetJumpMaxHoldTime() const
```

AST · строки 1629–1632

```
1631 Возвращает JumpMaxHoldTime
```

<a id="sym-1318921"></a>

## ACharacter::PreNetReceive

Source/Runtime/Engine/Private/Character.cpp, строка 1639 · function

```
void ACharacter::PreNetReceive()
```

AST · строки 1639–1644

```
1641 Записывает в SavedMovementMode значение GetReplicatedMovementMode()
1642 Записывает в PreNetReceivedGravityDirection значение GetReplicatedGravityDirection()
1643 Вызывает Super::PreNetReceive()
```

<a id="sym-1318922"></a>

## ACharacter::PostNetReceive

Source/Runtime/Engine/Private/Character.cpp, строка 1646 · function

```
void ACharacter::PostNetReceive()
```

AST · строки 1646–1656

```
1648 Если (GetLocalRole() == ROLE_SimulatedProxy)
1650   Записывает в CharacterMovement->bNetworkGravityDirectionChanged значение !PreNetReceivedGravityDirection.Equals(GetReplicatedGravityDirection())
1651   Обновляет CharacterMovement->bNetworkMovementModeChanged операцией |= с ((SavedMovementMode != GetReplicatedMovementMode()) || (CharacterMovement->PackNetworkMovementMode() != GetReplicatedMovementMode()))
1652   Обновляет CharacterMovement->bNetworkUpdateReceived операцией |= с CharacterMovement->bNetworkMovementModeChanged || CharacterMovement->bJustTeleported || CharacterMovement->bNetworkGravityDirectionChanged
1655 Вызывает Super::PostNetReceive()
```

<a id="sym-1318923"></a>

## ACharacter::OnRep_ReplicatedBasedMovement

Source/Runtime/Engine/Private/Character.cpp, строка 1658 · function

```
void ACharacter::OnRep_ReplicatedBasedMovement()
```

AST с фрагментами · строки 1658–1732

```
1661 Если (!IsReplicatingMovement())
1663   Завершает вызов без значения
1666 Если (GetLocalRole() != ROLE_SimulatedProxy)
1668   Завершает вызов без значения
1672 Если (IsPlayingNetworkedRootMotionMontage())
1674   Завершает вызов без значения
1677 Записывает в CharacterMovement->bNetworkUpdateReceived значение true
1678 Вызывает FGuardValue_Bitfield(bInBaseReplication, true)
1680 Объявляет — const FBasedMovementInfo& RepBasedMovement = GetReplicatedBasedMovement();
1681 Объявляет — FMovementBaseInterfaceData RepMovementBaseInterfaceData = MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner(RepBasedMovement.MovementBaseInterfaceData.PhysicsObjectOwner.Get());
1683 Объявляет — const bool bBaseChanged = (BasedMovement.MovementBaseInterfaceData != RepMovementBaseInterfaceData || BasedMovement.BoneName != RepBasedMovement.BoneName);
1684 Если (bBaseChanged)
1687   Вызывает SetBase(&RepMovementBaseInterfaceData, RepBasedMovement.BoneName)
1691 Записывает в BasedMovement значение RepBasedMovement
1692 Записывает в BasedMovement.MovementBaseInterfaceData значение RepMovementBaseInterfaceData
1693 Записывает в ReplicatedBasedMovement.MovementBaseInterfaceData значение RepMovementBaseInterfaceData
1695 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BasedMovement.MovementBase = RepBasedMovement.MovementBase;
1697 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (BasedMovement.HasRelativeLocation())
1702 Объявляет — const FVector OldLocation = GetActorLocation();
1703 Объявляет — const FQuat OldRotation = GetActorQuat();
1704 Вызывает MovementBaseUtility::GetMovementBaseTransform(&BasedMovement.MovementBaseInterfaceData, BasedMovement.BoneName, CharacterMovement->OldBaseLocation, CharacterMovement->OldBaseQuat)
1705 Объявляет — const FTransform BaseTransform(CharacterMovement->OldBaseQuat, CharacterMovement->OldBaseLocation);
1706 Объявляет — const FVector NewLocation = BaseTransform.TransformPositionNoScale(BasedMovement.Location);
1707 Объявляет — FRotator NewRotation;
1709 Если (BasedMovement.HasRelativeRotation())
1712   Записывает в NewRotation значение (FRotationMatrix(BasedMovement.Rotation) * FQuatRotationMatrix(CharacterMovement->OldBaseQuat)).Rotator()
1714   Если (CharacterMovement->ShouldRemainVertical())
1716     Записывает в NewRotation.Pitch значение 0.f
1717     Записывает в NewRotation.Roll значение 0.f
1720 Иначе
1723   Записывает в NewRotation значение BasedMovement.Rotation
1727 Обновляет CharacterMovement->bJustTeleported операцией |= с (bBaseChanged || NewLocation != OldLocation)
1728 Записывает в CharacterMovement->bNetworkSmoothingComplete значение false
1729 Вызывает CharacterMovement->SmoothCorrection(OldLocation, OldRotation, NewLocation, NewRotation.Quaternion())
1730 Вызывает OnUpdateSimulatedPosition(OldLocation, OldRotation)
```

<a id="sym-1318924"></a>

## ACharacter::GatherCurrentMovement

Source/Runtime/Engine/Private/Character.cpp, строка 1734 · function

```
void ACharacter::GatherCurrentMovement()
```

AST · строки 1734–1752

```
1736 Вызывает Super::GatherCurrentMovement()
1738 Если (IsReplicatingMovement())
1740   Объявляет — FRepMovement& MutableRepMovement = GetReplicatedMovement_Mutable();
1742   Если (ShouldReplicateAcceleration())
1744     Записывает в MutableRepMovement.bRepAcceleration значение true
1745     Записывает в MutableRepMovement.Acceleration значение CharacterMovement->GetCurrentAcceleration()
1747   Иначе
1749     Записывает в MutableRepMovement.bRepAcceleration значение false
```

<a id="sym-1318925"></a>

## ACharacter::OnRep_ReplicatedMovement

Source/Runtime/Engine/Private/Character.cpp, строка 1754 · function

```
void ACharacter::OnRep_ReplicatedMovement()
```

AST · строки 1754–1764

```
1757 Если (!IsPlayingNetworkedRootMotionMontage())
1759   Если (!CharacterMovement || !CharacterMovement->CurrentRootMotion.HasActiveRootMotionSources())
1761     Вызывает Super::OnRep_ReplicatedMovement()
```

<a id="sym-1318926"></a>

## ACharacter::OnRep_ReplayLastTransformUpdateTimeStamp

Source/Runtime/Engine/Private/Character.cpp, строка 1766 · function

```
void ACharacter::OnRep_ReplayLastTransformUpdateTimeStamp()
```

AST · строки 1766–1769

```
1768 Вызывает SetReplicatedServerLastTransformUpdateTimeStamp(GetReplayLastTransformUpdateTimeStamp())
```

<a id="sym-1318927"></a>

## ACharacter::GetRootMotionAnimMontageInstance

Source/Runtime/Engine/Private/Character.cpp, строка 1772 · function

```
FAnimMontageInstance * ACharacter::GetRootMotionAnimMontageInstance() const
```

AST · строки 1772–1775

```
1774 Возвращает (Mesh && Mesh->GetAnimInstance()) ? Mesh->GetAnimInstance()->GetRootMotionMontageInstance() : nullptr
```

<a id="sym-1318928"></a>

## ACharacter::GetRepRootMotion_Mutable

Source/Runtime/Engine/Private/Character.cpp, строка 1777 · function

```
FRepRootMotionMontage & ACharacter::GetRepRootMotion_Mutable()
```

Границы Ctags · строки 1777–1780

```
1779 Возвращает RepRootMotion
```

<a id="sym-1318929"></a>

## ACharacter::SetRepRootMotion

Source/Runtime/Engine/Private/Character.cpp, строка 1781 · function

```
void ACharacter::SetRepRootMotion(const FRepRootMotionMontage & InRepRootMotion)
```

Выполняет присваивание RepRootMotion из InRepRootMotion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1781–1784

```
1783 Записывает в RepRootMotion значение InRepRootMotion
```

<a id="sym-1318930"></a>

## ACharacter::OnRep_RootMotion

Source/Runtime/Engine/Private/Character.cpp, строка 1786 · function

```
void ACharacter::OnRep_RootMotion()
```

AST · строки 1786–1819

```
1789 Если (!IsReplicatingMovement())
1791   Завершает вызов без значения
1794 Если (GetLocalRole() == ROLE_SimulatedProxy)
1797   Вызывает UE_LOGF(LogRootMotion, Log, "ACharacter::OnRep_RootMotion")
1800   Если ( GetRepRootMotion().bIsActive )
1803     Вызывает RootMotionRepMoves.AddZeroed(1)
1804     Объявляет — FSimulatedRootMotionReplicatedMove& NewMove = RootMotionRepMoves.Last();
1805     Записывает в NewMove.RootMotion значение GetRepRootMotion()
1806     Записывает в NewMove.Time значение GetWorld()->GetTimeSeconds()
1808   Иначе
1811     Вызывает RootMotionRepMoves.Empty()
1814   Если (CharacterMovement)
1816     Записывает в CharacterMovement->bNetworkUpdateReceived значение true
```

<a id="sym-1318931"></a>

## ACharacter::SimulatedRootMotionPositionFixup

Source/Runtime/Engine/Private/Character.cpp, строка 1821 · function

```
void ACharacter::SimulatedRootMotionPositionFixup(float DeltaSeconds)
```

AST · строки 1821–1872

```
1823 Объявляет — const FAnimMontageInstance* ClientMontageInstance = GetRootMotionAnimMontageInstance();
1824 Если ( ClientMontageInstance && CharacterMovement && Mesh )
1827   Объявляет — const int32 MoveIndex = FindRootMotionRepMove(*ClientMontageInstance);
1828   Если ( MoveIndex != INDEX_NONE )
1830     Объявляет — const FVector OldLocation = GetActorLocation();
1831     Объявляет — const FQuat OldRotation = GetActorQuat();
1833     Объявляет — const FSimulatedRootMotionReplicatedMove& RootMotionRepMove = RootMotionRepMoves[MoveIndex];
1834     Если ( RestoreReplicatedMove(RootMotionRepMove) )
1836       Объявляет — const float ServerPosition = RootMotionRepMove.RootMotion.Position;
1837       Объявляет — const float ClientPosition = ClientMontageInstance->GetPosition();
1838       Объявляет — const float DeltaPosition = (ClientPosition - ServerPosition);
1839       Если ( FMath::Abs(DeltaPosition) > UE_KINDA_SMALL_NUMBER )
1842         Объявляет — const FTransform LocalRootMotionTransform = ClientMontageInstance->Montage->ExtractRootMotionFromTrackRange(ServerPosition, ClientPosition, FAnimExtractContext());
1845         Если ( CharacterMovement )
1847           Объявляет — const float MontagePlayRate = ClientMontageInstance->GetPlayRate();
1849           Если (!FMath::IsNearlyZero(MontagePlayRate))
1851             Объявляет — const float DeltaTime = DeltaPosition / MontagePlayRate;
1854             Вызывает check(DeltaTime > 0.f)
1855             Вызывает CharacterMovement->SimulateRootMotion(DeltaTime, LocalRootMotionTransform)
1858             Объявляет — const FVector NewLocation = GetActorLocation();
1859             Записывает в CharacterMovement->bNetworkSmoothingComplete значение false
1860             Обновляет CharacterMovement->bJustTeleported операцией |= с (OldLocation != NewLocation)
1861             Вызывает CharacterMovement->SmoothCorrection(OldLocation, OldRotation, NewLocation, GetActorQuat())
1868     Вызывает UE_LOGF(LogRootMotion, Log, "\tClearing old moves (%d)", MoveIndex+1)
1869     Вызывает RootMotionRepMoves.RemoveAt(0, MoveIndex+1)
```

<a id="sym-1318932"></a>

## ACharacter::FindRootMotionRepMove

Source/Runtime/Engine/Private/Character.cpp, строка 1874 · function

```
int32 ACharacter::FindRootMotionRepMove(const FAnimMontageInstance & ClientMontageInstance) const
```

AST · строки 1874–1890

```
1876 Объявляет — int32 FoundIndex = INDEX_NONE;
1879 Цикл — for(int32 MoveIndex=RootMotionRepMoves.Num()-1; MoveIndex>=0; MoveIndex--)
1881   Если ( CanUseRootMotionRepMove(RootMotionRepMoves[MoveIndex], ClientMontageInstance) )
1883     Записывает в FoundIndex значение MoveIndex
1884     Выходит из ближайшего цикла или switch — break;
1888 Вызывает UE_LOGF(LogRootMotion, Log, "\tACharacter::FindRootMotionRepMove FoundIndex: %d, NumSavedMoves: %d", FoundIndex, RootMotionRepMoves.Num())
1889 Возвращает FoundIndex
```

<a id="sym-1318933"></a>

## ACharacter::CanUseRootMotionRepMove

Source/Runtime/Engine/Private/Character.cpp, строка 1892 · function

```
bool ACharacter::CanUseRootMotionRepMove(const FSimulatedRootMotionReplicatedMove & RootMotionRepMove,const FAnimMontageInstance & ClientMontageInstance) const
```

AST · строки 1892–1927

```
1895 Если ( GetWorld()->TimeSince(RootMotionRepMove.Time) <= 0.5f )
1898   Объявляет — UAnimSequenceBase* ClientAnimation = ClientMontageInstance.Montage && ClientMontageInstance.Montage->IsDynamicMontage() ? ClientMontageInstance.Montage->GetFirstAnimReference() : ClientMontageInstance.Montage.Get();
1899   Если (RootMotionRepMove.RootMotion.Animation && RootMotionRepMove.RootMotion.Animation == ClientAnimation)
1901     Объявляет — UAnimMontage* AnimMontage = ClientMontageInstance.Montage;
1903     Объявляет — const float ServerPosition = RootMotionRepMove.RootMotion.Position;
1904     Объявляет — const float ClientPosition = ClientMontageInstance.GetPosition();
1905     Объявляет — const float DeltaPosition = (ClientPosition - ServerPosition);
1906     Объявляет — const int32 CurrentSectionIndex = AnimMontage->GetSectionIndexFromPosition(ClientPosition);
1907     Если ( CurrentSectionIndex != INDEX_NONE )
1909       Объявляет — const int32 NextSectionIndex = ClientMontageInstance.GetNextSectionID(CurrentSectionIndex);
1913       Объявляет — const bool bSameSections = (AnimMontage->GetSectionIndexFromPosition(ServerPosition) == CurrentSectionIndex);
1915       Объявляет — const bool bHasLooped = (NextSectionIndex == CurrentSectionIndex) && (FMath::Abs(DeltaPosition) > (AnimMontage->GetSectionLength(CurrentSectionIndex) / 2.f));
1917       Объявляет — const bool bServerAheadOfClient = ((DeltaPosition * ClientMontageInstance.GetPlayRate()) < 0.f);
1919       Вызывает UE_LOGF(LogRootMotion, Log, "\t\tACharacter::CanUseRootMotionRepMove ServerPosition: %.3f, ClientPosition: %.3f, DeltaPosition: %.3f, bSameSections: %d, bHasLooped: %d, bServerAheadOfClient: %d", ServerPosition, ClientPosition, DeltaPosition, bSameSections, bHasLooped, bServerAheadOfClient)
1922       Возвращает bSameSections && !bHasLooped && !bServerAheadOfClient
1926 Возвращает false
```

<a id="sym-1318934"></a>

## ACharacter::RestoreReplicatedMove

Source/Runtime/Engine/Private/Character.cpp, строка 1929 · function

```
bool ACharacter::RestoreReplicatedMove(const FSimulatedRootMotionReplicatedMove & RootMotionRepMove)
```

AST · строки 1929–1979

```
1931 Объявляет — const FName ServerBaseBoneName = RootMotionRepMove.RootMotion.MovementBaseBoneName;
1933 Объявляет — FMovementBaseInterfaceData ServerMovementBaseInterfaceData = MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner(RootMotionRepMove.RootMotion.PhysicsObjectOwner);
1936 Если ( RootMotionRepMove.RootMotion.bRelativePosition )
1938   Объявляет — bool bSuccess = false;
1939   Если ( MovementBaseUtility::UseRelativeLocation(&ServerMovementBaseInterfaceData) )
1941     Объявляет — FVector BaseLocation;
1942     Объявляет — FQuat BaseRotation;
1943     Вызывает MovementBaseUtility::GetMovementBaseTransform(&ServerMovementBaseInterfaceData, ServerBaseBoneName, BaseLocation, BaseRotation)
1944     Объявляет — const FTransform BaseTransform(BaseRotation, BaseLocation);
1946     Объявляет — const FVector ServerLocation = BaseTransform.TransformPositionNoScale(RootMotionRepMove.RootMotion.Location);
1947     Объявляет — FRotator ServerRotation;
1948     Если (RootMotionRepMove.RootMotion.bRelativeRotation)
1951       Записывает в ServerRotation значение (FRotationMatrix(RootMotionRepMove.RootMotion.Rotation) * FQuatRotationTranslationMatrix(BaseRotation, FVector::ZeroVector)).Rotator()
1953     Иначе
1956       Записывает в ServerRotation значение RootMotionRepMove.RootMotion.Rotation
1959     Вызывает SetActorLocationAndRotation(ServerLocation, ServerRotation)
1960     Записывает в bSuccess значение true
1963   Если ( !bSuccess )
1965     Возвращает false
1969 Иначе
1971   Объявляет — FVector LocalLocation = FRepMovement::RebaseOntoLocalOrigin(RootMotionRepMove.RootMotion.Location, this);
1972   Вызывает SetActorLocationAndRotation(LocalLocation, RootMotionRepMove.RootMotion.Rotation)
1975 Записывает в CharacterMovement->bJustTeleported значение true
1976 Вызывает SetBase(&ServerMovementBaseInterfaceData, ServerBaseBoneName)
1978 Возвращает true
```

<a id="sym-1318935"></a>

## ACharacter::OnUpdateSimulatedPosition

Source/Runtime/Engine/Private/Character.cpp, строка 1981 · function

```
void ACharacter::OnUpdateSimulatedPosition(const FVector & OldLocation,const FQuat & OldRotation)
```

AST · строки 1981–2002

```
1983 Вызывает SCOPE_CYCLE_COUNTER(STAT_CharacterOnNetUpdateSimulatedPosition)
1985 Записывает в bSimGravityDisabled значение false
1986 Объявляет — const bool bLocationChanged = (OldLocation != GetActorLocation());
1987 Если (bClientCheckEncroachmentOnNetUpdate)
1992   Если (CharacterMovement->Velocity.IsZero() && (bLocationChanged || CreationTime == GetWorld()->TimeSeconds))
1994     Если (GetWorld()->EncroachingBlockingGeometry(this, GetActorLocation(), GetActorRotation()))
1996       Записывает в bSimGravityDisabled значение true
2000 Обновляет CharacterMovement->bJustTeleported операцией |= с bLocationChanged
2001 Записывает в CharacterMovement->bNetworkUpdateReceived значение true
```

<a id="sym-1318936"></a>

## ACharacter::PostNetReceiveLocationAndRotation

Source/Runtime/Engine/Private/Character.cpp, строка 2004 · function

```
void ACharacter::PostNetReceiveLocationAndRotation()
```

AST · строки 2004–2026

```
2006 Если (GetLocalRole() == ROLE_SimulatedProxy)
2008   Объявляет — const FBasedMovementInfo& RepBasedMovement = GetReplicatedBasedMovement();
2009   Объявляет — FMovementBaseInterfaceData RepMovementBaseInterfaceData = MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner(RepBasedMovement.MovementBaseInterfaceData.PhysicsObjectOwner.Get());
2012   Если (!MovementBaseUtility::UseRelativeLocation(&RepMovementBaseInterfaceData))
2014     Объявляет — const FRepMovement& ConstRepMovement = GetReplicatedMovement();
2015     Объявляет — const FVector OldLocation = GetActorLocation();
2016     Объявляет — const FVector NewLocation = FRepMovement::RebaseOntoLocalOrigin(ConstRepMovement.Location, this);
2017     Объявляет — const FQuat OldRotation = GetActorQuat();
2019     Записывает в CharacterMovement->bNetworkSmoothingComplete значение false
2020     Обновляет CharacterMovement->bJustTeleported операцией |= с (OldLocation != NewLocation)
2021     Вызывает CharacterMovement->SmoothCorrection(OldLocation, OldRotation, NewLocation, ConstRepMovement.Rotation.Quaternion())
2022     Вызывает OnUpdateSimulatedPosition(OldLocation, OldRotation)
2024   Записывает в CharacterMovement->bNetworkUpdateReceived значение true
```

<a id="sym-1318937"></a>

## ACharacter::PreReplication

Source/Runtime/Engine/Private/Character.cpp, строка 2028 · function

```
void ACharacter::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

AST с фрагментами · строки 2028–2111

```
2030 Вызывает Super::PreReplication( ChangedPropertyTracker )
2032 Если (IsReplicatingMovement() && (CharacterMovement->CurrentRootMotion.HasActiveRootMotionSources() || IsPlayingNetworkedRootMotionMontage()))
2034   Объявляет — const FAnimMontageInstance* RootMotionMontageInstance = GetRootMotionAnimMontageInstance();
2036   Объявляет — FRepRootMotionMontage& RepRootMotionRef = GetRepRootMotion_Mutable();
2037   Записывает в RepRootMotionRef.bIsActive значение true
2039   Записывает в RepRootMotionRef.bRelativePosition значение BasedMovement.HasRelativeLocation()
2040   Записывает в RepRootMotionRef.bRelativeRotation значение BasedMovement.HasRelativeRotation()
2041   Записывает в RepRootMotionRef.Location значение RepRootMotionRef.bRelativePosition ? BasedMovement.Location : FRepMovement::RebaseOntoZeroOrigin(GetActorLocation(), GetWorld()->OriginLocation)
2042   Записывает в RepRootMotionRef.Rotation значение RepRootMotionRef.bRelativeRotation ? BasedMovement.Rotation : GetActorRotation()
2043   Записывает в RepRootMotionRef.PhysicsObjectOwner значение BasedMovement.MovementBaseInterfaceData.PhysicsObjectOwner.Get()
2044   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RepRootMotionRef.MovementBase = BasedMovement.MovementBase;
2046   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RepRootMotionRef.MovementBaseBoneName = BasedMovement.BoneName;
2048   Если (RootMotionMontageInstance)
2050     Записывает в RepRootMotionRef.Animation значение RootMotionMontageInstance->Montage->IsDynamicMontage() ? RootMotionMontageInstance->Montage->GetFirstAnimReference() : RootMotionMontageInstance->Montage
2051     Записывает в RepRootMotionRef.Position значение RootMotionMontageInstance->GetPosition()
2053   Иначе
2055     Записывает в RepRootMotionRef.Animation значение nullptr
2058   Записывает в RepRootMotionRef.AuthoritativeRootMotion значение CharacterMovement->CurrentRootMotion
2059   Записывает в RepRootMotionRef.Acceleration значение CharacterMovement->GetCurrentAcceleration()
2060   Записывает в RepRootMotionRef.LinearVelocity значение CharacterMovement->Velocity
2062   Вызывает DOREPLIFETIME_ACTIVE_OVERRIDE_FAST(ACharacter, RepRootMotion, true)
2064 Иначе
2066   Объявляет — const bool bWasRootMotionPreviouslyActive = GetRepRootMotion().bIsActive;
2068   Объявляет — FRepRootMotionMontage& RepRootMotionRef = GetRepRootMotion_Mutable();
2069   Вызывает RepRootMotionRef.Clear()
2073   Вызывает DOREPLIFETIME_ACTIVE_OVERRIDE_FAST(ACharacter, RepRootMotion, bWasRootMotionPreviouslyActive)
2076 Вызывает SetProxyIsJumpForceApplied(JumpForceTimeRemaining > 0.0f)
2077 Вызывает SetProxyCharacterMovementActive(CharacterMovement->IsActive())
2078 Вызывает SetReplicatedMovementMode(CharacterMovement->PackNetworkMovementMode())
2079 Вызывает SetReplicatedGravityDirection(CharacterMovement->GetGravityDirection())
2081 Если (IsReplicatingMovement())
2083   Объявляет — FBasedMovementInfo& ReplicatedBasedMovementRef = GetReplicatedBasedMovement_Mutable();
2084   Записывает в ReplicatedBasedMovementRef значение BasedMovement
2087   Если (BasedMovement.HasRelativeLocation())
2090     Записывает в ReplicatedBasedMovementRef.bServerHasVelocity значение !CharacterMovement->Velocity.IsZero()
2093     Если (!BasedMovement.HasRelativeRotation())
2095       Записывает в ReplicatedBasedMovementRef.Rotation значение GetActorRotation()
2100 Вызывает DOREPLIFETIME_ACTIVE_OVERRIDE_FAST(ACharacter, ReplicatedBasedMovement, IsReplicatingMovement())
2103 Если ((CharacterMovement->NetworkSmoothingMode == ENetworkSmoothingMode::Linear) || CharacterMovement->bNetworkAlwaysReplicateTransformUpdateTimestamp)
2105   Вызывает SetReplicatedServerLastTransformUpdateTimeStamp(CharacterMovement->GetServerLastTransformUpdateTimeStamp())
2107 Иначе
2109   Вызывает SetReplicatedServerLastTransformUpdateTimeStamp(0.f)
```

<a id="sym-1318938"></a>

## ACharacter::GetReplicatedCustomConditionState

Source/Runtime/Engine/Private/Character.cpp, строка 2113 · function

```
void ACharacter::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

AST · строки 2113–2118

```
2115 Вызывает Super::GetReplicatedCustomConditionState(OutActiveState)
2117 Вызывает DOREPCUSTOMCONDITION_ACTIVE_FAST(ACharacter, RepRootMotion, CharacterMovement->CurrentRootMotion.HasActiveRootMotionSources() || IsPlayingNetworkedRootMotionMontage())
```

<a id="sym-1318939"></a>

## ACharacter::PreReplicationForReplay

Source/Runtime/Engine/Private/Character.cpp, строка 2120 · function

```
void ACharacter::PreReplicationForReplay(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

AST · строки 2120–2136

```
2122 Вызывает Super::PreReplicationForReplay(ChangedPropertyTracker)
2124 Объявляет — const UWorld* World = GetWorld();
2125 Если (World)
2129   Если (World->IsRecordingClientReplay() && GetController() != nullptr && GetLocalRole() == ROLE_AutonomousProxy && GetNetMode() == NM_Client)
2131     Вызывает SetRemoteViewPitch(GetController()->GetControlRotation().Pitch)
2134   Вызывает SetReplayLastTransformUpdateTimeStamp(World->GetTimeSeconds())
```

<a id="sym-1318940"></a>

## ACharacter::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Character.cpp, строка 2138 · function

```
void ACharacter::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 2138–2155

```
2140 Вызывает Super::GetLifetimeReplicatedProps( OutLifetimeProps )
2142 Вызывает DISABLE_REPLICATED_PROPERTY(ACharacter, JumpMaxHoldTime)
2143 Вызывает DISABLE_REPLICATED_PROPERTY(ACharacter, JumpMaxCount)
2145 Вызывает DOREPLIFETIME_CONDITION( ACharacter, RepRootMotion, COND_SimulatedOnly )
2146 Вызывает DOREPLIFETIME_CONDITION( ACharacter, ReplicatedBasedMovement, COND_SimulatedOnly )
2147 Вызывает DOREPLIFETIME_CONDITION( ACharacter, ReplicatedServerLastTransformUpdateTimeStamp, COND_SimulatedOnlyNoReplay )
2148 Вызывает DOREPLIFETIME_CONDITION( ACharacter, ReplicatedMovementMode, COND_SimulatedOnly )
2149 Вызывает DOREPLIFETIME_CONDITION( ACharacter, bIsCrouched, COND_SimulatedOnly )
2150 Вызывает DOREPLIFETIME_CONDITION( ACharacter, bProxyIsCharacterMovementActive, COND_SimulatedOnly )
2151 Вызывает DOREPLIFETIME_CONDITION( ACharacter, bProxyIsJumpForceApplied, COND_SimulatedOnly )
2152 Вызывает DOREPLIFETIME_CONDITION( ACharacter, AnimRootMotionTranslationScale, COND_SimulatedOnly )
2153 Вызывает DOREPLIFETIME_CONDITION( ACharacter, ReplicatedGravityDirection, COND_SimulatedOnly )
2154 Вызывает DOREPLIFETIME_CONDITION( ACharacter, ReplayLastTransformUpdateTimeStamp, COND_ReplayOnly )
```

<a id="sym-1318941"></a>

## ACharacter::IsPlayingRootMotion

Source/Runtime/Engine/Private/Character.cpp, строка 2157 · function

```
bool ACharacter::IsPlayingRootMotion() const
```

AST · строки 2157–2164

```
2159 Если (Mesh)
2161   Возвращает Mesh->IsPlayingRootMotion()
2163 Возвращает false
```

<a id="sym-1318942"></a>

## ACharacter::HasAnyRootMotion

Source/Runtime/Engine/Private/Character.cpp, строка 2166 · function

```
bool ACharacter::HasAnyRootMotion() const
```

AST · строки 2166–2169

```
2168 Возвращает CharacterMovement ? CharacterMovement->HasRootMotionSources() : false
```

<a id="sym-1318943"></a>

## ACharacter::IsPlayingNetworkedRootMotionMontage

Source/Runtime/Engine/Private/Character.cpp, строка 2171 · function

```
bool ACharacter::IsPlayingNetworkedRootMotionMontage() const
```

AST · строки 2171–2178

```
2173 Если (Mesh)
2175   Возвращает Mesh->IsPlayingNetworkedRootMotionMontage()
2177 Возвращает false
```

<a id="sym-1318944"></a>

## ACharacter::SetAnimRootMotionTranslationScale

Source/Runtime/Engine/Private/Character.cpp, строка 2180 · function

```
void ACharacter::SetAnimRootMotionTranslationScale(float InAnimRootMotionTranslationScale)
```

Выполняет присваивание AnimRootMotionTranslationScale из InAnimRootMotionTranslationScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2180–2183

```
2182 Записывает в AnimRootMotionTranslationScale значение InAnimRootMotionTranslationScale
```

<a id="sym-1318945"></a>

## ACharacter::GetAnimRootMotionTranslationScale

Source/Runtime/Engine/Private/Character.cpp, строка 2185 · function

```
float ACharacter::GetAnimRootMotionTranslationScale() const
```

AST · строки 2185–2188

```
2187 Возвращает AnimRootMotionTranslationScale
```

<a id="sym-1318946"></a>

## ACharacter::PlayAnimMontage

Source/Runtime/Engine/Private/Character.cpp, строка 2190 · function

```
float ACharacter::PlayAnimMontage(class UAnimMontage * AnimMontage,float InPlayRate,FName StartSectionName)
```

AST · строки 2190–2210

```
2192 Объявляет — UAnimInstance * AnimInstance = (Mesh)? Mesh->GetAnimInstance() : nullptr;
2193 Если ( AnimMontage && AnimInstance )
2195   Объявляет — float const Duration = AnimInstance->Montage_Play(AnimMontage, InPlayRate);
2197   Если (Duration > 0.f)
2200     Если ( StartSectionName != NAME_None )
2202       Вызывает AnimInstance->Montage_JumpToSection(StartSectionName, AnimMontage)
2205     Возвращает Duration
2209 Возвращает 0.f
```

<a id="sym-1318947"></a>

## ACharacter::StopAnimMontage

Source/Runtime/Engine/Private/Character.cpp, строка 2212 · function

```
void ACharacter::StopAnimMontage(class UAnimMontage * AnimMontage)
```

AST · строки 2212–2222

```
2214 Объявляет — UAnimInstance * AnimInstance = (Mesh)? Mesh->GetAnimInstance() : nullptr;
2215 Объявляет — UAnimMontage * MontageToStop = (AnimMontage)? AnimMontage : GetCurrentMontage();
2216 Объявляет — bool bShouldStopMontage = AnimInstance && MontageToStop && !AnimInstance->Montage_GetIsStopped(MontageToStop);
2218 Если ( bShouldStopMontage )
2220   Вызывает AnimInstance->Montage_Stop(MontageToStop->BlendOut.GetBlendTime(), MontageToStop)
```

<a id="sym-1318948"></a>

## ACharacter::GetCurrentMontage

Source/Runtime/Engine/Private/Character.cpp, строка 2224 · function

```
class:UAnimMontage * ACharacter::GetCurrentMontage() const
```

AST · строки 2224–2233

```
2226 Объявляет — UAnimInstance * AnimInstance = (Mesh)? Mesh->GetAnimInstance() : nullptr;
2227 Если ( AnimInstance )
2229   Возвращает AnimInstance->GetCurrentActiveMontage()
2232 Возвращает nullptr
```

<a id="sym-1318949"></a>

## ACharacter::ClientCheatWalk_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2235 · function

```
void ACharacter::ClientCheatWalk_Implementation()
```

AST · строки 2235–2245

```
2237 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2238   Вызывает SetActorEnableCollision(true)
2239   Если (CharacterMovement)
2241     Записывает в CharacterMovement->bCheatFlying значение false
2242     Вызывает CharacterMovement->SetMovementMode(MOVE_Falling)
```

<a id="sym-1318950"></a>

## ACharacter::ClientCheatFly_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2247 · function

```
void ACharacter::ClientCheatFly_Implementation()
```

AST · строки 2247–2257

```
2249 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2250   Вызывает SetActorEnableCollision(true)
2251   Если (CharacterMovement)
2253     Записывает в CharacterMovement->bCheatFlying значение true
2254     Вызывает CharacterMovement->SetMovementMode(MOVE_Flying)
```

<a id="sym-1318951"></a>

## ACharacter::ClientCheatGhost_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2259 · function

```
void ACharacter::ClientCheatGhost_Implementation()
```

AST · строки 2259–2269

```
2261 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2262   Вызывает SetActorEnableCollision(false)
2263   Если (CharacterMovement)
2265     Записывает в CharacterMovement->bCheatFlying значение true
2266     Вызывает CharacterMovement->SetMovementMode(MOVE_Flying)
```

<a id="sym-1318952"></a>

## ACharacter::RootMotionDebugClientPrintOnScreen_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2271 · function

```
void ACharacter::RootMotionDebugClientPrintOnScreen_Implementation(const FString & InString)
```

AST · строки 2271–2276

```
2273 Ветка препроцессора — #if ROOT_MOTION_DEBUG
2274   Вызывает RootMotionSourceDebug::PrintOnScreenServerMsg(InString)
```

<a id="sym-1318953"></a>

## ACharacter::ServerMovePacked_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2280 · function

```
void ACharacter::ServerMovePacked_Implementation(const FCharacterServerMovePackedBits & PackedBits)
```

AST · строки 2280–2283

```
2282 Вызывает GetCharacterMovement()->ServerMovePacked_ServerReceive(PackedBits)
```

<a id="sym-1318954"></a>

## ACharacter::ServerMovePacked_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2285 · function

```
bool ACharacter::ServerMovePacked_Validate(const FCharacterServerMovePackedBits & PackedBits)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2285–2289

```
2288 Возвращает true
```

<a id="sym-1318955"></a>

## ACharacter::ServerMove_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2292 · function

```
void ACharacter::ServerMove_Implementation(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

AST · строки 2292–2295

```
2294 Вызывает GetCharacterMovement()->ServerMove_Implementation(TimeStamp, InAccel, ClientLoc, CompressedMoveFlags, ClientRoll, View, ClientMovementBase, ClientBaseBoneName, ClientMovementMode)
```

<a id="sym-1318956"></a>

## ACharacter::ServerMove_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2297 · function

```
bool ACharacter::ServerMove_Validate(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

AST · строки 2297–2300

```
2299 Возвращает GetCharacterMovement()->ServerMove_Validate(TimeStamp, InAccel, ClientLoc, CompressedMoveFlags, ClientRoll, View, ClientMovementBase, ClientBaseBoneName, ClientMovementMode)
```

<a id="sym-1318957"></a>

## ACharacter::ServerMoveNoBase_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2303 · function

```
void ACharacter::ServerMoveNoBase_Implementation(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,uint8 ClientMovementMode)
```

AST · строки 2303–2306

```
2305 Вызывает GetCharacterMovement()->ServerMove_Implementation(TimeStamp, InAccel, ClientLoc, CompressedMoveFlags, ClientRoll, View, /*ClientMovementBase=*/ nullptr, /*ClientBaseBoneName=*/ NAME_None, ClientMovementMode)
```

<a id="sym-1318958"></a>

## ACharacter::ServerMoveNoBase_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2308 · function

```
bool ACharacter::ServerMoveNoBase_Validate(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,uint8 ClientMovementMode)
```

AST · строки 2308–2311

```
2310 Возвращает GetCharacterMovement()->ServerMove_Validate(TimeStamp, InAccel, ClientLoc, CompressedMoveFlags, ClientRoll, View, /*ClientMovementBase=*/ nullptr, /*ClientBaseBoneName=*/ NAME_None, ClientMovementMode)
```

<a id="sym-1318959"></a>

## ACharacter::ServerMoveDual_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2314 · function

```
void ACharacter::ServerMoveDual_Implementation(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

AST · строки 2314–2317

```
2316 Вызывает GetCharacterMovement()->ServerMoveDual_Implementation(TimeStamp0, InAccel0, PendingFlags, View0, TimeStamp, InAccel, ClientLoc, NewFlags, ClientRoll, View, ClientMovementBase, ClientBaseBoneName, ClientMovementMode)
```

<a id="sym-1318960"></a>

## ACharacter::ServerMoveDual_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2319 · function

```
bool ACharacter::ServerMoveDual_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

AST · строки 2319–2322

```
2321 Возвращает GetCharacterMovement()->ServerMoveDual_Validate(TimeStamp0, InAccel0, PendingFlags, View0, TimeStamp, InAccel, ClientLoc, NewFlags, ClientRoll, View, ClientMovementBase, ClientBaseBoneName, ClientMovementMode)
```

<a id="sym-1318961"></a>

## ACharacter::ServerMoveDualNoBase_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2325 · function

```
void ACharacter::ServerMoveDualNoBase_Implementation(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,uint8 ClientMovementMode)
```

AST · строки 2325–2328

```
2327 Вызывает GetCharacterMovement()->ServerMoveDual_Implementation(TimeStamp0, InAccel0, PendingFlags, View0, TimeStamp, InAccel, ClientLoc, NewFlags, ClientRoll, View, /*ClientMovementBase=*/ nullptr, /*ClientBaseBoneName=*/ NAME_None, ClientMovementMode)
```

<a id="sym-1318962"></a>

## ACharacter::ServerMoveDualNoBase_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2330 · function

```
bool ACharacter::ServerMoveDualNoBase_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,uint8 ClientMovementMode)
```

AST · строки 2330–2333

```
2332 Возвращает GetCharacterMovement()->ServerMoveDual_Validate(TimeStamp0, InAccel0, PendingFlags, View0, TimeStamp, InAccel, ClientLoc, NewFlags, ClientRoll, View, /*ClientMovementBase=*/ nullptr, /*ClientBaseBoneName=*/ NAME_None, ClientMovementMode)
```

<a id="sym-1318963"></a>

## ACharacter::ServerMoveDualHybridRootMotion_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2336 · function

```
void ACharacter::ServerMoveDualHybridRootMotion_Implementation(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

AST · строки 2336–2339

```
2338 Вызывает GetCharacterMovement()->ServerMoveDualHybridRootMotion_Implementation(TimeStamp0, InAccel0, PendingFlags, View0, TimeStamp, InAccel, ClientLoc, NewFlags, ClientRoll, View, ClientMovementBase, ClientBaseBoneName, ClientMovementMode)
```

<a id="sym-1318964"></a>

## ACharacter::ServerMoveDualHybridRootMotion_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2341 · function

```
bool ACharacter::ServerMoveDualHybridRootMotion_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

AST · строки 2341–2344

```
2343 Возвращает GetCharacterMovement()->ServerMoveDualHybridRootMotion_Validate(TimeStamp0, InAccel0, PendingFlags, View0, TimeStamp, InAccel, ClientLoc, NewFlags, ClientRoll, View, ClientMovementBase, ClientBaseBoneName, ClientMovementMode)
```

<a id="sym-1318965"></a>

## ACharacter::ServerMoveOld_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2347 · function

```
void ACharacter::ServerMoveOld_Implementation(float OldTimeStamp,FVector_NetQuantize10 OldAccel,uint8 OldMoveFlags)
```

AST · строки 2347–2350

```
2349 Вызывает GetCharacterMovement()->ServerMoveOld_Implementation(OldTimeStamp, OldAccel, OldMoveFlags)
```

<a id="sym-1318966"></a>

## ACharacter::ServerMoveOld_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2352 · function

```
bool ACharacter::ServerMoveOld_Validate(float OldTimeStamp,FVector_NetQuantize10 OldAccel,uint8 OldMoveFlags)
```

AST · строки 2352–2355

```
2354 Возвращает GetCharacterMovement()->ServerMoveOld_Validate(OldTimeStamp, OldAccel, OldMoveFlags)
```

<a id="sym-1318967"></a>

## ACharacter::ClientMoveResponsePacked_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2358 · function

```
void ACharacter::ClientMoveResponsePacked_Implementation(const FCharacterMoveResponsePackedBits & PackedBits)
```

AST · строки 2358–2361

```
2360 Вызывает GetCharacterMovement()->MoveResponsePacked_ClientReceive(PackedBits)
```

<a id="sym-1318968"></a>

## ACharacter::ClientMoveResponsePacked_Validate

Source/Runtime/Engine/Private/Character.cpp, строка 2363 · function

```
bool ACharacter::ClientMoveResponsePacked_Validate(const FCharacterMoveResponsePackedBits & PackedBits)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2363–2367

```
2366 Возвращает true
```

<a id="sym-1318969"></a>

## ACharacter::ClientAckGoodMove_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2370 · function

```
void ACharacter::ClientAckGoodMove_Implementation(float TimeStamp)
```

AST · строки 2370–2373

```
2372 Вызывает GetCharacterMovement()->ClientAckGoodMove_Implementation(TimeStamp)
```

<a id="sym-1318970"></a>

## ACharacter::ClientAdjustPosition_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2376 · function

```
void ACharacter::ClientAdjustPosition_Implementation(float TimeStamp,FVector NewLoc,FVector NewVel,UPrimitiveComponent * NewBase,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

AST · строки 2376–2380

```
2378 Объявляет — FMovementBaseInterfaceData NewMovementBaseData(NewBase);
2379 Вызывает GetCharacterMovement()->ClientAdjustPosition_Implementation(TimeStamp, NewLoc, NewVel, &NewMovementBaseData, NewBaseBoneName, bHasBase, bBaseRelativePosition, ServerMovementMode)
```

<a id="sym-1318971"></a>

## ACharacter::ClientVeryShortAdjustPosition_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2383 · function

```
void ACharacter::ClientVeryShortAdjustPosition_Implementation(float TimeStamp,FVector NewLoc,UPrimitiveComponent * NewBase,FName NewBaseBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

AST · строки 2383–2387

```
2385 Объявляет — FMovementBaseInterfaceData NewMovementBaseData(NewBase);
2386 Вызывает GetCharacterMovement()->ClientVeryShortAdjustPosition_Implementation(TimeStamp, NewLoc, &NewMovementBaseData, NewBaseBoneName, bHasBase, bBaseRelativePosition, ServerMovementMode)
```

<a id="sym-1318972"></a>

## ACharacter::ClientAdjustRootMotionPosition_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2390 · function

```
void ACharacter::ClientAdjustRootMotionPosition_Implementation(float TimeStamp,float ServerMontageTrackPosition,FVector ServerLoc,FVector_NetQuantizeNormal ServerRotation,float ServerVelZ,UPrimitiveComponent * ServerBase,FName ServerBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

AST · строки 2390–2394

```
2392 Объявляет — FMovementBaseInterfaceData ServerMovementBaseData(ServerBase);
2393 Вызывает GetCharacterMovement()->ClientAdjustRootMotionPosition_Implementation(TimeStamp, ServerMontageTrackPosition, ServerLoc, ServerRotation, ServerVelZ, &ServerMovementBaseData, ServerBoneName, bHasBase, bBaseRelativePosition, ServerMovementMode)
```

<a id="sym-1318973"></a>

## ACharacter::ClientAdjustRootMotionSourcePosition_Implementation

Source/Runtime/Engine/Private/Character.cpp, строка 2397 · function

```
void ACharacter::ClientAdjustRootMotionSourcePosition_Implementation(float TimeStamp,FRootMotionSourceGroup ServerRootMotion,bool bHasAnimRootMotion,float ServerMontageTrackPosition,FVector ServerLoc,FVector_NetQuantizeNormal ServerRotation,float ServerVelZ,UPrimitiveComponent * ServerBase,FName ServerBoneName,bool bHasBase,bool bBaseRelativePosition,uint8 ServerMovementMode)
```

AST · строки 2397–2401

```
2399 Объявляет — FMovementBaseInterfaceData ServerMovementBaseData(ServerBase);
2400 Вызывает GetCharacterMovement()->ClientAdjustRootMotionSourcePosition_Implementation(TimeStamp, ServerRootMotion, bHasAnimRootMotion, ServerMontageTrackPosition, ServerLoc, ServerRotation, ServerVelZ, &ServerMovementBaseData, ServerBoneName, bHasBase, bBaseRelativePosition, ServerMovementMode)
```

<a id="sym-1318974"></a>

## ACharacter::FillAsyncInput

Source/Runtime/Engine/Private/Character.cpp, строка 2403 · function

```
void ACharacter::FillAsyncInput(FCharacterAsyncInput & Input) const
```

AST · строки 2403–2415

```
2405 Записывает в Input.JumpMaxHoldTime значение GetJumpMaxHoldTime()
2406 Записывает в Input.JumpMaxCount значение JumpMaxCount
2407 Записывает в Input.LocalRole значение ENetRole::ROLE_Authority
2408 Записывает в Input.RemoteRole значение GetRemoteRole()
2409 Записывает в Input.bIsLocallyControlled значение true
2410 Записывает в Input.bIsPlayingNetworkedRootMontage значение IsPlayingNetworkedRootMotionMontage()
2411 Записывает в Input.bUseControllerRotationPitch значение bUseControllerRotationPitch
2412 Записывает в Input.bUseControllerRotationYaw значение bUseControllerRotationYaw
2413 Записывает в Input.bUseControllerRotationRoll значение bUseControllerRotationRoll
2414 Записывает в Input.ControllerDesiredRotation значение GetController()->GetDesiredRotation()
```

<a id="sym-1318975"></a>

## ACharacter::InitializeAsyncOutput

Source/Runtime/Engine/Private/Character.cpp, строка 2417 · function

```
void ACharacter::InitializeAsyncOutput(FCharacterAsyncOutput & Output) const
```

AST · строки 2417–2427

```
2419 Записывает в Output.Rotation значение GetActorRotation()
2420 Записывает в Output.JumpCurrentCountPreJump значение JumpCurrentCountPreJump
2421 Записывает в Output.JumpCurrentCount значение JumpCurrentCount
2422 Записывает в Output.JumpForceTimeRemaining значение JumpForceTimeRemaining
2423 Записывает в Output.bWasJumping значение bWasJumping
2424 Записывает в Output.bPressedJump значение bPressedJump
2425 Записывает в Output.JumpKeyHoldTime значение JumpKeyHoldTime
2426 Записывает в Output.bClearJumpInput значение false
```

<a id="sym-1318976"></a>

## ACharacter::ApplyAsyncOutput

Source/Runtime/Engine/Private/Character.cpp, строка 2429 · function

```
void ACharacter::ApplyAsyncOutput(const FCharacterAsyncOutput & Output)
```

AST · строки 2429–2441

```
2431 Записывает в JumpCurrentCountPreJump значение Output.JumpCurrentCountPreJump
2432 Записывает в JumpCurrentCount значение Output.JumpCurrentCount
2433 Записывает в JumpForceTimeRemaining значение Output.JumpForceTimeRemaining
2434 Записывает в bWasJumping значение Output.bWasJumping
2435 Записывает в JumpKeyHoldTime значение Output.JumpKeyHoldTime
2437 Если (Output.bClearJumpInput)
2439   Записывает в bPressedJump значение false
```

<a id="sym-1318977"></a>

## ACharacter::UpdateMeshAllowAutonomousTickPose

Source/Runtime/Engine/Private/Character.cpp, строка 2443 · function

```
void ACharacter::UpdateMeshAllowAutonomousTickPose()
```

AST · строки 2443–2453

```
2445 Если (Mesh)
2448   Объявляет — const bool bCharacterMovementWillTickPose = IsReplicatingMovement() && (CharacterMovement && CharacterMovement->IsActive());
2449   Объявляет — const bool bRemotelyControlled = (GetRemoteRole() == ROLE_AutonomousProxy && GetNetConnection() != nullptr);
2451   Записывает в Mesh->bOnlyAllowAutonomousTickPose значение bCharacterMovementWillTickPose && bRemotelyControlled
```

<a id="sym-1318978"></a>

## FRepRootMotionMontage::GetAnimMontage

Source/Runtime/Engine/Private/Character.cpp, строка 2455 · function

```
UAnimMontage * FRepRootMotionMontage::GetAnimMontage() const
```

AST · строки 2455–2458

```
2457 Возвращает Cast<UAnimMontage>(Animation)
```

<a id="sym-1318979"></a>

## FCharacterMovementComponentAsyncInput::Simulate

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 13 · function

```
void FCharacterMovementComponentAsyncInput::Simulate(const float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 13–79

```
18 Записывает в Output.DeltaTime значение DeltaSeconds
20 Если (CharacterInput->LocalRole > ROLE_SimulatedProxy)
25   Объявляет — const bool bIsClient = (CharacterInput->LocalRole == ROLE_AutonomousProxy && bIsNetModeClient);
35   Если (CharacterInput->bIsLocallyControlled)
37     Вызывает ControlledCharacterMove(DeltaSeconds, Output)
54 Иначе
54   Если (CharacterInput->LocalRole == ROLE_SimulatedProxy)
62     Вызывает ensure(false)
```

<a id="sym-1318980"></a>

## FCharacterMovementComponentAsyncInput::ControlledCharacterMove

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 81 · function

```
void FCharacterMovementComponentAsyncInput::ControlledCharacterMove(const float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 81–104

```
88 Вызывает CharacterInput->CheckJumpInput(DeltaSeconds, *this, Output)
91 Записывает в Output.Acceleration значение ScaleInputAcceleration(ConstrainInputAcceleration(InputVector, Output), Output)
92 Записывает в Output.AnalogInputModifier значение ComputeAnalogInputModifier(Output.Acceleration)
98 Вызывает PerformMovement(DeltaSeconds, Output)
```

<a id="sym-1318981"></a>

## FCharacterMovementComponentAsyncInput::PerformMovement

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 106 · function

```
void FCharacterMovementComponentAsyncInput::PerformMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 106–464

```
108 Объявляет — EMovementMode& MovementMode = Output.MovementMode;
109 Объявляет — FVector& LastUpdateLocation = Output.LastUpdateLocation;
110 Объявляет — const FVector UpdatedComponentLocation = UpdatedComponentInput->GetPosition();
111 Объявляет — bool& bForceNextFloorCheck = Output.bForceNextFloorCheck;
112 Объявляет — const FVector& Velocity = Output.Velocity;
113 Объявляет — const FVector& LastUpdateVelocity = Output.LastUpdateVelocity;
138 Обновляет bForceNextFloorCheck операцией |= с (IsMovingOnGround(Output) && UpdatedComponentLocation != LastUpdateLocation)
141 Если (RootMotion.bHasAdditiveRootMotion)
143   Объявляет — FVector Adjustment = (Velocity - LastUpdateVelocity);
144   Обновляет Output.LastPreAdditiveVelocity операцией += с Adjustment
165 Вызывает MaybeUpdateBasedMovement(DeltaSeconds, Output)
174 Объявляет — const bool bHasRootMotionSources = Output.bWasSimulatingRootMotion;
198 Записывает в Output.OldVelocity значение Velocity
199 Записывает в Output.OldLocation значение UpdatedComponentLocation
202 Вызывает ApplyAccumulatedForces(DeltaSeconds, Output)
218 Вызывает ClearAccumulatedForces(Output)
235 Если (RootMotion.bHasAdditiveRootMotion)
237   Объявляет — const FVector Adjustment = (Velocity - Output.OldVelocity);
238   Обновляет Output.LastPreAdditiveVelocity операцией += с Adjustment
290 Если (RootMotion.bHasOverrideRootMotion || RootMotion.bHasAnimRootMotion)
293   Если (RootMotion.bHasAnimRootMotion)
296     Если (RootMotion.TimeAccumulated > 0.f)
298       Записывает в Output.AnimRootMotionVelocity значение CalcAnimRootMotionVelocity(RootMotion.AnimTransform.GetTranslation(), RootMotion.TimeAccumulated, Velocity)
299       Записывает в Output.Velocity значение ConstrainAnimRootMotionVelocity(Output.AnimRootMotionVelocity, Output.Velocity, Output)
309   Иначе
312     Если (DeltaSeconds > 0.f)
314       Записывает в Output.Velocity значение RootMotion.OverrideVelocity
333 Вызывает CharacterInput->ClearJumpInput(DeltaSeconds, *this, Output)
334 Записывает в Output.NumJumpApexAttempts значение 0
337 Вызывает StartNewPhysics(DeltaSeconds, 0, Output)
339 Если (!bHasValidData)
341   Завершает вызов без значения
345 Вызывает UpdateCharacterStateAfterMovement(DeltaSeconds, Output)
347 Если ((bAllowPhysicsRotationDuringAnimRootMotion || !RootMotion.bHasAnimRootMotion))
349   Вызывает PhysicsRotation(DeltaSeconds, Output)
353 Если (RootMotion.bHasAnimRootMotion)
355   Объявляет — const FQuat OldActorRotationQuat = UpdatedComponentInput->GetRotation();
356   Объявляет — const FQuat RootMotionRotationQuat = RootMotion.AnimTransform.GetRotation();
357   Если (!RootMotionRotationQuat.IsIdentity())
359     Объявляет — const FQuat NewActorRotationQuat = RootMotionRotationQuat * OldActorRotationQuat;
360     Вызывает MoveUpdatedComponent(FVector::ZeroVector, NewActorRotationQuat, true, Output)
390 Иначе
390   Если (RootMotion.bHasOverrideRootMotion)
392     Если (UpdatedComponentInput && !RootMotion.OverrideRotation.IsIdentity())
394       Объявляет — const FQuat OldActorRotationQuat = UpdatedComponentInput->GetRotation();
395       Объявляет — const FQuat NewActorRotationQuat = RootMotion.OverrideRotation * OldActorRotationQuat;
396       Вызывает MoveUpdatedComponent(FVector::ZeroVector, NewActorRotationQuat, true, Output)
401 Записывает в Output.LastUpdateRequestedVelocity значение Output.bHasRequestedVelocity ? Output.RequestedVelocity : FVector::ZeroVector
402 Записывает в Output.bHasRequestedVelocity значение false
436 Объявляет — const FVector NewLocation = UpdatedComponentInput->GetPosition();
437 Объявляет — const FQuat NewRotation = UpdatedComponentInput->GetRotation();
461 Записывает в Output.LastUpdateLocation значение NewLocation
462 Записывает в Output.LastUpdateRotation значение NewRotation
463 Записывает в Output.LastUpdateVelocity значение Velocity
```

<a id="sym-1318982"></a>

## FCharacterMovementComponentAsyncInput::MaybeUpdateBasedMovement

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 466 · function

```
void FCharacterMovementComponentAsyncInput::MaybeUpdateBasedMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 466–519

```
468 Объявляет — bool& bDeferUpdateBasedMovement = Output.bDeferUpdateBasedMovement;
470 Вызывает MovementBaseAsyncData.Validate(Output)
471 Объявляет — const bool& bMovementBaseUsesRelativeLocation = MovementBaseAsyncData.bMovementBaseUsesRelativeLocationCached;
472 Объявляет — const bool& bMovementBaseIsSimulated = MovementBaseAsyncData.bMovementBaseIsSimulatedCached;
474 Записывает в bDeferUpdateBasedMovement значение false
478 Если (bMovementBaseUsesRelativeLocation)
481   Если (bMovementBaseIsSimulated == false)
483     Записывает в bDeferUpdateBasedMovement значение false
485     Вызывает UpdateBasedMovement(DeltaSeconds, Output)
487     Записывает в Output.bShouldDisablePostPhysicsTick значение true
488     Записывает в Output.bShouldAddMovementBaseTickDependency значение true
496   Иначе
499     Записывает в bDeferUpdateBasedMovement значение true
500     Записывает в Output.bShouldEnablePostPhysicsTick значение true
501     Записывает в Output.bShouldRemoveMovementBaseTickDependency значение true
510 Иначе
512   Записывает в Output.bShouldEnablePostPhysicsTick значение true
```

<a id="sym-1318983"></a>

## FCharacterMovementComponentAsyncInput::UpdateBasedMovement

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 521 · function

```
void FCharacterMovementComponentAsyncInput::UpdateBasedMovement(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 521–668

```
528 Вызывает MovementBaseAsyncData.Validate(Output)
529 Объявляет — const bool& bMovementBaseUsesRelativeLocation = MovementBaseAsyncData.bMovementBaseUsesRelativeLocationCached;
530 Объявляет — const bool& bIsMovementBaseValid = MovementBaseAsyncData.bMovementBaseIsValidCached;
531 Объявляет — const bool& bIsMovementBaseOwnerValid = MovementBaseAsyncData.bMovementBaseOwnerIsValidCached;
532 Объявляет — EMoveComponentFlags& MoveComponentFlags = Output.MoveComponentFlags;
533 Объявляет — const FQuat& OldBaseQuat = MovementBaseAsyncData.OldBaseQuat;
534 Объявляет — const FVector& OldBaseLocation = MovementBaseAsyncData.OldBaseLocation;
537 Если (bMovementBaseUsesRelativeLocation == false)
539   Завершает вызов без значения
542 Если (!bIsMovementBaseValid || !bIsMovementBaseOwnerValid)
544   Записывает в Output.NewMovementBase значение nullptr
545   Записывает в Output.NewMovementBaseOwner значение nullptr
546   Завершает вызов без значения
550 Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, MoveComponentFlags | MOVECOMP_IgnoreBases);
552 Записывает в Output.DeltaQuat значение FQuat::Identity
553 Записывает в Output.DeltaPosition значение FVector::ZeroVector
555 Если (!MovementBaseAsyncData.bIsBaseTransformValid)
557   Завершает вызов без значения
559 Объявляет — FQuat NewBaseQuat = MovementBaseAsyncData.BaseQuat;
560 Объявляет — FVector NewBaseLocation = MovementBaseAsyncData.BaseLocation;
564 Объявляет — const bool bRotationChanged = !OldBaseQuat.Equals(NewBaseQuat, 1e-8f);
565 Если (bRotationChanged)
567   Записывает в Output.DeltaQuat значение NewBaseQuat * OldBaseQuat.Inverse()
571 Если (bRotationChanged || (OldBaseLocation != NewBaseLocation))
574   Объявляет — const FQuatRotationTranslationMatrix OldLocalToWorld(OldBaseQuat, OldBaseLocation);
575   Объявляет — const FQuatRotationTranslationMatrix NewLocalToWorld(NewBaseQuat, NewBaseLocation);
577   Объявляет — FQuat FinalQuat = UpdatedComponentInput->GetRotation();
579   Если (bRotationChanged && !bIgnoreBaseRotation)
582     Объявляет — const FQuat PawnOldQuat = UpdatedComponentInput->GetRotation();
583     Объявляет — const FQuat TargetQuat = Output.DeltaQuat * FinalQuat;
584     Объявляет — FRotator TargetRotator(TargetQuat);
588     Вызывает CharacterInput->FaceRotation(TargetRotator, 0.0f, *this, Output)
589     Записывает в FinalQuat значение Output.CharacterOutput->Rotation.Quaternion()
592     Если (PawnOldQuat.Equals(FinalQuat, 1e-6f))
596       Если (bOrientRotationToMovement || (bUseControllerDesiredRotation /*&& CharacterOwner->Controller*/))
598         Записывает в TargetRotator.Pitch значение 0.f
599         Записывает в TargetRotator.Roll значение 0.f
601         Вызывает MoveUpdatedComponent(FVector::ZeroVector, FQuat(TargetRotator), /*bSweep=*/false, Output)
603         Записывает в FinalQuat значение UpdatedComponentInput->GetRotation()
619   Объявляет — float HalfHeight = Output.ScaledCapsuleHalfHeight;
620   Объявляет — float Radius = Output.ScaledCapsuleRadius;
622   Объявляет — FVector const BaseOffset(0.0f, 0.0f, HalfHeight);
623   Объявляет — FVector const LocalBasePos = OldLocalToWorld.InverseTransformPosition(UpdatedComponentInput->GetPosition() - BaseOffset);
624   Объявляет — FVector const NewWorldPos = ConstrainLocationToPlane(NewLocalToWorld.TransformPosition(LocalBasePos) + BaseOffset);
625   Записывает в Output.DeltaPosition значение ConstrainDirectionToPlane(NewWorldPos - UpdatedComponentInput->GetPosition())
628   Ветка препроцессора — #if (0)//bFastAttachedMove) // TODO bFastAttachedMove
633     Вызывает UpdatedComponentInput->SetPosition(NewWorldPos)
634     Вызывает UpdatedComponentInput->SetRotation(FinalQuat)
636     Ветка препроцессора — #else
639       Объявляет — FVector BaseMoveDelta = NewBaseLocation - OldBaseLocation;
640       Если (!bRotationChanged && (BaseMoveDelta.X == 0.f) && (BaseMoveDelta.Y == 0.f))
642         Записывает в Output.DeltaPosition.X значение 0.f
643         Записывает в Output.DeltaPosition.Y значение 0.f
646       Объявляет — FHitResult MoveOnBaseHit(1.f);
647       Объявляет — const FVector OldLocation = UpdatedComponentInput->GetPosition();
648       Вызывает MoveUpdatedComponent(Output.DeltaPosition, FinalQuat, true, Output, &MoveOnBaseHit)
649       Если ((UpdatedComponentInput->GetPosition() - (OldLocation + Output.DeltaPosition)).IsNearlyZero() == false)
657   Вызывает MovementBaseAsyncData.Validate(Output)
658   Если (MovementBaseAsyncData.bMovementBaseIsSimulatedCached /*MovementBase->IsSimulatingPhysics() && CharacterOwner->GetMesh()*/)
663     Вызывает ensure(Output.bShouldApplyDeltaToMeshPhysicsTransforms == false)
665     Записывает в Output.bShouldApplyDeltaToMeshPhysicsTransforms значение true
```

<a id="sym-1318984"></a>

## FCharacterMovementComponentAsyncInput::StartNewPhysics

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 670 · function

```
void FCharacterMovementComponentAsyncInput::StartNewPhysics(float deltaTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 670–724

```
672 Если ((deltaTime < UCharacterMovementComponent::MIN_TICK_TIME) || (Iterations >= MaxSimulationIterations) || !bHasValidData)
674   Завершает вызов без значения
677 Если (UpdatedComponentInput->bIsSimulatingPhysics)
680   Завершает вызов без значения
683 Объявляет — const bool bSavedMovementInProgress = Output.bMovementInProgress;
684 Записывает в Output.bMovementInProgress значение true
687 Выбор ветви — switch (Output.MovementMode)
689   Ветка MOVE_None
690     Выходит из ближайшего цикла или switch — break;
691   Ветка MOVE_Walking
692     Вызывает PhysWalking(deltaTime, Iterations, Output)
693     Выходит из ближайшего цикла или switch — break;
698   Ветка MOVE_Falling
699     Вызывает PhysFalling(deltaTime, Iterations, Output)
700     Выходит из ближайшего цикла или switch — break;
712   Ветка default
714     Вызывает SetMovementMode(MOVE_None, Output)
715     Выходит из ближайшего цикла или switch — break;
718 Записывает в Output.bMovementInProgress значение bSavedMovementInProgress
719 Если (bDeferUpdateMoveComponent)
721   Вызывает ensure(false)
```

<a id="sym-1318985"></a>

## FCharacterMovementComponentAsyncInput::PhysWalking

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 726 · function

```
void FCharacterMovementComponentAsyncInput::PhysWalking(float deltaTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 726–972

```
730 Объявляет — const FCharacterMovementComponentAsyncInput& Input = *this;
732 Если (deltaTime < UCharacterMovementComponent::MIN_TICK_TIME)
734   Завершает вызов без значения
737 Объявляет — FVector& Velocity = Output.Velocity;
738 Объявляет — FVector& Acceleration = Output.Acceleration;
741 Ветка препроцессора — #if (0)//!CharacterOwner || (!CharacterOwner->Controller && !bRunPhysicsWithNoController && !Output.RootMotionParams.bHasRootMotion && !Output.CurrentRootMotion.HasOverrideVelocity() && (LocalRole != ROLE_SimulatedProxy)))
743   Записывает в Acceleration значение FVector::ZeroVector
744   Записывает в Velocity значение FVector::ZeroVector
745   Завершает вызов без значения
749 Если (!UpdatedComponentInput->bIsQueryCollisionEnabled)
751   Вызывает SetMovementMode(MOVE_Walking, Output)
752   Завершает вызов без значения
758 Записывает в Output.bJustTeleported значение false
759 Объявляет — bool bCheckedFall = false;
760 Объявляет — bool bTriedLedgeMove = false;
761 Объявляет — float remainingTime = deltaTime;
764 Цикл с условием — while ((remainingTime >= UCharacterMovementComponent::MIN_TICK_TIME) && (Iterations < MaxSimulationIterations) /*&& CharacterOwner*/ && (/*CharacterOwner->Controller ||*/ bRunPhysicsWithNoController || RootMotion.bHasAnimRootMotion || RootMotion.bHasOverrideRootMotion || (true/*LocalRole == ROLE_SimulatedProxy TODO NetRole*/)))
767   Операция — Iterations++
768   Записывает в Output.bJustTeleported значение false
769   Объявляет — const float timeTick = GetSimulationTimeStep(remainingTime, Iterations);
770   Обновляет remainingTime операцией -= с timeTick
773   Вызывает MovementBaseAsyncData.Validate(Output)
774   Объявляет — UPrimitiveComponent* const OldBase = MovementBaseAsyncData.CachedMovementBase;
775   Объявляет — const FVector PreviousBaseLocation = MovementBaseAsyncData.BaseLocation;
776   Объявляет — const FVector OldLocation = UpdatedComponentInput->GetPosition();
777   Объявляет — const FFindFloorResult OldFloor = Output.CurrentFloor;
779   Вызывает RestorePreAdditiveRootMotionVelocity(Output)
782   Вызывает MaintainHorizontalGroundVelocity(Output)
783   Объявляет — const FVector OldVelocity = Velocity;
784   Записывает в Acceleration.Z значение 0.f
787   Если (!RootMotion.bHasAnimRootMotion && !RootMotion.bHasOverrideRootMotion)
789     Вызывает CalcVelocity(timeTick, GroundFriction, false, GetMaxBrakingDeceleration(Output), Output)
793   Вызывает ApplyRootMotionToVelocity(timeTick, Output)
796   Если (IsFalling(Output))
800     Вызывает StartNewPhysics(remainingTime + timeTick, Iterations - 1, Output)
801     Завершает вызов без значения
805   Объявляет — const FVector MoveVelocity = Velocity;
806   Объявляет — const FVector Delta = timeTick * MoveVelocity;
807   Объявляет — const bool bZeroDelta = Delta.IsNearlyZero();
808   Объявляет — FStepDownResult StepDownResult;
816   Если (bZeroDelta)
818     Записывает в remainingTime значение 0.f
820   Иначе
823     Вызывает MoveAlongFloor(MoveVelocity, timeTick, &StepDownResult, Output)
825     Если (IsFalling(Output))
828       Объявляет — const float DesiredDist = Delta.Size();
829       Если (DesiredDist > UE_KINDA_SMALL_NUMBER)
831         Объявляет — const float ActualDist = (UpdatedComponentInput->GetPosition() - OldLocation).Size2D();
832         Обновляет remainingTime операцией += с timeTick * (1.f - FMath::Min(1.f, ActualDist / DesiredDist))
834       Вызывает StartNewPhysics(remainingTime, Iterations, Output)
835       Завершает вызов без значения
847   Если (StepDownResult.bComputedFloor)
849     Записывает в Output.CurrentFloor значение StepDownResult.FloorResult
851   Иначе
853     Вызывает FindFloor(UpdatedComponentInput->GetPosition(), Output.CurrentFloor, bZeroDelta, Output)
857   Объявляет — const bool bCheckLedges = !CanWalkOffLedges(Output);
858   Если (bCheckLedges && !Output.CurrentFloor.IsWalkableFloor())
861     Объявляет — const FVector GravDir = FVector(0.f, 0.f, -1.f);
862     Объявляет — const FVector NewDelta = bTriedLedgeMove ? FVector::ZeroVector : GetLedgeMove(OldLocation, Delta, GravDir, Output);
863     Если (!NewDelta.IsZero())
866       Вызывает RevertMove(OldLocation, OldBase, PreviousBaseLocation, OldFloor, false, Output)
869       Записывает в bTriedLedgeMove значение true
872       Записывает в Velocity значение NewDelta / timeTick
873       Обновляет remainingTime операцией += с timeTick
874       Переходит к следующей итерации — continue;
876     Иначе
878       Вызывает ensure(false)
891       Выходит из ближайшего цикла или switch — break;
894   Иначе
897     Если (Output.CurrentFloor.IsWalkableFloor())
899       Если (ShouldCatchAir(OldFloor, Output.CurrentFloor))
901         Вызывает HandleWalkingOffLedge(OldFloor.HitResult.ImpactNormal, OldFloor.HitResult.Normal, OldLocation, timeTick)
902         Если (IsMovingOnGround(Output))
905           Вызывает StartFalling(Iterations, remainingTime, timeTick, Delta, OldLocation, Output)
907         Завершает вызов без значения
910       Вызывает AdjustFloorHeight(Output)
913       Записывает в Output.NewMovementBase значение Output.CurrentFloor.HitResult.Component.Get()
914       Записывает в Output.NewMovementBaseOwner значение Output.CurrentFloor.HitResult.GetActor()
916     Иначе
916       Если (Output.CurrentFloor.HitResult.bStartPenetrating && remainingTime <= 0.f)
920         Объявляет — FHitResult Hit(Output.CurrentFloor.HitResult);
921         Записывает в Hit.TraceEnd значение Hit.TraceStart + FVector(0.f, 0.f, UCharacterMovementComponent::MAX_FLOOR_DIST)
922         Объявляет — const FVector RequestedAdjustment = GetPenetrationAdjustment(Hit);
923         Вызывает ResolvePenetration(RequestedAdjustment, Hit, UpdatedComponentInput->GetRotation(), Output)
924         Записывает в Output.bForceNextFloorCheck значение true
936     Если (!Output.CurrentFloor.IsWalkableFloor() && !Output.CurrentFloor.HitResult.bStartPenetrating)
939       Объявляет — const bool bMustJump = Output.bJustTeleported || bZeroDelta;
940       Если ((bMustJump || !bCheckedFall) && CheckFall(OldFloor, Output.CurrentFloor.HitResult, Delta, OldLocation, remainingTime, timeTick, Iterations, bMustJump, Output))
942         Завершает вызов без значения
944       Записывает в bCheckedFall значение true
949   Если (IsMovingOnGround(Output))
952     Если (!Output.bJustTeleported && !RootMotion.bHasAnimRootMotion && !RootMotion.bHasOverrideRootMotion && timeTick >= UCharacterMovementComponent::MIN_TICK_TIME)
955       Записывает в Velocity значение (UpdatedComponentInput->GetPosition() - OldLocation) / timeTick
956       Вызывает MaintainHorizontalGroundVelocity(Output)
961   Если (UpdatedComponentInput->GetPosition() == OldLocation)
963     Записывает в remainingTime значение 0.f
964     Выходит из ближайшего цикла или switch — break;
968 Если (IsMovingOnGround(Output))
970   Вызывает MaintainHorizontalGroundVelocity(Output)
```

<a id="sym-1318986"></a>

## FCharacterMovementComponentAsyncInput::PhysFalling

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 974 · function

```
void FCharacterMovementComponentAsyncInput::PhysFalling(float deltaTime,int32 Iterations,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 974–1284

```
978 Объявляет — const float MIN_TICK_TIME = UCharacterMovementComponent::MIN_TICK_TIME;
980 Если (deltaTime < MIN_TICK_TIME)
982   Завершает вызов без значения
985 Объявляет — FVector& Velocity = Output.Velocity;
987 Объявляет — FVector FallAcceleration = GetFallingLateralAcceleration(deltaTime, Output);
988 Записывает в FallAcceleration.Z значение 0.f
989 Объявляет — const bool bHasLimitedAirControl = ShouldLimitAirControl(deltaTime, FallAcceleration, Output);
991 Объявляет — float remainingTime = deltaTime;
992 Цикл с условием — while ((remainingTime >= MIN_TICK_TIME) && (Iterations < MaxSimulationIterations))
994   Операция — Iterations++
995   Объявляет — float timeTick = GetSimulationTimeStep(remainingTime, Iterations);
996   Обновляет remainingTime операцией -= с timeTick
998   Объявляет — const FVector OldLocation = UpdatedComponentInput->GetPosition();
999   Объявляет — const FQuat PawnRotation = UpdatedComponentInput->GetRotation();
1000   Записывает в Output.bJustTeleported значение false
1002   Вызывает RestorePreAdditiveRootMotionVelocity(Output)
1004   Объявляет — const FVector OldVelocity = Velocity;
1007   Объявляет — const float MaxDecel = GetMaxBrakingDeceleration(Output);
1008   Если (!RootMotion.bHasAnimRootMotion && !RootMotion.bHasOverrideRootMotion)
1013     Объявляет — TGuardValue<FVector> RestoreAcceleration(Output.Acceleration, FallAcceleration);
1014     Записывает в Velocity.Z значение 0.f
1015     Вызывает CalcVelocity(timeTick, FallingLateralFriction, false, MaxDecel, Output)
1016     Записывает в Velocity.Z значение OldVelocity.Z
1021   Объявляет — const FVector Gravity(0.f, 0.f, GravityZ);
1022   Объявляет — float GravityTime = timeTick;
1025   Объявляет — bool bEndingJumpForce = false;
1026   Если (Output.CharacterOutput->JumpForceTimeRemaining > 0.0f)
1029     Объявляет — const float JumpForceTime = FMath::Min(Output.CharacterOutput->JumpForceTimeRemaining, timeTick);
1030     Записывает в GravityTime значение bApplyGravityWhileJumping ? timeTick : FMath::Max(0.0f, timeTick - JumpForceTime)
1033     Обновляет Output.CharacterOutput->JumpForceTimeRemaining операцией -= с JumpForceTime
1034     Если (Output.CharacterOutput->JumpForceTimeRemaining <= 0.0f)
1036       Вызывает CharacterInput->ResetJumpState(*this, Output)
1037       Записывает в bEndingJumpForce значение true
1042   Записывает в Velocity значение NewFallVelocity(Velocity, Gravity, GravityTime, Output)
1045   Если (CharacterMovementCVars::ForceJumpPeakSubstep && OldVelocity.Z > 0.f && Velocity.Z <= 0.f && Output.NumJumpApexAttempts < MaxJumpApexAttemptsPerSimulation)
1047     Объявляет — const FVector DerivedAccel = (Velocity - OldVelocity) / timeTick;
1048     Если (!FMath::IsNearlyZero(DerivedAccel.Z))
1050       Объявляет — const float TimeToApex = -OldVelocity.Z / DerivedAccel.Z;
1053       Объявляет — const float ApexTimeMinimum = 0.0001f;
1054       Если (TimeToApex >= ApexTimeMinimum && TimeToApex < timeTick)
1056         Объявляет — const FVector ApexVelocity = OldVelocity + DerivedAccel * TimeToApex;
1057         Записывает в Velocity значение ApexVelocity
1058         Записывает в Velocity.Z значение 0.f
1061         Обновляет remainingTime операцией += с (timeTick - TimeToApex)
1062         Записывает в timeTick значение TimeToApex
1063         Операция — Iterations--
1064         Операция — Output.NumJumpApexAttempts++
1082   Объявляет — FVector Adjusted = 0.5f * (OldVelocity + Velocity) * timeTick;
1085   Если (bEndingJumpForce && !bApplyGravityWhileJumping)
1089     Объявляет — const float NonGravityTime = FMath::Max(0.f, timeTick - GravityTime);
1090     Записывает в Adjusted значение (OldVelocity * NonGravityTime) + (0.5f * (OldVelocity + Velocity) * GravityTime)
1094   Объявляет — FHitResult Hit(1.f);
1095   Вызывает SafeMoveUpdatedComponent(Adjusted, PawnRotation, true, Hit, Output)
1097   Если (!bHasValidData)
1099     Завершает вызов без значения
1102   Объявляет — float LastMoveTimeSlice = timeTick;
1103   Объявляет — float subTimeTickRemaining = timeTick * (1.f - Hit.Time);
1106   Если (false)
1112   Иначе
1112     Если (Hit.bBlockingHit)
1114       Если (IsValidLandingSpot(UpdatedComponentInput->GetPosition(), Hit, Output))
1116         Обновляет remainingTime операцией += с subTimeTickRemaining
1117         Вызывает ProcessLanded(Hit, remainingTime, Iterations, Output)
1118         Завершает вызов без значения
1120       Иначе
1124         Записывает в Adjusted значение Velocity * timeTick
1127         Если (!Hit.bStartPenetrating && ShouldCheckForValidLandingSpot(timeTick, Adjusted, Hit, Output))
1129           Объявляет — const FVector PawnLocation = UpdatedComponentInput->GetPosition();
1130           Объявляет — FFindFloorResult FloorResult;
1131           Вызывает FindFloor(PawnLocation, FloorResult, false, Output)
1132           Если (FloorResult.IsWalkableFloor() && IsValidLandingSpot(PawnLocation, FloorResult.HitResult, Output))
1134             Обновляет remainingTime операцией += с subTimeTickRemaining
1135             Вызывает ProcessLanded(FloorResult.HitResult, remainingTime, Iterations, Output)
1136             Завершает вызов без значения
1140         Вызывает HandleImpact(Hit, Output, LastMoveTimeSlice, Adjusted)
1143         Если (!bHasValidData || !IsFalling(Output))
1145           Завершает вызов без значения
1150         Объявляет — FVector VelocityNoAirControl = OldVelocity;
1151         Объявляет — FVector AirControlAccel = Output.Acceleration;
1152         Если (bHasLimitedAirControl)
1157           Объявляет — TGuardValue<FVector> RestoreAcceleration(Output.Acceleration, FVector::ZeroVector);
1158           Объявляет — TGuardValue<FVector> RestoreVelocity(Velocity, OldVelocity);
1159           Записывает в Velocity.Z значение 0.f
1160           Вызывает CalcVelocity(timeTick, FallingLateralFriction, false, MaxDecel, Output)
1161           Записывает в VelocityNoAirControl значение FVector(Velocity.X, Velocity.Y, OldVelocity.Z)
1162           Записывает в VelocityNoAirControl значение NewFallVelocity(VelocityNoAirControl, Gravity, GravityTime, Output)
1165           Объявляет — const bool bCheckLandingSpot = false;
1166           Записывает в AirControlAccel значение (Velocity - VelocityNoAirControl) / timeTick
1167           Объявляет — const FVector AirControlDeltaV = LimitAirControl(LastMoveTimeSlice, AirControlAccel, Hit, bCheckLandingSpot, Output) * LastMoveTimeSlice;
1168           Записывает в Adjusted значение (VelocityNoAirControl + AirControlDeltaV) * LastMoveTimeSlice
1171         Объявляет — const FVector OldHitNormal = Hit.Normal;
1172         Объявляет — const FVector OldHitImpactNormal = Hit.ImpactNormal;
1173         Объявляет — FVector Delta = ComputeSlideVector(Adjusted, 1.f - Hit.Time, OldHitNormal, Hit, Output);
1176         Если (subTimeTickRemaining > UE_KINDA_SMALL_NUMBER && !Output.bJustTeleported)
1178           Объявляет — const FVector NewVelocity = (Delta / subTimeTickRemaining);
1179           Записывает в Velocity значение RootMotion.bHasAnimRootMotion || RootMotion.bHasOverrideWithIgnoreZAccumulate ? FVector(Velocity.X, Velocity.Y, NewVelocity.Z) : NewVelocity
1182         Если (subTimeTickRemaining > UE_KINDA_SMALL_NUMBER && (Delta | Adjusted) > 0.f)
1185           Вызывает SafeMoveUpdatedComponent(Delta, PawnRotation, true, Hit, Output)
1187           Если (Hit.bBlockingHit)
1190             Записывает в LastMoveTimeSlice значение subTimeTickRemaining
1191             Записывает в subTimeTickRemaining значение subTimeTickRemaining * (1.f - Hit.Time)
1193             Если (IsValidLandingSpot(UpdatedComponentInput->GetPosition(), Hit, Output))
1195               Обновляет remainingTime операцией += с subTimeTickRemaining
1196               Вызывает ProcessLanded(Hit, remainingTime, Iterations, Output)
1197               Завершает вызов без значения
1200             Вызывает HandleImpact(Hit, Output, LastMoveTimeSlice, Delta)
1203             Если (!bHasValidData || !IsFalling(Output))
1205               Завершает вызов без значения
1209             Если (bHasLimitedAirControl && Hit.Normal.Z > CharacterMovementConstants::VERTICAL_SLOPE_NORMAL_Z)
1211               Объявляет — const FVector LastMoveNoAirControl = VelocityNoAirControl * LastMoveTimeSlice;
1212               Записывает в Delta значение ComputeSlideVector(LastMoveNoAirControl, 1.f, OldHitNormal, Hit, Output)
1215             Объявляет — FVector PreTwoWallDelta = Delta;
1216             Вызывает TwoWallAdjust(Delta, Hit, OldHitNormal, Output)
1219             Если (bHasLimitedAirControl)
1221               Объявляет — const bool bCheckLandingSpot = false;
1222               Объявляет — const FVector AirControlDeltaV = LimitAirControl(subTimeTickRemaining, AirControlAccel, Hit, bCheckLandingSpot, Output) * subTimeTickRemaining;
1225               Если (FVector::DotProduct(AirControlDeltaV, OldHitNormal) > 0.f)
1227                 Обновляет Delta операцией += с (AirControlDeltaV * subTimeTickRemaining)
1232             Если (subTimeTickRemaining > UE_KINDA_SMALL_NUMBER && !Output.bJustTeleported)
1234               Объявляет — const FVector NewVelocity = (Delta / subTimeTickRemaining);
1235               Записывает в Velocity значение RootMotion.bHasAnimRootMotion || RootMotion.bHasOverrideWithIgnoreZAccumulate ? FVector(Velocity.X, Velocity.Y, NewVelocity.Z) : NewVelocity
1239             Объявляет — bool bDitch = ((OldHitImpactNormal.Z > 0.f) && (Hit.ImpactNormal.Z > 0.f) && (FMath::Abs(Delta.Z) <= UE_KINDA_SMALL_NUMBER) && ((Hit.ImpactNormal | OldHitImpactNormal) < 0.f));
1240             Вызывает SafeMoveUpdatedComponent(Delta, PawnRotation, true, Hit, Output)
1241             Если (Hit.Time == 0.f)
1244               Объявляет — FVector SideDelta = (OldHitNormal + Hit.ImpactNormal).GetSafeNormal2D();
1245               Если (SideDelta.IsNearlyZero())
1247                 Записывает в SideDelta значение FVector(OldHitNormal.Y, -OldHitNormal.X, 0).GetSafeNormal()
1249               Вызывает SafeMoveUpdatedComponent(SideDelta, PawnRotation, true, Hit, Output)
1252             Если (bDitch || IsValidLandingSpot(UpdatedComponentInput->GetPosition(), Hit, Output) || Hit.Time == 0.f)
1254               Записывает в remainingTime значение 0.f
1255               Вызывает ProcessLanded(Hit, remainingTime, Iterations, Output)
1256               Завершает вызов без значения
1258             Иначе
1258               Если (GetPerchRadiusThreshold() > 0.f && Hit.Time == 1.f && OldHitImpactNormal.Z >= WalkableFloorZ)
1261                 Объявляет — const FVector PawnLocation = UpdatedComponentInput->GetPosition();
1262                 Объявляет — const float ZMovedDist = FMath::Abs(PawnLocation.Z - OldLocation.Z);
1263                 Объявляет — const float MovedDist2DSq = (PawnLocation - OldLocation).SizeSquared2D();
1264                 Если (ZMovedDist <= 0.2f * timeTick && MovedDist2DSq <= 4.f * timeTick)
1266                   Обновляет Velocity.X операцией += с 0.25f * GetMaxSpeed(Output) * (RandomStream.FRand() - 0.5f)
1267                   Обновляет Velocity.Y операцией += с 0.25f * GetMaxSpeed(Output) * (RandomStream.FRand() - 0.5f)
1268                   Записывает в Velocity.Z значение FMath::Max<float>(JumpZVelocity * 0.25f, 1.f)
1269                   Записывает в Delta значение Velocity * timeTick
1270                   Вызывает SafeMoveUpdatedComponent(Delta, PawnRotation, true, Hit, Output)
1278   Если (Velocity.SizeSquared2D() <= UE_KINDA_SMALL_NUMBER * 10.f)
1280     Записывает в Velocity.X значение 0.f
1281     Записывает в Velocity.Y значение 0.f
```

<a id="sym-1318987"></a>

## FCharacterMovementComponentAsyncInput::PhysicsRotation

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1286 · function

```
void FCharacterMovementComponentAsyncInput::PhysicsRotation(float DeltaTime,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1286–1356

```
1288 Если (!(bOrientRotationToMovement || bUseControllerDesiredRotation))
1290   Завершает вызов без значения
1293 Если (!bHasValidData/* || (!CharacterOwner->Controller && !bRunPhysicsWithNoController)*/)
1295   Завершает вызов без значения
1298 Объявляет — FRotator CurrentRotation = FRotator(UpdatedComponentInput->GetRotation());
1299 Вызывает CurrentRotation.DiagnosticCheckNaN(TEXT("CharacterMovementComponent::PhysicsRotation(): CurrentRotation"))
1301 Объявляет — FRotator DeltaRot = Output.GetDeltaRotation(GetRotationRate(Output), DeltaTime);
1302 Вызывает DeltaRot.DiagnosticCheckNaN(TEXT("CharacterMovementComponent::PhysicsRotation(): GetDeltaRotation"))
1304 Объявляет — FRotator DesiredRotation = CurrentRotation;
1305 Если (bOrientRotationToMovement)
1307   Записывает в DesiredRotation значение ComputeOrientToMovementRotation(CurrentRotation, DeltaTime, DeltaRot, Output)
1309 Иначе
1309   Если (/*CharacterOwner->Controller && */ bUseControllerDesiredRotation)
1311     Записывает в DesiredRotation значение CharacterInput->ControllerDesiredRotation
1313   Иначе
1315     Завершает вызов без значения
1318 Если (ShouldRemainVertical(Output))
1320   Записывает в DesiredRotation.Pitch значение 0.f
1321   Записывает в DesiredRotation.Yaw значение FRotator::NormalizeAxis(DesiredRotation.Yaw)
1322   Записывает в DesiredRotation.Roll значение 0.f
1324 Иначе
1326   Вызывает DesiredRotation.Normalize()
1330 Объявляет — const float AngleTolerance = 1e-3f;
1332 Если (!CurrentRotation.Equals(DesiredRotation, AngleTolerance))
1335   Если (!FMath::IsNearlyEqual(CurrentRotation.Pitch, DesiredRotation.Pitch, AngleTolerance))
1337     Записывает в DesiredRotation.Pitch значение FMath::FixedTurn(CurrentRotation.Pitch, DesiredRotation.Pitch, DeltaRot.Pitch)
1341   Если (!FMath::IsNearlyEqual(CurrentRotation.Yaw, DesiredRotation.Yaw, AngleTolerance))
1343     Записывает в DesiredRotation.Yaw значение FMath::FixedTurn(CurrentRotation.Yaw, DesiredRotation.Yaw, DeltaRot.Yaw)
1347   Если (!FMath::IsNearlyEqual(CurrentRotation.Roll, DesiredRotation.Roll, AngleTolerance))
1349     Записывает в DesiredRotation.Roll значение FMath::FixedTurn(CurrentRotation.Roll, DesiredRotation.Roll, DeltaRot.Roll)
1353   Вызывает DesiredRotation.DiagnosticCheckNaN(TEXT("CharacterMovementComponent::PhysicsRotation(): DesiredRotation"))
1354   Вызывает MoveUpdatedComponent(FVector::ZeroVector, DesiredRotation.Quaternion(), /*bSweep*/ false, Output)
```

<a id="sym-1318988"></a>

## FCharacterMovementComponentAsyncInput::MoveAlongFloor

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1358 · function

```
void FCharacterMovementComponentAsyncInput::MoveAlongFloor(const FVector & InVelocity,float DeltaSeconds,FStepDownResult * OutStepDownResult,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1358–1437

```
1360 Если (!Output.CurrentFloor.IsWalkableFloor())
1362   Завершает вызов без значения
1366 Объявляет — const FVector Delta = FVector(InVelocity.X, InVelocity.Y, 0.f) * DeltaSeconds;
1367 Объявляет — FHitResult Hit(1.f);
1369 Объявляет — FVector RampVector = ComputeGroundMovementDelta(Delta, Output.CurrentFloor.HitResult, Output.CurrentFloor.bLineTrace, Output);
1370 Вызывает SafeMoveUpdatedComponent(RampVector, UpdatedComponentInput->GetRotation(), true, Hit, Output)
1371 Объявляет — float LastMoveTimeSlice = DeltaSeconds;
1373 Если (Hit.bStartPenetrating)
1376   Вызывает HandleImpact(Hit, Output)
1377   Вызывает SlideAlongSurface(Delta, 1.f, Hit.Normal, Hit, true, Output)
1379   Если (Hit.bStartPenetrating)
1381     Вызывает OnCharacterStuckInGeometry(&Hit, Output)
1384 Иначе
1384   Если (Hit.IsValidBlockingHit())
1387     Объявляет — float PercentTimeApplied = Hit.Time;
1388     Если ((Hit.Time > 0.f) && (Hit.Normal.Z > UE_KINDA_SMALL_NUMBER) && IsWalkable(Hit))
1391       Объявляет — const float InitialPercentRemaining = 1.f - PercentTimeApplied;
1392       Записывает в RampVector значение ComputeGroundMovementDelta(Delta * InitialPercentRemaining, Hit, false, Output)
1393       Записывает в LastMoveTimeSlice значение InitialPercentRemaining * LastMoveTimeSlice
1394       Вызывает SafeMoveUpdatedComponent(RampVector, UpdatedComponentInput->GetRotation(), true, Hit, Output)
1396       Объявляет — const float SecondHitPercent = Hit.Time * InitialPercentRemaining;
1397       Записывает в PercentTimeApplied значение FMath::Clamp(PercentTimeApplied + SecondHitPercent, 0.f, 1.f)
1400     Если (Hit.IsValidBlockingHit())
1402       Если (CanStepUp(Hit, Output) || (Output.NewMovementBase != NULL && Output.NewMovementBaseOwner == Hit.GetActor()))
1405         Объявляет — const FVector PreStepUpLocation = UpdatedComponentInput->GetPosition();
1406         Объявляет — const FVector GravDir(0.f, 0.f, -1.f);
1407         Если (!StepUp(GravDir, Delta * (1.f - PercentTimeApplied), Hit, Output, OutStepDownResult))
1410           Вызывает HandleImpact(Hit, Output, LastMoveTimeSlice, RampVector)
1411           Вызывает SlideAlongSurface(Delta, 1.f - PercentTimeApplied, Hit.Normal, Hit, true, Output)
1413         Иначе
1416           Если (!bMaintainHorizontalGroundVelocity)
1419             Записывает в Output.bJustTeleported значение true
1420             Объявляет — const float StepUpTimeSlice = (1.f - PercentTimeApplied) * DeltaSeconds;
1421             Если (!RootMotion.bHasAnimRootMotion && !RootMotion.bHasOverrideRootMotion && StepUpTimeSlice >= UE_KINDA_SMALL_NUMBER)
1423               Записывает в Output.Velocity значение (UpdatedComponentInput->GetPosition() - PreStepUpLocation) / StepUpTimeSlice
1424               Записывает в Output.Velocity.Z значение 0
```

<a id="sym-1318989"></a>

## FCharacterMovementComponentAsyncInput::ComputeGroundMovementDelta

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1439 · function

```
FVector FCharacterMovementComponentAsyncInput::ComputeGroundMovementDelta(const FVector & Delta,const FHitResult & RampHit,const bool bHitFromLineTrace,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1439–1461

```
1441 Объявляет — const FVector FloorNormal = RampHit.ImpactNormal;
1442 Объявляет — const FVector ContactNormal = RampHit.Normal;
1444 Если (FloorNormal.Z < (1.f - UE_KINDA_SMALL_NUMBER) && FloorNormal.Z > UE_KINDA_SMALL_NUMBER && ContactNormal.Z > UE_KINDA_SMALL_NUMBER && !bHitFromLineTrace && IsWalkable(RampHit))
1447   Объявляет — const float FloorDotDelta = (FloorNormal | Delta);
1448   Объявляет — FVector RampMovement(Delta.X, Delta.Y, -FloorDotDelta / FloorNormal.Z);
1450   Если (bMaintainHorizontalGroundVelocity)
1452     Возвращает RampMovement
1454   Иначе
1456     Возвращает RampMovement.GetSafeNormal() * Delta.Size()
1460 Возвращает Delta
```

<a id="sym-1318990"></a>

## FCharacterMovementComponentAsyncInput::CanCrouchInCurrentState

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1464 · function

```
bool FCharacterMovementComponentAsyncInput::CanCrouchInCurrentState(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1464–1472

```
1466 Если (!bCanEverCrouch)
1468   Возвращает false
1471 Возвращает (IsFalling(Output) || IsMovingOnGround(Output)) && UpdatedComponentInput->bIsSimulatingPhysics
```

<a id="sym-1318991"></a>

## FCharacterMovementComponentAsyncInput::ConstrainInputAcceleration

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1475 · function

```
FVector FCharacterMovementComponentAsyncInput::ConstrainInputAcceleration(FVector InputAcceleration,const FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1475–1484

```
1478 Если (InputAcceleration.Z != 0.f && (IsMovingOnGround(Output) || IsFalling(Output)))
1480   Возвращает FVector(InputAcceleration.X, InputAcceleration.Y, 0.f)
1483 Возвращает InputAcceleration
```

<a id="sym-1318992"></a>

## FCharacterMovementComponentAsyncInput::ScaleInputAcceleration

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1486 · function

```
FVector FCharacterMovementComponentAsyncInput::ScaleInputAcceleration(FVector InputAcceleration,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1486–1489

```
1488 Возвращает MaxAcceleration * InputAcceleration.GetClampedToMaxSize(1.0f)
```

<a id="sym-1318993"></a>

## FCharacterMovementComponentAsyncInput::ComputeAnalogInputModifier

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1491 · function

```
float FCharacterMovementComponentAsyncInput::ComputeAnalogInputModifier(FVector Acceleration) const
```

AST · строки 1491–1500

```
1493 Объявляет — const float MaxAccel = MaxAcceleration;
1494 Если (Acceleration.SizeSquared() > 0.f && MaxAccel > UE_SMALL_NUMBER)
1496   Возвращает FMath::Clamp(Acceleration.Size() / MaxAccel, 0.f, 1.f)
1499 Возвращает 0.f
```

<a id="sym-1318994"></a>

## FCharacterMovementComponentAsyncInput::ConstrainDirectionToPlane

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1502 · function

```
FVector FCharacterMovementComponentAsyncInput::ConstrainDirectionToPlane(FVector Direction) const
```

AST · строки 1502–1510

```
1504 Если (bConstrainToPlane)
1506   Записывает в Direction значение FVector::VectorPlaneProject(Direction, PlaneConstraintNormal)
1509 Возвращает Direction
```

<a id="sym-1318995"></a>

## FCharacterMovementComponentAsyncInput::ConstrainNormalToPlane

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1512 · function

```
FVector FCharacterMovementComponentAsyncInput::ConstrainNormalToPlane(FVector Normal) const
```

AST · строки 1512–1520

```
1514 Если (bConstrainToPlane)
1516   Записывает в Normal значение FVector::VectorPlaneProject(Normal, PlaneConstraintNormal).GetSafeNormal()
1519 Возвращает Normal
```

<a id="sym-1318996"></a>

## FCharacterMovementComponentAsyncInput::ConstrainLocationToPlane

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1522 · function

```
FVector FCharacterMovementComponentAsyncInput::ConstrainLocationToPlane(FVector Location) const
```

AST · строки 1522–1530

```
1524 Если (bConstrainToPlane)
1526   Записывает в Location значение FVector::PointPlaneProject(Location, PlaneConstraintOrigin, PlaneConstraintNormal)
1529 Возвращает Location
```

<a id="sym-1318997"></a>

## FCharacterMovementComponentAsyncInput::MaintainHorizontalGroundVelocity

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1533 · function

```
void FCharacterMovementComponentAsyncInput::MaintainHorizontalGroundVelocity(FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1533–1548

```
1535 Если (Output.Velocity.Z != 0.f)
1537   Если (bMaintainHorizontalGroundVelocity)
1540     Записывает в Output.Velocity.Z значение 0.f
1542   Иначе
1545     Записывает в Output.Velocity значение Output.Velocity.GetSafeNormal2D() * Output.Velocity.Size()
```

<a id="sym-1318998"></a>

## FCharacterMovementComponentAsyncInput::MoveUpdatedComponent

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1550 · function

```
bool FCharacterMovementComponentAsyncInput::MoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FCharacterMovementComponentAsyncOutput & Output,FHitResult * OutHitResult,ETeleportType TeleportType) const
```

AST · строки 1550–1554

```
1552 Объявляет — const FVector NewDelta = ConstrainDirectionToPlane(Delta);
1553 Возвращает UpdatedComponentInput->MoveComponent(Delta, NewRotation, bSweep, OutHitResult, Output.MoveComponentFlags, TeleportType, *this, Output)
```

<a id="sym-1318999"></a>

## FCharacterMovementComponentAsyncInput::SafeMoveUpdatedComponent

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1556 · function

```
bool FCharacterMovementComponentAsyncInput::SafeMoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,FCharacterMovementComponentAsyncOutput & Output,ETeleportType Teleport) const
```

AST · строки 1556–1589

```
1565 Объявляет — bool bMoveResult = false;
1570 Объявляет — const EMoveComponentFlags IncludeBlockingOverlapsWithoutEvents = (MOVECOMP_NeverIgnoreBlockingOverlaps | MOVECOMP_DisableBlockingOverlapDispatch);
1571 Объявляет — EMoveComponentFlags& MoveComponentFlags = Output.MoveComponentFlags;
1572 Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, MovementComponentCVars::MoveIgnoreFirstBlockingOverlap ? MoveComponentFlags : (MoveComponentFlags | IncludeBlockingOverlapsWithoutEvents));
1573 Записывает в bMoveResult значение MoveUpdatedComponent(Delta, NewRotation, bSweep, Output, &OutHit, Teleport)
1577 Если (OutHit.bStartPenetrating/* && UpdatedComponent*/)
1579   Объявляет — const FVector RequestedAdjustment = GetPenetrationAdjustment(OutHit);
1581   Если (ResolvePenetration(RequestedAdjustment, OutHit, NewRotation, Output))
1584     Записывает в bMoveResult значение MoveUpdatedComponent(Delta, NewRotation, bSweep, Output, &OutHit, Teleport)
1588 Возвращает bMoveResult
```

<a id="sym-1319000"></a>

## FCharacterMovementComponentAsyncInput::ApplyAccumulatedForces

Source/Runtime/Engine/Private/CharacterMovementComponentAsync.cpp, строка 1591 · function

```
void FCharacterMovementComponentAsyncInput::ApplyAccumulatedForces(float DeltaSeconds,FCharacterMovementComponentAsyncOutput & Output) const
```

AST · строки 1591–1607

```
1593 Если (Output.PendingImpulseToApply.Z != 0.f || Output.PendingForceToApply.Z != 0.f)
1596   Если (IsMovingOnGround(Output) && (Output.PendingImpulseToApply.Z + (Output.PendingForceToApply.Z * DeltaSeconds) + (GravityZ * DeltaSeconds) > UE_SMALL_NUMBER))
1598     Вызывает SetMovementMode(MOVE_Falling, Output)
1602 Обновляет Output.Velocity операцией += с Output.PendingImpulseToApply + (Output.PendingForceToApply * DeltaSeconds)
1605 Записывает в Output.PendingImpulseToApply значение FVector::ZeroVector
1606 Записывает в Output.PendingForceToApply значение FVector::ZeroVector
```

