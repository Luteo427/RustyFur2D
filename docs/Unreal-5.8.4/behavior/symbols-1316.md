# Записи 1315001–1316000

[По модулям](README.md) · [Предыдущий том](symbols-1315.md) · [Следующий том](symbols-1317.md)

<a id="sym-1315001"></a>

## FAnimSequenceTransformProviderCompilingManager::FinishCompilation::FCompilableProvider::GetName

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 261 · function

```
FName FAnimSequenceTransformProviderCompilingManager::FinishCompilation::FCompilableProvider::GetName()
```

AST · строки 261–261

```
261 Возвращает Provider->GetOutermost()->GetFName()
```

<a id="sym-1315002"></a>

## FAnimSequenceTransformProviderCompilingManager::FinishCompilation::__anone6d035e70302

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 267 · function

```
AsyncCompilationHelpers::ICompilable & FAnimSequenceTransformProviderCompilingManager::FinishCompilation::__anone6d035e70302(int32 Index)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [&CompilableProviders]
267 Возвращает CompilableProviders[Index]
```

<a id="sym-1315003"></a>

## FAnimSequenceTransformProviderCompilingManager::FinishCompilation::__anone6d035e70402

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 272 · function

```
FAnimSequenceTransformProviderCompilingManager::FinishCompilation::__anone6d035e70402(AsyncCompilationHelpers::ICompilable* Object)
```

Лямбда AST · строки 272–276

```
271 Захват лямбды — [this]
273 Объявляет — UAnimSequenceTransformProviderData* Provider = static_cast<FCompilableProvider*>(Object)->Provider;
274 Вызывает PostCompilation(Provider)
275 Вызывает RegisteredProviders.Remove(Provider)
```

<a id="sym-1315004"></a>

## FAnimSequenceTransformProviderCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 283 · function

```
void FAnimSequenceTransformProviderCompilingManager::FinishAllCompilation()
```

AST · строки 283–303

```
285 Вызывает check(IsInGameThread())
286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimSequenceTransformProviderCompilingManager::FinishAllCompilation)
288 Если (GetNumRemainingAssets())
290   Объявляет — TArray<UAnimSequenceTransformProviderData*> PendingProviders;
291   Вызывает PendingProviders.Reserve(GetNumRemainingAssets())
293   Перебор — for (TWeakObjectPtr<UAnimSequenceTransformProviderData>& WeakProvider : RegisteredProviders)
295     Если (WeakProvider.IsValid())
297       Вызывает PendingProviders.Add(WeakProvider.Get())
301   Вызывает FinishCompilation(PendingProviders)
```

<a id="sym-1315005"></a>

## FAnimSequenceTransformProviderCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 305 · function

```
void FAnimSequenceTransformProviderCompilingManager::PostCompilation(TArrayView<UAnimSequenceTransformProviderData * const> Providers)
```

AST · строки 305–328

```
307 Если (Providers.Num())
309   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnAssetPostCompileEvent)
311   Объявляет — TArray<FAssetCompileData> AssetsData;
312   Вызывает AssetsData.Reserve(Providers.Num())
314   Перебор — for (UAnimSequenceTransformProviderData* Provider : Providers)
317     Если (!Provider->IsUnreachable())
319       Вызывает AssetsData.Emplace(Provider)
323   Если (AssetsData.Num())
325     Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast(AssetsData)
```

<a id="sym-1315006"></a>

## FAnimSequenceTransformProviderCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 330 · function

```
void FAnimSequenceTransformProviderCompilingManager::PostCompilation(UAnimSequenceTransformProviderData * Provider)
```

AST · строки 330–366

```
332 Объявляет — using namespace AnimSequenceTransformProviderCompilingManagerImpl;
335 Если (!IsEngineExitRequested())
337   Вызывает check(IsInGameThread())
338   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCompilation)
340   Вызывает Provider->FinishCacheDerivedData()
343   Если (Provider->IsUnreachable())
345     Завершает вызов без значения
348   Объявляет — FObjectCacheContextScope ObjectCacheScope;
349   Перебор — for (UInstancedSkinnedMeshComponent* Component : ObjectCacheScope.GetContext().GetInstancedSkinnedMeshComponents(Provider->GetRootTransformProvider()))
351     Вызывает Component->PostAssetCompilation()
358   Если (!GExitPurge && !IsGarbageCollecting())
362     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
363     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Provider, EmptyPropertyChangedEvent)
```

<a id="sym-1315007"></a>

## FAnimSequenceTransformProviderCompilingManager::ProcessProviders

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 368 · function

```
void FAnimSequenceTransformProviderCompilingManager::ProcessProviders(bool bLimitExecutionTime,int32 MinBatchSize)
```

AST · строки 368–417

```
370 Объявляет — using namespace AnimSequenceTransformProviderCompilingManagerImpl;
371 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimSequenceTransformProviderCompilingManager::ProcessProviders)
373 Объявляет — const int32 NumRemainingProviders = GetNumRemainingAssets();
376 Объявляет — const int32 MaxProviderUpdatesPerFrame = bLimitExecutionTime ? FMath::Max(64, NumRemainingProviders / 10) : INT32_MAX;
378 Объявляет — FObjectCacheContextScope ObjectCacheScope;
379 Если (NumRemainingProviders && NumRemainingProviders >= MinBatchSize)
381   Объявляет — TSet<UAnimSequenceTransformProviderData*> ProvidersToProcess;
382   Перебор — for (TWeakObjectPtr<UAnimSequenceTransformProviderData>& Provider : RegisteredProviders)
384     Если (Provider.IsValid())
386       Вызывает ProvidersToProcess.Add(Provider.Get())
391   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessFinishedProviders)
393   Объявляет — TSet<TWeakObjectPtr<UAnimSequenceTransformProviderData>> ProvidersToPostpone;
394   Объявляет — TArray<UAnimSequenceTransformProviderData*> ProcessedProviders;
396   Если (ProvidersToProcess.Num())
398     Перебор — for (UAnimSequenceTransformProviderData* Provider : ProvidersToProcess)
400       Объявляет — const bool bHasProviderUpdateLeft = ProcessedProviders.Num() <= MaxProviderUpdatesPerFrame;
401       Если (bHasProviderUpdateLeft && Provider->IsAsyncTaskComplete())
403         Вызывает PostCompilation(Provider)
404         Вызывает ProcessedProviders.Add(Provider)
406       Иначе
408         Вызывает ProvidersToPostpone.Emplace(Provider)
413   Записывает в RegisteredProviders значение MoveTemp(ProvidersToPostpone)
414   Вызывает PostCompilation(ProcessedProviders)
```

<a id="sym-1315008"></a>

## FAnimSequenceTransformProviderCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 419 · function

```
void FAnimSequenceTransformProviderCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 419–424

```
421 Объявляет — FObjectCacheContextScope ObjectCacheScope;
422 Вызывает ProcessProviders(bLimitExecutionTime)
423 Вызывает UpdateCompilationNotification()
```

<a id="sym-1315009"></a>

## FAnimSequenceTransformProviderAsyncBuildWorker::FAnimSequenceTransformProviderAsyncBuildWorker

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 434 · function

```
FAnimSequenceTransformProviderAsyncBuildWorker::FAnimSequenceTransformProviderAsyncBuildWorker(FAnimSequenceTransformProviderBuildAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 434–438

```
435 Инициализирует — : Owner(InOwner) , IoHash(InIoHash)
437 Пустое тело функции.
```

<a id="sym-1315010"></a>

## FAnimSequenceTransformProviderAsyncBuildWorker::GetStatId

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 440 · function

```
TStatId FAnimSequenceTransformProviderAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimSequenceTransformProviderAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimSequenceTransformProviderAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1315011"></a>

## FAnimSequenceTransformProviderAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 445 · prototype

```
void FAnimSequenceTransformProviderAsyncBuildWorker::DoWork()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315025)

<a id="sym-1315012"></a>

## FAnimSequenceTransformProviderAsyncBuildTask::FAnimSequenceTransformProviderAsyncBuildTask

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 450 · function

```
FAnimSequenceTransformProviderAsyncBuildTask::FAnimSequenceTransformProviderAsyncBuildTask(FAnimSequenceTransformProviderBuildAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 450–453

```
451 Инициализирует — : FAsyncTask<FAnimSequenceTransformProviderAsyncBuildWorker>(InOwner, InIoHash)
452 Пустое тело функции.
```

<a id="sym-1315013"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::FAnimSequenceTransformProviderBuildAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 459 · function

```
FAnimSequenceTransformProviderBuildAsyncCacheTask::FAnimSequenceTransformProviderBuildAsyncCacheTask(const FIoHash & InKeyHash,FAnimSequenceTransformProviderCachedData * InData,UAnimSequenceTransformProviderData & InProvider,const ITargetPlatform * InTargetPlatform)
```

AST · строки 459–486

```
464 Инициализирует — : Data(InData) , WeakProvider(&InProvider) , Sequences(InProvider.GetSequences()) , SkinnedAsset(InProvider.GetSkinnedAsset()) , TargetPlatform(InTargetPlatform) // Once we pass the BeginCache throttling gate, we want to finish as fast as possible // to avoid holding on to memory for a long time. We use the high priority since it will go fast, // but also it will avoid starving the critical threads in the subsequent task. , Owner(UE::DerivedData::EPriority::High) , bIsWaitingOnCompilation(ShouldWaitForCompilation()) , KeyHash(InKeyHash)
482 Если (!bIsWaitingOnCompilation)
484   Вызывает BeginCache(InKeyHash)
```

<a id="sym-1315014"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::Wait

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 488 · function

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::Wait()
```

AST · строки 488–501

```
490 Если (bIsWaitingOnCompilation)
492   Вызывает WaitForDependenciesAndBeginCache()
495 Если (BuildTask != nullptr)
497   Вызывает BuildTask->EnsureCompletion()
500 Вызывает Owner.Wait()
```

<a id="sym-1315015"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitWithTimeout

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 503 · function

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitWithTimeout(float TimeLimitSeconds)
```

AST · строки 503–519

```
505 Если (bIsWaitingOnCompilation)
507   Если (!WaitForDependenciesAndBeginCacheWithTimeout(TimeLimitSeconds))
509     Возвращает false
513 Если (BuildTask != nullptr && !BuildTask->WaitCompletionWithTimeout(TimeLimitSeconds))
515   Возвращает false
518 Возвращает Owner.Poll()
```

<a id="sym-1315016"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::Poll

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 521 · function

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::Poll()
```

AST · строки 521–534

```
523 Если (bIsWaitingOnCompilation)
525   Вызывает BeginCacheIfDependenciesAreFree()
528 Если (BuildTask && !BuildTask->IsDone())
530   Возвращает false
533 Возвращает Owner.Poll()
```

<a id="sym-1315017"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::Cancel

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 536 · function

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::Cancel()
```

AST · строки 536–547

```
539 Записывает в bIsWaitingOnCompilation значение false
541 Если (BuildTask)
543   Вызывает BuildTask->Cancel()
546 Вызывает Owner.Cancel()
```

<a id="sym-1315018"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::ShouldWaitForCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 550 · prototype

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::ShouldWaitForCompilation() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315027)

<a id="sym-1315019"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 552 · prototype

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315028)

<a id="sym-1315020"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCache

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 553 · prototype

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCache()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315029)

<a id="sym-1315021"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 554 · prototype

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315030)

<a id="sym-1315022"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCache

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 556 · prototype

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCache(const FIoHash & InKeyHash)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315031)

<a id="sym-1315023"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 557 · prototype

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315032)

<a id="sym-1315024"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::BuildData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 558 · prototype

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::BuildData(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315035)

<a id="sym-1315025"></a>

## FAnimSequenceTransformProviderAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 574 · function

```
void FAnimSequenceTransformProviderAsyncBuildWorker::DoWork()
```

AST · строки 574–591

```
576 Объявляет — using namespace UE::DerivedData;
577 Если (UAnimSequenceTransformProviderData* Provider = Owner->WeakProvider.Get())
581   Записывает в Owner->ExecutionResource значение FExecutionResourceContext::Get()
583   Объявляет — static const FCacheBucket Bucket("AnimSequenceTransformProvider");
584   Вызывает GetCache().GetValue({ {{Provider->GetPathName()}, {Bucket, IoHash}} }, Owner->Owner, [Task = Owner](FCacheGetValueResponse&& Response) { Task->EndCache(MoveTemp(Response)); } )
```

<a id="sym-1315026"></a>

## FAnimSequenceTransformProviderAsyncBuildWorker::DoWork::__anone6d035e70502

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 586 · function

```
FAnimSequenceTransformProviderAsyncBuildWorker::DoWork::__anone6d035e70502(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 586–588

```
585 Захват лямбды — [Task = Owner]
587 Вызывает Task->EndCache(MoveTemp(Response))
```

<a id="sym-1315027"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::ShouldWaitForCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 593 · function

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::ShouldWaitForCompilation() const
```

AST · строки 593–617

```
595 Если (IsValid(SkinnedAsset))
597   Если (SkinnedAsset->HasAnyFlags(RF_NeedPostLoad) || SkinnedAsset->IsCompiling())
599     Возвращает true
603 Перебор — for (const FAnimSequenceTransformProviderSequence& SequenceData : Sequences)
605   Если (!IsValid(SequenceData.Sequence))
607     Переходит к следующей итерации — continue;
611   Если (SequenceData.Sequence->HasAnyFlags(RF_NeedPostLoad) || SequenceData.Sequence->IsCompiling() || !SequenceData.Sequence->CanBeCompressed())
613     Возвращает true
616 Возвращает false
```

<a id="sym-1315028"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 619 · function

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree()
```

AST · строки 619–633

```
621 Если (UAnimSequenceTransformProviderData* Provider = WeakProvider.Get())
623   Если (!ShouldWaitForCompilation())
625     Записывает в bIsWaitingOnCompilation значение false
626     Вызывает BeginCache(KeyHash)
629 Иначе
631   Записывает в bIsWaitingOnCompilation значение false
```

<a id="sym-1315029"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCache

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 635 · function

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCache()
```

AST · строки 635–663

```
637 Если (IsValid(SkinnedAsset))
639   Если (SkinnedAsset->HasAnyFlags(RF_NeedPostLoad))
641     Вызывает SkinnedAsset->ConditionalPostLoad()
644   Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ SkinnedAsset })
647 Перебор — for (const FAnimSequenceTransformProviderSequence& SequenceData : Sequences)
649   Если (!SequenceData.Sequence)
651     Переходит к следующей итерации — continue;
653   Если (SequenceData.Sequence->HasAnyFlags(RF_NeedPostLoad))
655     Вызывает SequenceData.Sequence->ConditionalPostLoad()
658   Вызывает UE::Anim::FAnimSequenceCompilingManager::Get().FinishCompilation({ SequenceData.Sequence.Get() })
661 Записывает в bIsWaitingOnCompilation значение false
662 Вызывает BeginCache(KeyHash)
```

<a id="sym-1315030"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 665 · function

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout(float TimeLimitSeconds)
```

AST · строки 665–683

```
667 Перебор — for (const FAnimSequenceTransformProviderSequence& SequenceData : Sequences)
669   Если (!SequenceData.Sequence || !SequenceData.Sequence->IsCompiling())
671     Переходит к следующей итерации — continue;
673   Если (!SequenceData.Sequence->WaitForAsyncTasks(TimeLimitSeconds))
675     Возвращает false
680 Вызывает WaitForDependenciesAndBeginCache()
682 Возвращает true
```

<a id="sym-1315031"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCache

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 685 · function

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::BeginCache(const FIoHash & InKeyHash)
```

AST · строки 685–711

```
687 Объявляет — using namespace UE::DerivedData;
689 Если (UAnimSequenceTransformProviderData* Provider = WeakProvider.Get())
691   Перебор — for (const FAnimSequenceTransformProviderSequence& SequenceData : Sequences)
693     Объявляет — UAnimSequence* Sequence = SequenceData.Sequence;
694     Если (!IsValid(Sequence))
696       Переходит к следующей итерации — continue;
698     Вызывает Sequence->BeginCacheDerivedData(TargetPlatform)
702   Объявляет — FQueuedThreadPool* ThreadPool = FAnimSequenceTransformProviderCompilingManager::Get().GetThreadPool();
703   Объявляет — EQueuedWorkPriority BasePriority = FAnimSequenceTransformProviderCompilingManager::Get().GetBasePriority(Provider);
705   Объявляет — int64 RequiredMemory = 1024 * 1024 * CVarMemoryForAnimSequenceTransformProviderCompile.GetValueOnAnyThread();
707   Вызывает check(BuildTask == nullptr)
708   Записывает в BuildTask значение MakeUnique<FAnimSequenceTransformProviderAsyncBuildTask>(this, InKeyHash)
709   Вызывает BuildTask->StartBackgroundTask(ThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("AnimSequenceTransformProvider"))
```

<a id="sym-1315032"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 713 · function

```
void FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

AST с фрагментами · строки 713–759

```
715 Объявляет — using namespace UE::DerivedData;
717 Если (Response.Status == EStatus::Ok)
719   Вызывает Owner.LaunchTask(TEXT("AnimSequenceTransformProviderSerialize"), [this, Value = MoveTemp(Response.Value)] { // Release execution resource as soon as the task is done ON_SCOPE_EXIT { ExecutionResource = nullptr; }; if (WeakProvider.Get()) { FSharedBuffer RecordData = Value.GetData().Decompress(); FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true); Ar << *Data; } })
732 Иначе
732   Если (Response.Status == EStatus::Error)
734     Вызывает Owner.LaunchTask(TEXT("AnimSequenceTransformProviderBuild"), [this, Name = Response.Name, Key = Response.Key] { // Release execution resource as soon as the task is done ON_SCOPE_EXIT { ExecutionResource = nullptr; }; if (!BuildData(Name, Key)) { return; } if (WeakProvider.Get()) { TArray64<uint8> RecordData; FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true); Ar << *Data; GetCache().PutValue({ {Name, Key, FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner); } })
754   Иначе
757     Записывает в ExecutionResource значение nullptr
```

<a id="sym-1315033"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache::__anone6d035e70602

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 720 · function

```
FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache::__anone6d035e70602
```

Лямбда AST с фрагментами · строки 720–730

```
719 Захват лямбды — [this, Value = MoveTemp(Response.Value)]
722 Операция — ON_SCOPE_EXIT { ExecutionResource = nullptr; }
724 Если (WeakProvider.Get())
726   Объявляет — FSharedBuffer RecordData = Value.GetData().Decompress();
727   Объявляет — FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true);
728   Операция — Ar << *Data
```

<a id="sym-1315034"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache::__anone6d035e70702

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 735 · function

```
FAnimSequenceTransformProviderBuildAsyncCacheTask::EndCache::__anone6d035e70702
```

Лямбда AST с фрагментами · строки 735–752

```
734 Захват лямбды — [this, Name = Response.Name, Key = Response.Key]
737 Операция — ON_SCOPE_EXIT { ExecutionResource = nullptr; }
739 Если (!BuildData(Name, Key))
741   Завершает вызов без значения
744 Если (WeakProvider.Get())
746   Объявляет — TArray64<uint8> RecordData;
747   Объявляет — FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true);
748   Операция — Ar << *Data
750   Вызывает GetCache().PutValue({ {Name, Key, FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner)
```

<a id="sym-1315035"></a>

## FAnimSequenceTransformProviderBuildAsyncCacheTask::BuildData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 761 · function

```
bool FAnimSequenceTransformProviderBuildAsyncCacheTask::BuildData(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

AST · строки 761–889

```
763 Записывает в *Data значение {}
765 Если (!IsValid(SkinnedAsset))
767   Возвращает false
770 Объявляет — const FBoxSphereBounds AssetBounds = SkinnedAsset->GetBounds();
771 Вызывает Data->SequenceBounds.SetNum(Sequences.Num())
773 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < Sequences.Num(); ++SequenceIndex)
775   Если (Owner.IsCanceled())
777     Возвращает false
780   Объявляет — const FAnimSequenceTransformProviderSequence& SequenceData = Sequences[SequenceIndex];
781   Объявляет — UAnimSequence* Sequence = SequenceData.Sequence;
783   Если (!IsValid(Sequence))
785     Записывает в Data->SequenceBounds[SequenceIndex] значение AssetBounds
786     Переходит к следующей итерации — continue;
789   Вызывает Sequence->FinishAsyncTasks()
791   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimSequenceTransformProviderBuildAsyncCacheTask::BuildSequence)
792   Объявляет — const FReferenceSkeleton& MeshRefSkeleton = SkinnedAsset->GetRefSkeleton();
793   Объявляет — const int32 NumMeshBones = MeshRefSkeleton.GetRawBoneNum();
795   Объявляет — FVector3f AnimatedBoundsMin(AssetBounds.Origin - AssetBounds.BoxExtent);
796   Объявляет — FVector3f AnimatedBoundsMax(AssetBounds.Origin + AssetBounds.BoxExtent);
798   Объявляет — const int32 NumFrames = FMath::Max(1, Sequence->GetSamplingFrameRate().AsFrameTime(Sequence->GetPlayLength()).RoundToFrame().Value);
800   Объявляет — TArray<FBoneIndexType> BoneIndices;
801   Вызывает BoneIndices.SetNumUninitialized(NumMeshBones)
802   Цикл — for (int32 Index = 0; Index < NumMeshBones; ++Index)
804     Записывает в BoneIndices[Index] значение (FBoneIndexType)Index
807   Объявляет — UPhysicsAsset* PhysicsAsset = SkinnedAsset->GetPhysicsAsset();
809   Объявляет — FBoneContainer BoneContainer(BoneIndices, UE::Anim::FCurveFilterSettings(), *SkinnedAsset);
810   Объявляет — const TArray<FTransform>& MeshLocalRefPose = MeshRefSkeleton.GetRawRefBonePose();
811   Объявляет — TArray<FTransform> SampledGlobalMeshPose;
812   Вызывает SampledGlobalMeshPose.SetNumUninitialized(NumMeshBones)
814   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
817     Объявляет — FMemMark Mark(FMemStack::Get());
819     Объявляет — const double SeekTime = Sequence->GetSamplingFrameRate().AsSeconds(FFrameTime(FrameIndex));
821     Объявляет — FCompactPose AnimPose;
822     Вызывает AnimPose.SetBoneContainer(&BoneContainer)
823     Объявляет — FBlendedCurve AnimCurve;
824     Вызывает AnimCurve.InitFrom(BoneContainer)
825     Объявляет — UE::Anim::FStackAttributeContainer AnimAttributes;
827     Объявляет — FAnimExtractContext ExtractionContext(SeekTime);
828     Объявляет — FAnimationPoseData AnimationPoseData(AnimPose, AnimCurve, AnimAttributes);
829     Вызывает Sequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
831     Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumMeshBones; ++MeshBoneIndex)
833       Объявляет — const FCompactPoseBoneIndex CompactIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
834       Объявляет — const int32 ParentIndex = MeshRefSkeleton.GetParentIndex(MeshBoneIndex);
835       Если (SampledGlobalMeshPose.IsValidIndex(ParentIndex) && ParentIndex < MeshBoneIndex)
837         Записывает в SampledGlobalMeshPose[MeshBoneIndex] значение AnimationPoseData.GetPose()[CompactIndex] * SampledGlobalMeshPose[ParentIndex]
839       Иначе
841         Записывает в SampledGlobalMeshPose[MeshBoneIndex] значение MeshLocalRefPose[MeshBoneIndex]
845     Если (PhysicsAsset)
847       Перебор — for (int32 BodyIdx : PhysicsAsset->BoundsBodies)
849         Объявляет — USkeletalBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIdx];
850         Объявляет — int32 BoneIndex = MeshRefSkeleton.FindBoneIndex(BodySetup->BoneName);
852         Если (BoneIndex != INDEX_NONE && BoneIndex < SampledGlobalMeshPose.Num())
854           Объявляет — FTransform BoneTransform = SampledGlobalMeshPose[BoneIndex];
855           Объявляет — FBox BodyBounds = BodySetup->AggGeom.CalcAABB(BoneTransform);
857           Записывает в AnimatedBoundsMin значение FVector3f::Min(AnimatedBoundsMin, FVector3f(BodyBounds.Min))
858           Записывает в AnimatedBoundsMax значение FVector3f::Max(AnimatedBoundsMax, FVector3f(BodyBounds.Max))
862     Иначе
864       Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumMeshBones; ++MeshBoneIndex)
866         Объявляет — const FVector3f BonePosition = FVector3f(SampledGlobalMeshPose[MeshBoneIndex].GetTranslation());
867         Записывает в AnimatedBoundsMin значение FVector3f::Min(AnimatedBoundsMin, BonePosition)
868         Записывает в AnimatedBoundsMax значение FVector3f::Max(AnimatedBoundsMax, BonePosition)
873   Записывает в Data->SequenceBounds[SequenceIndex] значение FBoxSphereBounds(FBox(FVector(AnimatedBoundsMin), FVector(AnimatedBoundsMax)))
876 Если (Owner.IsCanceled())
878   Возвращает false
882 Записывает в Data->ConservativeBounds значение AssetBounds
883 Перебор — for (const FBoxSphereBounds& Bounds : Data->SequenceBounds)
885   Записывает в Data->ConservativeBounds значение Data->ConservativeBounds + Bounds
888 Возвращает true
```

<a id="sym-1315036"></a>

## UAnimSequenceTransformProviderData::CreateDerivedDataKeyHash

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 893 · function

```
FIoHash UAnimSequenceTransformProviderData::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform)
```

AST · строки 893–926

```
895 Объявляет — FMemoryHasherBlake3 Writer;
896 Объявляет — FGuid VersionGuid(0xA3F7B2E1, 0x4D8C6F9A, 0xB84E5562, 0xC9D1E3A9);
897 Операция — Writer << VersionGuid
899 Если (IsValid(SkinnedAsset))
901   Объявляет — FString AssetHash = SkinnedAsset->BuildDerivedDataKey(TargetPlatform);
902   Операция — Writer << AssetHash
905 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < Sequences.Num(); ++SequenceIndex)
907   Операция — Writer << SequenceIndex
908   Объявляет — const FAnimSequenceTransformProviderSequence& SequenceData = Sequences[SequenceIndex];
909   Если (IsValid(SequenceData.Sequence))
911     Вызывает FAnimationUtils::EnsureAnimSequenceLoaded(*SequenceData.Sequence)
912     Объявляет — FIoHash SequenceHash = SequenceData.Sequence->GetDerivedDataKeyHash(TargetPlatform);
913     Операция — Writer << SequenceHash
917 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
921   Объявляет — FString ArmSuffix("_arm64");
922   Операция — Writer << ArmSuffix
925 Возвращает Writer.Finalize()
```

<a id="sym-1315037"></a>

## UAnimSequenceTransformProviderData::BeginCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 928 · function

```
FIoHash UAnimSequenceTransformProviderData::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

AST · строки 928–972

```
931 Если (!IsValid(SkinnedAsset))
933   Возвращает FIoHash()
937 Если (IsA<UAnimSequenceTransformProviderDataInstance>())
939   Возвращает FIoHash()
942 Объявляет — const FIoHash KeyHash = CreateDerivedDataKeyHash(TargetPlatform);
944 Если (KeyHash.IsZero() || DataKeyHash == KeyHash || DataByPlatformKeyHash.Contains(KeyHash))
946   Возвращает KeyHash
949 Если (CacheTasksByKeyHash.Contains(KeyHash))
951   Возвращает KeyHash
954 Записывает в CachedData значение {}
956 Объявляет — FAnimSequenceTransformProviderCachedData* TargetData = nullptr;
957 Если (TargetPlatform->IsRunningPlatform())
959   Записывает в DataKeyHash значение KeyHash
960   Записывает в TargetData значение &CachedData
962 Иначе
964   Записывает в TargetData значение DataByPlatformKeyHash.Emplace(KeyHash, MakeUnique<FAnimSequenceTransformProviderCachedData>()).Get()
967 Вызывает CacheTasksByKeyHash.Emplace(KeyHash, MakePimpl<FAnimSequenceTransformProviderBuildAsyncCacheTask>(KeyHash, TargetData, *this, TargetPlatform))
969 Вызывает FAnimSequenceTransformProviderCompilingManager::Get().AddProvider(this)
971 Возвращает KeyHash
```

<a id="sym-1315038"></a>

## UAnimSequenceTransformProviderData::PollCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 974 · function

```
bool UAnimSequenceTransformProviderData::PollCacheDerivedData(const FIoHash & KeyHash) const
```

AST · строки 974–987

```
976 Если (KeyHash.IsZero())
978   Возвращает true
981 Если (const TPimplPtr<FAnimSequenceTransformProviderBuildAsyncCacheTask>* Task = CacheTasksByKeyHash.Find(KeyHash))
983   Возвращает (*Task)->Poll()
986 Возвращает true
```

<a id="sym-1315039"></a>

## UAnimSequenceTransformProviderData::PollCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 989 · function

```
bool UAnimSequenceTransformProviderData::PollCacheDerivedData() const
```

AST · строки 989–999

```
991 Перебор — for (const auto& Pair : CacheTasksByKeyHash)
993   Если (!Pair.Value->Poll())
995     Возвращает false
998 Возвращает true
```

<a id="sym-1315040"></a>

## UAnimSequenceTransformProviderData::EndCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1001 · function

```
void UAnimSequenceTransformProviderData::EndCacheDerivedData(const FIoHash & KeyHash)
```

AST · строки 1001–1013

```
1003 Если (KeyHash.IsZero())
1005   Завершает вызов без значения
1008 Объявляет — TPimplPtr<FAnimSequenceTransformProviderBuildAsyncCacheTask> Task;
1009 Если (CacheTasksByKeyHash.RemoveAndCopyValue(KeyHash, Task))
1011   Вызывает Task->Wait()
```

<a id="sym-1315041"></a>

## UAnimSequenceTransformProviderData::CacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1015 · function

```
FAnimSequenceTransformProviderCachedData * UAnimSequenceTransformProviderData::CacheDerivedData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1015–1036

```
1017 Если (IsCompiling())
1019   Вызывает FAnimSequenceTransformProviderCompilingManager::Get().FinishCompilation({ this })
1022 Объявляет — const FIoHash KeyHash = BeginCacheDerivedData(TargetPlatform);
1023 Вызывает EndCacheDerivedData(KeyHash)
1025 Если (DataKeyHash == KeyHash)
1027   Возвращает &CachedData
1030 Если (TUniquePtr<FAnimSequenceTransformProviderCachedData>* Data = DataByPlatformKeyHash.Find(KeyHash))
1032   Возвращает Data->Get()
1035 Возвращает nullptr
```

<a id="sym-1315042"></a>

## UAnimSequenceTransformProviderData::FinishCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1038 · function

```
void UAnimSequenceTransformProviderData::FinishCacheDerivedData()
```

AST · строки 1038–1045

```
1040 Цикл — for (auto It = CacheTasksByKeyHash.CreateIterator(); It; ++It)
1042   Вызывает It->Value->Wait()
1043   Вызывает It.RemoveCurrent()
```

<a id="sym-1315043"></a>

## UAnimSequenceTransformProviderData::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1047 · function

```
void UAnimSequenceTransformProviderData::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1047–1051

```
1049 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
1050 Вызывает BeginCacheDerivedData(TargetPlatform)
```

<a id="sym-1315044"></a>

## UAnimSequenceTransformProviderData::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1053 · function

```
bool UAnimSequenceTransformProviderData::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 1053–1068

```
1055 Объявляет — const FIoHash KeyHash = CreateDerivedDataKeyHash(TargetPlatform);
1056 Если (KeyHash.IsZero())
1058   Возвращает true
1061 Если (PollCacheDerivedData(KeyHash))
1063   Вызывает EndCacheDerivedData(KeyHash)
1064   Возвращает true
1067 Возвращает false
```

<a id="sym-1315045"></a>

## UAnimSequenceTransformProviderData::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1070 · function

```
void UAnimSequenceTransformProviderData::ClearAllCachedCookedPlatformData()
```

AST · строки 1070–1087

```
1072 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAnimSequenceTransformProviderData::ClearAllCachedCookedPlatformData)
1074 Если (!TryCancelAsyncTasks())
1076   Вызывает FinishCacheDerivedData()
1083 Вызывает check(CacheTasksByKeyHash.IsEmpty())
1085 Вызывает DataByPlatformKeyHash.Empty()
1086 Вызывает Super::ClearAllCachedCookedPlatformData()
```

<a id="sym-1315046"></a>

## UAnimSequenceTransformProviderData::TryCancelAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1089 · function

```
bool UAnimSequenceTransformProviderData::TryCancelAsyncTasks()
```

AST · строки 1089–1118

```
1091 Объявляет — bool bHadCachedTaskForRunningPlatform = CacheTasksByKeyHash.Contains(DataKeyHash);
1093 Цикл — for (auto It = CacheTasksByKeyHash.CreateIterator(); It; ++It)
1095   Если (It->Value->Poll())
1097     Вызывает It.RemoveCurrent()
1099   Иначе
1101     Вызывает It->Value->Cancel()
1104     Если (It->Value->Poll())
1106       Вызывает It.RemoveCurrent()
1111 Если (bHadCachedTaskForRunningPlatform && !CacheTasksByKeyHash.Contains(DataKeyHash))
1114   Записывает в DataKeyHash значение FIoHash()
1117 Возвращает CacheTasksByKeyHash.IsEmpty()
```

<a id="sym-1315047"></a>

## UAnimSequenceTransformProviderData::IsAsyncTaskComplete

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1120 · function

```
bool UAnimSequenceTransformProviderData::IsAsyncTaskComplete() const
```

AST · строки 1120–1131

```
1122 Перебор — for (auto& Pair : CacheTasksByKeyHash)
1124   Если (!Pair.Value->Poll())
1126     Возвращает false
1130 Возвращает true
```

<a id="sym-1315048"></a>

## UAnimSequenceTransformProviderData::WaitForAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.cpp, строка 1133 · function

```
bool UAnimSequenceTransformProviderData::WaitForAsyncTasks(float TimeLimitSeconds)
```

AST · строки 1133–1147

```
1135 Объявляет — double StartTimeSeconds = FPlatformTime::Seconds();
1136 Перебор — for (auto& Pair : CacheTasksByKeyHash)
1139   Объявляет — const float TimeLimit = FMath::Max(0.0f, TimeLimitSeconds - static_cast<float>(FPlatformTime::Seconds() - StartTimeSeconds));
1140   Если (!Pair.Value->WaitWithTimeout(TimeLimit))
1142     Возвращает false
1146 Возвращает true
```

<a id="sym-1315049"></a>

## FAnimSequenceTransformProviderCompilingManager::Get

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 17 · prototype

```
FAnimSequenceTransformProviderCompilingManager & FAnimSequenceTransformProviderCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314993)

<a id="sym-1315050"></a>

## FAnimSequenceTransformProviderCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 22 · prototype

```
int32 FAnimSequenceTransformProviderCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314994)

Комментарий исходника

```
Returns the number of outstanding compilations.
```

<a id="sym-1315051"></a>

## FAnimSequenceTransformProviderCompilingManager::AddProvider

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 27 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::AddProvider(UAnimSequenceTransformProviderData * Provider)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314996)

Комментарий исходника

```
Queue providers to be compiled asynchronously so they are monitored.
```

<a id="sym-1315052"></a>

## FAnimSequenceTransformProviderCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 32 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::FinishCompilation(TArrayView<UAnimSequenceTransformProviderData * const> Providers)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314997)

Комментарий исходника

```
Blocks until completion of the requested providers.
```

<a id="sym-1315053"></a>

## FAnimSequenceTransformProviderCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 37 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315004)

Комментарий исходника

```
Blocks until completion of all async provider compilation.
```

<a id="sym-1315054"></a>

## FAnimSequenceTransformProviderCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 42 · prototype

```
EQueuedWorkPriority FAnimSequenceTransformProviderCompilingManager::GetBasePriority(UAnimSequenceTransformProviderData * InProvider) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314989)

Комментарий исходника

```
Returns the priority at which the given provider should be scheduled.
```

<a id="sym-1315055"></a>

## FAnimSequenceTransformProviderCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 47 · prototype

```
FQueuedThreadPool * FAnimSequenceTransformProviderCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314990)

Комментарий исходника

```
Returns the thread pool where provider compilation should be scheduled.
```

<a id="sym-1315056"></a>

## FAnimSequenceTransformProviderCompilingManager::Shutdown

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 52 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314992)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1315057"></a>

## FAnimSequenceTransformProviderCompilingManager::FAnimSequenceTransformProviderCompilingManager

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 57 · prototype

```
FAnimSequenceTransformProviderCompilingManager::FAnimSequenceTransformProviderCompilingManager()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314984)

<a id="sym-1315058"></a>

## FAnimSequenceTransformProviderCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 59 · prototype

```
FName FAnimSequenceTransformProviderCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314986)

<a id="sym-1315059"></a>

## FAnimSequenceTransformProviderCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 60 · prototype

```
FTextFormat FAnimSequenceTransformProviderCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314987)

<a id="sym-1315060"></a>

## FAnimSequenceTransformProviderCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 61 · prototype

```
TArrayView<FName> FAnimSequenceTransformProviderCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314988)

<a id="sym-1315061"></a>

## FAnimSequenceTransformProviderCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 62 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315008)

<a id="sym-1315062"></a>

## FAnimSequenceTransformProviderCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 64 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::PostCompilation(UAnimSequenceTransformProviderData * Provider)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315006)

<a id="sym-1315063"></a>

## FAnimSequenceTransformProviderCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 65 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::PostCompilation(TArrayView<UAnimSequenceTransformProviderData * const> Providers)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315005)

<a id="sym-1315064"></a>

## FAnimSequenceTransformProviderCompilingManager::ProcessProviders

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 67 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::ProcessProviders(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315007)

<a id="sym-1315065"></a>

## FAnimSequenceTransformProviderCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 68 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314995)

<a id="sym-1315066"></a>

## FAnimSequenceTransformProviderCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderCompiler.h, строка 70 · prototype

```
void FAnimSequenceTransformProviderCompilingManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314985)

<a id="sym-1315067"></a>

## FAnimSequenceTrackPackedData::Serialize

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 43 · function

```
void FAnimSequenceTrackPackedData::Serialize(FArchive & Ar)
```

AST · строки 43–163

```
45 Объявляет — constexpr auto MakeBitMask = [](uint32 Bits) -> uint32 { return (Bits >= 32) ? 0xffffffffu : ((1u << Bits) - 1u); };
47 Объявляет — constexpr uint32 SequenceIndexBits = 20;
48 Объявляет — constexpr uint32 SequenceIndexMask = MakeBitMask(SequenceIndexBits);
50 Объявляет — constexpr uint32 LoopModeShift = SequenceIndexBits;
51 Объявляет — constexpr uint32 LoopModeBits = 1;
52 Объявляет — constexpr uint32 LoopModeMask = MakeBitMask(LoopModeBits);
54 Объявляет — constexpr uint32 AutoPlayShift = LoopModeShift + LoopModeBits;
55 Объявляет — constexpr uint32 AutoPlayBits = 1;
56 Объявляет — constexpr uint32 AutoPlayMask = MakeBitMask(AutoPlayBits);
58 Объявляет — constexpr uint32 BlendSpaceShift = AutoPlayShift + AutoPlayBits;
59 Объявляет — constexpr uint32 BlendSpaceBits = 1;
60 Объявляет — constexpr uint32 BlendSpaceMask = MakeBitMask(BlendSpaceBits);
62 Объявляет — uint32 PackedBits;
64 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AnimSequenceTransformProviderLayers)
66   Если (Ar.IsSaving())
68     Записывает в PackedBits значение (SequenceIndex & SequenceIndexMask) | ((LoopMode & LoopModeMask) << LoopModeShift) | ((bAutoPlay & AutoPlayMask) << AutoPlayShift) | ((bBlendSpace & BlendSpaceMask) << BlendSpaceShift)
75   Операция — Ar << PackedBits
77   Если (Ar.IsLoading())
79     Записывает в SequenceIndex значение PackedBits & SequenceIndexMask
80     Записывает в LoopMode значение (PackedBits >> LoopModeShift) & LoopModeMask
81     Записывает в bAutoPlay значение (PackedBits >> AutoPlayShift) & AutoPlayMask
82     Записывает в bBlendSpace значение (PackedBits >> BlendSpaceShift) & BlendSpaceMask
83     Записывает в PatchFlags значение static_cast<uint32>(EAnimSequenceTrackPatchFlags::All)
86   Если (Ar.IsLoading() && bBlendSpace)
88     Вызывает FMemory::Memzero(&BlendSpace, sizeof(BlendSpace))
91   Если (bBlendSpace)
93     Операция — Ar << BlendSpace.Position
94     Операция — Ar << BlendSpace.PlayRate.Encoded
95     Операция — Ar << BlendSpace.BlendPosition[0].Encoded
96     Операция — Ar << BlendSpace.BlendPosition[1].Encoded
97     Операция — Ar << BlendSpace.BlendSpaceIndex
99   Иначе
99     Если (bAutoPlay)
101       Операция — Ar << Auto.Position
102       Операция — Ar << Auto.PlayRate.Encoded
104     Иначе
106       Операция — Ar << Manual.Position
109   Операция — Ar << BlendTime.Encoded
110   Операция — Ar << LayerWeight.Encoded
112 Иначе
114   Операция — Ar << PackedBits
115   Записывает в SequenceIndex значение PackedBits & SequenceIndexMask
116   Записывает в LoopMode значение (PackedBits >> LoopModeShift) & LoopModeMask
117   Записывает в bAutoPlay значение (PackedBits >> AutoPlayShift) & AutoPlayMask
118   Записывает в bBlendSpace значение 0
119   Записывает в PatchFlags значение static_cast<uint32>(EAnimSequenceTrackPatchFlags::All)
121   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AnimSequenceTrackTimestamps)
123     Если (bAutoPlay)
125       Операция — Ar << Auto.Position
126       Объявляет — float LegacyPlayRate;
127       Операция — Ar << LegacyPlayRate
128       Записывает в Auto.PlayRate значение FFloat16(LegacyPlayRate)
129       Объявляет — float LegacyBlendTime;
130       Операция — Ar << LegacyBlendTime
131       Записывает в BlendTime значение FFloat16(LegacyBlendTime)
133     Иначе
135       Операция — Ar << Manual.Position
136       Объявляет — float LegacyPreviousPosition;
137       Операция — Ar << LegacyPreviousPosition
140   Иначе
142     Объявляет — float Position;
143     Операция — Ar << Position
145     Если (bAutoPlay)
147       Записывает в Auto.Position значение Position
148       Объявляет — float LegacyPlayRate;
149       Операция — Ar << LegacyPlayRate
150       Записывает в Auto.PlayRate значение FFloat16(LegacyPlayRate)
151       Объявляет — float LegacyBlendTime;
152       Операция — Ar << LegacyBlendTime
153       Записывает в BlendTime значение FFloat16(LegacyBlendTime)
155     Иначе
157       Записывает в Manual.Position значение Position
158       Объявляет — float LegacyPreviousPosition;
159       Операция — Ar << LegacyPreviousPosition
```

<a id="sym-1315068"></a>

## FAnimSequenceTrackPackedData::Serialize::__anonb29e2d660102

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 45 · function

```
uint32 FAnimSequenceTrackPackedData::Serialize::__anonb29e2d660102(uint32 Bits)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает (Bits >= 32) ? 0xffffffffu : ((1u << Bits) - 1u)
```

<a id="sym-1315069"></a>

## FAnimSequenceTrackRenderData::Patch

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 167 · function

```
void FAnimSequenceTrackRenderData::Patch(const FAnimSequenceTrackPackedData & Data,double WorldTime,bool bWasActive)
```

AST · строки 167–206

```
169 Если (!bWasActive)
171   Записывает в bHasPreviousPosition значение false
175 Если (Data.GetPatchFlags() != EAnimSequenceTrackPatchFlags::None && Data.GetPatchFlags() != EAnimSequenceTrackPatchFlags::All)
177   Если (EnumHasAnyFlags(Data.GetPatchFlags(), EAnimSequenceTrackPatchFlags::PlayRate))
179     Вызывает Source.SetPlayRate(Data.GetPlayRate(), WorldTime)
180     Вызывает Target.SetPlayRate(Data.GetPlayRate(), WorldTime)
183   Если (EnumHasAnyFlags(Data.GetPatchFlags(), EAnimSequenceTrackPatchFlags::LoopMode))
185     Вызывает Source.SetLoopMode(Data.GetLoopMode())
186     Вызывает Target.SetLoopMode(Data.GetLoopMode())
189 Иначе
191   Если (Data.GetBlendTime() <= 0.0f || !bWasActive || !CVarAnimSequenceTransformProviderBlending.GetValueOnRenderThread())
193     Записывает в Source значение Data
195   Иначе
195     Если (BlendWeight.GetFloat() > 0.0f)
197       Записывает в Source значение Target
200   Записывает в BlendWeight значение FFloat16(0.0f)
201   Записывает в Target значение Data
204 Вызывает Source.ResetPatchFlags()
205 Вызывает Target.ResetPatchFlags()
```

<a id="sym-1315070"></a>

## FAnimSequenceTrackRenderData::Tick

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 208 · function

```
void FAnimSequenceTrackRenderData::Tick(float DeltaTime,double WorldTime)
```

AST · строки 208–236

```
210 Если (Target.IsBlendSpace())
212   Объявляет — const FVector2f BlendPos = Target.GetBlendSpacePosition();
213   Записывает в PreviousBlendSpacePosition[0] значение FFloat16(BlendPos.X)
214   Записывает в PreviousBlendSpacePosition[1] значение FFloat16(BlendPos.Y)
216 Записывает в PreviousTimePosition значение Target.GetTimePosition(WorldTime)
217 Записывает в PreviousBlendWeight значение BlendWeight
218 Записывает в bHasPreviousPosition значение true
220 Объявляет — const float BlendTimeValue = Target.GetBlendTime();
222 Если (BlendTimeValue > 0.0f && BlendWeight.GetFloat() < 1.0f && CVarAnimSequenceTransformProviderBlending.GetValueOnRenderThread())
224   Объявляет — const float NewBlendWeight = BlendWeight.GetFloat() + DeltaTime / BlendTimeValue;
226   Если (NewBlendWeight >= 1.0f)
228     Записывает в BlendWeight значение FFloat16(0.0f)
229     Записывает в Source значение Target
231   Иначе
233     Записывает в BlendWeight значение FFloat16(NewBlendWeight)
```

<a id="sym-1315071"></a>

## FAnimSequenceTransformProviderRenderData::~FAnimSequenceTransformProviderRenderData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 240 · function

```
FAnimSequenceTransformProviderRenderData::~FAnimSequenceTransformProviderRenderData()
```

AST · строки 240–243

```
242 Вызывает check(Proxies.Num() == 0)
```

<a id="sym-1315072"></a>

## FAnimSequenceTransformProviderRenderData::InsertProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 245 · function

```
void FAnimSequenceTransformProviderRenderData::InsertProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

Передаёт управление Proxies.FindOrAdd с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает Proxies.FindOrAdd(Proxy)
```

<a id="sym-1315073"></a>

## FAnimSequenceTransformProviderRenderData::RemoveProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 250 · function

```
void FAnimSequenceTransformProviderRenderData::RemoveProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

Передаёт управление Proxies.Remove с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает Proxies.Remove(Proxy)
```

<a id="sym-1315074"></a>

## FAnimSequenceTransformProviderRenderData::Patch

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 255 · function

```
void FAnimSequenceTransformProviderRenderData::Patch(TArray<FAnimSequenceTrackPool::FPatch> && InPatches,TArray<FAnimSequenceTransformProviderRenderLayer> && InLayers,double WorldTime)
```

AST · строки 255–296

```
257 Вызывает check(!InLayers.IsEmpty())
258 Вызывает check(InPatches.Num() == InLayers.Num())
259 Вызывает check(InLayers.Num() <= MAX_ANIM_SEQUENCE_LAYERS)
260 Вызывает Layers.SetNum(InLayers.Num())
261 Записывает в MeshSpaceMask значение 0
262 Записывает в LayerModeMask значение 0
264 Цикл — for (int32 LayerIndex = 0; LayerIndex < Layers.Num(); LayerIndex++)
266   Записывает в Layers[LayerIndex].Layer значение InLayers[LayerIndex].Layer
267   Записывает в Layers[LayerIndex].Weight значение InLayers[LayerIndex].Weight
269   Если (Layers[LayerIndex].Layer.bMeshSpaceRotation)
271     Обновляет MeshSpaceMask операцией |= с (1u << LayerIndex)
274   Объявляет — const uint32 Mode = Layers[LayerIndex].Layer.BlendMode == EAnimSequenceTransformProviderLayerBlendMode::Additive ? SKINNING_LAYER_MODE_ADDITIVE : SKINNING_LAYER_MODE_OVERRIDE;
275   Обновляет LayerModeMask операцией |= с (Mode << (LayerIndex * SKINNING_LAYER_MODE_BITS_PER_LAYER))
278 Если (InPatches[0].GetNumTracks() != Layers[0].Tracks.GetNumTracks())
280   Перебор — for (FInstancedSkinningSceneExtensionProxy* Proxy : Proxies)
282     Вызывает Proxy->SetUniqueAnimationCount(InPatches[0].GetNumTracks())
286 Цикл — for (int32 LayerIndex = 0; LayerIndex < InPatches.Num(); LayerIndex++)
288   Если (InPatches[LayerIndex].GetNumTracks() > 0)
290     Вызывает Layers[LayerIndex].Tracks.Patch<FAnimSequenceTrackPackedData>(MoveTemp(InPatches[LayerIndex]), [WorldTime](FAnimSequenceTrackRenderData& Dst, const FAnimSequenceTrackPackedData& Src, bool bWasActive, int32 Index) { Dst.Patch(Src, WorldTime, bWasActive); })
```

<a id="sym-1315075"></a>

## FAnimSequenceTransformProviderRenderData::Patch::__anonb29e2d660202

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 291 · function

```
FAnimSequenceTransformProviderRenderData::Patch::__anonb29e2d660202(FAnimSequenceTrackRenderData& Dst, const FAnimSequenceTrackPackedData& Src, bool bWasActive, int32 Index)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [WorldTime]
292 Вызывает Dst.Patch(Src, WorldTime, bWasActive)
```

<a id="sym-1315076"></a>

## FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 300 · function

```
FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy(TConstArrayView<FAnimSequenceTransformProviderSequence> InSequences,FInstancedSkinningSceneExtensionProxy * InSceneExtensionProxy)
```

AST · строки 300–320

```
301 Инициализирует — : Sequences(InSequences) , RenderData(new FAnimSequenceTransformProviderRenderData()) , SceneExtensionProxy(InSceneExtensionProxy) , bOwnsRenderData(true)
306 Объявляет — FAnimSequenceTransformProviderRenderLayer& BaseLayer = RenderData->Layers.Emplace_GetRef();
307 Вызывает BaseLayer.Tracks.Reserve(Sequences.Num())
309 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < Sequences.Num(); ++SequenceIndex)
311   Объявляет — const FAnimSequenceTransformProviderSequence& Sequence = Sequences[SequenceIndex];
313   Объявляет — FAnimSequenceTrackAutoPlayData Data;
314   Записывает в Data.SequenceIndex значение SequenceIndex
315   Записывает в Data.Position значение Sequence.Position
316   Записывает в Data.PlayRate значение Sequence.PlayRate
318   Вызывает BaseLayer.Tracks.AllocateTrack(FAnimSequenceTrackPackedData::Pack(Data, 0.0))
```

<a id="sym-1315077"></a>

## FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 322 · function

```
FAnimSequenceTransformProviderProxy::FAnimSequenceTransformProviderProxy(TConstArrayView<FAnimSequenceTransformProviderSequence> InSequences,FInstancedSkinningSceneExtensionProxy * InSceneExtensionProxy,FAnimSequenceTransformProviderRenderData & InRenderData)
```

AST · строки 322–327

```
323 Инициализирует — : Sequences(InSequences) , RenderData(&InRenderData) , SceneExtensionProxy(InSceneExtensionProxy)
326 Пустое тело функции.
```

<a id="sym-1315078"></a>

## FAnimSequenceTransformProviderProxy::~FAnimSequenceTransformProviderProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 329 · function

```
FAnimSequenceTransformProviderProxy::~FAnimSequenceTransformProviderProxy()
```

AST · строки 329–335

```
331 Если (bOwnsRenderData)
333   Операция — delete RenderData
```

<a id="sym-1315079"></a>

## FAnimSequenceTransformProviderProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 337 · function

```
void FAnimSequenceTransformProviderProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

AST · строки 337–350

```
339 Если (RenderData)
341   Вызывает RenderData->InsertProxy(SceneExtensionProxy)
344 Записывает в AnimSequenceTransformProvider значение Scene.GetAnimSequenceTransformProvider()
346 Если (AnimSequenceTransformProvider)
348   Вызывает AnimSequenceTransformProvider->RegisterProxy(this)
```

<a id="sym-1315080"></a>

## FAnimSequenceTransformProviderProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 352 · function

```
void FAnimSequenceTransformProviderProxy::DestroyRenderThreadResources()
```

AST · строки 352–364

```
354 Если (RenderData)
356   Вызывает RenderData->RemoveProxy(SceneExtensionProxy)
359 Если (AnimSequenceTransformProvider)
361   Вызывает AnimSequenceTransformProvider->UnregisterProxy(this)
362   Записывает в AnimSequenceTransformProvider значение nullptr
```

<a id="sym-1315081"></a>

## UAnimSequenceTransformProviderData::IsEnabled

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 368 · function

```
bool UAnimSequenceTransformProviderData::IsEnabled() const
```

AST · строки 368–384

```
370 Если (Sequences.IsEmpty())
372   Возвращает false
375 Перебор — for (const FAnimSequenceTransformProviderSequence& Sequence : Sequences)
377   Если (Sequence.Sequence == nullptr)
379     Возвращает false
383 Возвращает true
```

<a id="sym-1315082"></a>

## UAnimSequenceTransformProviderData::GetTransformProviderID

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 386 · function

```
const FGuid & UAnimSequenceTransformProviderData::GetTransformProviderID() const
```

Границы Ctags · строки 386–390

```
388 Объявляет — static FGuid AnimSequenceProviderId(ANIM_SEQUENCE_GPU_TRANSFORM_PROVIDER_GUID);
389 Возвращает AnimSequenceProviderId
```

<a id="sym-1315083"></a>

## UAnimSequenceTransformProviderData::GetUniqueAnimationCount

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 392 · function

```
uint32 UAnimSequenceTransformProviderData::GetUniqueAnimationCount() const
```

Возвращает результат Sequences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает Sequences.Num()
```

<a id="sym-1315084"></a>

## UAnimSequenceTransformProviderData::UsesSkeletonBatching

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 397 · function

```
bool UAnimSequenceTransformProviderData::UsesSkeletonBatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 397–400

```
399 Возвращает false
```

<a id="sym-1315085"></a>

## UAnimSequenceTransformProviderData::HasAnimationBounds

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 402 · function

```
bool UAnimSequenceTransformProviderData::HasAnimationBounds() const
```

Результат определяет оператор > для левого операнда CachedData.ConservativeBounds.SphereRadius и правого операнда 0.0f.

AST · строки 402–405

```
404 Возвращает CachedData.ConservativeBounds.SphereRadius > 0.0f
```

<a id="sym-1315086"></a>

## UAnimSequenceTransformProviderData::GetAnimationBounds

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 407 · function

```
bool UAnimSequenceTransformProviderData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

AST · строки 407–415

```
409 Если (CachedData.ConservativeBounds.SphereRadius > 0.0f)
411   Записывает в OutBounds значение CachedData.ConservativeBounds
412   Возвращает true
414 Возвращает false
```

<a id="sym-1315087"></a>

## UAnimSequenceTransformProviderData::IsCompiling

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 417 · function

```
bool UAnimSequenceTransformProviderData::IsCompiling() const
```

AST · строки 417–424

```
419 Ветка препроцессора — #if WITH_EDITOR
420   Возвращает CacheTasksByKeyHash.Num() > 0
421   Ветка препроцессора — #else
422     Возвращает false
```

<a id="sym-1315088"></a>

## UAnimSequenceTransformProviderData::GetSkinningDataOffset

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 426 · function

```
uint32 UAnimSequenceTransformProviderData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

AST · строки 426–435

```
428 Объявляет — const uint32 AnimationIndex = InstanceData.AnimationIndex;
429 Если (AnimationIndex < uint32(Sequences.Num()))
431   Возвращает AnimationIndex * 2u
434 Возвращает 0u
```

<a id="sym-1315089"></a>

## UAnimSequenceTransformProviderData::BeginDestroy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 437 · function

```
void UAnimSequenceTransformProviderData::BeginDestroy()
```

AST · строки 437–441

```
439 Вызывает DestroyFence.BeginFence()
440 Вызывает Super::BeginDestroy()
```

<a id="sym-1315090"></a>

## UAnimSequenceTransformProviderData::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 443 · function

```
bool UAnimSequenceTransformProviderData::IsReadyForFinishDestroy()
```

AST · строки 443–458

```
445 Если (!Super::IsReadyForFinishDestroy())
447   Возвращает false
450 Ветка препроцессора — #if WITH_EDITOR
451   Если (!TryCancelAsyncTasks())
453     Возвращает false
457 Возвращает DestroyFence.IsFenceComplete()
```

<a id="sym-1315091"></a>

## UAnimSequenceTransformProviderData::IsValidFor

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 460 · function

```
bool UAnimSequenceTransformProviderData::IsValidFor(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

AST · строки 460–575

```
462 Если (!SkinnedAsset || !ExtensionProxy->GetSkinnedAsset())
464   Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: null skinned asset for provider '%ls'", *GetPathName())
465   Возвращает false
468 Если (SkinnedAsset != ExtensionProxy->GetSkinnedAsset())
470   Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: SkinnedAsset '%ls' in provider '%ls' doesn't match SkinnedAsset on InstancedSkinnedMesh: '%ls'", *SkinnedAsset->GetPathName(), *GetPathName(), *ExtensionProxy->GetSkinnedAsset()->GetPathName())
472   Возвращает false
475 Объявляет — const FSkeletalMeshRenderData* RenderData = SkinnedAsset->GetResourceForRendering();
476 Если (!RenderData || !RenderData->HasUnifiedBoneMap())
478   Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: SkinnedAsset '%ls' in provider '%ls' requires 'Optimize for Instancing' enabled on the skeletal mesh in the build settings.", *SkinnedAsset->GetPathName(), *GetPathName())
480   Возвращает false
486 Объявляет — const FSkeletalMeshObject* MeshObject = ExtensionProxy->GetMeshObject();
487 Если (MeshObject && MeshObject->IsNaniteMesh())
489   Если (!RenderData->LODRenderData.IsValidIndex(0) || RenderData->LODRenderData[0].RequiredBones.IsEmpty())
491     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Nanite skinned asset '%ls' in provider '%ls' is missing LOD 0 render data. Nanite ASTP requires LOD 0 to be loaded (set MinLodLevel = 0).", *SkinnedAsset->GetPathName(), *GetPathName())
493     Возвращает false
497 Объявляет — const bool bHasMeshSpaceLayer = Layers.ContainsByPredicate([](const FAnimSequenceTransformProviderLayer& Layer) { return Layer.bMeshSpaceRotation; });
498 Объявляет — const int32 MaxBonesPerGroup = bHasMeshSpaceLayer ? SKINNING_MAX_BONES_PER_GROUP_MESHSPACE : SKINNING_MAX_BONES_PER_GROUP;
499 Объявляет — const int32 MinLODLevel = ExtensionProxy->GetMeshObject() ? ExtensionProxy->GetMeshObject()->MinLODLevel : 0;
500 Цикл — for (int32 LODIndex = MinLODLevel; LODIndex < RenderData->LODRenderData.Num(); ++LODIndex)
502   Если (RenderData->LODRenderData[LODIndex].RequiredBones.Num() > MaxBonesPerGroup)
504     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: SkinnedAsset '%ls' in provider '%ls' LOD %d has %d bones which exceeds the maximum of %d%ls.", *SkinnedAsset->GetPathName(), *GetPathName(), LODIndex, RenderData->LODRenderData[LODIndex].RequiredBones.Num(), MaxBonesPerGroup, bHasMeshSpaceLayer ? TEXT(" (reduced due to mesh-space rotation layer)") : TEXT(""))
507     Возвращает false
511 Перебор — for (const FAnimSequenceTransformProviderSequence& Sequence : Sequences)
513   Если (Sequence.Sequence == nullptr)
515     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Invalid null sequence in provider '%ls' for skinned asset '%ls'", *GetPathName(), *SkinnedAsset->GetPathName())
518     Возвращает false
521   Объявляет — const USkeleton* SourceSkeleton = Sequence.Sequence->GetSkeleton();
522   Объявляет — const USkeleton* TargetSkeleton = SkinnedAsset->GetSkeleton();
524   Если (SourceSkeleton == nullptr)
526     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Sequence '%ls' has no skeleton, cannot use with skinned asset '%ls'", *Sequence.Sequence->GetPathName(), *SkinnedAsset->GetPathName())
529     Возвращает false
532   Если (TargetSkeleton == nullptr)
534     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Skinned asset '%ls' has no skeleton, cannot use with sequence '%ls'", *SkinnedAsset->GetPathName(), *Sequence.Sequence->GetPathName())
537     Возвращает false
540   Если (SourceSkeleton != TargetSkeleton)
542     Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
544     Если (!SkeletonRemapping.IsValid())
546       Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Incompatible skeletons: sequence '%ls' uses skeleton '%ls', but skinned asset '%ls' uses skeleton '%ls' with no valid remapping", *Sequence.Sequence->GetPathName(), *SourceSkeleton->GetPathName(), *SkinnedAsset->GetPathName(), *TargetSkeleton->GetPathName())
551       Возвращает false
556 Цикл — for (int32 BlendSpaceIndex = 0; BlendSpaceIndex < BlendSpaces.Num(); BlendSpaceIndex++)
558   Объявляет — const UBlendSpace* BlendSpace = BlendSpaces[BlendSpaceIndex].BlendSpace;
559   Если (!BlendSpace)
561     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Null blend space at index %d in provider '%ls'", BlendSpaceIndex, *GetPathName())
563     Возвращает false
566   Если (BlendSpace->GetBlendSamples().IsEmpty())
568     Вызывает UE_LOGF(LogAnimation, Warning, "AnimSequenceTransformProvider: Blend space '%ls' at index %d in provider '%ls' has no samples.", *BlendSpace->GetPathName(), BlendSpaceIndex, *GetPathName())
570     Возвращает false
574 Возвращает true
```

<a id="sym-1315092"></a>

## UAnimSequenceTransformProviderData::IsValidFor::__anonb29e2d660302

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 497 · function

```
UAnimSequenceTransformProviderData::IsValidFor::__anonb29e2d660302(const FAnimSequenceTransformProviderLayer& Layer)
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — []
497 Возвращает Layer.bMeshSpaceRotation
```

<a id="sym-1315093"></a>

## UAnimSequenceTransformProviderData::CreateRenderProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 577 · function

```
FTransformProviderRenderProxy * UAnimSequenceTransformProviderData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy) const
```

AST · строки 577–584

```
579 Если (IsValidFor(SceneExtensionProxy))
581   Возвращает new FAnimSequenceTransformProviderProxy(Sequences, SceneExtensionProxy)
583 Возвращает nullptr
```

<a id="sym-1315094"></a>

## UAnimSequenceTransformProviderData::GetSequencePlayLength

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 586 · function

```
float UAnimSequenceTransformProviderData::GetSequencePlayLength(int32 SequenceIndex) const
```

AST · строки 586–593

```
588 Если (Sequences.IsValidIndex(SequenceIndex) && Sequences[SequenceIndex].Sequence)
590   Возвращает Sequences[SequenceIndex].Sequence->GetPlayLength()
592 Возвращает 0.0f
```

<a id="sym-1315095"></a>

## AnimSequenceTrackTime::GetTimeScale

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 597 · function

```
float AnimSequenceTrackTime::GetTimeScale()
```

AST · строки 597–601

```
599 Объявляет — static const auto* CVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.AnimSequenceTransformProvider.TimeScale"));
600 Возвращает CVar ? CVar->GetValueOnAnyThread() : 1.0f
```

<a id="sym-1315096"></a>

## AnimSequenceTrackTime::GetTime

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 611 · function

```
double AnimSequenceTrackTime::GetTime(UWorld * World)
```

AST · строки 611–622

```
613 Если (World)
615   Если (GTimeCache.Frame != GFrameCounter || GTimeCache.World != World)
617     Записывает в GTimeCache значение { World, GFrameCounter, World->GetTimeSeconds() * GetTimeScale() }
619   Возвращает GTimeCache.WorldTime
621 Возвращает FGameTime::GetTimeSinceAppStart().GetWorldTimeSeconds()
```

<a id="sym-1315097"></a>

## UAnimSequenceTransformProviderData::GetWorldTime

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 625 · function

```
double UAnimSequenceTransformProviderData::GetWorldTime() const
```

AST · строки 625–632

```
627 Ветка препроцессора — #if WITH_ENGINE
628   Возвращает AnimSequenceTrackTime::GetTime(GetWorld())
629   Ветка препроцессора — #else
630     Возвращает 0.0
```

<a id="sym-1315098"></a>

## UAnimSequenceTransformProviderData::GetRootTransformProvider

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 634 · function

```
UTransformProviderData * UAnimSequenceTransformProviderData::GetRootTransformProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 634–637

```
636 Возвращает this
```

<a id="sym-1315099"></a>

## UAnimSequenceTransformProviderData::ForEachReferencingProvider

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 640 · function

```
void UAnimSequenceTransformProviderData::ForEachReferencingProvider(TFunctionRef<bool (const UAnimSequenceTransformProviderData *)> Predicate,TFunctionRef<void (UAnimSequenceTransformProviderData *)> Action)
```

AST · строки 640–667

```
644 Вызывает ForEachObjectOfClass(UAnimSequenceTransformProviderData::StaticClass(), [&Predicate, &Action](UObject* Obj) { UAnimSequenceTransformProviderData* Provider = CastChecked<UAnimSequenceTransformProviderData>(Obj); if (!Predicate(Provider)) { return; } Action(Provider); if (UAnimSequenceTransformProviderDataInstance* Instance = Cast<UAnimSequenceTransformProviderDataInstance>(Provider)) { Instance->InitLayerPools(); } for (UInstancedSkinnedMeshComponent* Component : FObjectCacheContextScope().GetContext().GetInstancedSkinnedMeshComponents(Provider)) { if (Component && IsValid(Component)) { Component->MarkRenderStateDirty(); } } })
```

<a id="sym-1315100"></a>

## UAnimSequenceTransformProviderData::ForEachReferencingProvider::__anonb29e2d660402

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 645 · function

```
UAnimSequenceTransformProviderData::ForEachReferencingProvider::__anonb29e2d660402(UObject* Obj)
```

Лямбда AST · строки 645–666

```
644 Захват лямбды — [&Predicate, &Action]
646 Объявляет — UAnimSequenceTransformProviderData* Provider = CastChecked<UAnimSequenceTransformProviderData>(Obj);
647 Если (!Predicate(Provider))
649   Завершает вызов без значения
652 Вызывает Action(Provider)
654 Если (UAnimSequenceTransformProviderDataInstance* Instance = Cast<UAnimSequenceTransformProviderDataInstance>(Provider))
656   Вызывает Instance->InitLayerPools()
659 Перебор — for (UInstancedSkinnedMeshComponent* Component : FObjectCacheContextScope().GetContext().GetInstancedSkinnedMeshComponents(Provider))
661   Если (Component && IsValid(Component))
663     Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1315101"></a>

## UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 669 · function

```
void UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 669–688

```
671 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
673 Если (Layers.IsEmpty())
675   Вызывает Layers.Emplace()
678 Записывает в Layers[0] значение FAnimSequenceTransformProviderLayer()
680 Если (Layers.Num() > MAX_ANIM_SEQUENCE_LAYERS)
682   Вызывает Layers.SetNum(MAX_ANIM_SEQUENCE_LAYERS)
685 Вызывает UAnimSequenceTransformProviderData::ForEachReferencingProvider( [this](const UAnimSequenceTransformProviderData* Provider) { return Provider->GetLayerStack() == this; }, [this](UAnimSequenceTransformProviderData* Provider) { Provider->Layers = Layers; })
```

<a id="sym-1315102"></a>

## UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty::__anonb29e2d660502

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 686 · function

```
UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty::__anonb29e2d660502(const UAnimSequenceTransformProviderData* Provider)
```

Лямбда AST · строки 686–686

```
686 Захват лямбды — [this]
686 Возвращает Provider->GetLayerStack() == this
```

<a id="sym-1315103"></a>

## UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty::__anonb29e2d660602

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 687 · function

```
UAnimSequenceTransformProviderLayerStack::PostEditChangeProperty::__anonb29e2d660602(UAnimSequenceTransformProviderData* Provider)
```

Лямбда AST · строки 687–687

```
687 Захват лямбды — [this]
687 Записывает в Provider->Layers значение Layers
```

<a id="sym-1315104"></a>

## UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 690 · function

```
void UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 690–697

```
692 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
694 Вызывает UAnimSequenceTransformProviderData::ForEachReferencingProvider( [this](const UAnimSequenceTransformProviderData* Provider) { return Provider->SequenceList == this; }, [this](UAnimSequenceTransformProviderData* Provider) { Provider->Sequences = Sequences; })
```

<a id="sym-1315105"></a>

## UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty::__anonb29e2d660702

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 695 · function

```
UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty::__anonb29e2d660702(const UAnimSequenceTransformProviderData* Provider)
```

Лямбда AST · строки 695–695

```
695 Захват лямбды — [this]
695 Возвращает Provider->SequenceList == this
```

<a id="sym-1315106"></a>

## UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty::__anonb29e2d660802

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 696 · function

```
UAnimSequenceTransformProviderSequenceList::PostEditChangeProperty::__anonb29e2d660802(UAnimSequenceTransformProviderData* Provider)
```

Лямбда AST · строки 696–696

```
696 Захват лямбды — [this]
696 Записывает в Provider->Sequences значение Sequences
```

<a id="sym-1315107"></a>

## UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 699 · function

```
void UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 699–706

```
701 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
703 Вызывает UAnimSequenceTransformProviderData::ForEachReferencingProvider( [this](const UAnimSequenceTransformProviderData* Provider) { return Provider->BlendSpaceList == this; }, [this](UAnimSequenceTransformProviderData* Provider) { Provider->BlendSpaces = BlendSpaces; })
```

<a id="sym-1315108"></a>

## UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty::__anonb29e2d660902

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 704 · function

```
UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty::__anonb29e2d660902(const UAnimSequenceTransformProviderData* Provider)
```

Лямбда AST · строки 704–704

```
704 Захват лямбды — [this]
704 Возвращает Provider->BlendSpaceList == this
```

<a id="sym-1315109"></a>

## UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty::__anonb29e2d660a02

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 705 · function

```
UAnimSequenceTransformProviderBlendSpaceList::PostEditChangeProperty::__anonb29e2d660a02(UAnimSequenceTransformProviderData* Provider)
```

Лямбда AST · строки 705–705

```
705 Захват лямбды — [this]
705 Записывает в Provider->BlendSpaces значение BlendSpaces
```

<a id="sym-1315110"></a>

## UAnimSequenceTransformProviderData::Serialize

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 709 · function

```
void UAnimSequenceTransformProviderData::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 709–746

```
711 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
712 Вызывает Super::Serialize(Ar)
714 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AnimSequenceTransformProviderBounds)
716   Если (Ar.IsFilterEditorOnly() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData())
718     Ветка препроцессора — #if WITH_EDITOR
719       Если (Ar.IsCooking())
721         Если (FAnimSequenceTransformProviderCachedData* DataPtr = CacheDerivedData(Ar.CookingTarget()))
723           Операция — Ar << *DataPtr
725         Иначе
727           Объявляет — FAnimSequenceTransformProviderCachedData EmptyData;
728           Операция — Ar << EmptyData
731       Фрагмент с неоднозначным синтаксисом — else
734     Операция — Ar << CachedData
739 Если (Ar.IsLoading())
741   Если (Layers.IsEmpty())
743     Вызывает Layers.Emplace()
```

<a id="sym-1315111"></a>

## UAnimSequenceTransformProviderData::PostLoad

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 748 · function

```
void UAnimSequenceTransformProviderData::PostLoad()
```

AST · строки 748–780

```
750 Вызывает Super::PostLoad()
752 Ветка препроцессора — #if WITH_EDITORONLY_DATA
755   Если (SequenceList)
757     Вызывает SequenceList->ConditionalPostLoad()
758     Записывает в Sequences значение SequenceList->GetSequences()
761   Если (LayerStack)
763     Вызывает LayerStack->ConditionalPostLoad()
764     Записывает в Layers значение LayerStack->GetLayers()
767   Если (BlendSpaceList)
769     Вызывает BlendSpaceList->ConditionalPostLoad()
770     Записывает в BlendSpaces значение BlendSpaceList->GetBlendSpaces()
774 Ветка препроцессора — #if WITH_EDITOR
775   Если (FApp::CanEverRender() && CachedData.SequenceBounds.IsEmpty())
777     Вызывает BeginCacheDerivedData(GetTargetPlatformManagerRef().GetRunningTargetPlatform())
```

<a id="sym-1315112"></a>

## UAnimSequenceTransformProviderData::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 784 · function

```
void UAnimSequenceTransformProviderData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 784–848

```
786 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
788 Если (!IsTemplate() && !FUObjectThreadContext::Get().IsRoutingPostLoad)
790   Вызывает MarkPackageDirty()
794 Ветка препроцессора — #if WITH_EDITORONLY_DATA
795   Если (SequenceList)
797     Записывает в Sequences значение SequenceList->GetSequences()
800   Если (LayerStack)
802     Записывает в Layers значение LayerStack->GetLayers()
805   Если (BlendSpaceList)
807     Записывает в BlendSpaces значение BlendSpaceList->GetBlendSpaces()
812 Если (Layers.IsEmpty())
814   Вызывает Layers.Emplace()
818 Записывает в Layers[0] значение FAnimSequenceTransformProviderLayer()
821 Если (Layers.Num() > MAX_ANIM_SEQUENCE_LAYERS)
823   Вызывает Layers.SetNum(MAX_ANIM_SEQUENCE_LAYERS)
826 Вызывает ForEachObjectOfClass(UAnimSequenceTransformProviderDataInstance::StaticClass(), [this](UObject* Obj) { if (UAnimSequenceTransformProviderDataInstance* Provider = Cast<UAnimSequenceTransformProviderDataInstance>(Obj)) { if (Provider->GetRootTransformProvider() == this) { Provider->SetParentProvider(this); } } })
837 Вызывает BeginCacheDerivedData(GetTargetPlatformManagerRef().GetRunningTargetPlatform())
840 Объявляет — FObjectCacheContextScope ObjectCacheScope;
841 Перебор — for (UInstancedSkinnedMeshComponent* Component : ObjectCacheScope.GetContext().GetInstancedSkinnedMeshComponents(this))
843   Если (Component && IsValid(Component))
845     Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1315113"></a>

## UAnimSequenceTransformProviderData::PostEditChangeProperty::__anonb29e2d660b02

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 827 · function

```
UAnimSequenceTransformProviderData::PostEditChangeProperty::__anonb29e2d660b02(UObject* Obj)
```

Лямбда AST · строки 827–835

```
826 Захват лямбды — [this]
828 Если (UAnimSequenceTransformProviderDataInstance* Provider = Cast<UAnimSequenceTransformProviderDataInstance>(Obj))
830   Если (Provider->GetRootTransformProvider() == this)
832     Вызывает Provider->SetParentProvider(this)
```

<a id="sym-1315114"></a>

## UAnimSequenceTransformProviderData::CreateFromAnimBankData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 850 · function

```
UAnimSequenceTransformProviderData * UAnimSequenceTransformProviderData::CreateFromAnimBankData(UAnimBankData * InAnimBankData)
```

AST · строки 850–906

```
852 Если (!InAnimBankData)
854   Возвращает nullptr
857 Объявляет — UPackage* Package = InAnimBankData->GetOutermost();
858 Объявляет — const FString NewAssetName = InAnimBankData->GetName() + TEXT("_ASTP");
859 Объявляет — const FString NewAssetPath = FPackageName::GetLongPackagePath(Package->GetName()) / NewAssetName;
861 Если (StaticFindObject(UAnimSequenceTransformProviderData::StaticClass(), nullptr, *NewAssetPath))
863   Вызывает UE_LOGF(LogAnimation, Warning, "CreateFromAnimBankData: Asset already exists at %ls", *NewAssetPath)
864   Возвращает nullptr
867 Объявляет — UPackage* NewPackage = CreatePackage(*NewAssetPath);
868 Если (!NewPackage)
870   Возвращает nullptr
873 Объявляет — UAnimSequenceTransformProviderData* NewProviderData = NewObject<UAnimSequenceTransformProviderData>(NewPackage, *NewAssetName, RF_Public | RF_Standalone);
875 Если (!NewProviderData)
877   Возвращает nullptr
880 Перебор — for (const FAnimBankItem& BankItem : InAnimBankData->AnimBankItems)
882   Объявляет — FAnimSequenceTransformProviderSequence Sequence;
883   Если (BankItem.BankAsset)
885     Если (!NewProviderData->SkinnedAsset)
887       Записывает в NewProviderData->SkinnedAsset значение BankItem.BankAsset->Asset
890     Объявляет — const TArray<FAnimBankSequence>& BankSequences = BankItem.BankAsset->Sequences;
891     Если (BankSequences.IsValidIndex(BankItem.SequenceIndex))
893       Объявляет — const FAnimBankSequence& BankSequence = BankSequences[BankItem.SequenceIndex];
894       Записывает в Sequence.Sequence значение BankSequence.Sequence
895       Записывает в Sequence.PlayRate значение BankSequence.PlayRate
896       Записывает в Sequence.Position значение BankSequence.Position
899   Вызывает NewProviderData->Sequences.Add(Sequence)
902 Вызывает NewProviderData->Layers.Emplace()
903 Вызывает NewProviderData->MarkPackageDirty()
904 Вызывает FAssetRegistryModule::AssetCreated(NewProviderData)
905 Возвращает NewProviderData
```

<a id="sym-1315115"></a>

## UAnimSequenceTransformProviderData::CreateFromAnimBank

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 908 · function

```
UAnimSequenceTransformProviderData * UAnimSequenceTransformProviderData::CreateFromAnimBank(UAnimBank * InAnimBank)
```

AST · строки 908–952

```
910 Если (!InAnimBank)
912   Возвращает nullptr
915 Объявляет — UPackage* Package = InAnimBank->GetOutermost();
916 Объявляет — const FString NewAssetName = InAnimBank->GetName() + TEXT("_ASTP");
917 Объявляет — const FString NewAssetPath = FPackageName::GetLongPackagePath(Package->GetName()) / NewAssetName;
919 Если (StaticFindObject(UAnimSequenceTransformProviderData::StaticClass(), nullptr, *NewAssetPath))
921   Вызывает UE_LOGF(LogAnimation, Warning, "CreateFromAnimBankData: Asset already exists at %ls", *NewAssetPath)
922   Возвращает nullptr
925 Объявляет — UPackage* NewPackage = CreatePackage(*NewAssetPath);
926 Если (!NewPackage)
928   Возвращает nullptr
931 Объявляет — UAnimSequenceTransformProviderData* NewProviderData = NewObject<UAnimSequenceTransformProviderData>(NewPackage, *NewAssetName, RF_Public | RF_Standalone);
933 Если (!NewProviderData)
935   Возвращает nullptr
938 Перебор — for (const FAnimBankSequence& BankSequence : InAnimBank->Sequences)
940   Объявляет — FAnimSequenceTransformProviderSequence Sequence;
941   Записывает в Sequence.Sequence значение BankSequence.Sequence
942   Записывает в Sequence.PlayRate значение BankSequence.PlayRate
943   Записывает в Sequence.Position значение BankSequence.Position
944   Вызывает NewProviderData->Sequences.Add(Sequence)
947 Записывает в NewProviderData->SkinnedAsset значение InAnimBank->Asset
948 Вызывает NewProviderData->Layers.Emplace()
949 Вызывает NewProviderData->MarkPackageDirty()
950 Вызывает FAssetRegistryModule::AssetCreated(NewProviderData)
951 Возвращает NewProviderData
```

<a id="sym-1315116"></a>

## UAnimSequenceTransformProviderData::IsDataValid

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 954 · function

```
EDataValidationResult UAnimSequenceTransformProviderData::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 954–1125

```
956 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
958 Если (SkinnedAsset)
960   Объявляет — const FSkeletalMeshRenderData* RenderData = SkinnedAsset->GetResourceForRendering();
961   Если (RenderData)
963     Если (!RenderData->HasUnifiedBoneMap())
965       Вызывает Context.AddError(FText::Format(LOCTEXT("NoUnifiedBoneMap", "AnimSequenceTransformProvider {0} requires 'Optimize for Instancing' on skinned asset {1}. It can be enabled in the skeletal mesh build settings."), FText::FromString(GetPathName()), FText::FromString(SkinnedAsset->GetPathName()) ))
970       Записывает в Result значение EDataValidationResult::Invalid
973     Объявляет — const bool bHasMeshSpaceLayer = Layers.ContainsByPredicate([](const FAnimSequenceTransformProviderLayer& Layer) { return Layer.bMeshSpaceRotation; });
974     Объявляет — const int32 MaxBonesPerGroup = bHasMeshSpaceLayer ? SKINNING_MAX_BONES_PER_GROUP_MESHSPACE : SKINNING_MAX_BONES_PER_GROUP;
975     Перебор — for (const FSkeletalMeshLODRenderData& LODData : RenderData->LODRenderData)
977       Если (LODData.RequiredBones.Num() > MaxBonesPerGroup)
979         Вызывает Context.AddWarning(FText::Format(LOCTEXT("TooManyBones", "AnimSequenceTransformProvider {0} skinned asset {1} LOD has {2} bones which exceeds the maximum of {3}.{4}"), FText::FromString(GetPathName()), FText::FromString(SkinnedAsset->GetPathName()), FText::AsNumber(LODData.RequiredBones.Num()), FText::AsNumber(MaxBonesPerGroup), bHasMeshSpaceLayer ? LOCTEXT("MeshSpaceNote", " Limit is reduced due to mesh-space rotation layer.") : FText::GetEmpty() ))
987         Выходит из ближайшего цикла или switch — break;
993 Перебор — for (const FAnimSequenceTransformProviderSequence& Sequence : Sequences)
995   Если (Sequence.Sequence == nullptr)
997     Вызывает Context.AddError(FText::Format(LOCTEXT("NullSequence", "AnimSequenceTransformProvider {0} invalid null sequence."), FText::FromString(GetPathName()) ))
1001     Записывает в Result значение EDataValidationResult::Invalid
1002     Переходит к следующей итерации — continue;
1005   Объявляет — const FFrameRate SampleRate = Sequence.Sequence->GetSamplingFrameRate();
1006   Объявляет — const int32 NumFrames = SampleRate.AsFrameTime(Sequence.Sequence->GetPlayLength()).RoundToFrame().Value;
1007   Если (NumFrames > SKINNING_MAX_KEY_INDEX)
1009     Вызывает Context.AddWarning(FText::Format(LOCTEXT("TooManyFrames", "AnimSequenceTransformProvider {0} sequence {1} has {2} frames which exceeds the maximum of {3}. Frames will be clamped."), FText::FromString(GetPathName()), FText::FromString(Sequence.Sequence->GetPathName()), FText::AsNumber(NumFrames), FText::AsNumber(SKINNING_MAX_KEY_INDEX) ))
1018   Объявляет — const USkeleton* SourceSkeleton = Sequence.Sequence->GetSkeleton();
1020   Если (SourceSkeleton == nullptr)
1022     Вызывает Context.AddError(FText::Format(LOCTEXT("NullSourceSkeleton", "AnimSequenceTransformProvider {0} sequence {1} has a null skeleton."), FText::FromString(GetPathName()), FText::FromString(Sequence.Sequence->GetPathName()) ))
1027     Записывает в Result значение EDataValidationResult::Invalid
1028     Переходит к следующей итерации — continue;
1031   Если (SkinnedAsset)
1033     Объявляет — const USkeleton* TargetSkeleton = SkinnedAsset->GetSkeleton();
1035     Если (TargetSkeleton == nullptr)
1037       Вызывает Context.AddError(FText::Format(LOCTEXT("NullTargetSkeleton", "AnimSequenceTransformProvider {0} skinned mesh {1} has a null skeleton."), FText::FromString(GetPathName()), FText::FromString(SkinnedAsset->GetPathName()) ))
1042       Записывает в Result значение EDataValidationResult::Invalid
1043       Переходит к следующей итерации — continue;
1046     Если (SourceSkeleton != TargetSkeleton)
1048       Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
1050       Если (!SkeletonRemapping.IsValid())
1052         Вызывает Context.AddError(FText::Format(LOCTEXT("IncompatibleSkeletons", "AnimSequenceTransformProvider {0} Incompatible skeletons: sequence {1} uses skeleton {2}, but skinned asset {3} uses skeleton {4} with no valid remapping."), FText::FromString(GetPathName()), FText::FromString(Sequence.Sequence->GetPathName()), FText::FromString(SourceSkeleton->GetPathName()), FText::FromString(SkinnedAsset->GetPathName()) ))
1059         Записывает в Result значение EDataValidationResult::Invalid
1060         Переходит к следующей итерации — continue;
1066 Цикл — for (int32 BlendSpaceIndex = 0; BlendSpaceIndex < BlendSpaces.Num(); BlendSpaceIndex++)
1068   Объявляет — const UBlendSpace* BlendSpace = BlendSpaces[BlendSpaceIndex].BlendSpace;
1069   Если (!BlendSpace)
1071     Вызывает Context.AddError(FText::Format(LOCTEXT("NullBlendSpace", "AnimSequenceTransformProvider {0} has a null blend space at index {1}."), FText::FromString(GetPathName()), FText::AsNumber(BlendSpaceIndex) ))
1076     Записывает в Result значение EDataValidationResult::Invalid
1077     Переходит к следующей итерации — continue;
1080   Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
1081   Если (Samples.IsEmpty())
1083     Вызывает Context.AddError(FText::Format(LOCTEXT("EmptyBlendSpace", "AnimSequenceTransformProvider {0} blend space {1} at index {2} has no samples."), FText::FromString(GetPathName()), FText::FromString(BlendSpace->GetPathName()), FText::AsNumber(BlendSpaceIndex) ))
1089     Записывает в Result значение EDataValidationResult::Invalid
1090     Переходит к следующей итерации — continue;
1093   Перебор — for (const FBlendSample& Sample : Samples)
1095     Объявляет — const UAnimSequence* SampleSequence = Cast<UAnimSequence>(Sample.Animation);
1096     Если (!SampleSequence)
1098       Переходит к следующей итерации — continue;
1101     Объявляет — bool bFound = false;
1102     Перебор — for (const FAnimSequenceTransformProviderSequence& Seq : Sequences)
1104       Если (Seq.Sequence == SampleSequence)
1106         Записывает в bFound значение true
1107         Выходит из ближайшего цикла или switch — break;
1111     Если (!bFound)
1113       Вызывает Context.AddError(FText::Format(LOCTEXT("BlendSpaceSampleNotInSequences", "AnimSequenceTransformProvider {0} blend space {1} sample sequence {2} is not in the Sequences array."), FText::FromString(GetPathName()), FText::FromString(BlendSpace->GetPathName()), FText::FromString(SampleSequence->GetPathName()) ))
1119       Записывает в Result значение EDataValidationResult::Invalid
1124 Возвращает Result
```

<a id="sym-1315117"></a>

## UAnimSequenceTransformProviderData::IsDataValid::__anonb29e2d660c02

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 973 · function

```
UAnimSequenceTransformProviderData::IsDataValid::__anonb29e2d660c02(const FAnimSequenceTransformProviderLayer& Layer)
```

Лямбда AST · строки 973–973

```
973 Захват лямбды — []
973 Возвращает Layer.bMeshSpaceRotation
```

<a id="sym-1315118"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::FPlaybackTracker

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1134 · function

```
UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::FPlaybackTracker(int32 InNumLayers)
```

AST · строки 1134–1136

```
1135 Инициализирует — : NumLayers(InNumLayers)
1136 Пустое тело функции.
```

<a id="sym-1315119"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::SetSourceData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1138 · function

```
void UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::SetSourceData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackPackedData & Current,float InBlendTime,double WorldTime)
```

AST · строки 1138–1174

```
1140 Объявляет — const int32 RequiredSize = (TrackIndex + 1) * NumLayers;
1141 Если (States.Num() < RequiredSize)
1143   Записывает в NumTracks значение TrackIndex + 1
1144   Вызывает States.SetNum(RequiredSize)
1147 Объявляет — FBlendState& State = GetState(TrackIndex, LayerIndex);
1149 Если (State.BlendStartTime < 0.0)
1151   Записывает в State.BlendStartTime значение 0.0
1152   Завершает вызов без значения
1155 Если (InBlendTime > 0.0f)
1157   Если (Current.IsManual())
1159     Записывает в State.ManualPosition значение Current.GetManualPosition()
1161   Иначе
1163     Записывает в State.ReferenceTimestamp значение Current.GetReferenceTimestamp()
1166   Записывает в State.PlayRate значение FFloat16(Current.GetPlayRate())
1167   Записывает в State.SequenceIndex значение Current.IsBlendSpace() ? 0 : Current.GetSequenceIndex()
1168   Записывает в State.LoopMode значение static_cast<uint32>(Current.GetLoopMode())
1169   Записывает в State.bAutoPlay значение Current.IsAutoPlay()
1170   Записывает в State.bBlendSpace значение Current.IsBlendSpace()
1171   Записывает в State.BlendStartTime значение WorldTime
1172   Записывает в State.BlendTime значение FFloat16(InBlendTime)
```

<a id="sym-1315120"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::GetPosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1176 · function

```
FAnimSequenceTrackPosition UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::GetPosition(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackPackedData & CurrentTarget,double WorldTime,TConstArrayView<FAnimSequenceTransformProviderSequence> InSequences) const
```

AST · строки 1176–1217

```
1183 Объявляет — FAnimSequenceTrackPosition Result;
1184 Записывает в Result.TargetPosition значение DerivePosition(CurrentTarget, WorldTime, InSequences)
1186 Если (!IsValidIndex(TrackIndex, LayerIndex))
1188   Записывает в Result.SourcePosition значение Result.TargetPosition
1189   Возвращает Result
1192 Объявляет — const FBlendState& State = GetState(TrackIndex, LayerIndex);
1194 Если (State.BlendStartTime >= 0.0)
1196   Объявляет — const float BlendTimeValue = State.BlendTime.GetFloat();
1197   Объявляет — const float Elapsed = static_cast<float>(WorldTime - State.BlendStartTime);
1198   Записывает в Result.BlendWeight значение (BlendTimeValue > 0.0f) ? FMath::Clamp(Elapsed / BlendTimeValue, 0.0f, 1.0f) : 0.0f
1199   Записывает в Result.BlendTime значение BlendTimeValue
1201   Если (Result.IsBlending())
1203     Записывает в Result.SourcePosition значение DerivePosition(State, WorldTime, InSequences)
1205   Иначе
1207     Записывает в Result.SourcePosition значение Result.TargetPosition
1208     Записывает в Result.BlendWeight значение 0.0f
1211 Иначе
1213   Записывает в Result.SourcePosition значение Result.TargetPosition
1216 Возвращает Result
```

<a id="sym-1315121"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::GetState

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1236 · function

```
FBlendState & UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::GetState(int32 TrackIndex,int32 LayerIndex)
```

Границы Ctags · строки 1236–1239

```
1238 Возвращает States[TrackIndex * NumLayers + LayerIndex]
```

<a id="sym-1315122"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::GetState

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1241 · function

```
const FBlendState & UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::GetState(int32 TrackIndex,int32 LayerIndex) const
```

Границы Ctags · строки 1241–1244

```
1243 Возвращает States[TrackIndex * NumLayers + LayerIndex]
```

<a id="sym-1315123"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::IsValidIndex

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1246 · function

```
bool UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::IsValidIndex(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1246–1250

```
1248 Объявляет — const int32 Index = TrackIndex * NumLayers + LayerIndex;
1249 Возвращает Index >= 0 && Index < States.Num()
```

<a id="sym-1315124"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::DerivePosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1252 · function

```
float UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::DerivePosition(const FAnimSequenceTrackPackedData & Data,double WorldTime,TConstArrayView<FAnimSequenceTransformProviderSequence> InSequences)
```

AST · строки 1252–1270

```
1254 Если (Data.IsBlendSpace())
1256   Возвращает static_cast<float>(Data.GetTimePosition(WorldTime))
1259 Объявляет — const int32 SequenceIndex = Data.GetSequenceIndex();
1261 Если (!InSequences.IsValidIndex(SequenceIndex) || !InSequences[SequenceIndex].Sequence)
1263   Возвращает 0.0f
1266 Возвращает FAnimSequenceTrackPackedData::WrapPosition( Data.GetLoopMode(), Data.GetTimePosition(WorldTime), InSequences[SequenceIndex].Sequence->GetPlayLength())
```

<a id="sym-1315125"></a>

## UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::DerivePosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1272 · function

```
float UAnimSequenceTransformProviderDataInstance::FPlaybackTracker::DerivePosition(const FBlendState & State,double WorldTime,TConstArrayView<FAnimSequenceTransformProviderSequence> InSequences) const
```

AST · строки 1272–1296

```
1274 Если (State.bAutoPlay || State.bBlendSpace)
1276   Объявляет — const double RawPosition = (WorldTime - State.ReferenceTimestamp) * State.PlayRate.GetFloat();
1278   Если (State.bBlendSpace)
1281     Возвращает static_cast<float>(RawPosition)
1284   Если (InSequences.IsValidIndex(State.SequenceIndex) && InSequences[State.SequenceIndex].Sequence)
1286     Возвращает FAnimSequenceTrackPackedData::WrapPosition( static_cast<EAnimSequenceTrackLoopMode>(State.LoopMode), RawPosition, InSequences[State.SequenceIndex].Sequence->GetPlayLength())
1292   Возвращает static_cast<float>(RawPosition)
1295 Возвращает State.ManualPosition
```

<a id="sym-1315126"></a>

## UAnimSequenceTransformProviderDataInstance::CreateAnimSequenceTransformProviderDataInstance

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1305 · function

```
UAnimSequenceTransformProviderDataInstance * UAnimSequenceTransformProviderDataInstance::CreateAnimSequenceTransformProviderDataInstance(UAnimSequenceTransformProviderData * ProviderData,UInstancedSkinnedMeshComponent * Owner)
```

AST · строки 1305–1315

```
1307 Если (IsValid(ProviderData) && IsValid(Owner))
1309   Объявляет — UAnimSequenceTransformProviderDataInstance* AnimSequenceInstance = NewObject<UAnimSequenceTransformProviderDataInstance>(Owner);
1310   Вызывает AnimSequenceInstance->SetParentProvider(ProviderData)
1311   Возвращает AnimSequenceInstance
1314 Возвращает nullptr
```

<a id="sym-1315127"></a>

## UAnimSequenceTransformProviderDataInstance::SetParentProvider

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1317 · function

```
void UAnimSequenceTransformProviderDataInstance::SetParentProvider(UAnimSequenceTransformProviderData * ProviderData)
```

AST · строки 1317–1334

```
1319 Вызывает check(ProviderData)
1320 Записывает в ParentProvider значение ProviderData
1321 Записывает в SkinnedAsset значение ProviderData->SkinnedAsset
1322 Записывает в Sequences значение ProviderData->Sequences
1323 Записывает в Layers значение ProviderData->Layers
1324 Записывает в BlendSpaces значение ProviderData->BlendSpaces
1325 Записывает в bEnableBlendTracking значение ProviderData->bEnableBlendTracking
1327 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1328   Записывает в SequenceList значение ProviderData->SequenceList
1329   Записывает в LayerStack значение ProviderData->LayerStack
1330   Записывает в BlendSpaceList значение ProviderData->BlendSpaceList
1333 Вызывает InitLayerPools()
```

<a id="sym-1315128"></a>

## UAnimSequenceTransformProviderDataInstance::IsEnabled

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1336 · function

```
bool UAnimSequenceTransformProviderDataInstance::IsEnabled() const
```

AST · строки 1336–1339

```
1338 Возвращает !TrackPools.IsEmpty() && TrackPools[0].GetNumTracks() != 0 && Super::IsEnabled()
```

<a id="sym-1315129"></a>

## UAnimSequenceTransformProviderDataInstance::GetUniqueAnimationCount

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1341 · function

```
uint32 UAnimSequenceTransformProviderDataInstance::GetUniqueAnimationCount() const
```

AST · строки 1341–1344

```
1343 Возвращает !TrackPools.IsEmpty() ? TrackPools[0].GetNumTracks() : 0
```

<a id="sym-1315130"></a>

## UAnimSequenceTransformProviderDataInstance::GetSkinningDataOffset

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1346 · function

```
uint32 UAnimSequenceTransformProviderDataInstance::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

AST · строки 1346–1355

```
1348 Объявляет — const uint32 AnimationIndex = InstanceData.AnimationIndex;
1349 Если (!TrackPools.IsEmpty() && AnimationIndex < uint32(TrackPools[0].GetNumTracks()))
1351   Возвращает AnimationIndex * 2u
1354 Возвращает 0u
```

<a id="sym-1315131"></a>

## UAnimSequenceTransformProviderDataInstance::HasAnimationBounds

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1357 · function

```
bool UAnimSequenceTransformProviderDataInstance::HasAnimationBounds() const
```

AST · строки 1357–1360

```
1359 Возвращает ParentProvider && ParentProvider->HasAnimationBounds()
```

<a id="sym-1315132"></a>

## UAnimSequenceTransformProviderDataInstance::GetAnimationBounds

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1362 · function

```
bool UAnimSequenceTransformProviderDataInstance::GetAnimationBounds(uint32 TrackIndex,FRenderBounds & OutBounds) const
```

AST · строки 1362–1369

```
1364 Если (!ParentProvider)
1366   Возвращает false
1368 Возвращает ParentProvider->GetAnimationBounds(TrackIndex, OutBounds)
```

<a id="sym-1315133"></a>

## UAnimSequenceTransformProviderDataInstance::GetRootTransformProvider

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1371 · function

```
UTransformProviderData * UAnimSequenceTransformProviderDataInstance::GetRootTransformProvider()
```

AST · строки 1371–1374

```
1373 Возвращает ParentProvider
```

<a id="sym-1315134"></a>

## UAnimSequenceTransformProviderDataInstance::IsCompiling

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1376 · function

```
bool UAnimSequenceTransformProviderDataInstance::IsCompiling() const
```

AST · строки 1376–1384

```
1378 Если (ParentProvider && ParentProvider->IsCompiling())
1380   Возвращает true
1383 Возвращает Super::IsCompiling()
```

<a id="sym-1315135"></a>

## UAnimSequenceTransformProviderDataInstance::CreateRenderProxy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1386 · function

```
FTransformProviderRenderProxy * UAnimSequenceTransformProviderDataInstance::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy) const
```

AST · строки 1386–1393

```
1388 Если (IsValidFor(SceneExtensionProxy))
1390   Возвращает new FAnimSequenceTransformProviderProxy(Sequences, SceneExtensionProxy, *RenderData)
1392 Возвращает nullptr
```

<a id="sym-1315136"></a>

## UAnimSequenceTransformProviderDataInstance::BeginDestroy

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1395 · function

```
void UAnimSequenceTransformProviderDataInstance::BeginDestroy()
```

AST · строки 1395–1405

```
1397 Вызывает ENQUEUE_RENDER_COMMAND(AnimSequenceDataInstanceRelease)([RenderData = MoveTemp(RenderData)](FRHICommandList&) mutable { // Move destruction onto the render thread. })
1402 Вызывает PlaybackTracker.Reset()
1404 Вызывает Super::BeginDestroy()
```

<a id="sym-1315137"></a>

## UAnimSequenceTransformProviderDataInstance::BeginDestroy::__anonb29e2d660e02

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1398 · function

```
UAnimSequenceTransformProviderDataInstance::BeginDestroy::__anonb29e2d660e02(FRHICommandList&)
```

Лямбда AST · строки 1398–1400

```
1397 Захват лямбды — [RenderData = MoveTemp(RenderData)]
1398 Пустое тело функции.
```

<a id="sym-1315138"></a>

## UAnimSequenceTransformProviderDataInstance::MarkOwnerRenderStateDirty

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1407 · function

```
void UAnimSequenceTransformProviderDataInstance::MarkOwnerRenderStateDirty()
```

AST · строки 1407–1424

```
1409 Если (bPendingRenderStateDirty)
1411   Завершает вызов без значения
1414 Если (!CachedOwnerComponent)
1416   Записывает в CachedOwnerComponent значение GetTypedOuter<UInstancedSkinnedMeshComponent>()
1419 Если (CachedOwnerComponent)
1421   Вызывает CachedOwnerComponent->MarkRenderInstancesDirty()
1422   Записывает в bPendingRenderStateDirty значение true
```

<a id="sym-1315139"></a>

## UAnimSequenceTransformProviderDataInstance::InitLayerPools

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1426 · function

```
void UAnimSequenceTransformProviderDataInstance::InitLayerPools(bool bMarkDirty)
```

AST · строки 1426–1465

```
1428 Объявляет — const int32 NumLayers = Layers.Num();
1429 Вызывает check(NumLayers >= 1)
1431 Вызывает TrackPools.Reserve(NumLayers)
1433 Цикл с условием — while (TrackPools.Num() < NumLayers)
1435   Объявляет — FAnimSequenceTrackPool& Pool = TrackPools.Emplace_GetRef();
1437   Если (TrackPools.Num() > 1)
1439     Вызывает Pool.InitFrom(TrackPools[0], [](int32) { return FAnimSequenceTrackPackedData{}; })
1443 Цикл с условием — while (TrackPools.Num() > NumLayers)
1445   Вызывает TrackPools.Pop()
1448 Записывает в bTrackPoolsDirty значение true
1449 Вызывает BuildBlendSpaceCaches()
1452 Если (bEnableBlendTracking)
1454   Записывает в PlaybackTracker значение MakePimpl<FPlaybackTracker>(Layers.Num())
1456 Иначе
1458   Вызывает PlaybackTracker.Reset()
1461 Если (bMarkDirty)
1463   Вызывает MarkOwnerRenderStateDirty()
```

<a id="sym-1315140"></a>

## UAnimSequenceTransformProviderDataInstance::InitLayerPools::__anonb29e2d660f02

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1439 · function

```
UAnimSequenceTransformProviderDataInstance::InitLayerPools::__anonb29e2d660f02(int32)
```

Лямбда AST · строки 1439–1439

```
1439 Захват лямбды — []
1439 Возвращает FAnimSequenceTrackPackedData{}
```

<a id="sym-1315141"></a>

## UAnimSequenceTransformProviderDataInstance::IsValidTrackAndLayer

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1467 · function

```
bool UAnimSequenceTransformProviderDataInstance::IsValidTrackAndLayer(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1467–1470

```
1469 Возвращает TrackPools.IsValidIndex(LayerIndex) && TrackPools[LayerIndex].IsActiveIndex(TrackIndex)
```

<a id="sym-1315142"></a>

## UAnimSequenceTransformProviderDataInstance::BuildBlendSpaceCaches

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1472 · function

```
void UAnimSequenceTransformProviderDataInstance::BuildBlendSpaceCaches()
```

AST · строки 1472–1514

```
1474 Вызывает BlendSpaceCaches.SetNum(BlendSpaces.Num())
1476 Цикл — for (int32 BlendSpaceIndex = 0; BlendSpaceIndex < BlendSpaces.Num(); BlendSpaceIndex++)
1478   Объявляет — FBlendSpaceCache& Cache = BlendSpaceCaches[BlendSpaceIndex];
1479   Записывает в Cache.bValid значение false
1480   Вызывает Cache.SampleToSequenceIndex.Reset()
1482   Объявляет — const UBlendSpace* BlendSpace = BlendSpaces[BlendSpaceIndex].BlendSpace;
1483   Если (!BlendSpace)
1485     Переходит к следующей итерации — continue;
1488   Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
1489   Вызывает Cache.SampleToSequenceIndex.SetNum(Samples.Num())
1491   Объявляет — int32 NumSamplesFound = 0;
1493   Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples.Num(); SampleIndex++)
1495     Объявляет — const UAnimSequence* SampleSequence = Cast<UAnimSequence>(Samples[SampleIndex].Animation);
1496     Записывает в Cache.SampleToSequenceIndex[SampleIndex] значение INDEX_NONE
1498     Если (SampleSequence)
1500       Цикл — for (int32 SequenceIndex = 0; SequenceIndex < Sequences.Num(); SequenceIndex++)
1502         Если (Sequences[SequenceIndex].Sequence == SampleSequence)
1504           Записывает в Cache.SampleToSequenceIndex[SampleIndex] значение SequenceIndex
1505           Операция — NumSamplesFound++
1506           Выходит из ближайшего цикла или switch — break;
1512   Записывает в Cache.bValid значение (NumSamplesFound == Samples.Num())
```

<a id="sym-1315143"></a>

## UAnimSequenceTransformProviderDataInstance::ResolveBlendSpaceSamples

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1516 · function

```
void UAnimSequenceTransformProviderDataInstance::ResolveBlendSpaceSamples(FAnimSequenceTrackPackedData & Data) const
```

AST · строки 1516–1561

```
1518 Объявляет — const uint8 BlendSpaceIndex = Data.GetBlendSpaceIndex();
1520 Если (!BlendSpaceCaches.IsValidIndex(BlendSpaceIndex) || !BlendSpaceCaches[BlendSpaceIndex].bValid)
1522   Вызывает Data.SetNumSamples(0)
1523   Завершает вызов без значения
1526 Объявляет — const FBlendSpaceCache& Cache = BlendSpaceCaches[BlendSpaceIndex];
1527 Объявляет — const UBlendSpace* BlendSpace = BlendSpaces.IsValidIndex(BlendSpaceIndex) ? BlendSpaces[BlendSpaceIndex].BlendSpace.Get() : nullptr;
1528 Если (!BlendSpace)
1530   Вызывает Data.SetNumSamples(0)
1531   Завершает вызов без значения
1534 Объявляет — const FVector2f Position = Data.GetBlendSpacePosition();
1535 Объявляет — TArray<FBlendSampleData> SampleResults;
1536 Объявляет — int32 TriangulationIndex = 0;
1537 Вызывает BlendSpace->GetSamplesFromBlendInput(FVector(Position.X, Position.Y, 0.0f), SampleResults, TriangulationIndex, false)
1539 Если (SampleResults.IsEmpty())
1541   Вызывает Data.SetNumSamples(0)
1542   Завершает вызов без значения
1545 Объявляет — const int32 NumSamples = FMath::Min(SampleResults.Num(), 3);
1546 Вызывает Data.SetNumSamples(NumSamples)
1548 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
1550   Объявляет — const FBlendSampleData& Sample = SampleResults[SampleIndex];
1551   Объявляет — const int32 BlendSampleIndex = Sample.SampleDataIndex;
1553   Объявляет — uint16 SequenceIndex = 0;
1554   Если (Cache.SampleToSequenceIndex.IsValidIndex(BlendSampleIndex))
1556     Записывает в SequenceIndex значение Cache.SampleToSequenceIndex[BlendSampleIndex]
1559   Вызывает Data.SetSampleData(SampleIndex, SequenceIndex, FFloat16(Sample.GetClampedWeight()))
```

<a id="sym-1315144"></a>

## UAnimSequenceTransformProviderDataInstance::SubmitChanges

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1563 · function

```
void UAnimSequenceTransformProviderDataInstance::SubmitChanges()
```

AST · строки 1563–1646

```
1565 Вызывает check(RenderData)
1568 Объявляет — UE::TScopeLock Lock(SubmitChangesMutex);
1570 Вызывает check(TrackPools.Num() == Layers.Num())
1572 Если (bNeedsPostLoadInit)
1574   Объявляет — const double WorldTime = GetWorldTime();
1576   Перебор — for (FAnimSequenceTrackPool& Pool : TrackPools)
1578     Вызывает Pool.EnumerateActiveTracks([&](int32 TrackIndex) { Pool.GetData(TrackIndex).PostLoad(WorldTime); Pool.SetDirty(TrackIndex); })
1585   Записывает в bNeedsPostLoadInit значение false
1588 Записывает в bPendingRenderStateDirty значение false
1591 Цикл — for (int32 LayerIndex = 0; LayerIndex < TrackPools.Num(); LayerIndex++)
1593   Объявляет — FAnimSequenceTrackPool& Pool = TrackPools[LayerIndex];
1594   Вызывает Pool.EnumerateActiveTracks([&](int32 TrackIndex) { if (Pool.IsDirtyIndex(TrackIndex)) { FAnimSequenceTrackPackedData& Data = Pool.GetData(TrackIndex); if (Data.IsBlendSpace()) { ResolveBlendSpaceSamples(Data); } } })
1607 Объявляет — const int32 NumLayers = Layers.Num();
1608 Объявляет — bool bAnyDirty = bTrackPoolsDirty;
1609 Перебор — for (const FAnimSequenceTrackPool& Pool : TrackPools)
1611   Обновляет bAnyDirty операцией |= с Pool.GetNumDirtyTracks() > 0
1614 Если (bAnyDirty)
1616   Объявляет — TArray<FAnimSequenceTrackPool::FPatch> Patches;
1617   Вызывает Patches.SetNumZeroed(NumLayers)
1619   Объявляет — TArray<FAnimSequenceTransformProviderRenderLayer> PatchLayers;
1620   Вызывает PatchLayers.SetNum(NumLayers)
1622   Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; LayerIndex++)
1624     Записывает в Patches[LayerIndex] значение TrackPools[LayerIndex].Finalize([](FAnimSequenceTrackPackedData& Data) { Data.ResetPatchFlags(); })
1629     Записывает в PatchLayers[LayerIndex].Layer значение Layers[LayerIndex]
1630     Записывает в PatchLayers[LayerIndex].Weight значение Layers[LayerIndex].Weight
1633   Записывает в bTrackPoolsDirty значение false
1635   Вызывает ENQUEUE_RENDER_COMMAND(AnimSequenceDataInstanceSubmit)( [ &RenderData = *RenderData , Patches = MoveTemp(Patches) , InLayers = MoveTemp(PatchLayers) , WorldTime = GetWorldTime() ](FRHICommandList&) mutable { RenderData.Patch(MoveTemp(Patches), MoveTemp(InLayers), WorldTime); })
```

<a id="sym-1315145"></a>

## UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661002

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1579 · function

```
UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661002(int32 TrackIndex)
```

Лямбда AST · строки 1579–1582

```
1578 Захват лямбды — [&]
1580 Вызывает Pool.GetData(TrackIndex).PostLoad(WorldTime)
1581 Вызывает Pool.SetDirty(TrackIndex)
```

<a id="sym-1315146"></a>

## UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661102

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1595 · function

```
UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661102(int32 TrackIndex)
```

Лямбда AST · строки 1595–1604

```
1594 Захват лямбды — [&]
1596 Если (Pool.IsDirtyIndex(TrackIndex))
1598   Объявляет — FAnimSequenceTrackPackedData& Data = Pool.GetData(TrackIndex);
1599   Если (Data.IsBlendSpace())
1601     Вызывает ResolveBlendSpaceSamples(Data)
```

<a id="sym-1315147"></a>

## UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661202

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1625 · function

```
UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661202(FAnimSequenceTrackPackedData& Data)
```

Лямбда AST · строки 1625–1627

```
1624 Захват лямбды — []
1626 Вызывает Data.ResetPatchFlags()
```

<a id="sym-1315148"></a>

## UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661302

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1642 · function

```
UAnimSequenceTransformProviderDataInstance::SubmitChanges::__anonb29e2d661302(FRHICommandList&)
```

Лямбда AST · строки 1642–1644

```
1636 Захват лямбды — [ &RenderData = *RenderData , Patches = MoveTemp(Patches) , InLayers = MoveTemp(PatchLayers) , WorldTime = GetWorldTime() ]
1643 Вызывает RenderData.Patch(MoveTemp(Patches), MoveTemp(InLayers), WorldTime)
```

<a id="sym-1315149"></a>

## UAnimSequenceTransformProviderDataInstance::Serialize

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1648 · function

```
void UAnimSequenceTransformProviderDataInstance::Serialize(FArchive & Ar)
```

AST · строки 1648–1682

```
1650 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1651 Вызывает Super::Serialize(Ar)
1653 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AnimSequenceTransformProviderLayers)
1655   Объявляет — int32 NumLayers = TrackPools.Num();
1656   Операция — Ar << NumLayers
1658   Если (Ar.IsLoading())
1660     Вызывает TrackPools.SetNum(NumLayers)
1663   Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; LayerIndex++)
1665     Вызывает TrackPools[LayerIndex].Serialize(Ar)
1668 Иначе
1670   Объявляет — FAnimSequenceTrackPool LegacyPool;
1671   Вызывает LegacyPool.Serialize(Ar)
1673   Вызывает TrackPools.SetNum(1)
1674   Записывает в TrackPools[0] значение MoveTemp(LegacyPool)
1677 Если (Ar.IsLoading())
1679   Вызывает InitLayerPools(false)
1680   Записывает в bNeedsPostLoadInit значение true
```

<a id="sym-1315150"></a>

## UAnimSequenceTransformProviderDataInstance::SetLayerWeight

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1686 · function

```
void UAnimSequenceTransformProviderDataInstance::SetLayerWeight(int32 TrackIndex,int32 LayerIndex,float Weight)
```

AST · строки 1686–1696

```
1688 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1690   Завершает вызов без значения
1693 Вызывает TrackPools[LayerIndex].GetData(TrackIndex).SetLayerWeight(FMath::Clamp(Weight, 0.0f, 1.0f))
1694 Вызывает TrackPools[LayerIndex].SetDirty(TrackIndex)
1695 Вызывает MarkOwnerRenderStateDirty()
```

<a id="sym-1315151"></a>

## UAnimSequenceTransformProviderDataInstance::GetLayerWeight

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1698 · function

```
float UAnimSequenceTransformProviderDataInstance::GetLayerWeight(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1698–1706

```
1700 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1702   Возвращает 1.0f
1705 Возвращает TrackPools[LayerIndex].GetData(TrackIndex).GetLayerWeight()
```

<a id="sym-1315152"></a>

## UAnimSequenceTransformProviderDataInstance::AllocateTrack

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1710 · function

```
int32 UAnimSequenceTransformProviderDataInstance::AllocateTrack()
```

AST · строки 1710–1726

```
1712 Вызывает check(!TrackPools.IsEmpty())
1713 Объявляет — FAnimSequenceTrackPackedData DefaultData{};
1714 Объявляет — const int32 TrackIndex = TrackPools[0].AllocateTrack(DefaultData);
1716 Если (TrackIndex != INDEX_NONE)
1718   Цикл — for (int32 LayerIndex = 1; LayerIndex < TrackPools.Num(); LayerIndex++)
1720     Вызывает TrackPools[LayerIndex].AllocateTrackAt(TrackIndex, DefaultData)
1722   Вызывает MarkOwnerRenderStateDirty()
1725 Возвращает TrackIndex
```

<a id="sym-1315153"></a>

## UAnimSequenceTransformProviderDataInstance::DeallocateTrack

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1728 · function

```
bool UAnimSequenceTransformProviderDataInstance::DeallocateTrack(int32 TrackIndex)
```

AST · строки 1728–1743

```
1730 Объявляет — bool bDeallocated = false;
1732 Перебор — for (FAnimSequenceTrackPool& Pool : TrackPools)
1734   Обновляет bDeallocated операцией |= с Pool.DeallocateTrack(TrackIndex)
1737 Если (bDeallocated)
1739   Вызывает MarkOwnerRenderStateDirty()
1742 Возвращает bDeallocated
```

<a id="sym-1315154"></a>

## UAnimSequenceTransformProviderDataInstance::SetAutoPlayData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1745 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetAutoPlayData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackAutoPlayData & Data)
```

AST · строки 1745–1769

```
1747 Если (!TrackPools.IsValidIndex(LayerIndex) || !Sequences.IsValidIndex(Data.SequenceIndex))
1749   Возвращает false
1752 Объявляет — FAnimSequenceTrackPool& Pool = TrackPools[LayerIndex];
1754 Если (Pool.IsActiveIndex(TrackIndex))
1756   Если (PlaybackTracker)
1758     Вызывает PlaybackTracker->SetSourceData(TrackIndex, LayerIndex, Pool.GetData(TrackIndex), Data.BlendTime, GetWorldTime())
1761   Если (Pool.UpdateTrack(TrackIndex, FAnimSequenceTrackPackedData::Pack(Data, GetWorldTime())))
1763     Вызывает MarkOwnerRenderStateDirty()
1764     Возвращает true
1768 Возвращает false
```

<a id="sym-1315155"></a>

## UAnimSequenceTransformProviderDataInstance::SetManualData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1771 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetManualData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackManualData & Data)
```

AST · строки 1771–1795

```
1773 Если (!TrackPools.IsValidIndex(LayerIndex) || !Sequences.IsValidIndex(Data.SequenceIndex))
1775   Возвращает false
1778 Объявляет — FAnimSequenceTrackPool& Pool = TrackPools[LayerIndex];
1780 Если (Pool.IsActiveIndex(TrackIndex))
1782   Если (PlaybackTracker)
1784     Вызывает PlaybackTracker->SetSourceData(TrackIndex, LayerIndex, Pool.GetData(TrackIndex), Data.BlendTime, GetWorldTime())
1787   Если (Pool.UpdateTrack(TrackIndex, FAnimSequenceTrackPackedData::Pack(Data, GetSequencePlayLength(Data.SequenceIndex))))
1789     Вызывает MarkOwnerRenderStateDirty()
1790     Возвращает true
1794 Возвращает false
```

<a id="sym-1315156"></a>

## UAnimSequenceTransformProviderDataInstance::SetPlayRate

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1797 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetPlayRate(int32 TrackIndex,int32 LayerIndex,float PlayRate)
```

AST · строки 1797–1814

```
1799 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1801   Возвращает false
1804 Объявляет — FAnimSequenceTrackPackedData& Data = TrackPools[LayerIndex].GetData(TrackIndex);
1805 Если (Data.IsAutoPlay() || Data.IsBlendSpace())
1807   Вызывает Data.SetPlayRate(PlayRate, GetWorldTime())
1808   Вызывает TrackPools[LayerIndex].SetDirty(TrackIndex)
1809   Вызывает MarkOwnerRenderStateDirty()
1810   Возвращает true
1813 Возвращает false
```

<a id="sym-1315157"></a>

## UAnimSequenceTransformProviderDataInstance::GetPlayRate

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1816 · function

```
float UAnimSequenceTransformProviderDataInstance::GetPlayRate(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1816–1824

```
1818 Если (IsValidTrackAndLayer(TrackIndex, LayerIndex))
1820   Возвращает TrackPools[LayerIndex].GetData(TrackIndex).GetPlayRate()
1823 Возвращает 1.0f
```

<a id="sym-1315158"></a>

## UAnimSequenceTransformProviderDataInstance::SetLoopMode

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1826 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetLoopMode(int32 TrackIndex,int32 LayerIndex,EAnimSequenceTrackLoopMode LoopMode)
```

AST · строки 1826–1837

```
1828 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1830   Возвращает false
1833 Вызывает TrackPools[LayerIndex].GetData(TrackIndex).SetLoopMode(LoopMode)
1834 Вызывает TrackPools[LayerIndex].SetDirty(TrackIndex)
1835 Вызывает MarkOwnerRenderStateDirty()
1836 Возвращает true
```

<a id="sym-1315159"></a>

## UAnimSequenceTransformProviderDataInstance::GetLoopMode

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1839 · function

```
EAnimSequenceTrackLoopMode UAnimSequenceTransformProviderDataInstance::GetLoopMode(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1839–1847

```
1841 Если (IsValidTrackAndLayer(TrackIndex, LayerIndex))
1843   Возвращает TrackPools[LayerIndex].GetData(TrackIndex).GetLoopMode()
1846 Возвращает EAnimSequenceTrackLoopMode::Loop
```

<a id="sym-1315160"></a>

## UAnimSequenceTransformProviderDataInstance::GetSequenceIndex

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1849 · function

```
int32 UAnimSequenceTransformProviderDataInstance::GetSequenceIndex(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1849–1857

```
1851 Если (IsValidTrackAndLayer(TrackIndex, LayerIndex))
1853   Возвращает TrackPools[LayerIndex].GetData(TrackIndex).GetSequenceIndex()
1856 Возвращает INDEX_NONE
```

<a id="sym-1315161"></a>

## UAnimSequenceTransformProviderDataInstance::GetTrackMode

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1859 · function

```
EAnimSequenceTrackMode UAnimSequenceTransformProviderDataInstance::GetTrackMode(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1859–1877

```
1861 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1863   Возвращает EAnimSequenceTrackMode::Manual
1866 Объявляет — const FAnimSequenceTrackPackedData& Data = TrackPools[LayerIndex].GetData(TrackIndex);
1868 Если (Data.IsBlendSpace())
1870   Возвращает EAnimSequenceTrackMode::BlendSpace
1872 Если (Data.IsAutoPlay())
1874   Возвращает EAnimSequenceTrackMode::AutoPlay
1876 Возвращает EAnimSequenceTrackMode::Manual
```

<a id="sym-1315162"></a>

## UAnimSequenceTransformProviderDataInstance::GetPosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1879 · function

```
FAnimSequenceTrackPosition UAnimSequenceTransformProviderDataInstance::GetPosition(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1879–1914

```
1881 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1883   Возвращает {}
1886 Если (PlaybackTracker)
1888   Возвращает PlaybackTracker->GetPosition(TrackIndex, LayerIndex, TrackPools[LayerIndex].GetData(TrackIndex), GetWorldTime(), Sequences)
1892 Объявляет — FAnimSequenceTrackPosition Result;
1893 Объявляет — const FAnimSequenceTrackPackedData& Data = TrackPools[LayerIndex].GetData(TrackIndex);
1895 Если (Data.IsBlendSpace())
1898   Записывает в Result.TargetPosition значение static_cast<float>(Data.GetTimePosition(GetWorldTime()))
1900 Иначе
1902   Объявляет — const int32 SeqIndex = Data.GetSequenceIndex();
1903   Если (SeqIndex != INDEX_NONE && Sequences.IsValidIndex(SeqIndex))
1905     Записывает в Result.TargetPosition значение FAnimSequenceTrackPackedData::WrapPosition( Data.GetLoopMode(), Data.GetTimePosition(GetWorldTime()), GetSequencePlayLength(SeqIndex))
1912 Записывает в Result.SourcePosition значение Result.TargetPosition
1913 Возвращает Result
```

<a id="sym-1315163"></a>

## UAnimSequenceTransformProviderDataInstance::SetBlendSpaceData

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1916 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetBlendSpaceData(int32 TrackIndex,int32 LayerIndex,const FAnimSequenceTrackBlendSpaceData & InData)
```

AST · строки 1916–1937

```
1918 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1920   Возвращает false
1923 Объявляет — const int32 BlendSpaceIndex = InData.BlendSpaceIndex;
1924 Если (!BlendSpaces.IsValidIndex(BlendSpaceIndex) || !BlendSpaceCaches.IsValidIndex(BlendSpaceIndex) || !BlendSpaceCaches[BlendSpaceIndex].bValid || BlendSpaceCaches[BlendSpaceIndex].SampleToSequenceIndex.IsEmpty())
1926   Возвращает false
1929 Если (PlaybackTracker)
1931   Вызывает PlaybackTracker->SetSourceData(TrackIndex, LayerIndex, TrackPools[LayerIndex].GetData(TrackIndex), InData.BlendTime, GetWorldTime())
1934 Вызывает TrackPools[LayerIndex].UpdateTrack(TrackIndex, FAnimSequenceTrackPackedData::Pack(InData, GetWorldTime()))
1935 Вызывает MarkOwnerRenderStateDirty()
1936 Возвращает true
```

<a id="sym-1315164"></a>

## UAnimSequenceTransformProviderDataInstance::SetBlendSpacePosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1939 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetBlendSpacePosition(int32 TrackIndex,int32 LayerIndex,FVector2f Position)
```

AST · строки 1939–1956

```
1941 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1943   Возвращает false
1946 Объявляет — FAnimSequenceTrackPackedData& Data = TrackPools[LayerIndex].GetData(TrackIndex);
1947 Если (!Data.IsBlendSpace())
1949   Возвращает false
1952 Вызывает Data.SetBlendSpacePosition(Position)
1953 Вызывает TrackPools[LayerIndex].SetDirty(TrackIndex)
1954 Вызывает MarkOwnerRenderStateDirty()
1955 Возвращает true
```

<a id="sym-1315165"></a>

## UAnimSequenceTransformProviderDataInstance::SetManualPosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1958 · function

```
bool UAnimSequenceTransformProviderDataInstance::SetManualPosition(int32 TrackIndex,int32 LayerIndex,float Position)
```

AST · строки 1958–1981

```
1960 Если (!IsValidTrackAndLayer(TrackIndex, LayerIndex))
1962   Возвращает false
1965 Объявляет — FAnimSequenceTrackPackedData& Data = TrackPools[LayerIndex].GetData(TrackIndex);
1966 Если (!Data.IsManual())
1968   Возвращает false
1971 Объявляет — const int32 SeqIndex = Data.GetSequenceIndex();
1972 Если (SeqIndex == INDEX_NONE || !Sequences.IsValidIndex(SeqIndex))
1974   Возвращает false
1977 Вызывает Data.SetManualPosition(FAnimSequenceTrackPackedData::WrapPosition(Data.GetLoopMode(), Position, GetSequencePlayLength(SeqIndex)))
1978 Вызывает TrackPools[LayerIndex].SetDirty(TrackIndex)
1979 Вызывает MarkOwnerRenderStateDirty()
1980 Возвращает true
```

<a id="sym-1315166"></a>

## UAnimSequenceTransformProviderDataInstance::GetBlendSpacePosition

Source/Runtime/Engine/Private/Animation/AnimSequenceTransformProviderData.cpp, строка 1983 · function

```
FVector2f UAnimSequenceTransformProviderDataInstance::GetBlendSpacePosition(int32 TrackIndex,int32 LayerIndex) const
```

AST · строки 1983–1995

```
1985 Если (IsValidTrackAndLayer(TrackIndex, LayerIndex))
1987   Объявляет — const FAnimSequenceTrackPackedData& PackedData = TrackPools[LayerIndex].GetData(TrackIndex);
1988   Если (PackedData.IsBlendSpace())
1990     Возвращает PackedData.GetBlendSpacePosition()
1994 Возвращает FVector2f::ZeroVector
```

<a id="sym-1315167"></a>

## UAnimSet::UAnimSet

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 15 · function

```
UAnimSet::UAnimSet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1315168"></a>

## UAnimSet::PostLoad

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 21 · function

```
void UAnimSet::PostLoad()
```

AST · строки 21–41

```
23 Вызывает Super::PostLoad()
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Если (GetOutermost()->ContainsMap() && HasAnyFlags(RF_Standalone))
29     Вызывает ClearFlags(RF_Standalone)
31     Цикл — for(int32 i=0; i<Sequences.Num(); i++)
33       Объявляет — UAnimSequence* Seq = Sequences[i];
34       Если (Seq)
36         Вызывает Seq->ClearFlags(RF_Standalone)
```

<a id="sym-1315169"></a>

## UAnimSet::CanPlayOnSkeletalMesh

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 44 · function

```
bool UAnimSet::CanPlayOnSkeletalMesh(USkeletalMesh * SkelMesh) const
```

AST · строки 44–55

```
48 Ветка препроцессора — #if 0
51   Возвращает GetSkeletalMeshMatchRatio(SkelMesh) > 0.1f
52   Ветка препроцессора — #else
53     Возвращает true
```

<a id="sym-1315170"></a>

## UAnimSet::GetSkeletalMeshMatchRatio

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 57 · function

```
float UAnimSet::GetSkeletalMeshMatchRatio(USkeletalMesh * SkelMesh) const
```

AST · строки 57–78

```
60 Объявляет — int32 TracksMatched = 0;
61 Цикл — for(int32 i=0; i<TrackBoneNames.Num() ; i++)
63   Объявляет — const int32 BoneIndex = SkelMesh->GetRefSkeleton().FindBoneIndex( TrackBoneNames[i] );
64   Если ( BoneIndex != INDEX_NONE )
66     Операция — ++TracksMatched
71 Если ( TrackBoneNames.Num() == 0 || TracksMatched == 0 )
73   Возвращает 0.f
77 Возвращает (float)TracksMatched / float(TrackBoneNames.Num())
```

<a id="sym-1315171"></a>

## UAnimSet::FindAnimSequence

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 81 · function

```
UAnimSequence * UAnimSet::FindAnimSequence(FName SequenceName)
```

AST · строки 81–99

```
83 Объявляет — UAnimSequence* AnimSequence = NULL;
84 Ветка препроцессора — #if WITH_EDITORONLY_DATA
85   Если ( SequenceName != NAME_None )
87     Цикл — for(int32 i=0; i<Sequences.Num(); i++)
89       Если ( Sequences[i]->GetFName() == SequenceName )
91         Записывает в AnimSequence значение Sequences[i]
92         Выходит из ближайшего цикла или switch — break;
98 Возвращает AnimSequence
```

<a id="sym-1315172"></a>

## UAnimSet::GetMeshLinkupIndex

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 102 · function

```
int32 UAnimSet::GetMeshLinkupIndex(USkeletalMesh * SkelMesh)
```

AST · строки 102–130

```
105 Вызывает check(SkelMesh)
108 Объявляет — FName SkelMeshName = FName( *SkelMesh->GetPathName() );
111 Объявляет — const int32* IndexPtr = SkelMesh2LinkupCache.Find( SkelMeshName );
114 Если ( IndexPtr == NULL )
117   Объявляет — const int32 NewLinkupIndex = LinkupCache.AddZeroed();
120   Вызывает SkelMesh2LinkupCache.Add( SkelMeshName, NewLinkupIndex )
123   Объявляет — FAnimSetMeshLinkup* NewLinkup = &LinkupCache[NewLinkupIndex];
124   Вызывает NewLinkup->BuildLinkup(SkelMesh, this)
126   Возвращает NewLinkupIndex
129 Возвращает (*IndexPtr)
```

<a id="sym-1315173"></a>

## UAnimSet::ResetAnimSet

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 132 · function

```
void UAnimSet::ResetAnimSet()
```

AST · строки 132–159

```
134 Ветка препроцессора — #if WITH_EDITORONLY_DATA
136   Цикл — for(int32 i=0; i<Sequences.Num(); i++)
138     Объявляет — UAnimSequence* AnimSeq = Sequences[i];
139     Если ( AnimSeq )
141       Вызывает AnimSeq->ResetAnimation()
144   Вызывает Sequences.Empty()
145   Вызывает TrackBoneNames.Empty()
146   Вызывает LinkupCache.Empty()
147   Вызывает SkelMesh2LinkupCache.Empty()
150   Цикл — for(TObjectIterator<USkeletalMeshComponent> It;It;++It)
152     Объявляет — USkeletalMeshComponent* SkelComp = *It;
153     Если (IsValid(SkelComp) && !SkelComp->IsTemplate())
155       Вызывает SkelComp->InitAnim(true)
```

<a id="sym-1315174"></a>

## UAnimSet::RemoveAnimSequenceFromAnimSet

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 162 · function

```
bool UAnimSet::RemoveAnimSequenceFromAnimSet(UAnimSequence * AnimSeq)
```

AST · строки 162–181

```
164 Ветка препроцессора — #if WITH_EDITORONLY_DATA
165   Объявляет — int32 SequenceIndex = Sequences.Find(AnimSeq);
166   Если ( SequenceIndex != INDEX_NONE )
169     Вызывает AnimSeq->ResetAnimation()
171     Вызывает Sequences.RemoveAt(SequenceIndex, 1)
172     Если ( GIsEditor )
174       Вызывает MarkPackageDirty()
176     Возвращает true
180 Возвращает false
```

<a id="sym-1315175"></a>

## UAnimSet::ClearAllAnimSetLinkupCaches

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 183 · function

```
void UAnimSet::ClearAllAnimSetLinkupCaches()
```

AST · строки 183–213

```
185 Объявляет — double Start = FPlatformTime::Seconds();
187 Объявляет — TArray<UAnimSet*> AnimSets;
188 Объявляет — TArray<USkeletalMeshComponent*> SkelComps;
190 Цикл — for(TObjectIterator<UObject> It;It;++It)
192   Объявляет — UAnimSet* AnimSet = Cast<UAnimSet>(*It);
193   Если (IsValid(AnimSet) && !AnimSet->IsTemplate())
195     Вызывает AnimSets.Add(AnimSet)
198   Объявляет — USkeletalMeshComponent* SkelComp = Cast<USkeletalMeshComponent>(*It);
199   Если (IsValid(SkelComp) && !SkelComp->IsTemplate())
201     Вызывает SkelComps.Add(SkelComp)
206 Цикл — for(int32 i=0; i<AnimSets.Num(); i++)
208   Вызывает AnimSets[i]->LinkupCache.Empty()
209   Вызывает AnimSets[i]->SkelMesh2LinkupCache.Empty()
212 Вызывает UE_LOGF(LogAnimation, Log, "ClearAllAnimSetLinkupCaches - Took %3.2fms", (FPlatformTime::Seconds() - Start)*1000.f)
```

<a id="sym-1315176"></a>

## FAnimSetMeshLinkup::BuildLinkup

Source/Runtime/Engine/Private/Animation/AnimSet.cpp, строка 219 · function

```
void FAnimSetMeshLinkup::BuildLinkup(USkeletalMesh * InSkelMesh,UAnimSet * InAnimSet)
```

AST · строки 219–287

```
221 Объявляет — int32 const NumBones = InSkelMesh->GetRefSkeleton().GetNum();
224 Вызывает BoneToTrackTable.Empty(NumBones)
225 Вызывает BoneToTrackTable.AddUninitialized(NumBones)
228 Цикл — for (int32 i=0; i<NumBones; i++)
230   Объявляет — FName const BoneName = InSkelMesh->GetRefSkeleton().GetBoneName(i);
233   Записывает в BoneToTrackTable[i] значение InAnimSet->FindTrackWithName(BoneName)
237 Если ( InAnimSet->BoneUseAnimTranslation.Num() != InAnimSet->TrackBoneNames.Num() )
239   Объявляет — int32 const NumTracks = InAnimSet->TrackBoneNames.Num();
241   Вызывает InAnimSet->BoneUseAnimTranslation.Empty(NumTracks)
242   Вызывает InAnimSet->BoneUseAnimTranslation.AddUninitialized(NumTracks)
244   Вызывает InAnimSet->ForceUseMeshTranslation.Empty(NumTracks)
245   Вызывает InAnimSet->ForceUseMeshTranslation.AddUninitialized(NumTracks)
247   Цикл — for(int32 TrackIndex = 0; TrackIndex<NumTracks; TrackIndex++)
249     Объявляет — FName const TrackBoneName = InAnimSet->TrackBoneNames[TrackIndex];
252     Записывает в InAnimSet->BoneUseAnimTranslation[TrackIndex] значение InAnimSet->UseTranslationBoneNames.Contains(TrackBoneName)
253     Записывает в InAnimSet->ForceUseMeshTranslation[TrackIndex] значение InAnimSet->ForceMeshTranslationBoneNames.Contains(TrackBoneName)
257 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
258   Объявляет — TArray<bool> TrackUsed;
259   Вызывает TrackUsed.AddZeroed(InAnimSet->TrackBoneNames.Num())
260   Объявляет — const int32 AnimLinkupIndex = InAnimSet->GetMeshLinkupIndex( InSkelMesh );
261   Объявляет — const FAnimSetMeshLinkup& AnimLinkup = InAnimSet->LinkupCache[ AnimLinkupIndex ];
262   Цикл — for(int32 BoneIndex=0; BoneIndex<NumBones; BoneIndex++)
264     Объявляет — const int32 TrackIndex = AnimLinkup.BoneToTrackTable[BoneIndex];
266     Если ( TrackIndex == INDEX_NONE )
268       Переходит к следующей итерации — continue;
271     Если ( TrackUsed[TrackIndex] )
273       Вызывает UE_LOGF(LogAnimation, Warning, "%ls has multiple bones sharing the same track index!!!", *InAnimSet->GetFullName())
274       Цикл — for(int32 DupeBoneIndex=0; DupeBoneIndex<NumBones; DupeBoneIndex++)
276         Объявляет — const int32 DupeTrackIndex = AnimLinkup.BoneToTrackTable[DupeBoneIndex];
277         Если ( DupeTrackIndex == TrackIndex )
279           Вызывает UE_LOGF(LogAnimation, Warning, " BoneIndex: %i, BoneName: %ls, TrackIndex: %i, TrackBoneName: %ls", DupeBoneIndex, *InSkelMesh->GetRefSkeleton().GetBoneName(DupeBoneIndex).ToString(), DupeTrackIndex, *InAnimSet->TrackBoneNames[DupeTrackIndex].ToString())
284     Записывает в TrackUsed[TrackIndex] значение true
```

<a id="sym-1315177"></a>

## UAnimSingleNodeInstance::UAnimSingleNodeInstance

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 21 · function

```
UAnimSingleNodeInstance::UAnimSingleNodeInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1315178"></a>

## UAnimSingleNodeInstance::SetAnimationAsset

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 26 · function

```
void UAnimSingleNodeInstance::SetAnimationAsset(class UAnimationAsset * NewAsset,bool bInIsLooping,float InPlayRate)
```

AST с фрагментами · строки 26–97

```
28 Если (NewAsset != CurrentAsset)
30   Записывает в CurrentAsset значение NewAsset
33 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
35 Фрагмент с неоднозначным синтаксисом — if (
36 Ветка препроцессора — #if WITH_EDITOR
37   Фрагмент с неоднозначным синтаксисом — !Proxy.CanProcessAdditiveAnimations() && #endif NewAsset && NewAsset->IsValidAdditive())
41   Вызывает UE_LOGF(LogAnimation, Warning, "Setting an additive animation (%ls) on an AnimSingleNodeInstance (%ls) is not allowed. This will not function correctly in cooked builds!", *NewAsset->GetName(), *GetFullName())
44   Объявляет — USkeletalMeshComponent* MeshComponent = GetSkelMeshComponent();
45   Если (MeshComponent)
47     Если (MeshComponent->GetSkeletalMeshAsset() == nullptr)
50       Записывает в CurrentAsset значение nullptr
52     Иначе
52       Если (CurrentAsset != nullptr)
55         Если (CurrentAsset->GetSkeleton() == nullptr)
58           Записывает в CurrentAsset значение nullptr
64     Записывает в MeshComponent->ClothTeleportMode значение EClothingTeleportMode::TeleportAndReset
67   Вызывает Proxy.SetAnimationAsset(NewAsset, GetSkelMeshComponent(), bInIsLooping, InPlayRate)
72   Если (UAnimCompositeBase* CompositeBase = Cast<UAnimCompositeBase>(NewAsset))
74     Вызывает CompositeBase->InvalidateRecursiveAsset()
77   Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(NewAsset);
78   Если ( Montage!=NULL )
80     Вызывает Proxy.ReinitializeSlotNodes()
81     Если ( Montage->SlotAnimTracks.Num() > 0 )
83       Перебор — for (const FSlotAnimationTrack& SlotAnimationTrack : Montage->SlotAnimTracks)
85         Вызывает Proxy.RegisterSlotNodeWithAnimInstance(SlotAnimationTrack.SlotName)
87       Вызывает Proxy.SetMontagePreviewSlot(Montage->SlotAnimTracks[0].SlotName)
89     Вызывает RestartMontage( Montage )
90     Вызывает SetPlaying(IsPlaying())
92   Иначе
95     Вызывает StopAllMontages(0.25f)
```

<a id="sym-1315179"></a>

## UAnimSingleNodeInstance::GetAnimationAsset

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 99 · function

```
UAnimationAsset * UAnimSingleNodeInstance::GetAnimationAsset() const
```

AST · строки 99–102

```
101 Возвращает CurrentAsset
```

<a id="sym-1315180"></a>

## UAnimSingleNodeInstance::SetPreviewCurveOverride

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 104 · function

```
void UAnimSingleNodeInstance::SetPreviewCurveOverride(const FName & PoseName,float Value,bool bRemoveIfZero)
```

AST · строки 104–107

```
106 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().SetPreviewCurveOverride(PoseName, Value, bRemoveIfZero)
```

<a id="sym-1315181"></a>

## UAnimSingleNodeInstance::SetMontageLoop

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 109 · function

```
void UAnimSingleNodeInstance::SetMontageLoop(UAnimMontage * Montage,bool bIsLooping,FName StartingSection)
```

AST · строки 109–159

```
111 Вызывает check (Montage)
113 Объявляет — int32 TotalSection = Montage->CompositeSections.Num();
114 Если ( TotalSection > 0 )
116   Если (StartingSection == NAME_None)
118     Записывает в StartingSection значение Montage->CompositeSections[0].SectionName
120   Объявляет — FName FirstSection = StartingSection;
121   Объявляет — FName LastSection = StartingSection;
123   Объявляет — bool bSucceeded = false;
125   Объявляет — int32 CurSection = Montage->GetSectionIndex(FirstSection);
127   Объявляет — int32 Count = TotalSection;
128   Цикл с условием — while( Count-- > 0 )
130     Объявляет — FName NewLastSection = Montage->CompositeSections[CurSection].NextSectionName;
131     Записывает в CurSection значение Montage->GetSectionIndex(NewLastSection)
133     Если ( CurSection != INDEX_NONE )
136       Вызывает Montage_SetNextSection(LastSection, NewLastSection)
137       Записывает в LastSection значение NewLastSection
139     Иначе
141       Записывает в bSucceeded значение true
142       Выходит из ближайшего цикла или switch — break;
146   Если ( bSucceeded )
148     Если ( bIsLooping )
150       Вызывает Montage_SetNextSection(LastSection, FirstSection)
152     Иначе
154       Вызывает Montage_SetNextSection(LastSection, NAME_None)
```

<a id="sym-1315182"></a>

## UAnimSingleNodeInstance::SetMontagePreviewSlot

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 161 · function

```
void UAnimSingleNodeInstance::SetMontagePreviewSlot(FName PreviewSlot)
```

AST · строки 161–165

```
163 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
164 Вызывает Proxy.SetMontagePreviewSlot(PreviewSlot)
```

<a id="sym-1315183"></a>

## UAnimSingleNodeInstance::UpdateMontageWeightForTimeSkip

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 167 · function

```
void UAnimSingleNodeInstance::UpdateMontageWeightForTimeSkip(float TimeDifference)
```

AST · строки 167–187

```
169 Если (!ensureMsgf(TimeDifference >= 0, TEXT("Cannot update montage weights with a negative time difference [Passed in TimeDifference: %f]"), TimeDifference))
171   Записывает в TimeDifference значение 0.0f
174 Вызывает Montage_UpdateWeight(TimeDifference)
175 Если (UAnimMontage * Montage = Cast<UAnimMontage>(CurrentAsset))
177   Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
179   Вызывает UpdateMontageEvaluationData()
181   Если (Montage->SlotAnimTracks.Num() > 0)
183     Объявляет — const FName CurrentSlotNodeName = Montage->SlotAnimTracks[0].SlotName;
184     Вызывает Proxy.UpdateMontageWeightForSlot(CurrentSlotNodeName, 1.f)
```

<a id="sym-1315184"></a>

## UAnimSingleNodeInstance::UpdateBlendspaceSamples

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 189 · function

```
void UAnimSingleNodeInstance::UpdateBlendspaceSamples(FVector InBlendInput)
```

AST · строки 189–192

```
191 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().UpdateBlendspaceSamples(InBlendInput)
```

<a id="sym-1315185"></a>

## UAnimSingleNodeInstance::RestartMontage

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 194 · function

```
void UAnimSingleNodeInstance::RestartMontage(UAnimMontage * Montage,FName FromSection)
```

AST · строки 194–209

```
196 Если (Montage == CurrentAsset)
198   Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
200   Вызывает Proxy.ResetWeightInfo()
201   Вызывает Montage_Play(Montage, Proxy.GetPlayRate())
202   Если ( FromSection != NAME_None )
204     Вызывает Montage_JumpToSection(FromSection)
206   Вызывает SetMontageLoop(Montage, Proxy.IsLooping(), FromSection)
207   Вызывает UpdateMontageWeightForTimeSkip(Montage->BlendIn.GetBlendTime())
```

<a id="sym-1315186"></a>

## UAnimSingleNodeInstance::NativeInitializeAnimation

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 211 · function

```
void UAnimSingleNodeInstance::NativeInitializeAnimation()
```

AST · строки 211–215

```
213 Объявляет — USkeletalMeshComponent* SkelComp = GetSkelMeshComponent();
214 Вызывает SkelComp->AnimationData.Initialize(this)
```

<a id="sym-1315187"></a>

## UAnimSingleNodeInstance::NativePostEvaluateAnimation

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 217 · function

```
void UAnimSingleNodeInstance::NativePostEvaluateAnimation()
```

AST · строки 217–222

```
219 Вызывает PostEvaluateAnimEvent.ExecuteIfBound()
221 Вызывает Super::NativePostEvaluateAnimation()
```

<a id="sym-1315188"></a>

## UAnimSingleNodeInstance::OnMontageInstanceStopped

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 224 · function

```
void UAnimSingleNodeInstance::OnMontageInstanceStopped(FAnimMontageInstance & StoppedMontageInstance)
```

AST · строки 224–233

```
226 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
227 Если (StoppedMontageInstance.Montage == CurrentAsset)
229   Вызывает Proxy.SetCurrentTime(StoppedMontageInstance.GetPosition())
232 Вызывает Super::OnMontageInstanceStopped(StoppedMontageInstance)
```

<a id="sym-1315189"></a>

## UAnimSingleNodeInstance::Montage_Advance

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 235 · function

```
void UAnimSingleNodeInstance::Montage_Advance(float DeltaTime)
```

AST · строки 235–245

```
237 Вызывает Super::Montage_Advance(DeltaTime)
239 Объявляет — FAnimMontageInstance * CurMontageInstance = GetActiveMontageInstance();
240 Если ( CurMontageInstance )
242   Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
243   Вызывает Proxy.SetCurrentTime(CurMontageInstance->GetPosition())
```

<a id="sym-1315190"></a>

## UAnimSingleNodeInstance::SetMirrorDataTable

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 247 · function

```
void UAnimSingleNodeInstance::SetMirrorDataTable(const UMirrorDataTable * MirrorDataTable)
```

AST · строки 247–251

```
249 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
250 Вызывает Proxy.SetMirrorDataTable(MirrorDataTable)
```

<a id="sym-1315191"></a>

## UAnimSingleNodeInstance::GetMirrorDataTable

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 253 · function

```
const UMirrorDataTable * UAnimSingleNodeInstance::GetMirrorDataTable()
```

AST · строки 253–257

```
255 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
256 Возвращает Proxy.GetMirrorDataTable()
```

<a id="sym-1315192"></a>

## UAnimSingleNodeInstance::PlayAnim

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 260 · function

```
void UAnimSingleNodeInstance::PlayAnim(bool bIsLooping,float InPlayRate,float InStartPosition)
```

AST · строки 260–266

```
262 Вызывает SetPlaying(true)
263 Вызывает SetLooping(bIsLooping)
264 Вызывает SetPlayRate(InPlayRate)
265 Вызывает SetPosition(InStartPosition)
```

<a id="sym-1315193"></a>

## UAnimSingleNodeInstance::StopAnim

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 268 · function

```
void UAnimSingleNodeInstance::StopAnim()
```

Передаёт управление SetPlaying с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает SetPlaying(false)
```

<a id="sym-1315194"></a>

## UAnimSingleNodeInstance::SetLooping

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 273 · function

```
void UAnimSingleNodeInstance::SetLooping(bool bIsLooping)
```

AST · строки 273–282

```
275 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
276 Вызывает Proxy.SetLooping(bIsLooping)
278 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
280   Вызывает SetMontageLoop(Montage, Proxy.IsLooping())
```

<a id="sym-1315195"></a>

## UAnimSingleNodeInstance::SetPlaying

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 284 · function

```
void UAnimSingleNodeInstance::SetPlaying(bool bIsPlaying)
```

AST · строки 284–301

```
286 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
287 Вызывает Proxy.SetPlaying(bIsPlaying)
289 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
291   Записывает в CurMontageInstance->bPlaying значение bIsPlaying
293 Иначе
293   Если (Proxy.IsPlaying())
295     Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset);
296     Если (Montage)
298       Вызывает RestartMontage(Montage)
```

<a id="sym-1315196"></a>

## UAnimSingleNodeInstance::IsPlaying

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 303 · function

```
bool UAnimSingleNodeInstance::IsPlaying() const
```

AST · строки 303–312

```
306 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
308   Возвращает CurMontageInstance->bPlaying
311 Возвращает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().IsPlaying()
```

<a id="sym-1315197"></a>

## UAnimSingleNodeInstance::IsReverse

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 314 · function

```
bool UAnimSingleNodeInstance::IsReverse() const
```

AST · строки 314–317

```
316 Возвращает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().IsReverse()
```

<a id="sym-1315198"></a>

## UAnimSingleNodeInstance::IsLooping

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 319 · function

```
bool UAnimSingleNodeInstance::IsLooping() const
```

AST · строки 319–322

```
321 Возвращает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().IsLooping()
```

<a id="sym-1315199"></a>

## UAnimSingleNodeInstance::GetPlayRate

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 324 · function

```
float UAnimSingleNodeInstance::GetPlayRate() const
```

AST · строки 324–327

```
326 Возвращает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().GetPlayRate()
```

<a id="sym-1315200"></a>

## UAnimSingleNodeInstance::SetPlayRate

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 329 · function

```
void UAnimSingleNodeInstance::SetPlayRate(float InPlayRate)
```

AST · строки 329–337

```
331 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().SetPlayRate(InPlayRate)
333 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
335   Вызывает CurMontageInstance->SetPlayRate(InPlayRate)
```

<a id="sym-1315201"></a>

## UAnimSingleNodeInstance::GetCurrentAsset

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 339 · function

```
UAnimationAsset * UAnimSingleNodeInstance::GetCurrentAsset()
```

AST · строки 339–342

```
341 Возвращает CurrentAsset
```

<a id="sym-1315202"></a>

## UAnimSingleNodeInstance::GetCurrentTime

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 344 · function

```
float UAnimSingleNodeInstance::GetCurrentTime() const
```

AST · строки 344–347

```
346 Возвращает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().GetCurrentTime()
```

<a id="sym-1315203"></a>

## UAnimSingleNodeInstance::SetReverse

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 349 · function

```
void UAnimSingleNodeInstance::SetReverse(bool bInReverse)
```

AST · строки 349–357

```
351 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().SetReverse(bInReverse)
353 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
355   Вызывает CurMontageInstance->SetPlayRate(GetPlayRate())
```

<a id="sym-1315204"></a>

## UAnimSingleNodeInstance::SetPositionWithPreviousTime

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 359 · function

```
void UAnimSingleNodeInstance::SetPositionWithPreviousTime(float InPosition,float InPreviousTime,bool bFireNotifies)
```

AST · строки 359–394

```
361 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
363 Вызывает Proxy.SetCurrentTime(FMath::Clamp<float>(InPosition, 0.f, GetLength()))
365 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
367   Вызывает CurMontageInstance->SetPosition(Proxy.GetCurrentTime())
373 Если (bFireNotifies)
375   Объявляет — UAnimSequenceBase * SequenceBase = Cast<UAnimSequenceBase> (CurrentAsset);
376   Если (SequenceBase)
378     Объявляет — FAnimTickRecord TickRecord;
379     Записывает в TickRecord.TimeAccumulator значение &InPosition
380     Объявляет — FAnimNotifyContext NotifyContext(TickRecord);
381     Вызывает NotifyQueue.Reset(GetSkelMeshComponent())
383     Вызывает SequenceBase->GetAnimNotifiesFromDeltaPositions(InPreviousTime, Proxy.GetCurrentTime(), NotifyContext)
384     Если ( NotifyContext.ActiveNotifies.Num() > 0 )
387       Вызывает NotifyQueue.AddAnimNotifies(NotifyContext.ActiveNotifies, 1.0f)
390     Вызывает TriggerAnimNotifies(0.f)
```

<a id="sym-1315205"></a>

## UAnimSingleNodeInstance::SetPosition

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 396 · function

```
void UAnimSingleNodeInstance::SetPosition(float InPosition,bool bFireNotifies)
```

AST · строки 396–403

```
398 Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
400 Объявляет — float PreviousTime = Proxy.GetCurrentTime();
402 Вызывает SetPositionWithPreviousTime(InPosition, PreviousTime, bFireNotifies)
```

<a id="sym-1315206"></a>

## UAnimSingleNodeInstance::SetBlendSpacePosition

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 405 · function

```
void UAnimSingleNodeInstance::SetBlendSpacePosition(const FVector & InPosition)
```

AST · строки 405–408

```
407 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().SetBlendSpacePosition(InPosition)
```

<a id="sym-1315207"></a>

## UAnimSingleNodeInstance::SetInterpolationOverride

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 410 · function

```
void UAnimSingleNodeInstance::SetInterpolationOverride(TOptional<EAnimInterpolationType> InterpolationType)
```

AST · строки 410–413

```
412 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().SetInterpolationOverride(InterpolationType)
```

<a id="sym-1315208"></a>

## UAnimSingleNodeInstance::GetInterpolationOverride

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 415 · function

```
TOptional<EAnimInterpolationType> UAnimSingleNodeInstance::GetInterpolationOverride() const
```

AST · строки 415–418

```
417 Возвращает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().GetInterpolationOverride()
```

<a id="sym-1315209"></a>

## UAnimSingleNodeInstance::GetBlendSpaceState

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 420 · function

```
void UAnimSingleNodeInstance::GetBlendSpaceState(FVector & OutPosition,FVector & OutFilteredPosition) const
```

AST · строки 420–423

```
422 Вызывает GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>().GetBlendSpaceState(OutPosition, OutFilteredPosition)
```

<a id="sym-1315210"></a>

## UAnimSingleNodeInstance::GetLength

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 425 · function

```
float UAnimSingleNodeInstance::GetLength()
```

AST · строки 425–440

```
427 Если ((CurrentAsset != NULL))
429   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(CurrentAsset))
432     Возвращает 1.0f
434   Иначе
434     Если (UAnimSequenceBase* SequenceBase = Cast<UAnimSequenceBase>(CurrentAsset))
436       Возвращает SequenceBase->GetPlayLength()
439 Возвращает 0.f
```

<a id="sym-1315211"></a>

## UAnimSingleNodeInstance::StepForward

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 442 · function

```
void UAnimSingleNodeInstance::StepForward()
```

AST · строки 442–478

```
444 Если (UAnimSequenceBase* Sequence = Cast<UAnimSequenceBase>(CurrentAsset))
446   Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
448   Объявляет — const FFrameRate& FrameRate = Sequence->GetSamplingFrameRate();
449   Объявляет — const FFrameNumber LastSequenceFrameNumber = FrameRate.AsFrameTime(Sequence->GetPlayLength()).RoundToFrame();
452   Объявляет — FFrameNumber StepToFrame = FrameRate.AsFrameTime(Proxy.GetCurrentTime() + UE_KINDA_SMALL_NUMBER).CeilToFrame();
453   Если (IsLooping())
456     Обновляет StepToFrame операцией %= с (LastSequenceFrameNumber + 1)
459   Записывает в StepToFrame.Value значение FMath::Clamp<int32>(StepToFrame.Value, 0, LastSequenceFrameNumber.Value)
461   Вызывает SetPosition(FrameRate.AsSeconds(StepToFrame))
463 Иначе
463   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(CurrentAsset))
466     Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
467     Объявляет — float Length = Proxy.GetBlendSpaceLength();
468     Если (Length > 0.0f)
470       Объявляет — const float FixedFrameRate = 30.0f;
471       Объявляет — float NormalizedDt = 1.0f / (FixedFrameRate * Length);
472       Объявляет — float NormalizedTime = Proxy.GetCurrentTime() + NormalizedDt;
473       Записывает в NormalizedTime значение IsLooping() ? FMath::Wrap(NormalizedTime, 0.0f, 1.0f) : FMath::Clamp(NormalizedTime, 0.0f, 1.0f)
475       Вызывает SetPosition(NormalizedTime)
```

<a id="sym-1315212"></a>

## UAnimSingleNodeInstance::StepBackward

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 480 · function

```
void UAnimSingleNodeInstance::StepBackward()
```

AST · строки 480–516

```
482 Если (UAnimSequenceBase* Sequence = Cast<UAnimSequenceBase>(CurrentAsset))
484   Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
486   Объявляет — const FFrameRate& FrameRate = Sequence->GetSamplingFrameRate();
487   Объявляет — const FFrameNumber LastSequenceFrameNumber = FrameRate.AsFrameTime(Sequence->GetPlayLength()).RoundToFrame();
490   Объявляет — FFrameNumber StepToFrame = FrameRate.AsFrameTime(Proxy.GetCurrentTime() - UE_KINDA_SMALL_NUMBER).FloorToFrame();
491   Если (IsLooping())
494     Записывает в StepToFrame значение StepToFrame.Value < 0 ? LastSequenceFrameNumber : StepToFrame
497   Записывает в StepToFrame.Value значение FMath::Clamp<int32>(StepToFrame.Value, 0, LastSequenceFrameNumber.Value)
499   Вызывает SetPosition(FrameRate.AsSeconds(StepToFrame))
501 Иначе
501   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(CurrentAsset))
504     Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
505     Объявляет — float Length = Proxy.GetBlendSpaceLength();
506     Если (Length > 0.0f)
508       Объявляет — const float FixedFrameRate = 30.0f;
509       Объявляет — float NormalizedDt = 1.0f / (FixedFrameRate * Length);
510       Объявляет — float NormalizedTime = Proxy.GetCurrentTime() - NormalizedDt;
511       Записывает в NormalizedTime значение IsLooping() ? FMath::Wrap(NormalizedTime, 0.0f, 1.0f) : FMath::Clamp(NormalizedTime, 0.0f, 1.0f)
513       Вызывает SetPosition(NormalizedTime)
```

<a id="sym-1315213"></a>

## UAnimSingleNodeInstance::CreateAnimInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 518 · function

```
FAnimInstanceProxy * UAnimSingleNodeInstance::CreateAnimInstanceProxy()
```

AST · строки 518–521

```
520 Возвращает new FAnimSingleNodeInstanceProxy(this)
```

<a id="sym-1315214"></a>

## UAnimSingleNodeInstance::GetFilterLastOutput

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstance.cpp, строка 523 · function

```
FVector UAnimSingleNodeInstance::GetFilterLastOutput()
```

AST · строки 523–532

```
525 Если (UBlendSpace* Blendspace = Cast<UBlendSpace>(CurrentAsset))
527   Объявляет — FAnimSingleNodeInstanceProxy& Proxy = GetProxyOnGameThread<FAnimSingleNodeInstanceProxy>();
528   Возвращает Proxy.GetFilterLastOutput()
531 Возвращает FVector::ZeroVector
```

<a id="sym-1315215"></a>

## FAnimSingleNodeInstanceProxy::~FAnimSingleNodeInstanceProxy

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 18 · function

```
FAnimSingleNodeInstanceProxy::~FAnimSingleNodeInstanceProxy()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1315216"></a>

## FAnimSingleNodeInstanceProxy::Initialize

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 22 · function

```
void FAnimSingleNodeInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 22–42

```
24 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
26 Записывает в CurrentAsset значение nullptr
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Записывает в PreviewPoseCurrentTime значение 0.0f
31 Вызывает UpdateCounter.Reset()
34 Записывает в BlendSpacePosition значение FVector::ZeroVector
36 Записывает в CurrentTime значение 0.f
37 Записывает в DeltaTimeRecord значение FDeltaTimeRecord()
40 Объявляет — FAnimationInitializeContext InitContext(this);
41 Вызывает SingleNode.Initialize_AnyThread(InitContext)
```

<a id="sym-1315217"></a>

## FAnimSingleNodeInstanceProxy::Evaluate

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 44 · function

```
bool FAnimSingleNodeInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 44–49

```
46 Вызывает SingleNode.Evaluate_AnyThread(Output)
48 Возвращает true
```

<a id="sym-1315218"></a>

## FAnimSingleNodeInstanceProxy::SetMirrorDataTable

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 51 · function

```
void FAnimSingleNodeInstanceProxy::SetMirrorDataTable(const UMirrorDataTable * InMirrorDataTable)
```

Выполняет присваивание MirrorDataTable из InMirrorDataTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в MirrorDataTable значение InMirrorDataTable
```

<a id="sym-1315219"></a>

## FAnimSingleNodeInstanceProxy::GetMirrorDataTable

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 56 · function

```
const UMirrorDataTable * FAnimSingleNodeInstanceProxy::GetMirrorDataTable()
```

AST · строки 56–59

```
58 Возвращает MirrorDataTable
```

<a id="sym-1315220"></a>

## FAnimSingleNodeInstanceProxy::PropagatePreviewCurve

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 63 · function

```
void FAnimSingleNodeInstanceProxy::PropagatePreviewCurve(FPoseContext & Output)
```

AST · строки 63–71

```
65 Объявляет — USkeleton* MySkeleton = GetSkeleton();
67 Объявляет — FBlendedCurve Curve;
68 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(Curve, PreviewCurveOverride)
70 Вызывает Output.Curve.Combine(Curve)
```

<a id="sym-1315221"></a>

## FAnimSingleNodeInstanceProxy::UpdateAnimationNode

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 74 · function

```
void FAnimSingleNodeInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 74–79

```
76 Вызывает UpdateCounter.Increment()
78 Вызывает SingleNode.Update_AnyThread(InContext)
```

<a id="sym-1315222"></a>

## FAnimSingleNodeInstanceProxy::PostUpdate

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 81 · function

```
void FAnimSingleNodeInstanceProxy::PostUpdate(UAnimInstance * InAnimInstance) const
```

AST · строки 81–98

```
83 Вызывает FAnimInstanceProxy::PostUpdate(InAnimInstance)
86 Объявляет — int32 EvaluationDataIndex = 0;
87 Объявляет — const TArray<FMontageEvaluationState>& EvaluationData = GetMontageEvaluationData();
88 Перебор — for (FAnimMontageInstance* MontageInstance : InAnimInstance->MontageInstances)
90   Если (MontageInstance->Montage && MontageInstance->GetWeight() > ZERO_ANIMWEIGHT_THRESH)
93     Вызывает check(MontageInstance->Montage == EvaluationData[EvaluationDataIndex].Montage)
94     Записывает в MontageInstance->bPlaying значение EvaluationData[EvaluationDataIndex].bIsPlaying
95     Операция — EvaluationDataIndex++
```

<a id="sym-1315223"></a>

## FAnimSingleNodeInstanceProxy::PreUpdate

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 100 · function

```
void FAnimSingleNodeInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 100–115

```
102 Вызывает FAnimInstanceProxy::PreUpdate(InAnimInstance, DeltaSeconds)
103 Ветка препроцессора — #if WITH_EDITOR
```

<a id="sym-1315224"></a>

## FAnimSingleNodeInstanceProxy::InitializeObjects

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 116 · function

```
void FAnimSingleNodeInstanceProxy::InitializeObjects(UAnimInstance * InAnimInstance)
```

AST · строки 116–124

```
118 Вызывает FAnimInstanceProxy::InitializeObjects(InAnimInstance)
120 Объявляет — UAnimSingleNodeInstance* AnimSingleNodeInstance = CastChecked<UAnimSingleNodeInstance>(InAnimInstance);
121 Записывает в CurrentAsset значение AnimSingleNodeInstance->CurrentAsset
123 Записывает в InterpolationOverride значение AnimSingleNodeInstance->GetInterpolationOverride()
```

<a id="sym-1315225"></a>

## FAnimSingleNodeInstanceProxy::ClearObjects

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 126 · function

```
void FAnimSingleNodeInstanceProxy::ClearObjects()
```

AST · строки 126–131

```
128 Вызывает FAnimInstanceProxy::ClearObjects()
130 Записывает в CurrentAsset значение nullptr
```

<a id="sym-1315226"></a>

## FAnimSingleNodeInstanceProxy::SetPreviewCurveOverride

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 133 · function

```
void FAnimSingleNodeInstanceProxy::SetPreviewCurveOverride(const FName & PoseName,float Value,bool bRemoveIfZero)
```

AST · строки 133–157

```
135 Объявляет — float *CurveValPtr = PreviewCurveOverride.Find(PoseName);
136 Объявляет — bool bShouldAddToList = bRemoveIfZero == false || FPlatformMath::Abs(Value) > ZERO_ANIMWEIGHT_THRESH;
137 Если (bShouldAddToList)
139   Если (CurveValPtr)
143     Записывает в *CurveValPtr значение Value
145   Иначе
147     Вызывает PreviewCurveOverride.Add(PoseName, Value)
152 Иначе
155   Вызывает PreviewCurveOverride.Remove(PoseName)
```

<a id="sym-1315227"></a>

## FAnimSingleNodeInstanceProxy::UpdateMontageWeightForSlot

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 159 · function

```
void FAnimSingleNodeInstanceProxy::UpdateMontageWeightForSlot(const FName CurrentSlotNodeName,float InGlobalNodeWeight)
```

AST · строки 159–163

```
161 Вызывает GetSlotWeight(CurrentSlotNodeName, WeightInfo.SlotNodeWeight, WeightInfo.SourceWeight, WeightInfo.TotalNodeWeight)
162 Вызывает UpdateSlotNodeWeight(CurrentSlotNodeName, WeightInfo.SlotNodeWeight, InGlobalNodeWeight)
```

<a id="sym-1315228"></a>

## FAnimSingleNodeInstanceProxy::SetMontagePreviewSlot

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 165 · function

```
void FAnimSingleNodeInstanceProxy::SetMontagePreviewSlot(FName PreviewSlot)
```

Выполняет присваивание SingleNode.ActiveMontageSlot из PreviewSlot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в SingleNode.ActiveMontageSlot значение PreviewSlot
```

<a id="sym-1315229"></a>

## FAnimSingleNodeInstanceProxy::InternalBlendSpaceEvaluatePose

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 170 · function

```
void FAnimSingleNodeInstanceProxy::InternalBlendSpaceEvaluatePose(class UBlendSpace * BlendSpace,TArray<FBlendSampleData> & BlendSampleDataCache,FPoseContext & OutContext)
```

AST с фрагментами · строки 170–211

```
172 Объявляет — FAnimationPoseData AnimationPoseData = { OutContext.Pose, OutContext.Curve, OutContext.CustomAttributes };
174 Объявляет — FAnimExtractContext ExtractionContext(static_cast<double>(CurrentTime), ShouldExtractRootMotion(), DeltaTimeRecord, bLooping);
175 Записывает в ExtractionContext.InterpolationOverride значение InterpolationOverride
177 Если (BlendSpace->IsValidAdditive())
179   Объявляет — FCompactPose& OutPose = OutContext.Pose;
180   Объявляет — FBlendedCurve& OutCurve = OutContext.Curve;
181   Объявляет — FCompactPose AdditivePose;
182   Объявляет — FBlendedCurve AdditiveCurve;
183   Объявляет — UE::Anim::FStackAttributeContainer AdditiveAttributes;
184   Вызывает AdditivePose.SetBoneContainer(&OutPose.GetBoneContainer())
185   Вызывает AdditiveCurve.InitFrom(OutCurve)
186   Ветка препроцессора — #if WITH_EDITORONLY_DATA
187     Если (BlendSpace->PreviewBasePose)
189       Объявляет — FAnimExtractContext Context(static_cast<double>(PreviewPoseCurrentTime));
190       Записывает в Context.InterpolationOverride значение InterpolationOverride
191       Вызывает BlendSpace->PreviewBasePose->GetBonePose(AnimationPoseData, Context)
193     Фрагмент с неоднозначным синтаксисом — else
197   Вызывает OutPose.ResetToRefPose()
200   Объявляет — FAnimationPoseData AdditiveAnimationPoseData = { AdditivePose, AdditiveCurve, AdditiveAttributes };
201   Вызывает BlendSpace->GetAnimationPose(BlendSampleDataCache, ExtractionContext, AdditiveAnimationPoseData)
203   Объявляет — enum EAdditiveAnimationType AdditiveType = BlendSpace->bContainsRotationOffsetMeshSpaceSamples ? AAT_RotationOffsetMeshSpace : AAT_LocalSpaceBase;
205   Вызывает FAnimationRuntime::AccumulateAdditivePose(AnimationPoseData, AdditiveAnimationPoseData, 1.f, AdditiveType)
207 Иначе
209   Вызывает BlendSpace->GetAnimationPose(BlendSampleDataCache, ExtractionContext, AnimationPoseData)
```

<a id="sym-1315230"></a>

## FAnimSingleNodeInstanceProxy::SetAnimationAsset

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 213 · function

```
void FAnimSingleNodeInstanceProxy::SetAnimationAsset(class UAnimationAsset * NewAsset,USkeletalMeshComponent * MeshComponent,bool bIsLooping,float InPlayRate)
```

AST · строки 213–234

```
215 Записывает в bLooping значение bIsLooping
216 Записывает в PlayRate значение InPlayRate
217 Записывает в CurrentTime значение 0.f
218 Записывает в BlendSpacePosition значение FVector::ZeroVector
219 Вызывает BlendSampleData.Reset()
220 Вызывает MarkerTickRecord.Reset()
221 Вызывает ResetSync()
222 Вызывает UpdateBlendspaceSamples(BlendSpacePosition)
224 Ветка препроцессора — #if WITH_EDITORONLY_DATA
225   Записывает в PreviewPoseCurrentTime значение 0.0f
226   Вызывает PreviewCurveOverride.Reset()
230 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(NewAsset))
232   Вызывает BlendSpace->InitializeFilter(&BlendFilter)
```

<a id="sym-1315231"></a>

## FAnimSingleNodeInstanceProxy::UpdateBlendspaceSamples

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 236 · function

```
void FAnimSingleNodeInstanceProxy::UpdateBlendspaceSamples(FVector InBlendInput)
```

AST · строки 236–244

```
238 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(CurrentAsset))
240   Объявляет — float OutCurrentTime = 0.f;
241   Объявляет — FMarkerTickRecord TempMarkerTickRecord;
242   Вызывает BlendSpaceAdvanceImmediate(BlendSpace, InBlendInput, BlendSampleData, BlendFilter, false, 1.f, 0.f, OutCurrentTime, TempMarkerTickRecord)
```

<a id="sym-1315232"></a>

## FAnimSingleNodeInstanceProxy::SetReverse

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 246 · function

```
void FAnimSingleNodeInstanceProxy::SetReverse(bool bInReverse)
```

AST · строки 246–272

```
248 Записывает в bReverse значение bInReverse
249 Если (bInReverse)
251   Записывает в PlayRate значение -FMath::Abs(PlayRate)
253 Иначе
255   Записывает в PlayRate значение FMath::Abs(PlayRate)
```

<a id="sym-1315233"></a>

## FAnimSingleNodeInstanceProxy::SetBlendSpacePosition

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 274 · function

```
void FAnimSingleNodeInstanceProxy::SetBlendSpacePosition(const FVector & InPosition)
```

Выполняет присваивание BlendSpacePosition из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в BlendSpacePosition значение InPosition
```

<a id="sym-1315234"></a>

## FAnimSingleNodeInstanceProxy::GetBlendSpaceState

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 279 · function

```
void FAnimSingleNodeInstanceProxy::GetBlendSpaceState(FVector & OutPosition,FVector & OutFilteredPosition) const
```

AST · строки 279–283

```
281 Записывает в OutFilteredPosition значение BlendFilter.GetFilterLastOutput()
282 Записывает в OutPosition значение BlendSpacePosition
```

<a id="sym-1315235"></a>

## FAnimSingleNodeInstanceProxy::GetBlendSpaceLength

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 285 · function

```
float FAnimSingleNodeInstanceProxy::GetBlendSpaceLength() const
```

AST · строки 285–302

```
287 Объявляет — float TotalLength = 0.0f;
288 Объявляет — float TotalWeight = 0.0f;
289 Цикл — for (int32 Index = 0 ; Index != BlendSampleData.Num() ; ++Index)
291   Объявляет — const FBlendSampleData& Data = BlendSampleData[Index];
292   Объявляет — float AnimLength = Data.Animation->GetPlayLength();
293   Объявляет — float Weight = Data.GetClampedWeight();
294   Обновляет TotalLength операцией += с AnimLength * Weight
295   Обновляет TotalWeight операцией += с Weight
297 Если (TotalWeight > 0.0f)
299   Возвращает TotalLength / TotalWeight
301 Возвращает 0.0f
```

<a id="sym-1315236"></a>

## FAnimNode_SingleNode::Evaluate_AnyThread

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 304 · function

```
void FAnimNode_SingleNode::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 304–565

```
306 Объявляет — const bool bCanProcessAdditiveAnimationsLocal #if WITH_EDITOR = Proxy->bCanProcessAdditiveAnimations;
309 Операция — #else
310 Фрагмент с неоднозначным синтаксисом — =
310 Операция — false
311 Операция — #endif
313 Если (Proxy->CurrentAsset != nullptr && !Proxy->CurrentAsset->HasAnyFlags(RF_BeginDestroyed))
315   Объявляет — FAnimationPoseData OutputAnimationPoseData(Output);
318   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Proxy->CurrentAsset))
320     Вызывает Proxy->InternalBlendSpaceEvaluatePose(BlendSpace, Proxy->BlendSampleData, Output)
322   Иначе
322     Если (UAnimSequence* Sequence = Cast<UAnimSequence>(Proxy->CurrentAsset))
324       Объявляет — FAnimExtractContext ExtractionContext(static_cast<double>(Proxy->CurrentTime), Sequence->bEnableRootMotion, Proxy->DeltaTimeRecord, Proxy->bLooping);
325       Ветка препроцессора — #if WITH_EDITOR
326         Записывает в ExtractionContext.bIgnoreRootLock значение Proxy->bIgnoreRootLock
327         Записывает в ExtractionContext.bExtractRootMotion значение Proxy->bIgnoreRootMotion ? false : ExtractionContext.bExtractRootMotion
329       Записывает в ExtractionContext.InterpolationOverride значение Proxy->InterpolationOverride
331       Если (Sequence->IsValidAdditive())
333         Если (bCanProcessAdditiveAnimationsLocal)
335           Вызывает Sequence->GetAdditiveBasePose(OutputAnimationPoseData, ExtractionContext)
337         Иначе
339           Вызывает Output.ResetToRefPose()
342         Объявляет — FCompactPose AdditivePose;
343         Объявляет — FBlendedCurve AdditiveCurve;
344         Объявляет — UE::Anim::FStackAttributeContainer AdditiveAttributes;
345         Вызывает AdditivePose.SetBoneContainer(&Output.Pose.GetBoneContainer())
346         Вызывает AdditiveCurve.InitFrom(Output.Curve)
348         Объявляет — FAnimationPoseData AdditivePoseData = { AdditivePose, AdditiveCurve, AdditiveAttributes };
349         Вызывает Sequence->GetAnimationPose(AdditivePoseData, ExtractionContext)
350         Вызывает FAnimationRuntime::AccumulateAdditivePose(OutputAnimationPoseData, AdditivePoseData, 1.f, Sequence->AdditiveAnimType)
352         Вызывает Output.Pose.NormalizeRotations()
354       Иначе
357         Вызывает Sequence->GetAnimationPose(OutputAnimationPoseData, ExtractionContext)
360     Иначе
360       Если (UAnimStreamable* Streamable = Cast<UAnimStreamable>(Proxy->CurrentAsset))
388         Объявляет — FAnimExtractContext Context(static_cast<double>(Proxy->CurrentTime), Streamable->bEnableRootMotion, Proxy->DeltaTimeRecord, Proxy->bLooping);
389         Записывает в Context.InterpolationOverride значение Proxy->InterpolationOverride
390         Вызывает Streamable->GetAnimationPose(OutputAnimationPoseData, Context)
393       Иначе
393         Если (UAnimComposite* Composite = Cast<UAnimComposite>(Proxy->CurrentAsset))
395           Объявляет — FAnimExtractContext ExtractionContext(static_cast<double>(Proxy->CurrentTime), Proxy->ShouldExtractRootMotion(), Proxy->DeltaTimeRecord, Proxy->bLooping);
396           Записывает в ExtractionContext.InterpolationOverride значение Proxy->InterpolationOverride
397           Объявляет — const FAnimTrack& AnimTrack = Composite->AnimationTrack;
400           Если (AnimTrack.IsAdditive())
402             Ветка препроцессора — #if WITH_EDITORONLY_DATA
403               Если (bCanProcessAdditiveAnimationsLocal && Composite->PreviewBasePose)
405                 Вызывает Composite->PreviewBasePose->GetAdditiveBasePose(OutputAnimationPoseData, ExtractionContext)
407               Фрагмент с неоднозначным синтаксисом — else
411             Вызывает Output.Pose.ResetToRefPose()
414             Объявляет — EAdditiveAnimationType AdditiveAnimType = AnimTrack.IsRotationOffsetAdditive()? AAT_RotationOffsetMeshSpace : AAT_LocalSpaceBase;
416             Объявляет — FCompactPose AdditivePose;
417             Объявляет — FBlendedCurve AdditiveCurve;
418             Объявляет — UE::Anim::FStackAttributeContainer AdditiveAttributes;
419             Вызывает AdditivePose.SetBoneContainer(&Output.Pose.GetBoneContainer())
420             Вызывает AdditiveCurve.InitFrom(Output.Curve)
422             Объявляет — FAnimationPoseData AdditiveAnimationPoseData = { AdditivePose, AdditiveCurve, AdditiveAttributes };
423             Вызывает Composite->GetAnimationPose(AdditiveAnimationPoseData, ExtractionContext)
425             Вызывает FAnimationRuntime::AccumulateAdditivePose(OutputAnimationPoseData, AdditiveAnimationPoseData, 1.f, AdditiveAnimType)
427           Иначе
430             Вызывает Composite->GetAnimationPose(OutputAnimationPoseData, ExtractionContext)
433         Иначе
433           Если (UAnimMontage* Montage = Cast<UAnimMontage>(Proxy->CurrentAsset))
437             Если (Montage->SlotAnimTracks.Num() > 0)
439               Объявляет — FCompactPose LocalSourcePose;
440               Объявляет — FBlendedCurve LocalSourceCurve;
441               Вызывает LocalSourcePose.SetBoneContainer(&Output.Pose.GetBoneContainer())
442               Вызывает LocalSourceCurve.InitFrom(Output.Curve)
444               Объявляет — UE::Anim::FStackAttributeContainer LocalSourceAttributes;
446               Объявляет — FAnimTrack const* const AnimTrack = Montage->GetAnimationData(ActiveMontageSlot);
447               Если (AnimTrack && AnimTrack->IsAdditive())
449                 Ветка препроцессора — #if WITH_EDITORONLY_DATA
451                   Если (bCanProcessAdditiveAnimationsLocal && Montage->PreviewBasePose && Montage->GetPlayLength() > 0.f)
453                     Объявляет — FAnimationPoseData LocalAnimationPoseData = { LocalSourcePose, LocalSourceCurve, LocalSourceAttributes };
454                     Объявляет — FAnimExtractContext Context(static_cast<double>(Proxy->CurrentTime));
455                     Записывает в Context.InterpolationOverride значение Proxy->InterpolationOverride
456                     Вызывает Montage->PreviewBasePose->GetBonePose(LocalAnimationPoseData, Context)
458                   Фрагмент с неоднозначным синтаксисом — else
461                 Вызывает LocalSourcePose.ResetToRefPose()
464               Иначе
466                 Вызывает LocalSourcePose.ResetToRefPose()
469               Объявляет — const FAnimationPoseData LocalAnimationPoseData(LocalSourcePose, LocalSourceCurve, LocalSourceAttributes);
470               Вызывает Proxy->SlotEvaluatePose(ActiveMontageSlot, LocalAnimationPoseData, Proxy->WeightInfo.SourceWeight, OutputAnimationPoseData, Proxy->WeightInfo.SlotNodeWeight, Proxy->WeightInfo.TotalNodeWeight)
473           Иначе
477             Вызывает Output.ResetToRefPose()
480   Ветка препроцессора — #if WITH_EDITORONLY_DATA
482     Вызывает Proxy->PropagatePreviewCurve(Output)
485     Если (const UPoseAsset* PoseAsset = Proxy->CurrentAsset->PreviewPoseAsset)
487       Если (PoseAsset->GetSkeleton() != nullptr)
489         Объявляет — const TArray<FName>& PoseNames = PoseAsset->GetPoseFNames();
491         Объявляет — int32 TotalPoses = PoseNames.Num();
492         Объявляет — FAnimExtractContext ExtractContext;
493         Вызывает ExtractContext.PoseCurves.AddZeroed(TotalPoses)
495         Цикл — for (int32 PoseIndex = 0; PoseIndex <PoseNames.Num(); ++PoseIndex)
497           Объявляет — const FName& PoseName = PoseNames[PoseIndex];
498           Записывает в ExtractContext.PoseCurves[PoseIndex].PoseIndex значение PoseIndex
499           Записывает в ExtractContext.PoseCurves[PoseIndex].Value значение Output.Curve.Get(PoseName)
502         Если (PoseAsset->IsValidAdditive())
504           Объявляет — FCompactPose AdditivePose;
505           Объявляет — FBlendedCurve AdditiveCurve;
506           Объявляет — UE::Anim::FStackAttributeContainer AdditiveAttributes;
507           Вызывает AdditivePose.SetBoneContainer(&Output.Pose.GetBoneContainer())
508           Вызывает AdditiveCurve.InitFrom(Output.Curve)
510           Объявляет — FAnimationPoseData AdditiveAnimationPoseData { AdditivePose, AdditiveCurve, AdditiveAttributes };
511           Вызывает PoseAsset->GetAnimationPose(AdditiveAnimationPoseData, ExtractContext)
512           Вызывает FAnimationRuntime::AccumulateAdditivePose(OutputAnimationPoseData, AdditiveAnimationPoseData, 1.f, EAdditiveAnimationType::AAT_LocalSpaceBase)
514         Иначе
516           Объявляет — FPoseContext LocalCurrentPose(Output);
517           Объявляет — FPoseContext LocalSourcePose(Output);
519           Записывает в LocalSourcePose значение Output
521           Объявляет — FAnimationPoseData CurrentAnimationPoseData(LocalCurrentPose);
522           Если (PoseAsset->GetAnimationPose(CurrentAnimationPoseData, ExtractContext))
524             Объявляет — TArray<float> BoneBlendWeights;
526             Объявляет — const TArray<FName>& TrackNames = PoseAsset->GetTrackNames();
527             Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetBoneContainer();
528             Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = BoneContainer.GetBoneIndicesArray();
529             Вызывает BoneBlendWeights.AddZeroed(RequiredBoneIndices.Num())
531             Перебор — for (const auto& TrackName : TrackNames)
533               Объявляет — int32 MeshBoneIndex = BoneContainer.GetPoseBoneIndexForBoneName(TrackName);
534               Объявляет — FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
535               Если (CompactBoneIndex != INDEX_NONE)
537                 Записывает в BoneBlendWeights[CompactBoneIndex.GetInt()] значение 1.f
542             Объявляет — FAnimationPoseData AnimationPoseData = { Output.Pose, Output.Curve, Output.CustomAttributes };
544             Объявляет — const FAnimationPoseData SourceAnimationPoseData(LocalSourcePose);
545             Вызывает FAnimationRuntime::BlendTwoPosesTogetherPerBone(SourceAnimationPoseData, CurrentAnimationPoseData, BoneBlendWeights, AnimationPoseData)
551     Если (Proxy->MirrorDataTable)
553       Вызывает FAnimationRuntime::MirrorPose(Output.Pose, *(Proxy->MirrorDataTable))
557 Иначе
559   Вызывает Output.ResetToRefPose()
560   Ветка препроцессора — #if WITH_EDITORONLY_DATA
562     Вызывает Proxy->PropagatePreviewCurve(Output)
```

<a id="sym-1315237"></a>

## FAnimNode_SingleNode::Update_AnyThread

Source/Runtime/Engine/Private/Animation/AnimSingleNodeInstanceProxy.cpp, строка 567 · function

```
void FAnimNode_SingleNode::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 567–700

```
569 Объявляет — float NewPlayRate = Proxy->PlayRate;
570 Объявляет — UAnimSequence* PreviewBasePose = nullptr;
572 Если (Proxy->bPlaying == false)
575   Записывает в NewPlayRate значение 0.f
578 Если (Proxy->CurrentAsset != nullptr)
580   Объявляет — UE::Anim::FAnimSyncGroupScope& SyncScope = Context.GetMessageChecked<UE::Anim::FAnimSyncGroupScope>();
582   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Proxy->CurrentAsset))
584     Объявляет — FAnimTickRecord TickRecord( BlendSpace, Proxy->BlendSpacePosition, Proxy->BlendSampleData, Proxy->BlendFilter, Proxy->bLooping, NewPlayRate, false, false, 1.f, /*inout*/ Proxy->CurrentTime, Proxy->MarkerTickRecord);
587     Записывает в TickRecord.DeltaTimeRecord значение &(Proxy->DeltaTimeRecord)
588     Ветка препроцессора — #if ANIM_TRACE_ENABLED
589       Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
591     Вызывает SyncScope.AddTickRecord(TickRecord)
593     Ветка препроцессора — #if WITH_EDITORONLY_DATA
594       Записывает в PreviewBasePose значение BlendSpace->PreviewBasePose
597   Иначе
597     Если (UAnimSequence* Sequence = Cast<UAnimSequence>(Proxy->CurrentAsset))
599       Объявляет — FAnimTickRecord TickRecord(Sequence, Proxy->bLooping, NewPlayRate, false, 1.f, /*inout*/ Proxy->CurrentTime, Proxy->MarkerTickRecord);
600       Записывает в TickRecord.DeltaTimeRecord значение &(Proxy->DeltaTimeRecord)
601       Ветка препроцессора — #if ANIM_TRACE_ENABLED
602         Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
604       Вызывает SyncScope.AddTickRecord(TickRecord)
607       Если (!Proxy->bLooping)
609         Объявляет — const float CombinedPlayRate = NewPlayRate*Sequence->RateScale;
610         Если ((CombinedPlayRate < 0.f && Proxy->CurrentTime <= 0.f) || (CombinedPlayRate > 0.f && Proxy->CurrentTime >= Sequence->GetPlayLength()))
612           Вызывает Proxy->SetPlaying(false)
616     Иначе
616       Если (UAnimStreamable* Streamable = Cast<UAnimStreamable>(Proxy->CurrentAsset))
618         Объявляет — FAnimTickRecord TickRecord(Streamable, Proxy->bLooping, NewPlayRate, false, 1.f, /*inout*/ Proxy->CurrentTime, Proxy->MarkerTickRecord);
619         Записывает в TickRecord.DeltaTimeRecord значение &(Proxy->DeltaTimeRecord)
620         Ветка препроцессора — #if ANIM_TRACE_ENABLED
621           Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
624         Вызывает SyncScope.AddTickRecord(TickRecord)
627         Если (!Proxy->bLooping)
629           Объявляет — const float CombinedPlayRate = NewPlayRate * Streamable->RateScale;
630           Если ((CombinedPlayRate < 0.f && Proxy->CurrentTime <= 0.f) || (CombinedPlayRate > 0.f && Proxy->CurrentTime >= Streamable->GetPlayLength()))
632             Вызывает Proxy->SetPlaying(false)
636       Иначе
636         Если (UAnimComposite* Composite = Cast<UAnimComposite>(Proxy->CurrentAsset))
638           Объявляет — FAnimTickRecord TickRecord(Composite, Proxy->bLooping, NewPlayRate, false, 1.f, /*inout*/ Proxy->CurrentTime, Proxy->MarkerTickRecord);
639           Записывает в TickRecord.DeltaTimeRecord значение &(Proxy->DeltaTimeRecord)
640           Ветка препроцессора — #if ANIM_TRACE_ENABLED
641             Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
644           Вызывает SyncScope.AddTickRecord(TickRecord)
647           Если (!Proxy->bLooping)
649             Объявляет — const float CombinedPlayRate = NewPlayRate*Composite->RateScale;
650             Если ((CombinedPlayRate < 0.f && Proxy->CurrentTime <= 0.f) || (CombinedPlayRate > 0.f && Proxy->CurrentTime >= Composite->GetPlayLength()))
652               Вызывает Proxy->SetPlaying(false)
656         Иначе
656           Если (UAnimMontage * Montage = Cast<UAnimMontage>(Proxy->CurrentAsset))
659             Если ( Montage->SlotAnimTracks.Num() > 0 )
661               Вызывает Proxy->UpdateMontageWeightForSlot(ActiveMontageSlot, 1.f)
665             Объявляет — const FMontageEvaluationState* ActiveMontageEvaluationState = Proxy->GetActiveMontageEvaluationState();
666             Если (ActiveMontageEvaluationState)
668               Записывает в Proxy->CurrentTime значение ActiveMontageEvaluationState->MontagePosition
669               Записывает в Proxy->DeltaTimeRecord значение ActiveMontageEvaluationState->DeltaTimeRecord
671             Иначе
671               Если (Proxy->bPlaying)
673                 Вызывает Proxy->SetPlaying(false)
675             Ветка препроцессора — #if WITH_EDITORONLY_DATA
676               Записывает в PreviewBasePose значение Montage->PreviewBasePose
679           Иначе
679             Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(Proxy->CurrentAsset))
681               Объявляет — FAnimTickRecord TickRecord(PoseAsset, 1.f);
682               Записывает в TickRecord.DeltaTimeRecord значение &(Proxy->DeltaTimeRecord)
683               Ветка препроцессора — #if ANIM_TRACE_ENABLED
684                 Записывает в TickRecord.SourceProxy значение Context.AnimInstanceProxy
687               Вызывает SyncScope.AddTickRecord(TickRecord)
691 Ветка препроцессора — #if WITH_EDITORONLY_DATA
692   Если (PreviewBasePose)
694     Объявляет — float MoveDelta = Proxy->GetDeltaSeconds() * NewPlayRate;
695     Объявляет — const bool bIsPreviewPoseLooping = true;
697     Вызывает FAnimationRuntime::AdvanceTime(bIsPreviewPoseLooping, MoveDelta, Proxy->PreviewPoseCurrentTime, PreviewBasePose->GetPlayLength())
```

<a id="sym-1315238"></a>

## UAnimStateMachineTypes::UAnimStateMachineTypes

Source/Runtime/Engine/Private/Animation/AnimStateMachineTypes.cpp, строка 10 · function

```
UAnimStateMachineTypes::UAnimStateMachineTypes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1315239"></a>

## FBakedAnimationStateMachine::FindStateIndex

Source/Runtime/Engine/Private/Animation/AnimStateMachineTypes.cpp, строка 15 · function

```
int32 FBakedAnimationStateMachine::FindStateIndex(const FName & InStateName) const
```

AST · строки 15–26

```
17 Цикл — for (int32 Index = 0; Index < States.Num(); Index++)
19   Если (States[Index].StateName == InStateName)
21     Возвращает Index
25 Возвращает INDEX_NONE
```

<a id="sym-1315240"></a>

## FBakedAnimationStateMachine::FindTransitionIndex

Source/Runtime/Engine/Private/Animation/AnimStateMachineTypes.cpp, строка 28 · function

```
int32 FBakedAnimationStateMachine::FindTransitionIndex(const FName & InStateNameFrom,const FName & InStateNameTo) const
```

AST · строки 28–31

```
30 Возвращает FindTransitionIndex(FindStateIndex(InStateNameFrom), FindStateIndex(InStateNameTo))
```

<a id="sym-1315241"></a>

## FBakedAnimationStateMachine::FindTransitionIndex

Source/Runtime/Engine/Private/Animation/AnimStateMachineTypes.cpp, строка 33 · function

```
int32 FBakedAnimationStateMachine::FindTransitionIndex(const int32 InStateIdxFrom,const int32 InStateIdxTo) const
```

AST · строки 33–53

```
36 Если (InStateIdxFrom == INDEX_NONE || InStateIdxTo == INDEX_NONE)
38   Возвращает INDEX_NONE
41 Объявляет — const int32 Count = Transitions.Num();
42 Цикл — for(int32 Index = 0 ; Index < Count ; ++Index)
44   Объявляет — const FAnimationTransitionBetweenStates& Transition = Transitions[Index];
45   Если (Transition.PreviousState == InStateIdxFrom && Transition.NextState == InStateIdxTo)
48     Возвращает Index
52 Возвращает INDEX_NONE
```

<a id="sym-1315242"></a>

## AnimStreamableCookStats::__anon5ada466c0102

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 52 · function

```
AnimStreamableCookStats::__anon5ada466c0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Вызывает UsageStats.LogStats(AddStat, TEXT("AnimStreamable.Usage"), TEXT(""))
```

<a id="sym-1315243"></a>

## FAnimStreamableChunk::Serialize

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 74 · function

```
void FAnimStreamableChunk::Serialize(FArchive & Ar,UAnimStreamable * Owner,int32 ChunkIndex)
```

AST · строки 74–121

```
76 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAnimStreamableChunk::Serialize"), STAT_StreamedAnimChunk_Serialize, STATGROUP_LoadTime)
78 Объявляет — bool bCooked = Ar.IsCooking();
79 Операция — Ar << bCooked
81 Операция — Ar << StartTime
82 Операция — Ar << SequenceLength
84 Если (bCooked)
86   Если (ChunkIndex == 0)
89     Если (Ar.IsLoading())
91       Вызывает check(!CompressedAnimSequence)
92       Записывает в CompressedAnimSequence значение new FCompressedAnimSequence()
94     Вызывает CompressedAnimSequence->SerializeCompressedData(Ar, false, Owner, Owner->GetSkeleton(), Owner->BoneCompressionSettings, Owner->CurveCompressionSettings, false)
96   Иначе
98     Вызывает BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
100     Если (Ar.IsSaving())
103       Объявляет — TArray<uint8> TempBytes;
104       Объявляет — const int32 InitialSize = CompressedAnimSequence->CompressedDataStructure->GetApproxCompressedSize();
105       Вызывает TempBytes.Reset(InitialSize)
107       Объявляет — FMemoryWriter TempAr(TempBytes, true);
108       Вызывает TempAr.SetFilterEditorOnly(Ar.IsFilterEditorOnly())
109       Вызывает CompressedAnimSequence->SerializeCompressedData(TempAr, false, Owner, Owner->GetSkeleton(), Owner->BoneCompressionSettings, Owner->CurveCompressionSettings, false)
111       Вызывает BulkData.Lock(LOCK_READ_WRITE)
112       Объявляет — void* ChunkData = BulkData.Realloc(TempBytes.Num());
113       Вызывает FMemory::Memcpy(ChunkData, TempBytes.GetData(), TempBytes.Num())
114       Вызывает BulkData.Unlock()
118     Вызывает BulkData.Serialize(Ar, Owner, ChunkIndex, false)
```

<a id="sym-1315244"></a>

## FStreamableAnimPlatformData::Serialize

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 123 · function

```
void FStreamableAnimPlatformData::Serialize(FArchive & Ar,UAnimStreamable * Owner)
```

AST · строки 123–137

```
125 Объявляет — int32 NumChunks = Chunks.Num();
126 Операция — Ar << NumChunks
128 Если (Ar.IsLoading())
130   Вызывает Chunks.Reset(NumChunks)
131   Вызывает Chunks.AddDefaulted(NumChunks)
133 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < NumChunks; ++ChunkIndex)
135   Вызывает Chunks[ChunkIndex].Serialize(Ar, Owner, ChunkIndex)
```

<a id="sym-1315245"></a>

## UAnimStreamable::UAnimStreamable

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 139 · function

```
UAnimStreamable::UAnimStreamable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 139–146

```
140 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , RunningAnimPlatformData(nullptr)
145 Записывает в bUseRawDataOnly значение true
```

<a id="sym-1315246"></a>

## UAnimStreamable::PreSave

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 148 · function

```
void UAnimStreamable::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 148–160

```
150 Ветка препроцессора — #if WITH_EDITOR
151   Объявляет — const ITargetPlatform* TargetPlatform = ObjectSaveContext.GetTargetPlatform();
152   Если (TargetPlatform)
154     Вызывает RequestCompressedData(TargetPlatform)
159 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1315247"></a>

## UAnimStreamable::Serialize

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 162 · function

```
void UAnimStreamable::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 162–232

```
164 Вызывает Super::Serialize(Ar)
166 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
168 Объявляет — bool bCooked = Ar.IsCooking();
169 Операция — Ar << bCooked
171 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
173   Вызывает UE_LOGF(LogAnimation, Fatal, "This platform requires cooked packages, and animation data was not cooked into %ls.", *GetFullName())
176 Ветка препроцессора — #if WITH_EDITORONLY_DATA
177   Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::ReintroduceAnimationDataModelInterface)
180     Если (SourceSequence && !SourceSequence->HasAnyFlags(RF_NeedPostLoad))
182       Записывает в SamplingFrameRate значение SourceSequence->GetSamplingFrameRate()
184     Иначе
186       Объявляет — const int32 NumberOfFrames = FMath::Max(NumberOfKeys - 1, 1);
189       Объявляет — const double DecimalFrameRate = (double)NumberOfFrames / ((double)GetPlayLength() > 0.0 ? (double)GetPlayLength() : 1.0);
192       Объявляет — const double Denominator = 1000000.0;
193       Записывает в SamplingFrameRate значение FFrameRate(DecimalFrameRate * Denominator, Denominator)
196       Объявляет — TArrayView<const FCommonFrameRateInfo> CommonFrameRates = FModuleManager::LoadModulePtr<ITimeManagementModule>("TimeManagement")->GetAllCommonFrameRates();
197       Перебор — for (const FCommonFrameRateInfo& Info : CommonFrameRates)
199         Объявляет — const bool bDoesNotAlreadyMatch = Info.FrameRate.Denominator != SamplingFrameRate.Denominator && Info.FrameRate.Numerator != SamplingFrameRate.Numerator;
201         Если (bDoesNotAlreadyMatch && FMath::IsNearlyEqual(SamplingFrameRate.AsInterval(), Info.FrameRate.AsInterval()))
203           Записывает в SamplingFrameRate значение Info.FrameRate
204           Выходит из ближайшего цикла или switch — break;
211 Если (bCooked)
213   Если (Ar.IsLoading())
215     Вызывает GetRunningPlatformData().Serialize(Ar, this)
217   Иначе
219     Объявляет — FStreamableAnimPlatformData& PlatformData = GetStreamingAnimPlatformData(Ar.CookingTarget());
220     Вызывает PlatformData.Serialize(Ar, this)
224 Ветка препроцессора — #if WITH_EDITORONLY_DATA
225   Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RenamingAnimationNumFrames)
227     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NumberOfKeys = NumFrames;
229     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1315248"></a>

## UAnimStreamable::HandleAssetPlayerTickedInternal

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 234 · function

```
void UAnimStreamable::HandleAssetPlayerTickedInternal(FAnimAssetTickContext & Context,const float PreviousTime,const float MoveDelta,const FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue) const
```

AST · строки 234–243

```
236 Вызывает Super::HandleAssetPlayerTickedInternal(Context, PreviousTime, MoveDelta, Instance, NotifyQueue)
238 Объявляет — const int32 ChunkIndex = GetChunkIndexForTime(GetRunningPlatformData().Chunks, PreviousTime);
239 Объявляет — IAnimationStreamingManager& StreamingManager = IStreamingManager::Get().GetAnimationStreamingManager();
240 Объявляет — const FCompressedAnimSequence* CurveCompressedDataChunk = StreamingManager.GetLoadedChunk(this, ChunkIndex, true);
```

<a id="sym-1315249"></a>

## PreviousChunkIndex

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 245 · function

```
int32 PreviousChunkIndex(int32 ChunkIndex,int32 NumChunks)
```

AST · строки 245–248

```
247 Возвращает (ChunkIndex + NumChunks - 1) % NumChunks
```

<a id="sym-1315250"></a>

## UAnimStreamable::GetAnimationPose

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 250 · function

```
void UAnimStreamable::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

AST с фрагментами · строки 250–403

```
252 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimStreamable_GetAnimationPose)
253 Вызывает CSV_SCOPED_TIMING_STAT(Animation, AnimStreamable_GetAnimationPose)
255 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
256 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
258 Вызывает OutPose.ResetToRefPose()
260 Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
263 Объявляет — const bool bIsBakedAdditive = false;
264 Объявляет — const EAdditiveAnimationType AdditiveType = AAT_None;
266 Объявляет — const USkeleton* MySkeleton = GetSkeleton();
267 Если (!MySkeleton)
269   Если (bIsBakedAdditive)
271     Вызывает OutPose.ResetToAdditiveIdentity()
273   Иначе
275     Вызывает OutPose.ResetToRefPose()
277   Завершает вызов без значения
280 Объявляет — const bool bDisableRetargeting = RequiredBones.GetDisableRetargeting();
283 Если (bIsBakedAdditive)
286   Вызывает OutPose.ResetToAdditiveIdentity()
288 Иначе
291   Если (bDisableRetargeting)
293     Объявляет — TArray<FTransform> const& AuthoredOnRefSkeleton = MySkeleton->GetRefLocalPoses(RetargetSource);
294     Объявляет — TArray<FBoneIndexType> const& RequireBonesIndexArray = RequiredBones.GetBoneIndicesArray();
296     Объявляет — int32 const NumRequiredBones = RequireBonesIndexArray.Num();
297     Перебор — for (FCompactPoseBoneIndex PoseBoneIndex : OutPose.ForEachBoneIndex())
299       Объявляет — int32 const& SkeletonBoneIndex = RequiredBones.GetSkeletonIndex(PoseBoneIndex);
302       Вызывает checkSlow(SkeletonBoneIndex != INDEX_NONE)
303       Записывает в OutPose[PoseBoneIndex] значение AuthoredOnRefSkeleton[SkeletonBoneIndex]
306   Иначе
308     Вызывает OutPose.ResetToRefPose()
313 Объявляет — FRootMotionReset RootMotionReset(bEnableRootMotion, RootMotionRootLock, #if WITH_EDITOR !ExtractionContext.bIgnoreRootLock && #endif // WITH_EDITOR bForceRootLock, FTransform(), false);
320 Ветка препроцессора — #if WITH_EDITOR
321   Если (IsDataModelValid() && (!HasRunningPlatformData() || RequiredBones.ShouldUseRawData()))
324     Вызывает ValidateModel()
326     Объявляет — const UE::Anim::DataModel::FEvaluationContext EvaluationContext(ExtractionContext.CurrentTime, DataModelInterface->GetFrameRate(), RetargetSource, MySkeleton->GetRefLocalPoses(RetargetSource), Interpolation);
327     Вызывает DataModelInterface->Evaluate(OutAnimationPoseData, EvaluationContext)
329     Если ((ExtractionContext.bExtractRootMotion && RootMotionReset.bEnableRootMotion) || RootMotionReset.bForceRootLock)
331       Вызывает RootMotionReset.ResetRootBoneForRootMotion(OutPose[FCompactPoseBoneIndex(0)], RequiredBones)
333     Завершает вызов без значения
337 Объявляет — const FStreamableAnimPlatformData& StreamableAnimData = GetRunningPlatformData();
339 Объявляет — const int32 ChunkIndex = GetChunkIndexForTime(StreamableAnimData.Chunks, ExtractionContext.CurrentTime);
340 Если (ensureMsgf(ChunkIndex != INDEX_NONE, TEXT("Could not get valid chunk with Time %.2f for Streaming Anim %s"), ExtractionContext.CurrentTime, *GetFullName()))
342   Объявляет — const FAnimStreamableChunk& CurrentChunk = StreamableAnimData.Chunks[ChunkIndex];
343   Объявляет — const IAnimationStreamingManager& StreamingManager = IStreamingManager::Get().GetAnimationStreamingManager();
345   Объявляет — const bool bUsingFirstChunk = (ChunkIndex == 0);
347   Объявляет — const FCompressedAnimSequence* CurveCompressedDataChunk = StreamingManager.GetLoadedChunk(this, 0, bUsingFirstChunk);
349   Если (!CurveCompressedDataChunk)
351     Ветка препроцессора — #if WITH_EDITOR
352       Записывает в CurveCompressedDataChunk значение StreamableAnimData.Chunks[0].CompressedAnimSequence
353       Ветка препроцессора — #else
354         Вызывает UE_LOGF(LogAnimation, Warning, "Failed to get streamed compressed data Time: %.2f, ChunkIndex:%i, Anim: %ls", ExtractionContext.CurrentTime, 0, *GetFullName())
355         Завершает вызов без значения
359   Вызывает CurveCompressedDataChunk->CurveCompressionCodec->DecompressCurves(*CurveCompressedDataChunk, OutCurve, ExtractionContext.CurrentTime)
361   Объявляет — const FCompressedAnimSequence* CompressedData = bUsingFirstChunk ? CurveCompressedDataChunk : StreamingManager.GetLoadedChunk(this, ChunkIndex, true);
363   Объявляет — double ChunkCurrentTime = ExtractionContext.CurrentTime - CurrentChunk.StartTime;
364   Если (!CompressedData)
366     Ветка препроцессора — #if WITH_EDITOR
367       Записывает в CompressedData значение CurrentChunk.CompressedAnimSequence
368       Ветка препроцессора — #else
369         Объявляет — const int32 NumChunks = StreamableAnimData.Chunks.Num();
371         Объявляет — int32 FallbackChunkIndex = ChunkIndex;
372         Цикл с условием — while (!CompressedData)
374           Записывает в FallbackChunkIndex значение PreviousChunkIndex(FallbackChunkIndex, NumChunks)
375           Если (FallbackChunkIndex == ChunkIndex)
378             Вызывает UE_LOGF(LogAnimation, Warning, "Failed to get ANY streamed compressed data Time: %.2f, ChunkIndex:%i, Anim: %ls", ExtractionContext.CurrentTime, ChunkIndex, *GetFullName())
379             Завершает вызов без значения
381           Записывает в CompressedData значение StreamingManager.GetLoadedChunk(this, FallbackChunkIndex, false)
382           Записывает в ChunkCurrentTime значение StreamableAnimData.Chunks[FallbackChunkIndex].SequenceLength
385         Вызывает UE_LOGF(LogAnimation, Warning, "Failed to get streamed compressed data Time: %.2f, ChunkIndex:%i - Using Chunk %i Anim: %ls", ExtractionContext.CurrentTime, ChunkIndex, FallbackChunkIndex, *GetFullName())
389   Объявляет — const int32 NumTracks = CompressedData->CompressedTrackToSkeletonMapTable.Num();
390   Если (NumTracks == 0)
392     Завершает вызов без значения
395   Объявляет — FAnimExtractContext ChunkExtractionContext(ChunkCurrentTime, ExtractionContext.bExtractRootMotion);
396   Записывает в ChunkExtractionContext.BonesRequired значение ExtractionContext.BonesRequired
397   Записывает в ChunkExtractionContext.PoseCurves значение ExtractionContext.PoseCurves
400   Объявляет — FAnimSequenceDecompressionContext Context(SamplingFrameRate, CurrentChunk.NumFrames, Interpolation, GetFName(), *CompressedData->CompressedDataStructure.Get(), GetSkeleton()->GetRefLocalPoses(), CompressedData->CompressedTrackToSkeletonMapTable, GetSkeleton(), bIsBakedAdditive, AdditiveType);
401   Вызывает UE::Anim::Decompression::DecompressPose(OutPose, *CompressedData, ChunkExtractionContext, Context, RetargetSource, RootMotionReset)
```

<a id="sym-1315251"></a>

## UAnimStreamable::PostLoad

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 405 · function

```
void UAnimStreamable::PostLoad()
```

AST · строки 405–431

```
409 Вызывает Super::PostLoad()
411 Ветка препроцессора — #if WITH_EDITOR
412   Если (UAnimSequence* NonConstSeq = const_cast<UAnimSequence*>(ToRawPtr(SourceSequence)))
414     Вызывает NonConstSeq->ConditionalPreload()
415     Вызывает NonConstSeq->ConditionalPostLoad()
418   Объявляет — const bool bRequiresModelPopulation = GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::IntroducingAnimationDataModel;
419   Объявляет — const FGuid CurrentGuid = SourceSequence ? SourceSequence->GetDataModel()->GenerateGuid() : FGuid();
420   Если (SourceSequence && ( CurrentGuid != RawDataGuid || bRequiresModelPopulation))
422     Вызывает InitFrom(SourceSequence)
424   Иначе
426     Вызывает RequestCompressedData()
428   Ветка препроцессора — #else
429     Вызывает IStreamingManager::Get().GetAnimationStreamingManager().AddStreamingAnim(this)
```

<a id="sym-1315252"></a>

## UAnimStreamable::FinishDestroy

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 433 · function

```
void UAnimStreamable::FinishDestroy()
```

AST · строки 433–438

```
435 Вызывает Super::FinishDestroy()
437 Вызывает IStreamingManager::Get().GetAnimationStreamingManager().RemoveStreamingAnim(this)
```

<a id="sym-1315253"></a>

## UAnimStreamable::GetResourceSizeEx

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 440 · function

```
void UAnimStreamable::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 440–452

```
442 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
443 Ветка препроцессора — #if WITH_EDITOR
444   Перебор — for (auto& AnimData : StreamableAnimPlatformData)
446     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(AnimData.Value->GetMemorySize())
448   Ветка препроцессора — #else
449     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(GetRunningPlatformData().GetMemorySize())
450     Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(IStreamingManager::Get().GetAnimationStreamingManager().GetMemorySizeForAnim(this))
```

<a id="sym-1315254"></a>

## UAnimStreamable::GetChunkIndexForTime

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 454 · function

```
int32 UAnimStreamable::GetChunkIndexForTime(const TArray<FAnimStreamableChunk> & Chunks,float CurrentTime) const
```

AST · строки 454–467

```
456 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Chunks.Num(); ++ChunkIndex)
458   Объявляет — const float ChunkLength = Chunks[ChunkIndex].SequenceLength;
460   Если (CurrentTime < ChunkLength)
462     Возвращает ChunkIndex
464   Обновляет CurrentTime операцией -= с ChunkLength
466 Возвращает Chunks.Num() - 1
```

<a id="sym-1315255"></a>

## UAnimStreamable::InitFrom

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 470 · function

```
void UAnimStreamable::InitFrom(const UAnimSequence * InSourceSequence)
```

AST с фрагментами · строки 470–505

```
472 Вызывает Modify()
473 Вызывает SetSkeleton(InSourceSequence->GetSkeleton())
474 Записывает в SourceSequence значение InSourceSequence
476 Записывает в BoneCompressionSettings значение InSourceSequence->BoneCompressionSettings
477 Записывает в CurveCompressionSettings значение InSourceSequence->CurveCompressionSettings
479 Записывает в DataModelInterface значение StaticDuplicateObject(InSourceSequence->GetDataModelInterface().GetObject(), this)
480 Записывает в VariableFrameStrippingSettings значение InSourceSequence->VariableFrameStrippingSettings
483 Записывает в Controller значение DataModelInterface->GetController()
484 Вызывает Controller->SetModel(DataModelInterface)
486 Записывает в Notifies значение InSourceSequence->Notifies
487 Вызывает Controller->SetNumberOfFrames(InSourceSequence->GetDataModel()->GetNumberOfFrames())
488 Записывает в RateScale значение InSourceSequence->RateScale
489 Записывает в Interpolation значение InSourceSequence->Interpolation
490 Записывает в RetargetSource значение InSourceSequence->RetargetSource
491 Записывает в NumberOfKeys значение DataModelInterface->GetNumberOfKeys()
492 Записывает в SamplingFrameRate значение SourceSequence->GetDataModel()->GetFrameRate()
493 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SequenceLength = SamplingFrameRate.AsSeconds(NumberOfKeys - 1);
495 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Controller->NotifyPopulated();
499 Записывает в bEnableRootMotion значение InSourceSequence->bEnableRootMotion
500 Записывает в RootMotionRootLock значение InSourceSequence->RootMotionRootLock
501 Записывает в bForceRootLock значение InSourceSequence->bForceRootLock
502 Записывает в bUseNormalizedRootMotionScale значение InSourceSequence->bUseNormalizedRootMotionScale
504 Вызывает UpdateRawData()
```

<a id="sym-1315256"></a>

## GetChunkDDCKey

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 507 · function

```
FString GetChunkDDCKey(const FString & BaseKey,uint32 ChunkIndex)
```

AST · строки 507–513

```
509 Возвращает FString::Printf(TEXT("%s%u"), *BaseKey, ChunkIndex )
```

<a id="sym-1315257"></a>

## UAnimStreamable::RequestCompressedData

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 516 · function

```
void UAnimStreamable::RequestCompressedData(const ITargetPlatform * Platform)
```

AST · строки 516–617

```
518 Вызывает check(IsInGameThread())
520 Записывает в bUseRawDataOnly значение true
522 Объявляет — USkeleton* CurrentSkeleton = GetSkeleton();
523 Если (CurrentSkeleton == nullptr)
525   Завершает вызов без значения
528 Если (GetOutermost() == GetTransientPackage())
530   Завершает вызов без значения
533 Если (FPlatformProperties::RequiresCookedData())
535   Завершает вызов без значения
538 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
539 Если (!TPM)
541   Завершает вызов без значения
544 Если (!Platform)
546   Записывает в Platform значение TPM->GetRunningTargetPlatform()
547   Вызывает check( Platform != nullptr )
550 Объявляет — const bool bIsRunningPlatform = Platform->IsRunningPlatform();
552 Если (bIsRunningPlatform)
554   Вызывает IStreamingManager::Get().GetAnimationStreamingManager().RemoveStreamingAnim(this)
557 Если (BoneCompressionSettings == nullptr || !BoneCompressionSettings->AreSettingsValid())
559   Записывает в BoneCompressionSettings значение FAnimationUtils::GetDefaultAnimationBoneCompressionSettings()
562 Если (CurveCompressionSettings == nullptr || !CurveCompressionSettings->AreSettingsValid())
564   Записывает в CurveCompressionSettings значение FAnimationUtils::GetDefaultAnimationCurveCompressionSettings()
567 Если (VariableFrameStrippingSettings == nullptr)
569   Записывает в VariableFrameStrippingSettings значение FAnimationUtils::GetDefaultVariableFrameStrippingSettings()
572 Вызывает checkf(Platform, TEXT("Failed to specify platform for streamable animation compression"))
574 Объявляет — FStreamableAnimPlatformData& PlatformData = GetStreamingAnimPlatformData(Platform);
576 Если (bIsRunningPlatform)
578   Записывает в RunningAnimPlatformData значение &PlatformData
581 Вызывает PlatformData.Reset()
583 Объявляет — float ChunkSizeSeconds = GetChunkSizeSeconds(Platform);
585 Объявляет — uint32 NumChunks = 1;
586 Если (Platform->AllowAudioVisualData() && ChunkSizeSeconds > 0.f)
588   Записывает в ChunkSizeSeconds значение FMath::Max(ChunkSizeSeconds, MINIMUM_CHUNK_SIZE)
589   Объявляет — const int32 InitialNumChunks = FMath::FloorToInt(GetPlayLength() / ChunkSizeSeconds);
590   Записывает в NumChunks значение FMath::Max(InitialNumChunks, 1)
593 Объявляет — const int32 NumFramesToChunk = NumberOfKeys - 1;
594 Объявляет — const int32 FramesPerChunk = NumFramesToChunk / NumChunks;
596 Вызывает PlatformData.Chunks.AddDefaulted(NumChunks)
598 Объявляет — const FString BaseDDCKey = GetBaseDDCKey(NumChunks, Platform);
600 Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < NumChunks; ++ChunkIndex)
602   Объявляет — FString ChunkDDCKey = GetChunkDDCKey(BaseDDCKey, ChunkIndex);
604   Объявляет — const bool bLastChunk = (ChunkIndex == (NumChunks - 1));
605   Объявляет — const uint32 FrameStart = ChunkIndex * FramesPerChunk;
606   Объявляет — const uint32 FrameEnd = bLastChunk ? NumFramesToChunk : (ChunkIndex + 1) * FramesPerChunk;
608   Вызывает RequestCompressedDataForChunk(ChunkDDCKey, PlatformData.Chunks[ChunkIndex], ChunkIndex, FrameStart, FrameEnd, Platform)
611 Если (bIsRunningPlatform)
613   Вызывает IStreamingManager::Get().GetAnimationStreamingManager().AddStreamingAnim(this)
```

<a id="sym-1315258"></a>

## UAnimStreamable::GetChunkSizeSeconds

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 619 · function

```
float UAnimStreamable::GetChunkSizeSeconds(const ITargetPlatform * Platform) const
```

AST · строки 619–632

```
621 Объявляет — float CVarPlatformChunkSizeSeconds = 1.f;
622 Если (UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(Platform->IniPlatformName()))
624   Если (!DeviceProfile->GetConsolidatedCVarValue(ChunkSizeSecondsCVarName, CVarPlatformChunkSizeSeconds))
626     Записывает в CVarPlatformChunkSizeSeconds значение MINIMUM_CHUNK_SIZE
631 Возвращает CVarPlatformChunkSizeSeconds
```

<a id="sym-1315259"></a>

## MakeKeyChunk

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 635 · function

```
void MakeKeyChunk(const TArray<KeyInType> & SrcKeys,TArray<KeyOutType> & DestKeys,int32 NumberOfKeys,const uint32 FrameStart,const uint32 FrameEnd,Predicate InPredicate)
```

AST · строки 635–651

```
637 Если (SrcKeys.Num() == 1)
639   Вызывает DestKeys.Add(::Invoke(InPredicate, SrcKeys[0]))
641 Иначе
643   Вызывает check(SrcKeys.Num() == NumberOfKeys)
645   Вызывает DestKeys.Reset((FrameEnd - FrameStart) + 1)
646   Цикл — for (uint32 FrameIndex = FrameStart; FrameIndex <= FrameEnd; ++FrameIndex)
648     Вызывает DestKeys.Add(::Invoke(InPredicate, SrcKeys[FrameIndex]))
```

<a id="sym-1315260"></a>

## UAnimStreamable::RequestCompressedDataForChunk

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 653 · function

```
void UAnimStreamable::RequestCompressedDataForChunk(const FString & ChunkDDCKey,FAnimStreamableChunk & Chunk,const int32 ChunkIndex,const uint32 FrameStart,const uint32 FrameEnd,const ITargetPlatform * Platform)
```

AST с фрагментами · строки 653–763

```
657 Объявляет — TArray<uint8> OutData;
659 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AnimStreamableCookStats::UsageStats.TimeSyncWork())
659 Операция — ;
661 Объявляет — bool bNeedToCleanUpAnimCompressor = true;
662 Объявляет — FDerivedDataAnimationCompression* AnimCompressor = new FDerivedDataAnimationCompression(TEXT("StreamAnim"), ChunkDDCKey);
664 Объявляет — const FString FinalDDCKey = FDerivedDataCacheInterface::BuildCacheKey(AnimCompressor->GetPluginName(), AnimCompressor->GetVersionString(), *AnimCompressor->GetPluginSpecificCacheKeySuffix());
667 Объявляет — bool bSkipDDC = false;
669 Объявляет — const int32 ChunkNumFrames = FrameEnd - FrameStart;
670 Записывает в Chunk.StartTime значение SamplingFrameRate.AsSeconds(static_cast<int32>(FrameStart))
671 Записывает в Chunk.SequenceLength значение SamplingFrameRate.AsSeconds(ChunkNumFrames)
672 Записывает в Chunk.NumFrames значение ChunkNumFrames
674 Если (!bSkipDDC && GetDerivedDataCacheRef().GetSynchronous(*FinalDDCKey, OutData, GetPathName()))
676   Вызывает COOK_STAT(Timer.AddHit(OutData.Num()))
678 Иначе
680   Объявляет — FCompressibleAnimRef CompressibleData = MakeShared<FCompressibleAnimData, ESPMode::ThreadSafe>(BoneCompressionSettings, CurveCompressionSettings, GetSkeleton(), Interpolation, Chunk.SequenceLength, ChunkNumFrames+1, Platform);
682   Объявляет — TArray<FName> TrackNames;
683   Вызывает DataModelInterface->GetBoneTrackNames(TrackNames)
685   Вызывает CompressibleData->TrackToSkeletonMapTable.Empty()
687   Объявляет — TArray<FTransform> BoneTransforms;
688   Перебор — for (const FName& TrackName : TrackNames)
690     Объявляет — const int32 BoneIndex = GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(TrackName);
691     Если (BoneIndex != INDEX_NONE)
693       Объявляет — FRawAnimSequenceTrack& DestTrack = CompressibleData->RawAnimationData.AddDefaulted_GetRef();
695       Вызывает BoneTransforms.Reset()
696       Вызывает DataModelInterface->GetBoneTrackTransforms(TrackName, BoneTransforms)
699       Вызывает MakeKeyChunk(BoneTransforms, DestTrack.PosKeys, NumberOfKeys, FrameStart, FrameEnd, [](const FTransform& BoneTransform) -> FVector3f { return FVector3f(BoneTransform.GetLocation()); })
704       Вызывает MakeKeyChunk(BoneTransforms, DestTrack.RotKeys, NumberOfKeys, FrameStart, FrameEnd, [](const FTransform& BoneTransform) -> FQuat4f { return FQuat4f(BoneTransform.GetRotation()); })
709       Вызывает MakeKeyChunk(BoneTransforms, DestTrack.ScaleKeys, NumberOfKeys, FrameStart, FrameEnd, [](const FTransform& BoneTransform) -> FVector3f { return FVector3f(BoneTransform.GetScale3D()); })
714       Вызывает CompressibleData->TrackToSkeletonMapTable.Add(BoneIndex)
718   Если (FrameStart == 0)
721     Записывает в CompressibleData->RawFloatCurves значение DataModelInterface->GetFloatCurves()
725   Записывает в CompressibleData->bDataFetched значение true
726   Вызывает AnimCompressor->SetCompressibleData(CompressibleData)
728   Если (bSkipDDC)
730     Вызывает AnimCompressor->Build(OutData)
731     Вызывает COOK_STAT(Timer.AddMiss(OutData.Num()))
733   Иначе
733     Если (AnimCompressor->CanBuild())
735       Записывает в bNeedToCleanUpAnimCompressor значение false
736       Объявляет — bool bBuilt = false;
737       Объявляет — const bool bSuccess = GetDerivedDataCacheRef().GetSynchronous(AnimCompressor, OutData, &bBuilt);
738       Вызывает COOK_STAT(Timer.AddHitOrMiss(!bSuccess || bBuilt ? FCookStats::CallStats::EHitOrMiss::Miss : FCookStats::CallStats::EHitOrMiss::Hit, OutData.Num()))
740     Иначе
742       Вызывает COOK_STAT(Timer.TrackCyclesOnly())
746 Если (bNeedToCleanUpAnimCompressor)
748   Операция — delete AnimCompressor
749   Записывает в AnimCompressor значение nullptr
753 Вызывает check(OutData.Num() > 0)
755 Объявляет — FMemoryReader MemAr(OutData);
757 Если (!Chunk.CompressedAnimSequence)
759   Записывает в Chunk.CompressedAnimSequence значение new FCompressedAnimSequence()
761 Вызывает Chunk.CompressedAnimSequence->SerializeCompressedData(MemAr, true, this, this->GetSkeleton(), BoneCompressionSettings, CurveCompressionSettings)
```

<a id="sym-1315261"></a>

## UAnimStreamable::RequestCompressedDataForChunk::__anon5ada466c0202

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 700 · function

```
FVector3f UAnimStreamable::RequestCompressedDataForChunk::__anon5ada466c0202(const FTransform& BoneTransform)
```

Лямбда AST · строки 700–702

```
699 Захват лямбды — []
701 Возвращает FVector3f(BoneTransform.GetLocation())
```

<a id="sym-1315262"></a>

## UAnimStreamable::RequestCompressedDataForChunk::__anon5ada466c0302

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 705 · function

```
FQuat4f UAnimStreamable::RequestCompressedDataForChunk::__anon5ada466c0302(const FTransform& BoneTransform)
```

Лямбда AST · строки 705–707

```
704 Захват лямбды — []
706 Возвращает FQuat4f(BoneTransform.GetRotation())
```

<a id="sym-1315263"></a>

## UAnimStreamable::RequestCompressedDataForChunk::__anon5ada466c0402

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 710 · function

```
FVector3f UAnimStreamable::RequestCompressedDataForChunk::__anon5ada466c0402(const FTransform& BoneTransform)
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — []
711 Возвращает FVector3f(BoneTransform.GetScale3D())
```

<a id="sym-1315264"></a>

## UAnimStreamable::UpdateRawData

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 765 · function

```
void UAnimStreamable::UpdateRawData()
```

AST · строки 765–772

```
767 Если (IsDataModelValid())
769   Записывает в RawDataGuid значение DataModelInterface->GenerateGuid()
770   Вызывает RequestCompressedData()
```

<a id="sym-1315265"></a>

## UAnimStreamable::GetBaseDDCKey

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 774 · function

```
FString UAnimStreamable::GetBaseDDCKey(uint32 NumChunks,const ITargetPlatform * TargetPlatform) const
```

AST · строки 774–801

```
785 Объявляет — FArcToHexString ArcToHexString;
787 Операция — ArcToHexString.Ar << NumChunks
788 Вызывает BoneCompressionSettings->PopulateDDCKey(UE::Anim::Compression::FAnimDDCKeyArgs(*this, TargetPlatform), ArcToHexString.Ar)
789 Вызывает CurveCompressionSettings->PopulateDDCKey(ArcToHexString.Ar)
790 Вызывает VariableFrameStrippingSettings->PopulateDDCKey(UE::Anim::Compression::FAnimDDCKeyArgs(*this, TargetPlatform), ArcToHexString.Ar)
792 Объявляет — FString Ret = FString::Printf(TEXT("%s%s%s%s_%s"), StreamingAnimChunkVersion, *RawDataGuid.ToString(), *GetSkeleton()->GetGuid().ToString(), *GetSkeleton()->GetVirtualBoneGuid().ToString(), *ArcToHexString.MakeString() );
800 Возвращает Ret
```

<a id="sym-1315266"></a>

## UAnimStreamable::GetStreamingAnimPlatformData

Source/Runtime/Engine/Private/Animation/AnimStreamable.cpp, строка 805 · function

```
FStreamableAnimPlatformData & UAnimStreamable::GetStreamingAnimPlatformData(const ITargetPlatform * Platform)
```

Границы Ctags · строки 805–818

```
807 Ветка препроцессора — #if WITH_EDITOR
808   Объявляет — FStreamableAnimPlatformData** Data = StreamableAnimPlatformData.Find(Platform);
809   Если (!Data)
811     Возвращает *StreamableAnimPlatformData.Add(Platform, new FStreamableAnimPlatformData())
813   Вызывает checkf(*Data, TEXT("StreamableAnimPlatformData contains nullptr!"))
814   Возвращает **Data
815   Ветка препроцессора — #else
816     Возвращает RunningAnimPlatformData
```

<a id="sym-1315267"></a>

## FAnimSubsystem_Base::OnPostLoadDefaults

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Base.cpp, строка 9 · function

```
void FAnimSubsystem_Base::OnPostLoadDefaults(FAnimSubsystemPostLoadDefaultsContext & InContext)
```

AST · строки 9–12

```
11 Вызывает PatchValueHandlers(InContext.DefaultAnimInstance->GetClass())
```

<a id="sym-1315268"></a>

## FAnimSubsystem_Base::PatchValueHandlers

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Base.cpp, строка 14 · function

```
void FAnimSubsystem_Base::PatchValueHandlers(UClass * InClass)
```

AST · строки 14–35

```
16 Объявляет — FScopeLock Lock(&ValueHandlersCriticalSection);
18 Вызывает ExposedValueHandlers.Reset()
20 Объявляет — void* SparseClassData = const_cast<void*>(InClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull));
21 Вызывает check(SparseClassData)
22 Цикл — for (TFieldIterator<FProperty> ItParam(InClass->GetSparseClassDataStruct()); ItParam; ++ItParam)
24   Если (FStructProperty* StructProperty = CastField<FStructProperty>(*ItParam))
26     Если (StructProperty->Struct->IsChildOf(FAnimNodeExposedValueHandler::StaticStruct()))
28       Объявляет — FExposedValueHandler& NewHandler = ExposedValueHandlers.AddDefaulted_GetRef();
29       Записывает в NewHandler.HandlerStruct значение StructProperty->Struct
30       Записывает в NewHandler.Handler значение StructProperty->ContainerPtrToValuePtr<FAnimNodeExposedValueHandler>(SparseClassData)
31       Вызывает NewHandler.Handler->Initialize(InClass)
```

<a id="sym-1315269"></a>

## FAnimSubsystem_Base::FAnimSubsystem_Base

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Base.cpp, строка 38 · function

```
FAnimSubsystem_Base::FAnimSubsystem_Base(const FAnimSubsystem_Base & Other)
```

AST · строки 38–41

```
39 Инициализирует — : ExposedValueHandlers(Other.ExposedValueHandlers)
40 Пустое тело функции.
```

<a id="sym-1315270"></a>

## FAnimSubsystem_Base::operator =

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Base.cpp, строка 43 · function

```
FAnimSubsystem_Base & FAnimSubsystem_Base::operator =(const FAnimSubsystem_Base & Other)
```

Границы Ctags · строки 43–52

```
46 Объявляет — FScopeLock Lock(&ValueHandlersCriticalSection);
47 Объявляет — FScopeLock OtherLock(&Other.ValueHandlersCriticalSection);
49 Записывает в ExposedValueHandlers значение Other.ExposedValueHandlers
51 Возвращает *this
```

<a id="sym-1315271"></a>

## FAnimNodeRelevancyStatus::GetCurrentWeight

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 9 · function

```
float FAnimNodeRelevancyStatus::GetCurrentWeight() const
```

AST · строки 9–12

```
11 Возвращает CurrentWeight
```

<a id="sym-1315272"></a>

## FAnimNodeRelevancyStatus::GetPreviousWeight

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 14 · function

```
float FAnimNodeRelevancyStatus::GetPreviousWeight() const
```

AST · строки 14–17

```
16 Возвращает PreviousWeight
```

<a id="sym-1315273"></a>

## FAnimNodeRelevancyStatus::IsStartingBlendingOut

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 19 · function

```
bool FAnimNodeRelevancyStatus::IsStartingBlendingOut() const
```

AST · строки 19–22

```
21 Возвращает FAnimWeight::IsFullWeight(PreviousWeight) && !FAnimWeight::IsFullWeight(CurrentWeight)
```

<a id="sym-1315274"></a>

## FAnimNodeRelevancyStatus::IsStartingBlendingIn

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 24 · function

```
bool FAnimNodeRelevancyStatus::IsStartingBlendingIn() const
```

AST · строки 24–27

```
26 Возвращает !FAnimWeight::IsRelevant(PreviousWeight) && FAnimWeight::IsRelevant(CurrentWeight)
```

<a id="sym-1315275"></a>

## FAnimNodeRelevancyStatus::IsFinishingBlendingIn

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 29 · function

```
bool FAnimNodeRelevancyStatus::IsFinishingBlendingIn() const
```

AST · строки 29–32

```
31 Возвращает !FAnimWeight::IsFullWeight(PreviousWeight) && FAnimWeight::IsFullWeight(CurrentWeight)
```

<a id="sym-1315276"></a>

## FAnimNodeRelevancyStatus::IsFinishingBlendingOut

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 34 · function

```
bool FAnimNodeRelevancyStatus::IsFinishingBlendingOut() const
```

AST · строки 34–37

```
36 Возвращает FAnimWeight::IsRelevant(PreviousWeight) && !FAnimWeight::IsRelevant(CurrentWeight)
```

<a id="sym-1315277"></a>

## FAnimNodeRelevancyStatus::HasFullyBlendedIn

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 39 · function

```
bool FAnimNodeRelevancyStatus::HasFullyBlendedIn() const
```

AST · строки 39–42

```
41 Возвращает FAnimWeight::IsFullWeight(PreviousWeight) && FAnimWeight::IsFullWeight(CurrentWeight)
```

<a id="sym-1315278"></a>

## FAnimNodeRelevancyStatus::HasFullyBlendedOut

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 44 · function

```
bool FAnimNodeRelevancyStatus::HasFullyBlendedOut() const
```

AST · строки 44–47

```
46 Возвращает !FAnimWeight::IsRelevant(PreviousWeight) && !FAnimWeight::IsRelevant(CurrentWeight)
```

<a id="sym-1315279"></a>

## FAnimSubsystemInstance_NodeRelevancy::Initialize_WorkerThread

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 49 · function

```
void FAnimSubsystemInstance_NodeRelevancy::Initialize_WorkerThread()
```

Передаёт управление NodeTrackers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает NodeTrackers.Empty()
```

<a id="sym-1315280"></a>

## FAnimSubsystemInstance_NodeRelevancy::UpdateNodeRelevancy

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 54 · function

```
FAnimNodeRelevancyStatus FAnimSubsystemInstance_NodeRelevancy::UpdateNodeRelevancy(const FAnimationUpdateContext & InContext,const FAnimNode_Base & InNode)
```

AST · строки 54–71

```
56 Объявляет — FTracker& Tracker = NodeTrackers.FindOrAdd(&InNode);
58 Если (!Tracker.Counter.HasEverBeenUpdated() || !Tracker.Counter.WasSynchronizedCounter(InContext.AnimInstanceProxy->GetUpdateCounter()))
60   Записывает в Tracker.Status.CurrentWeight значение 0.0f
63 Если (!Tracker.Counter.IsSynchronized_All(InContext.AnimInstanceProxy->GetUpdateCounter()))
65   Вызывает Tracker.Counter.SynchronizeWith(InContext.AnimInstanceProxy->GetUpdateCounter())
66   Записывает в Tracker.Status.PreviousWeight значение Tracker.Status.CurrentWeight
67   Записывает в Tracker.Status.CurrentWeight значение InContext.GetFinalBlendWeight()
70 Возвращает Tracker.Status
```

<a id="sym-1315281"></a>

## FAnimSubsystemInstance_NodeRelevancy::GetNodeRelevancy

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 73 · function

```
FAnimNodeRelevancyStatus FAnimSubsystemInstance_NodeRelevancy::GetNodeRelevancy(const FAnimNode_Base & InNode) const
```

AST · строки 73–81

```
75 Если (const FTracker* Tracker = NodeTrackers.Find(&InNode))
77   Возвращает Tracker->Status
80 Возвращает FAnimNodeRelevancyStatus()
```

<a id="sym-1315282"></a>

## FAnimSubsystemInstance_NodeRelevancy::UpdateNodeInitializationStatus

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 83 · function

```
EAnimNodeInitializationStatus FAnimSubsystemInstance_NodeRelevancy::UpdateNodeInitializationStatus(const FAnimationUpdateContext & InContext,const FAnimNode_Base & InNode)
```

AST · строки 83–99

```
85 Объявляет — EAnimNodeInitializationStatus& Status = NodeInitTrackers.FindOrAdd(&InNode);
87 Выбор ветви — switch(Status)
89   Ветка EAnimNodeInitializationStatus::NotUpdated
90     Записывает в Status значение EAnimNodeInitializationStatus::InitialUpdate
91     Выходит из ближайшего цикла или switch — break;
92   Ветка default
93   Ветка EAnimNodeInitializationStatus::InitialUpdate
94     Записывает в Status значение EAnimNodeInitializationStatus::Updated
95     Выходит из ближайшего цикла или switch — break;
98 Возвращает Status
```

<a id="sym-1315283"></a>

## FAnimSubsystemInstance_NodeRelevancy::GetNodeInitializationStatus

Source/Runtime/Engine/Private/Animation/AnimSubsystem_NodeRelevancy.cpp, строка 101 · function

```
EAnimNodeInitializationStatus FAnimSubsystemInstance_NodeRelevancy::GetNodeInitializationStatus(const FAnimNode_Base & InNode) const
```

Возвращает результат NodeInitTrackers.FindRef с аргументами &InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает NodeInitTrackers.FindRef(&InNode)
```

<a id="sym-1315284"></a>

## FAnimSubsystem_PropertyAccess::OnPreUpdate_GameThread

Source/Runtime/Engine/Private/Animation/AnimSubsystem_PropertyAccess.cpp, строка 9 · function

```
void FAnimSubsystem_PropertyAccess::OnPreUpdate_GameThread(FAnimSubsystemUpdateContext & InContext) const
```

AST · строки 9–13

```
12 Вызывает PropertyAccess::ProcessCopies(InContext.AnimInstance, Library, PropertyAccess::FCopyBatchId((int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph))
```

<a id="sym-1315285"></a>

## FAnimSubsystem_PropertyAccess::OnPostUpdate_GameThread

Source/Runtime/Engine/Private/Animation/AnimSubsystem_PropertyAccess.cpp, строка 15 · function

```
void FAnimSubsystem_PropertyAccess::OnPostUpdate_GameThread(FAnimSubsystemUpdateContext & InContext) const
```

AST · строки 15–19

```
18 Вызывает PropertyAccess::ProcessCopies(InContext.AnimInstance, Library, PropertyAccess::FCopyBatchId((int32)EAnimPropertyAccessCallSite::GameThread_Batched_PostEventGraph))
```

<a id="sym-1315286"></a>

## FAnimSubsystem_PropertyAccess::OnPreUpdate_WorkerThread

Source/Runtime/Engine/Private/Animation/AnimSubsystem_PropertyAccess.cpp, строка 21 · function

```
void FAnimSubsystem_PropertyAccess::OnPreUpdate_WorkerThread(FAnimSubsystemParallelUpdateContext & InContext) const
```

AST · строки 21–25

```
24 Вызывает PropertyAccess::ProcessCopies(InContext.Proxy.GetAnimInstanceObject(), Library, PropertyAccess::FCopyBatchId((int32)EAnimPropertyAccessCallSite::WorkerThread_Batched_PreEventGraph))
```

<a id="sym-1315287"></a>

## FAnimSubsystem_PropertyAccess::OnPostUpdate_WorkerThread

Source/Runtime/Engine/Private/Animation/AnimSubsystem_PropertyAccess.cpp, строка 27 · function

```
void FAnimSubsystem_PropertyAccess::OnPostUpdate_WorkerThread(FAnimSubsystemParallelUpdateContext & InContext) const
```

AST · строки 27–31

```
30 Вызывает PropertyAccess::ProcessCopies(InContext.Proxy.GetAnimInstanceObject(), Library, PropertyAccess::FCopyBatchId((int32)EAnimPropertyAccessCallSite::WorkerThread_Batched_PostEventGraph))
```

<a id="sym-1315288"></a>

## FAnimSubsystem_PropertyAccess::OnPostLoad

Source/Runtime/Engine/Private/Animation/AnimSubsystem_PropertyAccess.cpp, строка 33 · function

```
void FAnimSubsystem_PropertyAccess::OnPostLoad(FAnimSubsystemPostLoadContext & InContext)
```

Передаёт управление PropertyAccess::PatchPropertyOffsets с аргументами Library. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает PropertyAccess::PatchPropertyOffsets(Library)
```

<a id="sym-1315289"></a>

## FAnimSubsystem_PropertyAccess::OnLink

Source/Runtime/Engine/Private/Animation/AnimSubsystem_PropertyAccess.cpp, строка 40 · function

```
void FAnimSubsystem_PropertyAccess::OnLink(FAnimSubsystemLinkContext & InContext)
```

Передаёт управление PropertyAccess::PatchPropertyOffsets с аргументами Library. Сам вызов записан как отдельная инструкция.

AST · строки 40–44

```
43 Вызывает PropertyAccess::PatchPropertyOffsets(Library)
```

<a id="sym-1315290"></a>

## __anon80450e5d0111::CheckLayerDataIntegrity

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 26 · function

```
void __anon80450e5d0111::CheckLayerDataIntegrity(const UAnimInstance * AnimInstance,FName FunctionName,bool bIsFree)
```

AST · строки 26–61

```
28 Объявляет — bool bFound = false;
30 Объявляет — TArray<const UAnimInstance*> AllAnimInstances;
31 Объявляет — const USkeletalMeshComponent* SkelMesh = AnimInstance->GetSkelMeshComponent();
32 Вызывает AllAnimInstances.Add(SkelMesh->GetAnimInstance())
33 Вызывает AllAnimInstances.Append(SkelMesh->GetLinkedAnimInstances())
34 Перебор — for (const UAnimInstance* LinkedAnimInstance : AllAnimInstances)
36   Объявляет — const IAnimClassInterface* const NewLinkedInstanceClass = IAnimClassInterface::GetFromClass(LinkedAnimInstance->GetClass());
37   Перебор — for (const FStructProperty* const LayerNodeProperty : NewLinkedInstanceClass->GetLinkedAnimLayerNodeProperties())
39     Объявляет — const FAnimNode_LinkedAnimLayer* const LinkedAnimLayerNode = LayerNodeProperty->ContainerPtrToValuePtr<const FAnimNode_LinkedAnimLayer>(LinkedAnimInstance);
40     Если (LinkedAnimLayerNode->GetDynamicLinkFunctionName() == FunctionName)
42       Если (LinkedAnimLayerNode->GetTargetInstance<const UAnimInstance>() == AnimInstance)
45         Если (bIsFree)
47           Вызывает check(0)
49         Иначе
52           Вызывает check(!bFound)
53           Записывает в bFound значение true
60 Вызывает check(bIsFree || bFound)
```

<a id="sym-1315291"></a>

## FLinkedAnimLayerInstanceData::AddLinkedFunction

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 66 · function

```
void FLinkedAnimLayerInstanceData::AddLinkedFunction(FName Function,UAnimInstance * AnimInstance)
```

AST · строки 66–73

```
68 Ветка препроцессора — #if LINKEDANIMLAYERSDATA_INTEGRITYCHECKS
69   Вызывает CheckLayerDataIntegrity(Instance, Function, true)
71 Вызывает check(!LinkedFunctions.Contains(Function))
72 Вызывает LinkedFunctions.Add(Function, AnimInstance)
```

<a id="sym-1315292"></a>

## FLinkedAnimLayerInstanceData::RemoveLinkedFunction

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 75 · function

```
void FLinkedAnimLayerInstanceData::RemoveLinkedFunction(FName Function)
```

AST · строки 75–82

```
77 Ветка препроцессора — #if LINKEDANIMLAYERSDATA_INTEGRITYCHECKS
78   Вызывает CheckLayerDataIntegrity(Instance, Function, true)
80 Вызывает check(LinkedFunctions.Contains(Function))
81 Вызывает LinkedFunctions.Remove(Function)
```

<a id="sym-1315293"></a>

## FLinkedAnimLayerClassData::FindInstanceData

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 84 · function

```
FLinkedAnimLayerInstanceData * FLinkedAnimLayerClassData::FindInstanceData(const UAnimInstance * AnimInstance)
```

AST · строки 84–87

```
86 Возвращает InstancesData.FindByPredicate([AnimInstance](FLinkedAnimLayerInstanceData& InstanceData) {return InstanceData.Instance == AnimInstance; })
```

<a id="sym-1315294"></a>

## FLinkedAnimLayerClassData::FindInstanceData::__anon80450e5d0202

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 86 · function

```
FLinkedAnimLayerClassData::FindInstanceData::__anon80450e5d0202(FLinkedAnimLayerInstanceData& InstanceData)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [AnimInstance]
86 Возвращает InstanceData.Instance == AnimInstance
```

<a id="sym-1315295"></a>

## FLinkedAnimLayerClassData::FindOrAddInstanceForLinking

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 89 · function

```
UAnimInstance * FLinkedAnimLayerClassData::FindOrAddInstanceForLinking(UAnimInstance * OwningInstance,FName Function,bool & bIsNewInstance)
```

AST · строки 89–131

```
91 Объявляет — USkeletalMeshComponent* Mesh = OwningInstance->GetSkelMeshComponent();
93 Перебор — for (FLinkedAnimLayerInstanceData& LayerInstanceData : InstancesData)
96   Если (!LayerInstanceData.GetLinkedFunctions().Contains(Function))
99     Если (LayerInstanceData.IsPersistent() && LayerInstanceData.GetLinkedFunctions().Num() == 0)
102       Вызывает LayerInstanceData.Instance->RecalcRequiredBones()
103       Вызывает check(!Mesh->GetLinkedAnimInstances().Contains(LayerInstanceData.Instance))
104       Вызывает Mesh->GetLinkedAnimInstances().Add(LayerInstanceData.Instance)
107     Записывает в bIsNewInstance значение false
108     Вызывает LayerInstanceData.AddLinkedFunction(Function, LayerInstanceData.Instance)
110     Возвращает LayerInstanceData.Instance
115 Записывает в bIsNewInstance значение true
116 Объявляет — UAnimInstance* NewAnimInstance = NewObject<UAnimInstance>(Mesh, Class);
117 Записывает в NewAnimInstance->bCreatedByLinkedAnimGraph значение true
118 Вызывает NewAnimInstance->InitializeAnimation()
120 Если (Mesh->HasBegunPlay())
122   Вызывает NewAnimInstance->NativeBeginPlay()
123   Вызывает NewAnimInstance->BlueprintBeginPlay()
126 Объявляет — FLinkedAnimLayerInstanceData& NewInstanceData = AddInstance(NewAnimInstance);
127 Вызывает NewInstanceData.AddLinkedFunction(Function, NewAnimInstance)
128 Вызывает OwningInstance->GetSkelMeshComponent()->GetLinkedAnimInstances().Add(NewAnimInstance)
130 Возвращает NewAnimInstance
```

<a id="sym-1315296"></a>

## FLinkedAnimLayerClassData::AddInstance

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 133 · function

```
FLinkedAnimLayerInstanceData & FLinkedAnimLayerClassData::AddInstance(UAnimInstance * AnimInstance)
```

Границы Ctags · строки 133–138

```
136 Вызывает InstancesData.Push(FLinkedAnimLayerInstanceData(AnimInstance, bIsPersistent && InstancesData.Num() == 0))
137 Возвращает InstancesData.Last()
```

<a id="sym-1315297"></a>

## FLinkedAnimLayerClassData::RemoveLinkedFunction

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 140 · function

```
void FLinkedAnimLayerClassData::RemoveLinkedFunction(UAnimInstance * AnimInstance,FName Function)
```

AST · строки 140–157

```
142 Если (FLinkedAnimLayerInstanceData* InstanceData = FindInstanceData(AnimInstance))
144   Вызывает InstanceData->RemoveLinkedFunction(Function)
145   Если (InstanceData->GetLinkedFunctions().Num() == 0)
147     Если (USkeletalMeshComponent* Mesh = InstanceData->Instance->GetSkelMeshComponent())
149       Вызывает Mesh->GetLinkedAnimInstances().Remove(AnimInstance)
151     Если (!InstanceData->IsPersistent())
153       Вызывает RemoveInstance(AnimInstance)
```

<a id="sym-1315298"></a>

## FLinkedAnimLayerClassData::RemoveInstance

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 159 · function

```
void FLinkedAnimLayerClassData::RemoveInstance(UAnimInstance * AnimInstance)
```

AST · строки 159–186

```
161 Цикл — for (int i = 0; i < InstancesData.Num(); ++i)
163   Если (InstancesData[i].Instance == AnimInstance)
165     Объявляет — const FLinkedAnimLayerInstanceData& InstanceData = InstancesData[i];
168     Вызывает check(!InstanceData.Instance->GetSkelMeshComponent() || !InstanceData.Instance->GetSkelMeshComponent()->GetLinkedAnimInstances().Contains(InstanceData.Instance))
170     Вызывает check(InstanceData.GetLinkedFunctions().Num() == 0)
171     Вызывает check(!InstanceData.IsPersistent())
174     Вызывает InstancesData.RemoveAt(i)
176     Вызывает AnimInstance->UninitializeAnimation()
177     Вызывает TRACE_OBJECT_LIFETIME_END(AnimInstance)
178     Если (SharedLinkedAnimLayersConsoleCommands::MarkLayerAsGarbageOnUninitialize)
180       Вызывает AnimInstance->MarkAsGarbage()
182     Завершает вызов без значения
185 Вызывает check(0)
```

<a id="sym-1315299"></a>

## FLinkedAnimLayerClassData::SetPersistence

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 188 · function

```
void FLinkedAnimLayerClassData::SetPersistence(bool bInIsPersistent)
```

AST · строки 188–216

```
190 Если (bInIsPersistent != IsPersistent())
192   Записывает в bIsPersistent значение bInIsPersistent
194   Если (bIsPersistent)
196     Если (InstancesData.Num())
198       Вызывает InstancesData[0].SetPersistence(true)
202   Иначе
204     Объявляет — int32 InstanceIndex = InstancesData.IndexOfByPredicate([](const FLinkedAnimLayerInstanceData& InstanceData) {return InstanceData.IsPersistent(); });
205     Если (InstanceIndex != INDEX_NONE)
207       Объявляет — FLinkedAnimLayerInstanceData& InstanceData = InstancesData[InstanceIndex];
208       Вызывает InstanceData.SetPersistence(false)
209       Если (InstanceData.GetLinkedFunctions().Num() == 0)
211         Вызывает RemoveInstance(InstanceData.Instance)
```

<a id="sym-1315300"></a>

## FLinkedAnimLayerClassData::SetPersistence::__anon80450e5d0302

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 204 · function

```
FLinkedAnimLayerClassData::SetPersistence::__anon80450e5d0302(const FLinkedAnimLayerInstanceData& InstanceData)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает InstanceData.IsPersistent()
```

<a id="sym-1315301"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::GetFromMesh

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 217 · function

```
FAnimSubsystem_SharedLinkedAnimLayers * FAnimSubsystem_SharedLinkedAnimLayers::GetFromMesh(USkeletalMeshComponent * SkelMesh)
```

AST · строки 217–233

```
219 Ветка препроцессора — #if WITH_EDITOR
220   Если (GIsReinstancing)
222     Возвращает nullptr
225 Вызывает check(SkelMesh)
228 Если (SkelMesh->GetAnimInstance())
230   Возвращает SkelMesh->GetAnimInstance()->FindSubsystem<FAnimSubsystem_SharedLinkedAnimLayers>()
232 Возвращает nullptr
```

<a id="sym-1315302"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::Reset

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 235 · function

```
void FAnimSubsystem_SharedLinkedAnimLayers::Reset()
```

AST · строки 235–239

```
237 Вызывает PersistentClasses.Empty()
238 Вызывает ClassesData.Empty(ClassesData.Num())
```

<a id="sym-1315303"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindInstanceData

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 241 · function

```
FLinkedAnimLayerInstanceData * FAnimSubsystem_SharedLinkedAnimLayers::FindInstanceData(const UAnimInstance * AnimInstance)
```

AST · строки 241–248

```
243 Если (FLinkedAnimLayerClassData* ClassData = FindClassData(AnimInstance->GetClass()))
245   Возвращает ClassData->FindInstanceData(AnimInstance)
247 Возвращает nullptr
```

<a id="sym-1315304"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindClassData

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 250 · function

```
FLinkedAnimLayerClassData * FAnimSubsystem_SharedLinkedAnimLayers::FindClassData(TSubclassOf<UAnimInstance> AnimClass)
```

AST · строки 250–253

```
252 Возвращает ClassesData.FindByPredicate([AnimClass](const FLinkedAnimLayerClassData& ClassData) {return ClassData.GetClass() == AnimClass; })
```

<a id="sym-1315305"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindClassData::__anon80450e5d0402

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 252 · function

```
FAnimSubsystem_SharedLinkedAnimLayers::FindClassData::__anon80450e5d0402(const FLinkedAnimLayerClassData& ClassData)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [AnimClass]
252 Возвращает ClassData.GetClass() == AnimClass
```

<a id="sym-1315306"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::FindOrAddClassData

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 255 · function

```
FLinkedAnimLayerClassData & FAnimSubsystem_SharedLinkedAnimLayers::FindOrAddClassData(TSubclassOf<UAnimInstance> AnimClass)
```

Границы Ctags · строки 255–264

```
257 Если (FLinkedAnimLayerClassData* Result = FindClassData(AnimClass))
259   Возвращает *Result
261 Объявляет — bool bIsPersistent = PersistentClasses.Find(AnimClass) != INDEX_NONE;
262 Вызывает ClassesData.Add(FLinkedAnimLayerClassData(AnimClass, bIsPersistent))
263 Возвращает ClassesData.Last()
```

<a id="sym-1315307"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::RemovePersistentAnimLayerClass

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 266 · function

```
void FAnimSubsystem_SharedLinkedAnimLayers::RemovePersistentAnimLayerClass(TSubclassOf<UAnimInstance> AnimInstanceClass)
```

AST · строки 266–277

```
269 Объявляет — int32 ClassIndex = ClassesData.IndexOfByPredicate([AnimInstanceClass](const FLinkedAnimLayerClassData& ClassData) {return ClassData.GetClass() == AnimInstanceClass; });
270 Если (ClassIndex != INDEX_NONE)
272   Объявляет — FLinkedAnimLayerClassData& ClassData = ClassesData[ClassIndex];
273   Вызывает ClassData.SetPersistence(false)
275 Вызывает PersistentClasses.Remove(AnimInstanceClass)
```

<a id="sym-1315308"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::RemovePersistentAnimLayerClass::__anon80450e5d0502

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 269 · function

```
FAnimSubsystem_SharedLinkedAnimLayers::RemovePersistentAnimLayerClass::__anon80450e5d0502(const FLinkedAnimLayerClassData& ClassData)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [AnimInstanceClass]
269 Возвращает ClassData.GetClass() == AnimInstanceClass
```

<a id="sym-1315309"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::AddLinkedFunction

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 279 · function

```
UAnimInstance * FAnimSubsystem_SharedLinkedAnimLayers::AddLinkedFunction(UAnimInstance * OwningInstance,TSubclassOf<UAnimInstance> AnimClass,FName Function,bool & bIsNewInstance)
```

AST · строки 279–283

```
281 Объявляет — FLinkedAnimLayerClassData& ClassData = FindOrAddClassData(AnimClass);
282 Возвращает ClassData.FindOrAddInstanceForLinking(OwningInstance, Function, bIsNewInstance)
```

<a id="sym-1315310"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::RemoveLinkedFunction

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 285 · function

```
void FAnimSubsystem_SharedLinkedAnimLayers::RemoveLinkedFunction(UAnimInstance * AnimInstance,FName Function)
```

AST · строки 285–297

```
287 Объявляет — int32 ClassIndex = ClassesData.IndexOfByPredicate([AnimInstance](const FLinkedAnimLayerClassData& ClassData) {return ClassData.GetClass() == AnimInstance->GetClass(); });
288 Если (ClassIndex != INDEX_NONE)
290   Объявляет — FLinkedAnimLayerClassData& ClassData = ClassesData[ClassIndex];
291   Вызывает ClassData.RemoveLinkedFunction(AnimInstance, Function)
292   Если (ClassData.GetInstancesData().Num() == 0)
294     Вызывает ClassesData.RemoveAt(ClassIndex)
```

<a id="sym-1315311"></a>

## FAnimSubsystem_SharedLinkedAnimLayers::RemoveLinkedFunction::__anon80450e5d0602

Source/Runtime/Engine/Private/Animation/AnimSubsystem_SharedLinkedAnimLayers.cpp, строка 287 · function

```
FAnimSubsystem_SharedLinkedAnimLayers::RemoveLinkedFunction::__anon80450e5d0602(const FLinkedAnimLayerClassData& ClassData)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — [AnimInstance]
287 Возвращает ClassData.GetClass() == AnimInstance->GetClass()
```

<a id="sym-1315312"></a>

## FAnimSubsystem_Tag::FindNodeIndexByTag

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Tag.cpp, строка 10 · function

```
int32 FAnimSubsystem_Tag::FindNodeIndexByTag(FName InTag) const
```

AST · строки 10–21

```
12 Если (const int32* NodeIndexPtr = NodeIndices.Find(InTag))
14   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClass->GetAnimNodeProperties();
16   Объявляет — int32 ReverseIndex = AnimNodeProperties.Num() - 1 - *NodeIndexPtr;
17   Возвращает ReverseIndex
20 Возвращает INDEX_NONE
```

<a id="sym-1315313"></a>

## FAnimSubsystem_Tag::FindNodeByTag_Internal

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Tag.cpp, строка 23 · function

```
FAnimNode_Base * FAnimSubsystem_Tag::FindNodeByTag_Internal(FName InTag,UAnimInstance * InInstance,UScriptStruct * InNodeType) const
```

AST · строки 23–42

```
25 Вызывает ensure(InInstance->GetClass()->IsChildOf(IAnimClassInterface::GetActualAnimClass(AnimClass)))
27 Если (const int32* NodeIndexPtr = NodeIndices.Find(InTag))
29   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimClass->GetAnimNodeProperties();
31   Объявляет — int32 ReverseIndex = AnimNodeProperties.Num() - 1 - *NodeIndexPtr;
33   Вызывает check(AnimNodeProperties.IsValidIndex(ReverseIndex))
34   Объявляет — FStructProperty* NodeProperty = AnimClass->GetAnimNodeProperties()[ReverseIndex];
35   Если (NodeProperty->Struct->IsChildOf(InNodeType))
37     Возвращает NodeProperty->ContainerPtrToValuePtr<FAnimNode_Base>(InInstance)
41 Возвращает nullptr
```

<a id="sym-1315314"></a>

## FAnimSubsystem_Tag::OnPostLoadDefaults

Source/Runtime/Engine/Private/Animation/AnimSubsystem_Tag.cpp, строка 44 · function

```
void FAnimSubsystem_Tag::OnPostLoadDefaults(FAnimSubsystemPostLoadDefaultsContext & InContext)
```

AST · строки 44–47

```
46 Записывает в AnimClass значение IAnimClassInterface::GetFromClass(InContext.DefaultAnimInstance->GetClass())
```

<a id="sym-1315315"></a>

## UE::Anim::FAnimSync::Reset

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 18 · function

```
void UE::Anim::FAnimSync::Reset()
```

AST · строки 18–28

```
20 Объявляет — TArray<FAnimTickRecord>& UngroupedActivePlayers = UngroupedActivePlayerArrays[GetSyncGroupWriteIndex()];
21 Вызывает UngroupedActivePlayers.Reset()
23 Объявляет — FSyncGroupMap& SyncGroups = SyncGroupMaps[GetSyncGroupWriteIndex()];
24 Перебор — for (auto& SyncGroupPair : SyncGroups)
26   Вызывает SyncGroupPair.Value.Reset()
```

<a id="sym-1315316"></a>

## UE::Anim::FAnimSync::ResetAll

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 30 · function

```
void UE::Anim::FAnimSync::ResetAll()
```

AST · строки 30–47

```
32 Перебор — for(TArray<FAnimTickRecord>& UngroupedActivePlayers : UngroupedActivePlayerArrays)
34   Вызывает UngroupedActivePlayers.Reset()
37 Перебор — for(FSyncGroupMap& SyncGroupMap : SyncGroupMaps)
39   Перебор — for (auto& SyncGroupPair : SyncGroupMap)
41     Вызывает SyncGroupPair.Value.Reset()
45 Записывает в MirrorDataTable значение nullptr
46 Записывает в SyncGroupWriteIndex значение 0
```

<a id="sym-1315317"></a>

## UE::Anim::FAnimSync::AddTickRecord

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 49 · function

```
void UE::Anim::FAnimSync::AddTickRecord(const FAnimTickRecord & InTickRecord,const FAnimSyncParams & InSyncParams)
```

AST · строки 49–72

```
51 Если (InSyncParams.GroupName != NAME_None)
54   Объявляет — FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupWriteIndex()];
55   Объявляет — FAnimGroupInstance& SyncGroupInstance = SyncGroupMap.FindOrAdd(InSyncParams.GroupName);
58   Вызывает SyncGroupInstance.ActivePlayers.Add(InTickRecord)
59   Записывает в SyncGroupInstance.ActivePlayers.Top().MirrorDataTable значение MirrorDataTable
60   Записывает в SyncGroupInstance.ActivePlayers.Top().bOverridePositionWhenJoiningSyncGroupAsLeader значение InSyncParams.bOverridePositionWhenJoiningSyncGroupAsLeader
61   Записывает в SyncGroupInstance.ActivePlayers.Top().bIsExclusiveLeader значение InSyncParams.Role == EAnimGroupRole::ExclusiveAlwaysLeader
65   Вызывает SyncGroupInstance.TestTickRecordForLeadership(InSyncParams.Role)
67 Иначе
69   Вызывает UngroupedActivePlayerArrays[GetSyncGroupWriteIndex()].Add(InTickRecord)
70   Записывает в UngroupedActivePlayerArrays[GetSyncGroupWriteIndex()].Top().MirrorDataTable значение MirrorDataTable
```

<a id="sym-1315318"></a>

## UE::Anim::FAnimSync::SetMirror

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 74 · function

```
void UE::Anim::FAnimSync::SetMirror(const UMirrorDataTable * MirrorTable)
```

Выполняет присваивание MirrorDataTable из MirrorTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в MirrorDataTable значение MirrorTable
```

<a id="sym-1315319"></a>

## UE::Anim::FAnimSync::TickAssetPlayerInstances

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 79 · function

```
void UE::Anim::FAnimSync::TickAssetPlayerInstances(FAnimInstanceProxy & InProxy,float InDeltaSeconds)
```

AST с фрагментами · строки 79–411

```
81 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
83 Вызывает SCOPE_CYCLE_COUNTER(STAT_TickAssetPlayerInstances)
86 Объявляет — auto AccumulateRootMotion = [&InProxy](FAnimTickRecord& TickRecord, FAnimAssetTickContext& TickContext) { if (TickRecord.MirrorDataTable) { FTransform InTransform = TickContext.RootMotionMovementParams.GetRootMotionTransform(); FVector T = InTransform.GetTranslation(); T = FAnimationRuntime::MirrorVector(T, TickRecord.MirrorDataTable->MirrorAxis); FQuat Q = InTransform.GetRotation(); Q = FAnimationRuntime::MirrorQuat(Q, TickRecord.MirrorDataTable->MirrorAxis); FVector S = InTransform.GetScale3D(); FTransform MirroredTransform = FTransform(Q, T, S); InProxy.ExtractedRootMotion.AccumulateWithBlend(MirroredTransform, TickRecord.GetRootMotionWeight()); } else { InProxy.ExtractedRootMotion.AccumulateWithBlend(TickContext.RootMotionMovementParams, TickRecord.GetRootMotionWeight()); } };
107 Объявляет — const ERootMotionMode::Type RootMotionMode = InProxy.GetRootMotionMode();
111 Объявляет — FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupWriteIndex()];
112 Объявляет — const FSyncGroupMap& PreviousSyncGroupMap = SyncGroupMaps[GetSyncGroupReadIndex()];
115 Перебор — for (TTuple<FName, FAnimGroupInstance>& SyncGroupPair : SyncGroupMap)
117   Объявляет — FAnimGroupInstance& SyncGroup = SyncGroupPair.Value;
119   Если (SyncGroup.ActivePlayers.Num() > 0)
121     Объявляет — const FAnimGroupInstance* PreviousGroup = PreviousSyncGroupMap.Find(SyncGroupPair.Key);
126     Вызывает SyncGroup.Prepare(PreviousGroup)
128     Вызывает UE_LOGF(LogAnimMarkerSync, Log, "Ticking Group [%ls] GroupLeader [%d]", *SyncGroupPair.Key.ToString(), SyncGroup.GroupLeaderIndex)
131     Объявляет — const bool bOnlyOneAnimationInGroup = SyncGroup.ActivePlayers.Num() == 1;
134     Объявляет — FAnimAssetTickContext TickContext(InDeltaSeconds, RootMotionMode, bOnlyOneAnimationInGroup, SyncGroup.ValidMarkers);
137     Если (PreviousGroup)
140       Вызывает TickContext.SetPreviousAnimationPositionRatio(PreviousGroup->AnimLengthRatio)
141       Вызывает TickContext.SetAnimationPositionRatio(PreviousGroup->AnimLengthRatio)
144       Объявляет — const FMarkerSyncAnimPosition& EndPosition = PreviousGroup->MarkerTickContext.GetMarkerSyncEndPosition();
145       Если (EndPosition.IsValid() && (EndPosition.PreviousMarkerName == NAME_None || SyncGroup.ValidMarkers.Contains(EndPosition.PreviousMarkerName)) && (EndPosition.NextMarkerName == NAME_None || SyncGroup.ValidMarkers.Contains(EndPosition.NextMarkerName)))
148         Вызывает TickContext.MarkerTickContext.SetMarkerSyncStartPosition(EndPosition)
152     Ветка препроцессора — #if DO_CHECK
154       Объявляет — FName InitialMarkerPrevious = TickContext.MarkerTickContext.GetMarkerSyncStartPosition().PreviousMarkerName;
155       Объявляет — FName InitialMarkerEnd = TickContext.MarkerTickContext.GetMarkerSyncStartPosition().NextMarkerName;
156       Объявляет — const bool bIsLeaderRecordValidPre = SyncGroup.ActivePlayers[0].MarkerTickRecord->IsValid(SyncGroup.ActivePlayers[0].bLooping);
157       Объявляет — FMarkerTickRecord LeaderPreMarkerTickRecord = *SyncGroup.ActivePlayers[0].MarkerTickRecord;
161     Вызывает ensureMsgf(SyncGroup.GroupLeaderIndex == INDEX_NONE, TEXT("SyncGroup %s had a non -1 group leader index of %d in asset %s"), *SyncGroupPair.Key.ToString(), SyncGroup.GroupLeaderIndex, *GetNameSafe(InProxy.GetAnimInstanceObject()))
164     Объявляет — int32 GroupLeaderIndex = 0;
165     Цикл — for (; GroupLeaderIndex < SyncGroup.ActivePlayers.Num(); ++GroupLeaderIndex)
167       Объявляет — FAnimTickRecord& GroupLeader = SyncGroup.ActivePlayers[GroupLeaderIndex];
169       Вызывает SCOPE_CYCLE_COUNTER(STAT_TickAssetPlayerInstance)
170       Объявляет — FScopeCycleCounterUObject Scope(GroupLeader.SourceAsset);
173       Если (GroupLeader.bOverridePositionWhenJoiningSyncGroupAsLeader)
175         Если (PreviousGroup && PreviousGroup->ActivePlayers.IsValidIndex(PreviousGroup->GroupLeaderIndex))
177           Объявляет — const FAnimTickRecord & PrevLeader = PreviousGroup->ActivePlayers[PreviousGroup->GroupLeaderIndex];
179           Если (TickContext.CanUseMarkerPosition() && !PreviousGroup->ValidMarkers.IsEmpty())
181             Объявляет — const bool bIsAssetPlayerJustJoiningGroup = PrevLeader.MarkerTickRecord != GroupLeader.MarkerTickRecord || PrevLeader.DeltaTimeRecord != GroupLeader.DeltaTimeRecord;
182             Объявляет — const bool bDidLeaderAssetChanged = PrevLeader.SourceAsset != GroupLeader.SourceAsset;
184             Если (bIsAssetPlayerJustJoiningGroup || bDidLeaderAssetChanged)
186               Вызывает TickContext.MarkerTickContext.SetMarkerSyncStartPosition(FMarkerSyncAnimPosition(NAME_None, NAME_None, 0))
189           Иначе
192             Вызывает TickContext.SetResyncToSyncGroup(false)
196       Иначе
199         Если (GroupLeader.bRequestedInertialization)
202           Если (PreviousGroup && !PreviousGroup->ActivePlayers.IsEmpty())
206             Если (!TickContext.CanUseMarkerPosition() || !(PreviousGroup->ValidMarkers.Num() > 0))
208               Объявляет — const FAnimTickRecord & PreviousGroupLeader = PreviousGroup->ActivePlayers[PreviousGroup->GroupLeaderIndex];
209               Объявляет — const bool bShouldResyncToSyncGroup = PreviousGroupLeader.LeaderScore >= GroupLeader.LeaderScore;
212               Вызывает TickContext.SetResyncToSyncGroup(bShouldResyncToSyncGroup)
219       Вызывает TickContext.MarkerTickContext.MarkersPassedThisTick.Reset()
220       Вызывает TickContext.RootMotionMovementParams.Clear()
221       Вызывает GroupLeader.SourceAsset->TickAssetPlayer(GroupLeader, InProxy.NotifyQueue, TickContext)
224       Если (RootMotionMode == ERootMotionMode::RootMotionFromEverything && TickContext.RootMotionMovementParams.bHasRootMotion)
226         Вызывает AccumulateRootMotion(GroupLeader, TickContext)
230       Если (TickContext.CanUseMarkerPosition() == false)
232         Записывает в SyncGroup.PreviousAnimLengthRatio значение TickContext.GetPreviousAnimationPositionRatio()
233         Записывает в SyncGroup.AnimLengthRatio значение TickContext.GetAnimationPositionRatio()
234         Записывает в SyncGroup.GroupLeaderIndex значение GroupLeaderIndex
235         Выходит из ближайшего цикла или switch — break;
238       Иначе
238         Если (TickContext.MarkerTickContext.IsMarkerSyncEndValid())
241           Записывает в SyncGroup.PreviousAnimLengthRatio значение TickContext.GetPreviousAnimationPositionRatio()
242           Записывает в SyncGroup.AnimLengthRatio значение TickContext.GetAnimationPositionRatio()
243           Записывает в SyncGroup.MarkerTickContext значение TickContext.MarkerTickContext
244           Записывает в SyncGroup.GroupLeaderIndex значение GroupLeaderIndex
245           Вызывает UE_LOGF(LogAnimMarkerSync, Log, "Previous Sync Group Marker Tick Context :\n%ls", *SyncGroup.MarkerTickContext.ToString())
246           Вызывает UE_LOGF(LogAnimMarkerSync, Log, "New Sync Group Marker Tick Context :\n%ls", *TickContext.MarkerTickContext.ToString())
247           Выходит из ближайшего цикла или switch — break;
250         Иначе
252           Записывает в SyncGroup.PreviousAnimLengthRatio значение TickContext.GetPreviousAnimationPositionRatio()
253           Записывает в SyncGroup.AnimLengthRatio значение TickContext.GetAnimationPositionRatio()
254           Записывает в SyncGroup.GroupLeaderIndex значение GroupLeaderIndex
255           Вызывает UE_LOGF(LogAnimMarkerSync, Log, "Invalid position from Leader %d. Trying next leader", GroupLeaderIndex)
259     Вызывает check(SyncGroup.GroupLeaderIndex != INDEX_NONE)
265     Вызывает SyncGroup.Finalize(PreviousGroup)
268     Цикл — for (int32 RecordIndex = GroupLeaderIndex + 1; RecordIndex < SyncGroup.ActivePlayers.Num(); ++RecordIndex)
271       Если (SyncGroup.ActivePlayers[RecordIndex].bIsExclusiveLeader)
273         Вызывает UngroupedActivePlayerArrays[GetSyncGroupWriteIndex()].Push(SyncGroup.ActivePlayers[RecordIndex])
278     Если (TickContext.CanUseMarkerPosition())
280       Объявляет — const FMarkerSyncAnimPosition& MarkerStart = TickContext.MarkerTickContext.GetMarkerSyncStartPosition();
281       Объявляет — FName SyncGroupName = SyncGroupPair.Key;
282       Объявляет — FAnimTickRecord& GroupLeader = SyncGroup.ActivePlayers[SyncGroup.GroupLeaderIndex];
283       Объявляет — FString LeaderAnimName = GroupLeader.SourceAsset->GetName();
286       Объявляет — const bool bStartMarkerValid = (MarkerStart.PreviousMarkerName == NAME_None) || SyncGroup.ValidMarkers.Contains(MarkerStart.PreviousMarkerName);
287       Объявляет — const bool bEndMarkerValid = (MarkerStart.NextMarkerName == NAME_None) || SyncGroup.ValidMarkers.Contains(MarkerStart.NextMarkerName);
289       Если (!bStartMarkerValid)
291         Ветка препроцессора — #if DO_CHECK
292           Объявляет — FString ErrorMsg = FString("Prev Marker name not valid for sync group.\n");
293           Обновляет ErrorMsg операцией += с FString::Format(TEXT("\tMarker {0} : SyncGroupName {1} : Leader {2}\n"), { MarkerStart.PreviousMarkerName.ToString(), SyncGroupName.ToString(), LeaderAnimName })
294           Обновляет ErrorMsg операцией += с FString::Format(TEXT("\tInitalPrev {0} : InitialNext {1} : GroupLeaderIndex {2}\n"), { InitialMarkerPrevious.ToString(), InitialMarkerEnd.ToString(), GroupLeaderIndex })
295           Обновляет ErrorMsg операцией += с FString::Format(TEXT("\tLeader (0 index) was originally valid: {0} | Record: {1}\n"), { bIsLeaderRecordValidPre, LeaderPreMarkerTickRecord.ToString() })
296           Обновляет ErrorMsg операцией += с FString::Format(TEXT("\t Valid Markers : {0}\n"), { SyncGroup.ValidMarkers.Num() })
297           Цикл — for (int32 MarkerIndex = 0; MarkerIndex < SyncGroup.ValidMarkers.Num(); ++MarkerIndex)
299             Обновляет ErrorMsg операцией += с FString::Format(TEXT("\t\t{0}) '{1}'\n"), {MarkerIndex, SyncGroup.ValidMarkers[MarkerIndex].ToString()})
301           Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
303         Вызывает TickContext.InvalidateMarkerSync()
305       Иначе
305         Если (!bEndMarkerValid)
307           Ветка препроцессора — #if DO_CHECK
308             Объявляет — FString ErrorMsg = FString("Next Marker name not valid for sync group.\n");
309             Обновляет ErrorMsg операцией += с FString::Format(TEXT("\tMarker {0} : SyncGroupName {1} : Leader {2}\n"), { MarkerStart.NextMarkerName.ToString(), SyncGroupName.ToString(), LeaderAnimName })
310             Обновляет ErrorMsg операцией += с FString::Format(TEXT("\tInitalPrev {0} : InitialNext {1} : GroupLeaderIndex {2}\n"), { InitialMarkerPrevious.ToString(), InitialMarkerEnd.ToString(), GroupLeaderIndex })
311             Обновляет ErrorMsg операцией += с FString::Format(TEXT("\tLeader (0 index) was originally valid: {0} | Record: {1}\n"), { bIsLeaderRecordValidPre, LeaderPreMarkerTickRecord.ToString() })
312             Обновляет ErrorMsg операцией += с FString::Format(TEXT("\t Valid Markers : {0}\n"), { SyncGroup.ValidMarkers.Num() })
313             Цикл — for (int32 MarkerIndex = 0; MarkerIndex < SyncGroup.ValidMarkers.Num(); ++MarkerIndex)
315               Обновляет ErrorMsg операцией += с FString::Format(TEXT("\t\t{0}) '{1}'\n"), { MarkerIndex, SyncGroup.ValidMarkers[MarkerIndex].ToString() })
317             Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
319           Вызывает TickContext.InvalidateMarkerSync()
324     Если (SyncGroup.ActivePlayers.Num() > GroupLeaderIndex + 1)
328       Вызывает TickContext.ConvertToFollower()
330       Цикл — for (int32 TickIndex = GroupLeaderIndex + 1; TickIndex < SyncGroup.ActivePlayers.Num(); ++TickIndex)
332         Объявляет — FAnimTickRecord& AssetPlayer = SyncGroup.ActivePlayers[TickIndex];
335         Если (AssetPlayer.bIsExclusiveLeader)
337           Переходит к следующей итерации — continue;
342         Вызывает SCOPE_CYCLE_COUNTER(STAT_TickAssetPlayerInstance)
343         Объявляет — FScopeCycleCounterUObject Scope(AssetPlayer.SourceAsset);
345         Вызывает TickContext.SetResyncToSyncGroup(AssetPlayer.bRequestedInertialization)
346         Вызывает TickContext.RootMotionMovementParams.Clear()
348         Вызывает AssetPlayer.SourceAsset->TickAssetPlayer(AssetPlayer, InProxy.NotifyQueue, TickContext)
352         Если (RootMotionMode == ERootMotionMode::RootMotionFromEverything && TickContext.RootMotionMovementParams.bHasRootMotion)
354           Вызывает AccumulateRootMotion(AssetPlayer, TickContext)
359     Ветка препроцессора — #if ANIM_TRACE_ENABLED
360       Перебор — for(const FPassedMarker& PassedMarker : TickContext.MarkerTickContext.MarkersPassedThisTick)
362         Вызывает TRACE_ANIM_SYNC_MARKER(CastChecked<UAnimInstance>(InProxy.GetAnimInstanceObject()), PassedMarker)
371 Объявляет — TArray<FAnimTickRecord>& UngroupedActivePlayers = UngroupedActivePlayerArrays[GetSyncGroupWriteIndex()];
372 Объявляет — const TArray<FAnimTickRecord>& PreviousUngroupedActivePlayers = UngroupedActivePlayerArrays[GetSyncGroupReadIndex()];
375 Цикл — for (int32 TickIndex = 0; TickIndex < UngroupedActivePlayers.Num(); ++TickIndex)
377   Объявляет — FAnimTickRecord& AssetPlayerToTick = UngroupedActivePlayers[TickIndex];
380   Объявляет — const TArray<FName>* UniqueNames = AssetPlayerToTick.SourceAsset->GetUniqueMarkerNames();
381   Объявляет — const TArray<FName>& ValidMarkers = UniqueNames ? *UniqueNames : FMarkerTickContext::DefaultMarkerNames;
384   Объявляет — const bool bOnlyOneAnimationInGroup = true;
385   Объявляет — FAnimAssetTickContext TickContext(InDeltaSeconds, RootMotionMode, bOnlyOneAnimationInGroup, ValidMarkers);
389   Вызывает SCOPE_CYCLE_COUNTER(STAT_TickAssetPlayerInstance)
390   Объявляет — FScopeCycleCounterUObject Scope(AssetPlayerToTick.SourceAsset);
391   Вызывает AssetPlayerToTick.SourceAsset->TickAssetPlayer(AssetPlayerToTick, InProxy.NotifyQueue, TickContext)
395   Если (RootMotionMode == ERootMotionMode::RootMotionFromEverything && TickContext.RootMotionMovementParams.bHasRootMotion)
397     Вызывает AccumulateRootMotion(AssetPlayerToTick, TickContext)
400   Ветка препроцессора — #if ANIM_TRACE_ENABLED
401     Перебор — for(const FPassedMarker& PassedMarker : TickContext.MarkerTickContext.MarkersPassedThisTick)
403       Вызывает TRACE_ANIM_SYNC_MARKER(CastChecked<UAnimInstance>(InProxy.GetAnimInstanceObject()), PassedMarker)
410 Вызывает TickSyncGroupWriteIndex()
```

<a id="sym-1315320"></a>

## UE::Anim::FAnimSync::TickAssetPlayerInstances::__anon8f92ef090102

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 87 · function

```
UE::Anim::FAnimSync::TickAssetPlayerInstances::__anon8f92ef090102(FAnimTickRecord& TickRecord, FAnimAssetTickContext& TickContext)
```

Лямбда AST · строки 87–105

```
86 Захват лямбды — [&InProxy]
88 Если (TickRecord.MirrorDataTable)
90   Объявляет — FTransform InTransform = TickContext.RootMotionMovementParams.GetRootMotionTransform();
91   Объявляет — FVector T = InTransform.GetTranslation();
92   Записывает в T значение FAnimationRuntime::MirrorVector(T, TickRecord.MirrorDataTable->MirrorAxis)
94   Объявляет — FQuat Q = InTransform.GetRotation();
95   Записывает в Q значение FAnimationRuntime::MirrorQuat(Q, TickRecord.MirrorDataTable->MirrorAxis)
97   Объявляет — FVector S = InTransform.GetScale3D();
98   Объявляет — FTransform MirroredTransform = FTransform(Q, T, S);
99   Вызывает InProxy.ExtractedRootMotion.AccumulateWithBlend(MirroredTransform, TickRecord.GetRootMotionWeight())
101 Иначе
103   Вызывает InProxy.ExtractedRootMotion.AccumulateWithBlend(TickContext.RootMotionMovementParams, TickRecord.GetRootMotionWeight())
```

<a id="sym-1315321"></a>

## UE::Anim::FAnimSync::GetTimeToClosestMarker

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 413 · function

```
bool UE::Anim::FAnimSync::GetTimeToClosestMarker(FName SyncGroup,FName MarkerName,float & OutMarkerTime) const
```

AST · строки 413–436

```
415 Объявляет — const FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupReadIndex()];
417 Если (const FAnimGroupInstance* SyncGroupInstancePtr = SyncGroupMap.Find(SyncGroup))
419   Если (SyncGroupInstancePtr->bCanUseMarkerSync && SyncGroupInstancePtr->ActivePlayers.IsValidIndex(SyncGroupInstancePtr->GroupLeaderIndex))
421     Объявляет — const FMarkerSyncAnimPosition& EndPosition = SyncGroupInstancePtr->MarkerTickContext.GetMarkerSyncEndPosition();
422     Объявляет — const FAnimTickRecord& Leader = SyncGroupInstancePtr->ActivePlayers[SyncGroupInstancePtr->GroupLeaderIndex];
423     Если (EndPosition.PreviousMarkerName == MarkerName)
425       Записывает в OutMarkerTime значение Leader.MarkerTickRecord->PreviousMarker.TimeToMarker
426       Возвращает true
428     Иначе
428       Если (EndPosition.NextMarkerName == MarkerName)
430         Записывает в OutMarkerTime значение Leader.MarkerTickRecord->NextMarker.TimeToMarker
431         Возвращает true
435 Возвращает false
```

<a id="sym-1315322"></a>

## UE::Anim::FAnimSync::HasMarkerBeenHitThisFrame

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 438 · function

```
bool UE::Anim::FAnimSync::HasMarkerBeenHitThisFrame(FName SyncGroup,FName MarkerName) const
```

AST · строки 438–453

```
440 Объявляет — const FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupReadIndex()];
442 Если (const FAnimGroupInstance* SyncGroupInstancePtr = SyncGroupMap.Find(SyncGroup))
444   Если (SyncGroupInstancePtr->bCanUseMarkerSync)
446     Возвращает SyncGroupInstancePtr->MarkerTickContext.MarkersPassedThisTick.ContainsByPredicate([&MarkerName](const FPassedMarker& PassedMarker) -> bool { return PassedMarker.PassedMarkerName == MarkerName; })
452 Возвращает false
```

<a id="sym-1315323"></a>

## UE::Anim::FAnimSync::HasMarkerBeenHitThisFrame::__anon8f92ef090202

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 447 · function

```
bool UE::Anim::FAnimSync::HasMarkerBeenHitThisFrame::__anon8f92ef090202(const FPassedMarker& PassedMarker)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [&MarkerName]
448 Возвращает PassedMarker.PassedMarkerName == MarkerName
```

<a id="sym-1315324"></a>

## UE::Anim::FAnimSync::IsSyncGroupBetweenMarkers

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 455 · function

```
bool UE::Anim::FAnimSync::IsSyncGroupBetweenMarkers(FName InSyncGroupName,FName PreviousMarker,FName NextMarker,bool bRespectMarkerOrder) const
```

AST · строки 455–469

```
457 Объявляет — const FMarkerSyncAnimPosition& SyncGroupPosition = GetSyncGroupPosition(InSyncGroupName);
458 Если ((SyncGroupPosition.PreviousMarkerName == PreviousMarker) && (SyncGroupPosition.NextMarkerName == NextMarker))
460   Возвращает true
463 Если (!bRespectMarkerOrder)
465   Возвращает ((SyncGroupPosition.PreviousMarkerName == NextMarker) && (SyncGroupPosition.NextMarkerName == PreviousMarker))
468 Возвращает false
```

<a id="sym-1315325"></a>

## UE::Anim::FAnimSync::GetSyncGroupPosition

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 471 · function

```
FMarkerSyncAnimPosition UE::Anim::FAnimSync::GetSyncGroupPosition(FName InSyncGroupName) const
```

AST · строки 471–488

```
473 Объявляет — const FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupReadIndex()];
475 Если (const FAnimGroupInstance* SyncGroupInstancePtr = SyncGroupMap.Find(InSyncGroupName))
477   Если (SyncGroupInstancePtr->bCanUseMarkerSync && SyncGroupInstancePtr->MarkerTickContext.IsMarkerSyncEndValid())
479     Возвращает SyncGroupInstancePtr->MarkerTickContext.GetMarkerSyncEndPosition()
481   Иначе
483     Возвращает FMarkerSyncAnimPosition(NAME_None, NAME_None, SyncGroupInstancePtr->AnimLengthRatio)
487 Возвращает FMarkerSyncAnimPosition()
```

<a id="sym-1315326"></a>

## UE::Anim::FAnimSync::IsSyncGroupValid

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 490 · function

```
bool UE::Anim::FAnimSync::IsSyncGroupValid(FName InSyncGroupName) const
```

AST · строки 490–502

```
492 Объявляет — const FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupReadIndex()];
494 Если (const FAnimGroupInstance* SyncGroupInstancePtr = SyncGroupMap.Find(InSyncGroupName))
497   Возвращает (!SyncGroupInstancePtr->bCanUseMarkerSync || SyncGroupInstancePtr->MarkerTickContext.IsMarkerSyncEndValid())
501 Возвращает false
```

<a id="sym-1315327"></a>

## UE::Anim::FAnimSync::CreateUninitializedTickRecord

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 504 · function

```
FAnimTickRecord & UE::Anim::FAnimSync::CreateUninitializedTickRecord(FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName)
```

Границы Ctags · строки 504–517

```
507 Записывает в OutSyncGroupPtr значение nullptr
508 Если (GroupName != NAME_None)
510   Объявляет — FSyncGroupMap& SyncGroupMap = SyncGroupMaps[GetSyncGroupWriteIndex()];
511   Записывает в OutSyncGroupPtr значение &SyncGroupMap.FindOrAdd(GroupName)
515 Объявляет — FAnimTickRecord& TickRecord = ((OutSyncGroupPtr != nullptr) ? OutSyncGroupPtr->ActivePlayers : UngroupedActivePlayerArrays[GetSyncGroupWriteIndex()]).AddDefaulted_GetRef();
516 Возвращает TickRecord
```

<a id="sym-1315328"></a>

## UE::Anim::FAnimSync::CreateUninitializedTickRecordInScope

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 519 · function

```
FAnimTickRecord & UE::Anim::FAnimSync::CreateUninitializedTickRecordInScope(FAnimInstanceProxy & InProxy,FAnimGroupInstance * & OutSyncGroupPtr,FName GroupName,EAnimSyncGroupScope Scope)
```

Границы Ctags с фрагментами · строки 519–546

```
521 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GroupName != NAME_None)
525 Если (InProxy.GetMainInstanceProxy() == nullptr || InProxy.GetMainInstanceProxy() == &InProxy)
527   Записывает в Scope значение EAnimSyncGroupScope::Local
530 Выбор ветви — switch(Scope)
532   Ветка default
533     Вызывает ensureMsgf(false, TEXT("FAnimSync::CreateUninitializedTickRecordInScope: Scope has invalid value %d"), EnumToUnderlyingType(Scope))
536   Ветка EAnimSyncGroupScope::Local
537     Возвращает CreateUninitializedTickRecord(OutSyncGroupPtr, GroupName)
538   Ветка EAnimSyncGroupScope::Component
540     Возвращает InProxy.GetMainInstanceProxy()->CreateUninitializedTickRecord(OutSyncGroupPtr, GroupName)
544 Возвращает CreateUninitializedTickRecord(OutSyncGroupPtr, GroupName)
545 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1315329"></a>

## UE::Anim::FAnimSync::AddReferencedObjects

Source/Runtime/Engine/Private/Animation/AnimSync.cpp, строка 548 · function

```
void UE::Anim::FAnimSync::AddReferencedObjects(UAnimInstance * InAnimInstance,FReferenceCollector & Collector)
```

AST · строки 548–567

```
550 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(UngroupedActivePlayerArrays); ++Index)
552   Объявляет — TArray<FAnimTickRecord>& UngroupedPlayers = UngroupedActivePlayerArrays[Index];
553   Перебор — for (FAnimTickRecord& TickRecord : UngroupedPlayers)
555     Вызывает Collector.AddReferencedObject(TickRecord.SourceAsset, InAnimInstance)
558   Объявляет — FSyncGroupMap& SyncGroupMap = SyncGroupMaps[Index];
559   Перебор — for(TPair<FName, FAnimGroupInstance>& GroupPair : SyncGroupMap)
561     Перебор — for (FAnimTickRecord& TickRecord : GroupPair.Value.ActivePlayers)
563       Вызывает Collector.AddReferencedObject(TickRecord.SourceAsset, InAnimInstance)
```

<a id="sym-1315330"></a>

## IMPLEMENT_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Private/Animation/AnimSyncScope.cpp, строка 8 · prototype

```
IMPLEMENT_ANIMGRAPH_MESSAGE(UE::Anim::FAnimSyncGroupScope)
```

[Одноимённые определения макроса](macros.md#macro-628)

<a id="sym-1315331"></a>

## UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo

Source/Runtime/Engine/Private/Animation/AnimSyncScope.cpp, строка 12 · function

```
UE::Anim::FAnimSyncDebugInfo::FAnimSyncDebugInfo(const FAnimationBaseContext & InContext)
```

AST · строки 12–15

```
13 Инициализирует — : SourceProxy(InContext.AnimInstanceProxy) , SourceNodeId(InContext.GetCurrentNodeId())
15 Пустое тело функции.
```

<a id="sym-1315332"></a>

## UE::Anim::FAnimSyncGroupScope::FAnimSyncGroupScope

Source/Runtime/Engine/Private/Animation/AnimSyncScope.cpp, строка 17 · function

```
UE::Anim::FAnimSyncGroupScope::FAnimSyncGroupScope(const FAnimationBaseContext & InContext,FName InSyncGroup,EAnimGroupRole::Type InGroupRole)
```

AST · строки 17–29

```
18 Инициализирует — : NodeId(InContext.GetCurrentNodeId()) , Proxy(*InContext.AnimInstanceProxy) , OuterProxy(nullptr) , SyncGroup(InSyncGroup) , GroupRole(InGroupRole)
25 Если (const FAnimSyncGroupScope* OuterMessage = InContext.GetMessage<FAnimSyncGroupScope>())
27   Записывает в OuterProxy значение OuterMessage->OuterProxy != nullptr ? OuterMessage->OuterProxy : &OuterMessage->Proxy
```

<a id="sym-1315333"></a>

## UE::Anim::FAnimSyncGroupScope::AddTickRecord

Source/Runtime/Engine/Private/Animation/AnimSyncScope.cpp, строка 31 · function

```
void UE::Anim::FAnimSyncGroupScope::AddTickRecord(const FAnimTickRecord & InTickRecord,const FAnimSyncParams & InSyncParams,const FAnimSyncDebugInfo & InDebugInfo)
```

AST · строки 31–73

```
33 Объявляет — FAnimSyncParams NewSyncParams = InSyncParams;
36 Выбор ветви — switch(InSyncParams.Method)
38   Ветка default
39   Ветка EAnimSyncMethod::DoNotSync
40     Вызывает check(InSyncParams.GroupName == NAME_None)
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EAnimSyncMethod::SyncGroup
43     Вызывает check(InSyncParams.GroupName != NAME_None)
44     Выходит из ближайшего цикла или switch — break;
45   Ветка EAnimSyncMethod::Graph
47     Вызывает check(InSyncParams.GroupName == NAME_None)
48     Записывает в NewSyncParams.GroupName значение SyncGroup
49     Записывает в NewSyncParams.Role значение GroupRole
50   Ветка препроцессора — #if !UE_BUILD_SHIPPING
51     Если (InDebugInfo.SourceProxy != nullptr && InDebugInfo.SourceNodeId != INDEX_NONE)
53       Ветка препроцессора — #if WITH_EDITORONLY_DATA
54         Вызывает Proxy.RecordNodeAttribute(*InDebugInfo.SourceProxy, NodeId, InDebugInfo.SourceNodeId, FAnimSync::Attribute)
55         Вызывает InDebugInfo.SourceProxy->RecordNodeSync(InDebugInfo.SourceNodeId, SyncGroup)
57       Вызывает TRACE_ANIM_NODE_ATTRIBUTE(Proxy, *InDebugInfo.SourceProxy, NodeId, InDebugInfo.SourceNodeId, FAnimSync::Attribute)
58       Вызывает TRACE_ANIM_NODE_SYNC(*InDebugInfo.SourceProxy, InDebugInfo.SourceNodeId, SyncGroup)
61   Выходит из ближайшего цикла или switch — break;
65 Если (OuterProxy)
67   Вызывает OuterProxy->AddTickRecord(InTickRecord, NewSyncParams)
69 Иначе
71   Вызывает Proxy.AddTickRecord(InTickRecord, NewSyncParams)
```

<a id="sym-1315334"></a>

## UE::Anim::FAnimSyncGroupScope::SetMirror

Source/Runtime/Engine/Private/Animation/AnimSyncScope.cpp, строка 75 · function

```
void UE::Anim::FAnimSyncGroupScope::SetMirror(const UMirrorDataTable * MirrorDataTable)
```

AST · строки 75–86

```
78 Если (OuterProxy)
80   Вызывает OuterProxy->SetSyncMirror(MirrorDataTable)
82 Иначе
84   Вызывает Proxy.SetSyncMirror(MirrorDataTable)
```

<a id="sym-1315335"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 24 · prototype

```
UE_TRACE_EVENT_BEGIN(Animation,TickRecord3)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1315336"></a>

## FAnimTrace::Reset

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 329 · function

```
void FAnimTrace::Reset()
```

AST · строки 329–334

```
331 Вызывает GSkeletalMeshTraceAnnotations.ClearAll()
332 Вызывает GAnimTraceNames.Reset()
333 Записывает в GAnimTraceCurrentNameId значение 1
```

<a id="sym-1315337"></a>

## FSuspendCounter::FSuspendCounter

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 353 · function

```
FSuspendCounter::FSuspendCounter()
```

AST · строки 353–355

```
354 Инициализирует — : SuspendCount(0)
355 Пустое тело функции.
```

<a id="sym-1315338"></a>

## FAnimTrace::FScopedAnimNodeTraceSuspend::FScopedAnimNodeTraceSuspend

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 360 · function

```
FAnimTrace::FScopedAnimNodeTraceSuspend::FScopedAnimNodeTraceSuspend()
```

Границы Ctags · строки 360–363

```
362 Операция — FSuspendCounter::Get().SuspendCount++
```

<a id="sym-1315339"></a>

## FAnimTrace::FScopedAnimNodeTraceSuspend::~FScopedAnimNodeTraceSuspend

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 365 · function

```
FAnimTrace::FScopedAnimNodeTraceSuspend::~FScopedAnimNodeTraceSuspend()
```

Границы Ctags · строки 365–369

```
367 Операция — FSuspendCounter::Get().SuspendCount--
368 Вызывает check(FSuspendCounter::Get().SuspendCount >= 0)
```

<a id="sym-1315340"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 371 · function

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FAnimationInitializeContext & InContext)
```

Границы Ctags · строки 371–378

```
374 Если (FSuspendCounter::Get().SuspendCount == 0)
376   Вызывает OutputAnimNodeStart(InContext, FPlatformTime::Cycles64(), InContext.GetPreviousNodeId(), InContext.GetCurrentNodeId(), 0.0f, 0.0f, (__underlying_type(EPhase))EPhase::Initialize)
```

<a id="sym-1315341"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 380 · function

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FAnimationUpdateContext & InContext)
```

Границы Ctags · строки 380–387

```
383 Если (FSuspendCounter::Get().SuspendCount == 0)
385   Вызывает OutputAnimNodeStart(InContext, FPlatformTime::Cycles64(), InContext.GetPreviousNodeId(), InContext.GetCurrentNodeId(), InContext.GetFinalBlendWeight(), InContext.GetRootMotionWeightModifier(), (__underlying_type(EPhase))EPhase::Update)
```

<a id="sym-1315342"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 389 · function

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FAnimationCacheBonesContext & InContext)
```

Границы Ctags · строки 389–396

```
392 Если (FSuspendCounter::Get().SuspendCount == 0)
394   Вызывает OutputAnimNodeStart(InContext, FPlatformTime::Cycles64(), InContext.GetPreviousNodeId(), InContext.GetCurrentNodeId(), 0.0f, 0.0f, (__underlying_type(EPhase))EPhase::CacheBones)
```

<a id="sym-1315343"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 398 · function

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FPoseContext & InContext)
```

Границы Ctags · строки 398–405

```
401 Если (FSuspendCounter::Get().SuspendCount == 0)
403   Вызывает OutputAnimNodeStart(InContext, FPlatformTime::Cycles64(), InContext.GetPreviousNodeId(), InContext.GetCurrentNodeId(), 0.0f, 0.0f, (__underlying_type(EPhase))EPhase::Evaluate)
```

<a id="sym-1315344"></a>

## FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 407 · function

```
FAnimTrace::FScopedAnimNodeTrace::FScopedAnimNodeTrace(const FComponentSpacePoseContext & InContext)
```

Границы Ctags · строки 407–414

```
410 Если (FSuspendCounter::Get().SuspendCount == 0)
412   Вызывает OutputAnimNodeStart(InContext, FPlatformTime::Cycles64(), InContext.GetPreviousNodeId(), InContext.GetCurrentNodeId(), 0.0f, 0.0f, (__underlying_type(EPhase))EPhase::Evaluate)
```

<a id="sym-1315345"></a>

## FAnimTrace::FScopedAnimNodeTrace::~FScopedAnimNodeTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 416 · function

```
FAnimTrace::FScopedAnimNodeTrace::~FScopedAnimNodeTrace()
```

Границы Ctags · строки 416–422

```
418 Если (FSuspendCounter::Get().SuspendCount == 0)
420   Вызывает OutputAnimNodeEnd(Context, FPlatformTime::Cycles64())
```

<a id="sym-1315346"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 424 · function

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FAnimationInitializeContext & InContext)
```

Границы Ctags · строки 424–428

```
428 Пустое тело функции.
```

<a id="sym-1315347"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 430 · function

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FAnimationUpdateContext & InContext)
```

Границы Ctags · строки 430–434

```
434 Пустое тело функции.
```

<a id="sym-1315348"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 436 · function

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FAnimationCacheBonesContext & InContext)
```

Границы Ctags · строки 436–440

```
440 Пустое тело функции.
```

<a id="sym-1315349"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 442 · function

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FPoseContext & InContext)
```

Границы Ctags · строки 442–446

```
446 Пустое тело функции.
```

<a id="sym-1315350"></a>

## FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 448 · function

```
FAnimTrace::FScopedAnimGraphTrace::FScopedAnimGraphTrace(const FComponentSpacePoseContext & InContext)
```

Границы Ctags · строки 448–452

```
452 Пустое тело функции.
```

<a id="sym-1315351"></a>

## FAnimTrace::FScopedAnimGraphTrace::~FScopedAnimGraphTrace

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 454 · function

```
FAnimTrace::FScopedAnimGraphTrace::~FScopedAnimGraphTrace()
```

Границы Ctags · строки 454–457

```
456 Вызывает OutputAnimGraph(Context, StartCycle, FPlatformTime::Cycles64(), (__underlying_type(EPhase))Phase)
```

<a id="sym-1315352"></a>

## FAnimTrace::OutputAnimTickRecord

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 459 · function

```
void FAnimTrace::OutputAnimTickRecord(const FAnimationBaseContext & InContext,const FAnimTickRecord & InTickRecord)
```

AST · строки 459–554

```
461 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
462 Если (!bChannelEnabled)
464   Завершает вызов без значения
467 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
469   Завершает вызов без значения
472 Если (InTickRecord.SourceAsset)
476   Объявляет — FAnimInstanceProxy* AttributionProxy = (InTickRecord.SourceProxy && InTickRecord.SourceProxy != InContext.AnimInstanceProxy) ? InTickRecord.SourceProxy : InContext.AnimInstanceProxy;
477   Объявляет — UObject* AnimInstance = AttributionProxy->GetAnimInstanceObject();
478   Вызывает TRACE_OBJECT(AnimInstance)
480   Вызывает TRACE_OBJECT(InTickRecord.SourceAsset)
482   Объявляет — float PlaybackTime = 0.0f;
483   Если (InTickRecord.TimeAccumulator)
485     Записывает в PlaybackTime значение *InTickRecord.TimeAccumulator
488   Если (InTickRecord.SourceAsset->IsA<UAnimMontage>())
490     Записывает в PlaybackTime значение InTickRecord.Montage.CurrentPosition
493   Объявляет — float BlendSpacePositionX = 0.0f;
494   Объявляет — float BlendSpacePositionY = 0.0f;
495   Объявляет — float BlendSpaceFilteredPositionX = 0.0f;
496   Объявляет — float BlendSpaceFilteredPositionY = 0.0f;
497   Объявляет — const bool bIsBlendSpace = InTickRecord.SourceAsset->IsA<UBlendSpace>();
498   Если (bIsBlendSpace)
500     Записывает в BlendSpacePositionX значение InTickRecord.BlendSpace.BlendSpacePositionX
501     Записывает в BlendSpacePositionY значение InTickRecord.BlendSpace.BlendSpacePositionY
502     Записывает в BlendSpaceFilteredPositionX значение InTickRecord.BlendSpace.BlendFilter->GetFilterLastOutput().X
503     Записывает в BlendSpaceFilteredPositionY значение InTickRecord.BlendSpace.BlendFilter->GetFilterLastOutput().Y
507   Объявляет — const TMap<FName, FAnimGroupInstance>& GroupedTickRecords = InContext.AnimInstanceProxy->GetSyncGroupMapRead();
509   Объявляет — static FName NoSyncGroupName(EName::None);
510   Объявляет — FName SyncGroupName = NoSyncGroupName;
511   Объявляет — bool IsSyncGroupLeader = false;
513   Перебор — for (const TTuple<FName, FAnimGroupInstance>& TickRecordGroup : GroupedTickRecords)
515     Объявляет — int32 GroupIdx = 0;
516     Перебор — for (const FAnimTickRecord& TickRecord : TickRecordGroup.Value.ActivePlayers)
518       Если (&TickRecord == &InTickRecord)
520         Записывает в SyncGroupName значение TickRecordGroup.Key
521         Записывает в IsSyncGroupLeader значение GroupIdx == TickRecordGroup.Value.GroupLeaderIndex
523       Операция — ++GroupIdx
527   Объявляет — uint32 SyncGroupNameId = FAnimTrace::OutputName(SyncGroupName);
529   Операция — UE_TRACE_LOG(Animation, TickRecord3, AnimationChannel) << TickRecord3.Cycle(FPlatformTime::Cycles64()) << TickRecord3.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << TickRecord3.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << TickRecord3.AssetId(FObjectTrace::GetObjectId(InTickRecord.SourceAsset)) << TickRecord3.NodeId(InContext.GetCurrentNodeId()) << TickRecord3.BlendWeight(InTickRecord.EffectiveBlendWeight) << TickRecord3.PlaybackTime(PlaybackTime) << TickRecord3.RootMotionWeight(InTickRecord.RootMotionWeightModifier) << TickRecord3.PlayRate(InTickRecord.PlayRateMultiplier) << TickRecord3.BlendSpacePositionX(BlendSpacePositionX) << TickRecord3.BlendSpacePositionY(BlendSpacePositionY) << TickRecord3.BlendSpaceFilteredPositionX(BlendSpaceFilteredPositionX) << TickRecord3.BlendSpaceFilteredPositionY(BlendSpaceFilteredPositionY) << TickRecord3.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << TickRecord3.Looping(InTickRecord.bLooping) << TickRecord3.IsBlendSpace(bIsBlendSpace) << TickRecord3.SyncGroupNameId(SyncGroupNameId) << TickRecord3.IsSyncGroupLeader(IsSyncGroupLeader) << TickRecord3.SyncLeaderScore(InTickRecord.LeaderScore) << TickRecord3.PrevMarkerIndex(InTickRecord.MarkerTickRecord ? InTickRecord.MarkerTickRecord->PreviousMarker.MarkerIndex : -1) << TickRecord3.NextMarkerIndex(InTickRecord.MarkerTickRecord ? InTickRecord.MarkerTickRecord->NextMarker.MarkerIndex : -1) << TickRecord3.TimeToPrevMarker(InTickRecord.MarkerTickRecord ? InTickRecord.MarkerTickRecord->PreviousMarker.TimeToMarker : 0) << TickRecord3.TimeToNextMarker(InTickRecord.MarkerTickRecord ? InTickRecord.MarkerTickRecord->NextMarker.TimeToMarker : 0)
```

<a id="sym-1315353"></a>

## FAnimTrace::OutputSkeletalMesh

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 556 · function

```
void FAnimTrace::OutputSkeletalMesh(const USkeletalMesh * InMesh)
```

AST · строки 556–590

```
558 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
559 Если (!bChannelEnabled || InMesh == nullptr)
561   Завершает вызов без значения
564 Если (GSkeletalMeshTraceAnnotations.Get(InMesh))
566   Завершает вызов без значения
569 Вызывает TRACE_OBJECT(InMesh)
570 Вызывает TRACE_OBJECT(InMesh->GetSkeleton())
572 Объявляет — uint32 BoneCount = (uint32)InMesh->GetRefSkeleton().GetNum();
574 Объявляет — TArray<int32>& ParentIndices = FAnimTraceScratchBuffers::Get().ParentIndices;
575 Вызывает ParentIndices.Reset()
576 Вызывает ParentIndices.SetNumUninitialized(BoneCount)
578 Объявляет — int32 BoneIndex = 0;
579 Перебор — for(const FMeshBoneInfo& BoneInfo : InMesh->GetRefSkeleton().GetRefBoneInfo())
581   Записывает в ParentIndices[BoneIndex++] значение BoneInfo.ParentIndex
584 Операция — UE_TRACE_LOG(Animation, SkeletalMesh3, AnimationChannel, ParentIndices.Num() * sizeof(int32)) << SkeletalMesh3.Id(FObjectTrace::GetObjectId(InMesh)) << SkeletalMesh3.SkeletonId(FObjectTrace::GetObjectId(InMesh->GetSkeleton())) << SkeletalMesh3.ParentIndices(ParentIndices.GetData(), ParentIndices.Num())
589 Вызывает GSkeletalMeshTraceAnnotations.Set(InMesh)
```

<a id="sym-1315354"></a>

## FAnimTrace::OutputName

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 592 · function

```
uint32 FAnimTrace::OutputName(const FName & InName)
```

AST · строки 592–624

```
594 Объявляет — uint32 NameId = 0;
595 Объявляет — bool bShouldTrace = false;
596 Если (InName != NAME_None)
598   Объявляет — FScopeLock ScopeLock(&GAnimTraceNameCriticalSection);
600   Объявляет — uint32* ExistingIdPtr = GAnimTraceNames.Find(InName);
601   Если (ExistingIdPtr == nullptr)
603     Записывает в NameId значение GAnimTraceCurrentNameId++
604     Вызывает GAnimTraceNames.Add(InName, NameId)
605     Записывает в bShouldTrace значение true
607   Иначе
609     Записывает в NameId значение *ExistingIdPtr
613 Если (bShouldTrace)
615   Объявляет — TCHAR Buffer[FName::StringBufferSize];
616   Объявляет — int32 NameStringLength = InName.ToString(Buffer);
618   Операция — UE_TRACE_LOG(Animation, Name, AnimationChannel, NameStringLength * sizeof(TCHAR)) << Name.Id(NameId) << Name.Name(Buffer, NameStringLength)
623 Возвращает NameId
```

<a id="sym-1315355"></a>

## FAnimTrace::OutputSkeletalMeshComponent

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 626 · function

```
void FAnimTrace::OutputSkeletalMeshComponent(const USkeletalMeshComponent * InComponent)
```

AST · строки 626–727

```
628 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
629 Если (!bChannelEnabled || InComponent == nullptr)
631   Завершает вызов без значения
634 Если (CANNOT_TRACE_OBJECT(InComponent))
636   Завершает вызов без значения
639 Объявляет — int32 BoneCount = InComponent->GetComponentSpaceTransforms().Num();
640 Объявляет — int32 CurveCount = 0;
641 Объявляет — UAnimInstance* AnimInstance = InComponent->GetAnimInstance();
643 Если (AnimInstance)
645   Перебор — for(EAnimCurveType CurveType : TEnumRange<EAnimCurveType>())
647     Обновляет CurveCount операцией += с AnimInstance->GetAnimationCurveList(CurveType).Num()
652 Объявляет — const int32 LOD = InComponent->GetPredictedLODLevel();
654 Объявляет — FExternalMorphSets* ExternalMorphSet = nullptr;
655 Если (InComponent->IsValidExternalMorphSetLODIndex(LOD) && CVarRecordExternalMorphTargets->GetBool())
657   Записывает в ExternalMorphSet значение const_cast<FExternalMorphSets*>(&InComponent->GetExternalMorphSets(LOD))
660 Если (BoneCount > 0 || CurveCount > 0 || (ExternalMorphSet && !ExternalMorphSet->IsEmpty()))
662   Вызывает TRACE_OBJECT(InComponent)
663   Вызывает TRACE_SKELETAL_MESH(InComponent->GetSkeletalMeshAsset())
665   Объявляет — TArray<float>& CurveValues = FAnimTraceScratchBuffers::Get().CurveValues;
666   Вызывает CurveValues.Reset()
667   Вызывает CurveValues.SetNumUninitialized(CurveCount)
668   Объявляет — TArray<uint32>& CurveIds = FAnimTraceScratchBuffers::Get().CurveIds;
669   Вызывает CurveIds.Reset()
670   Вызывает CurveIds.SetNumUninitialized(CurveCount)
672   Если (CurveCount > 0 && AnimInstance)
674     Объявляет — int32 CurveIndex = 0;
675     Перебор — for(EAnimCurveType CurveType : TEnumRange<EAnimCurveType>())
677       Перебор — for(TPair<FName, float> CurvePair : AnimInstance->GetAnimationCurveList(CurveType))
679         Записывает в CurveIds[CurveIndex] значение OutputName(CurvePair.Key)
680         Записывает в CurveValues[CurveIndex] значение CurvePair.Value
681         Операция — CurveIndex++
686   Объявляет — TArray<float>& ExternalMorphTraceWeights = FAnimTraceScratchBuffers::Get().ExternalMorphTargetWeights;
687   Объявляет — TArray<int32>& ExternalMorphTraceWeightCounts = FAnimTraceScratchBuffers::Get().ExternalMorphTargetWeightCounts;
688   Вызывает ExternalMorphTraceWeights.Reset()
689   Вызывает ExternalMorphTraceWeightCounts.Reset()
692   Если (ExternalMorphSet && !ExternalMorphSet->IsEmpty())
694     Объявляет — const FExternalMorphWeightData& ExternalMorphWeightData = InComponent->GetExternalMorphWeights(LOD);
695     Объявляет — const int32 NumMorphWeightSets = ExternalMorphWeightData.MorphSets.Num();
696     Объявляет — const int32 NumMorphDataSets = ExternalMorphSet->Num();
697     Если (!ExternalMorphWeightData.MorphSets.IsEmpty() && NumMorphDataSets == NumMorphWeightSets)
700       Вызывает ExternalMorphTraceWeightCounts.SetNumZeroed(NumMorphDataSets)
702       Объявляет — int32 SetIndex = 0;
703       Перебор — for (const auto& CurrentSet : ExternalMorphWeightData.MorphSets)
705         Записывает в ExternalMorphTraceWeightCounts[SetIndex] значение CurrentSet.Value.Weights.Num()
706         Вызывает ExternalMorphTraceWeights.Append(CurrentSet.Value.Weights)
707         Операция — SetIndex++
712   Операция — UE_TRACE_LOG(Animation, SkeletalMeshComponent4, AnimationChannel) << SkeletalMeshComponent4.Cycle(FPlatformTime::Cycles64()) << SkeletalMeshComponent4.RecordingTime(FObjectTrace::GetWorldElapsedTime(InComponent->GetWorld())) << SkeletalMeshComponent4.ComponentId(FObjectTrace::GetObjectId(InComponent)) << SkeletalMeshComponent4.MeshId(FObjectTrace::GetObjectId(InComponent->GetSkeletalMeshAsset())) << SkeletalMeshComponent4.IsVisible(InComponent->GetVisibleFlag()) << SkeletalMeshComponent4.ComponentToWorld(reinterpret_cast<const float*>(&InComponent->GetComponentToWorld()), sizeof(FTransform) / sizeof(float)) << SkeletalMeshComponent4.Pose(reinterpret_cast<const float*>(InComponent->GetComponentSpaceTransforms().GetData()), BoneCount * (sizeof(FTransform) / sizeof(float))) << SkeletalMeshComponent4.CurveIds(CurveIds.GetData(), CurveIds.Num()) << SkeletalMeshComponent4.CurveValues(CurveValues.GetData(), CurveValues.Num()) << SkeletalMeshComponent4.LodIndex((uint16)InComponent->GetPredictedLODLevel()) << SkeletalMeshComponent4.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(InComponent)) << SkeletalMeshComponent4.ExternalMorphSetWeights(ExternalMorphTraceWeights.GetData(), ExternalMorphTraceWeights.Num()) << SkeletalMeshComponent4.ExternalMorphSetWeightCounts(ExternalMorphTraceWeightCounts.GetData(), ExternalMorphTraceWeightCounts.Num())
```

<a id="sym-1315356"></a>

## FAnimTrace::OutputSkeletalMeshFrame

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 729 · function

```
void FAnimTrace::OutputSkeletalMeshFrame(const USkeletalMeshComponent * InComponent)
```

AST · строки 729–739

```
731 Если (CAN_TRACE_OBJECT(InComponent))
733   Вызывает TRACE_OBJECT(InComponent)
734   Операция — UE_TRACE_LOG(Animation, SkeletalMeshFrame, AnimationChannel) << SkeletalMeshFrame.Cycle(FPlatformTime::Cycles64()) << SkeletalMeshFrame.ComponentId(FObjectTrace::GetObjectId(InComponent)) << SkeletalMeshFrame.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(InComponent))
```

<a id="sym-1315357"></a>

## FAnimTrace::OutputAnimGraph

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 741 · function

```
void FAnimTrace::OutputAnimGraph(const FAnimationBaseContext & InContext,uint64 InStartCycle,uint64 InEndCycle,uint8 InPhase)
```

AST · строки 741–767

```
743 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
744 Если (!bChannelEnabled)
746   Завершает вызов без значения
749 Вызывает check(InContext.AnimInstanceProxy)
750 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
752   Завершает вызов без значения
755 Объявляет — const UAnimInstance* AnimInstance = Cast<UAnimInstance>(InContext.AnimInstanceProxy->GetAnimInstanceObject());
756 Объявляет — const UAnimBlueprintGeneratedClass* BPClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass());
758 Вызывает TRACE_OBJECT(AnimInstance)
760 Операция — UE_TRACE_LOG(Animation, AnimGraph, AnimationChannel) << AnimGraph.StartCycle(InStartCycle) << AnimGraph.EndCycle(InEndCycle) << AnimGraph.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimGraph.NodeCount(BPClass ? BPClass->GetAnimNodeProperties().Num() : 0) << AnimGraph.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimGraph.Phase(InPhase)
```

<a id="sym-1315358"></a>

## FAnimTrace::OutputAnimNodeStart

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 769 · function

```
void FAnimTrace::OutputAnimNodeStart(const FAnimationBaseContext & InContext,uint64 InStartCycle,int32 InPreviousNodeId,int32 InNodeId,float InBlendWeight,float InRootMotionWeight,uint8 InPhase)
```

AST · строки 769–827

```
771 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
772 Если (!bChannelEnabled)
774   Завершает вызов без значения
777 Если (InNodeId == INDEX_NONE)
779   Завершает вызов без значения
782 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
784   Завершает вызов без значения
787 Вызывает check(InContext.AnimInstanceProxy)
789 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
790 Вызывает TRACE_OBJECT(AnimInstance)
792 Объявляет — FString NameString, DisplayNameString;
793 Объявляет — IAnimClassInterface* AnimBlueprintClass = InContext.GetAnimClass();
794 Если (AnimBlueprintClass)
796   Объявляет — const TArray<FStructProperty*>& AnimNodeProperties = AnimBlueprintClass->GetAnimNodeProperties();
797   Вызывает check(AnimNodeProperties.IsValidIndex(InNodeId))
798   Объявляет — FStructProperty* LinkedProperty = AnimNodeProperties[InNodeId];
799   Вызывает check(LinkedProperty->Struct)
801   Записывает в NameString значение LinkedProperty->Struct->GetFName().ToString()
803   Ветка препроцессора — #if WITH_EDITOR
804     Записывает в DisplayNameString значение LinkedProperty->Struct->GetDisplayNameText().ToString()
805     Ветка препроцессора — #else
806       Записывает в DisplayNameString значение LinkedProperty->Struct->GetName()
808   Вызывает DisplayNameString.RemoveFromStart(TEXT("Anim Node "))
810 Иначе
812   Записывает в DisplayNameString значение TEXT("Anim Node")
815 Вызывает check(InPreviousNodeId != InNodeId)
817 Операция — UE_TRACE_LOG(Animation, AnimNodeStart, AnimationChannel) << AnimNodeStart.StartCycle(InStartCycle) << AnimNodeStart.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeStart.PreviousNodeId(InPreviousNodeId) << AnimNodeStart.NodeId(InNodeId) << AnimNodeStart.Weight(InBlendWeight) << AnimNodeStart.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeStart.Phase(InPhase) << AnimNodeStart.Name(*NameString, NameString.Len()) << AnimNodeStart.DisplayName(*DisplayNameString, DisplayNameString.Len())
```

<a id="sym-1315359"></a>

## FAnimTrace::OutputAnimNodeEnd

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 829 · function

```
void FAnimTrace::OutputAnimNodeEnd(const FAnimationBaseContext & InContext,uint64 InEndCycle)
```

AST · строки 829–850

```
831 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
832 Если (!bChannelEnabled)
834   Завершает вызов без значения
837 Вызывает check(InContext.AnimInstanceProxy)
839 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
841   Завершает вызов без значения
844 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
845 Вызывает TRACE_OBJECT(AnimInstance)
847 Операция — UE_TRACE_LOG(Animation, AnimNodeEnd, AnimationChannel) << AnimNodeEnd.EndCycle(InEndCycle) << AnimNodeEnd.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance))
```

<a id="sym-1315360"></a>

## FAnimTrace::OutputAnimNodeAttribute

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 852 · function

```
void FAnimTrace::OutputAnimNodeAttribute(const FAnimInstanceProxy & InTargetProxy,const FAnimInstanceProxy & InSourceProxy,int32 InTargetNodeId,int32 InSourceNodeId,FName InAttribute)
```

AST с фрагментами · строки 852–879

```
854 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
855 Если (!bChannelEnabled)
857   Завершает вызов без значения
860 Если (CANNOT_TRACE_OBJECT(InSourceProxy.GetSkelMeshComponent()) || CANNOT_TRACE_OBJECT(InTargetProxy.GetSkelMeshComponent()))
862   Завершает вызов без значения
865 Объявляет — const UObject* SourceAnimInstance = InSourceProxy.GetAnimInstanceObject();
866 Фрагмент с неоднозначным синтаксисом — TRACE_OBJECT(SourceAnimInstance) const
867 Объявляет — UObject* TargetAnimInstance = InTargetProxy.GetAnimInstanceObject();
868 Вызывает TRACE_OBJECT(TargetAnimInstance)
870 Объявляет — uint32 NameId = OutputName(InAttribute);
872 Операция — UE_TRACE_LOG(Animation, AnimNodeAttribute, AnimationChannel) << AnimNodeAttribute.Cycle(FPlatformTime::Cycles64()) << AnimNodeAttribute.SourceAnimInstanceId(FObjectTrace::GetObjectId(SourceAnimInstance)) << AnimNodeAttribute.TargetAnimInstanceId(FObjectTrace::GetObjectId(TargetAnimInstance)) << AnimNodeAttribute.SourceNodeId(InSourceNodeId) << AnimNodeAttribute.TargetNodeId(InTargetNodeId) << AnimNodeAttribute.NameId(NameId)
```

<a id="sym-1315361"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 881 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,bool InValue)
```

AST · строки 881–907

```
883 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
884 Если (!bChannelEnabled)
886   Завершает вызов без значения
889 Вызывает check(InContext.AnimInstanceProxy)
891 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
893   Завершает вызов без значения
896 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
897 Вызывает TRACE_OBJECT(AnimInstance)
899 Операция — UE_TRACE_LOG(Animation, AnimNodeValueBool, AnimationChannel) << AnimNodeValueBool.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueBool.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueBool.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueBool.NodeId(NodeIndex) << AnimNodeValueBool.Value(InValue) << AnimNodeValueBool.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueBool.Key(InKey)
```

<a id="sym-1315362"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 909 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,int32 InValue)
```

AST · строки 909–935

```
911 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
912 Если (!bChannelEnabled)
914   Завершает вызов без значения
917 Вызывает check(InContext.AnimInstanceProxy)
919 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
921   Завершает вызов без значения
924 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
925 Вызывает TRACE_OBJECT(AnimInstance)
927 Операция — UE_TRACE_LOG(Animation, AnimNodeValueInt, AnimationChannel) << AnimNodeValueInt.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueInt.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueInt.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueInt.NodeId(NodeIndex) << AnimNodeValueInt.Value(InValue) << AnimNodeValueInt.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueInt.Key(InKey)
```

<a id="sym-1315363"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 937 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,float InValue)
```

AST · строки 937–963

```
939 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
940 Если (!bChannelEnabled)
942   Завершает вызов без значения
945 Вызывает check(InContext.AnimInstanceProxy)
947 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
949   Завершает вызов без значения
952 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
953 Вызывает TRACE_OBJECT(AnimInstance)
955 Операция — UE_TRACE_LOG(Animation, AnimNodeValueFloat, AnimationChannel) << AnimNodeValueFloat.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueFloat.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueFloat.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueFloat.NodeId(NodeIndex) << AnimNodeValueFloat.Value(InValue) << AnimNodeValueFloat.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueFloat.Key(InKey)
```

<a id="sym-1315364"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 965 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FVector2D & InValue)
```

AST · строки 965–987

```
967 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
968 Если (!bChannelEnabled)
970   Завершает вызов без значения
973 Вызывает check(InContext.AnimInstanceProxy)
975 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
976 Вызывает TRACE_OBJECT(AnimInstance)
978 Операция — UE_TRACE_LOG(Animation, AnimNodeValueVector2D, AnimationChannel) << AnimNodeValueVector2D.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueVector2D.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueVector2D.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueVector2D.NodeId(NodeIndex) << AnimNodeValueVector2D.ValueX(InValue.X) << AnimNodeValueVector2D.ValueY(InValue.Y) << AnimNodeValueVector2D.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueVector2D.Key(InKey)
```

<a id="sym-1315365"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 990 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FRotator & Value)
```

AST · строки 990–994

```
992 Объявляет — const FVector VectorValue(Value.Roll, Value.Pitch, Value.Yaw);
993 Вызывает OutputAnimNodeValue(InContext, NodeIndex, InKey, VectorValue)
```

<a id="sym-1315366"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 996 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FVector & InValue)
```

AST · строки 996–1024

```
998 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
999 Если (!bChannelEnabled)
1001   Завершает вызов без значения
1004 Вызывает check(InContext.AnimInstanceProxy)
1006 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1008   Завершает вызов без значения
1011 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1012 Вызывает TRACE_OBJECT(AnimInstance)
1014 Операция — UE_TRACE_LOG(Animation, AnimNodeValueVector, AnimationChannel) << AnimNodeValueVector.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueVector.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueVector.AnimInstanceId(FObjectTrace::GetObjectId(InContext.AnimInstanceProxy->GetAnimInstanceObject())) << AnimNodeValueVector.NodeId(NodeIndex) << AnimNodeValueVector.ValueX(InValue.X) << AnimNodeValueVector.ValueY(InValue.Y) << AnimNodeValueVector.ValueZ(InValue.Z) << AnimNodeValueVector.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueVector.Key(InKey)
```

<a id="sym-1315367"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1026 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const FName & InValue)
```

AST · строки 1026–1055

```
1028 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1029 Если (!bChannelEnabled)
1031   Завершает вызов без значения
1034 Вызывает check(InContext.AnimInstanceProxy)
1036 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1038   Завершает вызов без значения
1041 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1042 Вызывает TRACE_OBJECT(AnimInstance)
1044 Объявляет — TCHAR Value[FName::StringBufferSize];
1045 Объявляет — uint32 ValueLength = InValue.ToString(Value);
1047 Операция — UE_TRACE_LOG(Animation, AnimNodeValueString, AnimationChannel) << AnimNodeValueString.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueString.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueString.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueString.NodeId(NodeIndex) << AnimNodeValueString.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueString.Key(InKey) << AnimNodeValueString.Value(Value, ValueLength)
```

<a id="sym-1315368"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1057 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const TCHAR * InValue)
```

AST · строки 1057–1083

```
1059 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1060 Если (!bChannelEnabled)
1062   Завершает вызов без значения
1065 Вызывает check(InContext.AnimInstanceProxy)
1067 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1069   Завершает вызов без значения
1072 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1073 Вызывает TRACE_OBJECT(AnimInstance)
1075 Операция — UE_TRACE_LOG(Animation, AnimNodeValueString, AnimationChannel) << AnimNodeValueString.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueString.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueString.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueString.NodeId(NodeIndex) << AnimNodeValueString.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueString.Key(InKey) << AnimNodeValueString.Value(InValue)
```

<a id="sym-1315369"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1085 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const UObject * InValue)
```

AST · строки 1085–1112

```
1087 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1088 Если (!bChannelEnabled)
1090   Завершает вызов без значения
1093 Вызывает check(InContext.AnimInstanceProxy)
1095 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1097   Завершает вызов без значения
1100 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1101 Вызывает TRACE_OBJECT(AnimInstance)
1102 Вызывает TRACE_OBJECT(InValue)
1104 Операция — UE_TRACE_LOG(Animation, AnimNodeValueObject, AnimationChannel) << AnimNodeValueObject.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueObject.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueObject.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueObject.NodeId(NodeIndex) << AnimNodeValueObject.Value(FObjectTrace::GetObjectId(InValue)) << AnimNodeValueObject.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueObject.Key(InKey)
```

<a id="sym-1315370"></a>

## FAnimTrace::OutputAnimNodeValue

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1114 · function

```
void FAnimTrace::OutputAnimNodeValue(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,const UClass * InValue)
```

AST · строки 1114–1141

```
1116 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1117 Если (!bChannelEnabled)
1119   Завершает вызов без значения
1122 Вызывает check(InContext.AnimInstanceProxy)
1124 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1126   Завершает вызов без значения
1129 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1130 Вызывает TRACE_OBJECT(AnimInstance)
1131 Вызывает TRACE_TYPE(InValue)
1133 Операция — UE_TRACE_LOG(Animation, AnimNodeValueClass, AnimationChannel) << AnimNodeValueClass.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueClass.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueClass.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueClass.NodeId(NodeIndex) << AnimNodeValueClass.Value(FObjectTrace::GetObjectId(InValue)) << AnimNodeValueClass.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueClass.Key(InKey)
```

<a id="sym-1315371"></a>

## FAnimTrace::OutputAnimNodeValueAnimNode

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1143 · function

```
void FAnimTrace::OutputAnimNodeValueAnimNode(const FAnimationBaseContext & InContext,uint32 NodeIndex,const TCHAR * InKey,int32 InValue,const UObject * InValueAnimInstanceId)
```

AST · строки 1143–1170

```
1145 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1146 Если (!bChannelEnabled)
1148   Завершает вызов без значения
1151 Вызывает check(InContext.AnimInstanceProxy)
1153 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1155   Завершает вызов без значения
1158 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1159 Вызывает TRACE_OBJECT(AnimInstance)
1161 Операция — UE_TRACE_LOG(Animation, AnimNodeValueAnimNode, AnimationChannel) << AnimNodeValueAnimNode.Cycle(FPlatformTime::Cycles64()) << AnimNodeValueAnimNode.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << AnimNodeValueAnimNode.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimNodeValueAnimNode.NodeId(NodeIndex) << AnimNodeValueAnimNode.Value(InValue) << AnimNodeValueAnimNode.ValueAnimInstanceId(FObjectTrace::GetObjectId(InValueAnimInstanceId)) << AnimNodeValueAnimNode.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(AnimInstance)) << AnimNodeValueAnimNode.Key(InKey)
```

<a id="sym-1315372"></a>

## FAnimTrace::OutputAnimSequencePlayer

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1172 · function

```
void FAnimTrace::OutputAnimSequencePlayer(const FAnimationBaseContext & InContext,const FAnimNode_SequencePlayerBase & InNode)
```

AST · строки 1172–1199

```
1174 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1175 Если (!bChannelEnabled)
1177   Завершает вызов без значения
1180 Вызывает check(InContext.AnimInstanceProxy)
1182 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1184   Завершает вызов без значения
1187 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1188 Вызывает TRACE_OBJECT(AnimInstance)
1190 Объявляет — UAnimSequenceBase* Sequence = InNode.GetSequence();
1192 Операция — UE_TRACE_LOG(Animation, AnimSequencePlayer, AnimationChannel) << AnimSequencePlayer.Cycle(FPlatformTime::Cycles64()) << AnimSequencePlayer.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << AnimSequencePlayer.NodeId(InContext.GetCurrentNodeId()) << AnimSequencePlayer.Position(InNode.GetAccumulatedTime()) << AnimSequencePlayer.Length(Sequence ? Sequence->GetPlayLength() : 0.0f) << AnimSequencePlayer.FrameCounter(Sequence ? Sequence->GetNumberOfSampledKeys() : 0)
```

<a id="sym-1315373"></a>

## FAnimTrace::OutputStateMachineState

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1201 · function

```
void FAnimTrace::OutputStateMachineState(const FAnimationBaseContext & InContext,int32 InStateMachineIndex,int32 InStateIndex,float InStateWeight,float InElapsedTime)
```

AST · строки 1201–1227

```
1203 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1204 Если (!bChannelEnabled)
1206   Завершает вызов без значения
1209 Вызывает check(InContext.AnimInstanceProxy)
1211 Если (CANNOT_TRACE_OBJECT(InContext.AnimInstanceProxy->GetSkelMeshComponent()))
1213   Завершает вызов без значения
1216 Объявляет — UObject* AnimInstance = InContext.AnimInstanceProxy->GetAnimInstanceObject();
1217 Вызывает TRACE_OBJECT(AnimInstance)
1219 Операция — UE_TRACE_LOG(Animation, StateMachineState, AnimationChannel) << StateMachineState.Cycle(FPlatformTime::Cycles64()) << StateMachineState.AnimInstanceId(FObjectTrace::GetObjectId(AnimInstance)) << StateMachineState.NodeId(InContext.GetCurrentNodeId()) << StateMachineState.StateMachineIndex(InStateMachineIndex) << StateMachineState.StateIndex(InStateIndex) << StateMachineState.StateWeight(InStateWeight) << StateMachineState.ElapsedTime(InElapsedTime)
```

<a id="sym-1315374"></a>

## FAnimTrace::OutputAnimNotify

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1229 · function

```
void FAnimTrace::OutputAnimNotify(UAnimInstance * InAnimInstance,const FAnimNotifyEvent & InNotifyEvent,ENotifyEventType InEventType)
```

AST · строки 1229–1281

```
1231 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1232 Если (!bChannelEnabled)
1234   Завершает вызов без значения
1237 Если (CANNOT_TRACE_OBJECT(InAnimInstance->GetSkelMeshComponent()))
1239   Завершает вызов без значения
1242 Вызывает TRACE_OBJECT(InAnimInstance)
1244 Объявляет — const UObject* NotifyObject = nullptr;
1245 Объявляет — const UObject* NotifyAsset = nullptr;
1246 Если (InNotifyEvent.Notify)
1248   Записывает в NotifyObject значение InNotifyEvent.Notify
1249   Записывает в NotifyAsset значение NotifyObject->GetOuter()
1251 Иначе
1251   Если (InNotifyEvent.NotifyStateClass)
1253     Записывает в NotifyObject значение InNotifyEvent.NotifyStateClass
1254     Записывает в NotifyAsset значение NotifyObject->GetOuter()
1256   Иначе
1258     Записывает в NotifyAsset значение InNotifyEvent.GetLinkedMontage()
1259     Если (NotifyAsset == nullptr)
1261       Записывает в NotifyAsset значение InNotifyEvent.GetLinkedSequence()
1266 Вызывает TRACE_OBJECT(NotifyAsset)
1267 Вызывает TRACE_OBJECT(NotifyObject)
1269 Объявляет — const uint32 NameId = OutputName(InNotifyEvent.NotifyName);
1271 Операция — UE_TRACE_LOG(Animation, Notify2, AnimationChannel) << Notify2.Cycle(FPlatformTime::Cycles64()) << Notify2.RecordingTime(FObjectTrace::GetWorldElapsedTime(InAnimInstance->GetWorld())) << Notify2.AnimInstanceId(FObjectTrace::GetObjectId(InAnimInstance)) << Notify2.AssetId(FObjectTrace::GetObjectId(NotifyAsset)) << Notify2.NotifyId(FObjectTrace::GetObjectId(NotifyObject)) << Notify2.NameId(NameId) << Notify2.Time(InNotifyEvent.GetTime()) << Notify2.Duration(InNotifyEvent.GetDuration()) << Notify2.NotifyEventType((uint8)InEventType)
```

<a id="sym-1315375"></a>

## FAnimTrace::OutputAnimSyncMarker

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1283 · function

```
void FAnimTrace::OutputAnimSyncMarker(UAnimInstance * InAnimInstance,const FPassedMarker & InPassedSyncMarker)
```

AST · строки 1283–1305

```
1285 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1286 Если (!bChannelEnabled)
1288   Завершает вызов без значения
1291 Если (CANNOT_TRACE_OBJECT(InAnimInstance->GetSkelMeshComponent()))
1293   Завершает вызов без значения
1296 Вызывает TRACE_OBJECT(InAnimInstance)
1298 Объявляет — const uint32 NameId = OutputName(InPassedSyncMarker.PassedMarkerName);
1300 Операция — UE_TRACE_LOG(Animation, SyncMarker2, AnimationChannel) << SyncMarker2.Cycle(FPlatformTime::Cycles64()) << SyncMarker2.AnimInstanceId(FObjectTrace::GetObjectId(InAnimInstance)) << SyncMarker2.RecordingTime(FObjectTrace::GetWorldElapsedTime(InAnimInstance->GetWorld())) << SyncMarker2.NameId(NameId)
```

<a id="sym-1315376"></a>

## FAnimTrace::OutputMontage

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1307 · function

```
void FAnimTrace::OutputMontage(UAnimInstance * InAnimInstance,const FAnimMontageInstance & InMontageInstance)
```

AST · строки 1307–1340

```
1309 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1310 Если (!bChannelEnabled)
1312   Завершает вызов без значения
1315 Если (InMontageInstance.Montage != nullptr)
1317   Если (CANNOT_TRACE_OBJECT(InAnimInstance->GetSkelMeshComponent()))
1319     Завершает вызов без значения
1322   Вызывает TRACE_OBJECT(InAnimInstance)
1323   Вызывает TRACE_OBJECT(InMontageInstance.Montage)
1325   Объявляет — const uint32 CurrentSectionNameId = OutputName(InMontageInstance.GetCurrentSection());
1326   Объявляет — const uint32 NextSectionNameId = OutputName(InMontageInstance.GetNextSection());
1328   Операция — UE_TRACE_LOG(Animation, Montage2, AnimationChannel) << Montage2.Cycle(FPlatformTime::Cycles64()) << Montage2.RecordingTime(FObjectTrace::GetWorldElapsedTime(InAnimInstance->GetWorld())) << Montage2.AnimInstanceId(FObjectTrace::GetObjectId(InAnimInstance)) << Montage2.MontageId(FObjectTrace::GetObjectId(InMontageInstance.Montage)) << Montage2.CurrentSectionNameId(CurrentSectionNameId) << Montage2.NextSectionNameId(NextSectionNameId) << Montage2.Weight(InMontageInstance.GetWeight()) << Montage2.DesiredWeight(InMontageInstance.GetDesiredWeight()) << Montage2.Position(InMontageInstance.GetPosition()) << Montage2.FrameCounter(FObjectTrace::GetObjectWorldTickCounter(InAnimInstance))
```

<a id="sym-1315377"></a>

## FAnimTrace::OutputSync

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1342 · function

```
void FAnimTrace::OutputSync(const FAnimInstanceProxy & InSourceProxy,int32 InSourceNodeId,FName InGroupName)
```

AST · строки 1342–1365

```
1344 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1345 Если (!bChannelEnabled)
1347   Завершает вызов без значения
1351 Если (CANNOT_TRACE_OBJECT(InSourceProxy.GetSkelMeshComponent()))
1353   Завершает вызов без значения
1356 Вызывает TRACE_OBJECT(InSourceProxy.GetAnimInstanceObject())
1358 Объявляет — uint32 GroupNameId = FAnimTrace::OutputName(InGroupName);
1360 Операция — UE_TRACE_LOG(Animation, Sync, AnimationChannel) << Sync.Cycle(FPlatformTime::Cycles64()) << Sync.AnimInstanceId(FObjectTrace::GetObjectId(InSourceProxy.GetAnimInstanceObject())) << Sync.SourceNodeId(InSourceNodeId) << Sync.GroupNameId(GroupNameId)
```

<a id="sym-1315378"></a>

## FAnimTrace::OutputPoseWatch

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1367 · function

```
void FAnimTrace::OutputPoseWatch(const FAnimInstanceProxy & InSourceProxy,UPoseWatchPoseElement * InPoseWatchElement,int32 InPoseWatchId,const TArray<FTransform> & BoneTransforms,const FBlendedHeapCurve & InCurves,const TArray<FBoneIndexType> & RequiredBones,const FTransform & WorldTransform,const bool bIsEnabled)
```

AST с фрагментами · строки 1367–1420

```
1369 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AnimationChannel);
1370 Если (!bChannelEnabled)
1372   Завершает вызов без значения
1375 Если (CANNOT_TRACE_OBJECT(InSourceProxy.GetSkelMeshComponent()))
1377   Завершает вызов без значения
1380 Объявляет — const UAnimInstance* AnimInstance = CastChecked<UAnimInstance>(InSourceProxy.GetAnimInstanceObject());
1381 Объявляет — const USkeletalMeshComponent* Component = CastChecked<USkeletalMeshComponent>(AnimInstance->GetSkelMeshComponent());
1383 Вызывает TRACE_OBJECT(Component)
1384 Вызывает TRACE_OBJECT(AnimInstance)
1386 Объявляет — TArray<float>& CurveValues = FAnimTraceScratchBuffers::Get().CurveValues;
1387 Вызывает CurveValues.Reset()
1388 Вызывает CurveValues.SetNumUninitialized(InCurves.Num())
1389 Объявляет — TArray<uint32>& CurveIds = FAnimTraceScratchBuffers::Get().CurveIds;
1390 Вызывает CurveIds.Reset()
1391 Вызывает CurveIds.SetNumUninitialized(InCurves.Num())
1393 Если (InCurves.Num() > 0)
1395   Объявляет — int32 CurveIndex = 0;
1396   Вызывает InCurves.ForEachElement([&CurveValues, &CurveIds, &CurveIndex](const UE::Anim::FCurveElement& InCurveElement) { CurveIds[CurveIndex] = OutputName(InCurveElement.Name); CurveValues[CurveIndex] = InCurveElement.Value; CurveIndex++; })
1404 Операция — UE_TRACE_LOG(Animation, PoseWatch2, AnimationChannel) << PoseWatch2.Cycle(FPlatformTime::Cycles64()) << PoseWatch2.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << PoseWatch2.ComponentId(FObjectTrace::GetObjectId(Component)) << PoseWatch2.AnimInstanceId(FObjectTrace::GetObjectId(InSourceProxy.GetAnimInstanceObject())) << PoseWatch2.PoseWatchId(InPoseWatchId) #if WITH_EDITOR << PoseWatch2.NameId(OutputName(*InPoseWatchElement->GetParent()->GetLabel().ToString())) << PoseWatch2.Color(InPoseWatchElement->GetColor().DWColor()) #endif << PoseWatch2.WorldTransform(reinterpret_cast<const float*>(&WorldTransform), sizeof(FTransform) / sizeof(float)) << PoseWatch2.BoneTransforms(reinterpret_cast<const float*>(BoneTransforms.GetData()), BoneTransforms.Num() * (sizeof(FTransform) / sizeof(float))) << PoseWatch2.CurveValues(CurveValues.GetData(), CurveValues.Num()) << PoseWatch2.CurveIds(CurveIds.GetData(), CurveIds.Num()) << PoseWatch2.RequiredBones(RequiredBones.GetData(), RequiredBones.Num()) << PoseWatch2.bIsEnabled(bIsEnabled)
```

<a id="sym-1315379"></a>

## FAnimTrace::OutputPoseWatch::__anon9bb155fb0102

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1397 · function

```
FAnimTrace::OutputPoseWatch::__anon9bb155fb0102(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 1397–1401

```
1396 Захват лямбды — [&CurveValues, &CurveIds, &CurveIndex]
1398 Записывает в CurveIds[CurveIndex] значение OutputName(InCurveElement.Name)
1399 Записывает в CurveValues[CurveIndex] значение InCurveElement.Value
1400 Операция — CurveIndex++
```

<a id="sym-1315380"></a>

## FAnimTrace::OutputInertialization

Source/Runtime/Engine/Private/Animation/AnimTrace.cpp, строка 1422 · function

```
void FAnimTrace::OutputInertialization(const FAnimInstanceProxy & InSourceProxy,int32 NodeId,float Weight,EInertializationType Type)
```

AST · строки 1422–1434

```
1424 Объявляет — const UAnimInstance* AnimInstance = CastChecked<UAnimInstance>(InSourceProxy.GetAnimInstanceObject());
1425 Вызывает TRACE_OBJECT(AnimInstance)
1427 Операция — UE_TRACE_LOG(Animation, Inertialization, AnimationChannel) << Inertialization.Cycle(FPlatformTime::Cycles64()) << Inertialization.RecordingTime(FObjectTrace::GetWorldElapsedTime(AnimInstance->GetWorld())) << Inertialization.AnimInstanceId(FObjectTrace::GetObjectId(InSourceProxy.GetAnimInstanceObject())) << Inertialization.NodeId(NodeId) << Inertialization.Weight(Weight) << Inertialization.Type(static_cast<uint8>(Type))
```

<a id="sym-1315381"></a>

## GetTriggerTimeOffsetForType

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 15 · function

```
float GetTriggerTimeOffsetForType(EAnimEventTriggerOffsets::Type OffsetType)
```

AST · строки 15–38

```
17 Выбор ветви — switch (OffsetType)
19   Ветка EAnimEventTriggerOffsets::OffsetBefore
21     Возвращает -NOTIFY_TRIGGER_OFFSET
23   Ветка EAnimEventTriggerOffsets::OffsetAfter
25     Возвращает NOTIFY_TRIGGER_OFFSET
27   Ветка EAnimEventTriggerOffsets::NoOffset
29     Возвращает 0.f
31   Ветка default
33     Вызывает check(false)
34     Выходит из ближайшего цикла или switch — break;
37 Возвращает 0.f
```

<a id="sym-1315382"></a>

## FAnimNotifyEvent::Serialize

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 45 · function

```
bool FAnimNotifyEvent::Serialize(FArchive & Ar)
```

AST · строки 45–49

```
47 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
48 Возвращает false
```

<a id="sym-1315383"></a>

## FAnimNotifyEvent::PostSerialize

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 51 · function

```
void FAnimNotifyEvent::PostSerialize(const FArchive & Ar)
```

AST · строки 51–61

```
53 Если (Ar.IsLoading())
55   Если (!Guid.IsValid())
58     Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-1315384"></a>

## FAnimNotifyEvent::RefreshTriggerOffset

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 65 · function

```
void FAnimNotifyEvent::RefreshTriggerOffset(EAnimEventTriggerOffsets::Type PredictedOffsetType)
```

AST · строки 65–71

```
67 Если (PredictedOffsetType == EAnimEventTriggerOffsets::NoOffset || TriggerTimeOffset == 0.f)
69   Записывает в TriggerTimeOffset значение GetTriggerTimeOffsetForType(PredictedOffsetType)
```

<a id="sym-1315385"></a>

## FAnimNotifyEvent::RefreshEndTriggerOffset

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 73 · function

```
void FAnimNotifyEvent::RefreshEndTriggerOffset(EAnimEventTriggerOffsets::Type PredictedOffsetType)
```

AST · строки 73–79

```
75 Если (PredictedOffsetType == EAnimEventTriggerOffsets::NoOffset || EndTriggerTimeOffset == 0.f)
77   Записывает в EndTriggerTimeOffset значение GetTriggerTimeOffsetForType(PredictedOffsetType)
```

<a id="sym-1315386"></a>

## FAnimNotifyEvent::GetTriggerTime

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 81 · function

```
float FAnimNotifyEvent::GetTriggerTime() const
```

AST · строки 81–84

```
83 Возвращает GetTime() + TriggerTimeOffset
```

<a id="sym-1315387"></a>

## FAnimNotifyEvent::GetEndTriggerTime

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 86 · function

```
float FAnimNotifyEvent::GetEndTriggerTime() const
```

AST · строки 86–94

```
88 Если (!NotifyStateClass && (EndTriggerTimeOffset != 0.f))
90   Вызывает UE_LOGF(LogAnimNotify, Log, "Anim Notify %ls is non state, but has an EndTriggerTimeOffset %f!", *NotifyName.ToString(), EndTriggerTimeOffset)
93 Возвращает NotifyStateClass ? (GetTriggerTime() + GetDuration() + EndTriggerTimeOffset) : GetTriggerTime()
```

<a id="sym-1315388"></a>

## FAnimNotifyEvent::GetDuration

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 96 · function

```
float FAnimNotifyEvent::GetDuration() const
```

AST · строки 96–99

```
98 Возвращает NotifyStateClass ? EndLink.GetTime() - GetTime() : 0.0f
```

<a id="sym-1315389"></a>

## FAnimNotifyEvent::SetDuration

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 101 · function

```
void FAnimNotifyEvent::SetDuration(float NewDuration)
```

AST · строки 101–105

```
103 Записывает в Duration значение NewDuration
104 Вызывает EndLink.SetTime(GetTime() + Duration)
```

<a id="sym-1315390"></a>

## FAnimNotifyEvent::IsBranchingPoint

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 107 · function

```
bool FAnimNotifyEvent::IsBranchingPoint() const
```

AST · строки 107–110

```
109 Возвращает GetLinkedMontage() && ((MontageTickType == EMontageNotifyTickType::BranchingPoint) || (Notify && Notify->bIsNativeBranchingPoint) || (NotifyStateClass && NotifyStateClass->bIsNativeBranchingPoint))
```

<a id="sym-1315391"></a>

## FAnimNotifyEvent::SetTime

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 112 · function

```
void FAnimNotifyEvent::SetTime(float NewTime,EAnimLinkMethod::Type ReferenceFrame)
```

AST · строки 112–116

```
114 Вызывает FAnimLinkableElement::SetTime(NewTime, ReferenceFrame)
115 Вызывает SetDuration(Duration)
```

<a id="sym-1315392"></a>

## FAnimNotifyEvent::GetNotifyEventName

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 118 · function

```
FName FAnimNotifyEvent::GetNotifyEventName() const
```

AST · строки 118–133

```
120 Если (NotifyName != NAME_None)
122   Если (NotifyName != CachedNotifyEventBaseName)
124     Объявляет — const FString EventName = FString::Printf(TEXT("AnimNotify_%s"), *NotifyName.ToString());
125     Записывает в CachedNotifyEventBaseName значение NotifyName
126     Записывает в CachedNotifyEventName значение FName(*EventName)
129   Возвращает CachedNotifyEventName
132 Возвращает NAME_None
```

<a id="sym-1315393"></a>

## FAnimNotifyEvent::GetNotifyEventName

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 135 · function

```
FName FAnimNotifyEvent::GetNotifyEventName(const UMirrorDataTable * MirrorDataTable) const
```

AST · строки 135–151

```
137 Если (MirrorDataTable)
139   Если (NotifyName == NAME_None)
141     Возвращает NAME_None
143   Объявляет — const FName* MirroredName = MirrorDataTable->AnimNotifyToMirrorAnimNotifyMap.Find(NotifyName);
144   Если (MirroredName)
146     Объявляет — const FString EventName = FString::Printf(TEXT("AnimNotify_%s"), *MirroredName->ToString());
147     Возвращает FName(*EventName)
150 Возвращает GetNotifyEventName()
```

<a id="sym-1315394"></a>

## FAnimSyncMarker::Serialize

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 160 · function

```
bool FAnimSyncMarker::Serialize(FArchive & Ar)
```

AST · строки 160–181

```
162 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
164 Объявляет — UScriptStruct* Struct = FAnimSyncMarker::StaticStruct();
166 Если (Ar.IsLoading() || Ar.IsSaving())
168   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
171 Если (Ar.IsLoading())
173   Если (!Guid.IsValid())
176     Записывает в Guid значение FGuid::NewGuid()
180 Возвращает true
```

<a id="sym-1315395"></a>

## FMarkerSyncData::GetMarkerIndicesForTime

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 190 · function

```
void FMarkerSyncData::GetMarkerIndicesForTime(float CurrentTime,bool bLooping,const TArray<FName> & ValidMarkerNames,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker,float SequenceLength) const
```

AST · строки 190–229

```
192 Объявляет — const int LoopModStart = bLooping ? -1 : 0;
193 Объявляет — const int LoopModEnd = bLooping ? 2 : 1;
195 Записывает в OutPrevMarker.MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
196 Записывает в OutPrevMarker.TimeToMarker значение -CurrentTime
197 Записывает в OutNextMarker.MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
198 Записывает в OutNextMarker.TimeToMarker значение SequenceLength - CurrentTime
200 Цикл — for (int32 LoopMod = LoopModStart; LoopMod < LoopModEnd; ++LoopMod)
202   Объявляет — const float LoopModTime = LoopMod * SequenceLength;
203   Цикл — for (int Idx = 0; Idx < AuthoredSyncMarkers.Num(); ++Idx)
205     Объявляет — const FAnimSyncMarker& Marker = AuthoredSyncMarkers[Idx];
206     Если (ValidMarkerNames.Contains(Marker.MarkerName))
208       Объявляет — const float MarkerTime = Marker.Time + LoopModTime;
209       Если (MarkerTime < CurrentTime)
211         Записывает в OutPrevMarker.MarkerIndex значение Idx
212         Записывает в OutPrevMarker.TimeToMarker значение MarkerTime - CurrentTime
214       Иначе
214         Если (MarkerTime >= CurrentTime)
216           Записывает в OutNextMarker.MarkerIndex значение Idx
217           Записывает в OutNextMarker.TimeToMarker значение MarkerTime - CurrentTime
218           Выходит из ближайшего цикла или switch — break;
224   Если (OutNextMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary)
226     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315396"></a>

## FMarkerSyncData::GetMarkerSyncPositionFromMarkerIndicies

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 231 · function

```
FMarkerSyncAnimPosition FMarkerSyncData::GetMarkerSyncPositionFromMarkerIndicies(int32 PrevMarker,int32 NextMarker,float CurrentTime,float SequenceLength,const UMirrorDataTable * MirrorTable) const
```

AST · строки 231–295

```
233 Объявляет — FMarkerSyncAnimPosition SyncPosition;
234 Объявляет — float PrevTime, NextTime;
237 Если (PrevMarker != MarkerIndexSpecialValues::AnimationBoundary && AuthoredSyncMarkers.IsValidIndex(PrevMarker))
239   Записывает в PrevTime значение AuthoredSyncMarkers[PrevMarker].Time
240   Записывает в SyncPosition.PreviousMarkerName значение AuthoredSyncMarkers[PrevMarker].MarkerName
241   Если (MirrorTable)
243     Объявляет — const FName* MirroredName = MirrorTable->SyncToMirrorSyncMap.Find(SyncPosition.PreviousMarkerName);
244     Если (MirroredName)
246       Записывает в SyncPosition.PreviousMarkerName значение *MirroredName
250 Иначе
252   Записывает в PrevTime значение 0.f
256 Если (NextMarker != MarkerIndexSpecialValues::AnimationBoundary && AuthoredSyncMarkers.IsValidIndex(NextMarker))
258   Записывает в NextTime значение AuthoredSyncMarkers[NextMarker].Time
259   Записывает в SyncPosition.NextMarkerName значение AuthoredSyncMarkers[NextMarker].MarkerName
260   Если (MirrorTable)
262     Объявляет — const FName* MirroredName = MirrorTable->SyncToMirrorSyncMap.Find(SyncPosition.NextMarkerName);
263     Если (MirroredName)
265       Записывает в SyncPosition.NextMarkerName значение *MirroredName
269 Иначе
271   Записывает в NextTime значение SequenceLength
275 Если (PrevTime > NextTime)
277   Записывает в PrevTime значение (PrevTime > CurrentTime) ? PrevTime - SequenceLength : PrevTime
278   Записывает в NextTime значение (NextTime < CurrentTime) ? NextTime + SequenceLength : NextTime
280 Иначе
280   Если (PrevTime > CurrentTime)
282     Обновляет CurrentTime операцией += с SequenceLength
285 Если (PrevTime == NextTime)
287   Обновляет PrevTime операцией -= с SequenceLength
290 Вызывает check(NextTime > PrevTime)
293 Записывает в SyncPosition.PositionBetweenMarkers значение (CurrentTime - PrevTime) / (NextTime - PrevTime)
294 Возвращает SyncPosition
```

<a id="sym-1315397"></a>

## FMarkerSyncData::CollectUniqueNames

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 297 · function

```
void FMarkerSyncData::CollectUniqueNames()
```

AST · строки 297–316

```
299 Если (AuthoredSyncMarkers.Num() > 0)
301   Вызывает AuthoredSyncMarkers.Sort()
302   Вызывает UniqueMarkerNames.Reset()
303   Вызывает UniqueMarkerNames.Reserve(AuthoredSyncMarkers.Num())
305   Объявляет — const FAnimSyncMarker* PreviousMarker = nullptr;
306   Перебор — for (const FAnimSyncMarker& Marker : AuthoredSyncMarkers)
308     Вызывает UniqueMarkerNames.AddUnique(Marker.MarkerName)
309     Записывает в PreviousMarker значение &Marker
312 Иначе
314   Вызывает UniqueMarkerNames.Empty()
```

<a id="sym-1315398"></a>

## FMarkerSyncData::CollectMarkersInRange

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 318 · function

```
void FMarkerSyncData::CollectMarkersInRange(float PrevPosition,float NewPosition,TArray<FPassedMarker> & OutMarkersPassedThisTick,float TotalDeltaMove)
```

Передаёт управление CollectMarkersInRange с аргументами PrevPosition, NewPosition, OutMarkersPassedThisTick, TotalDeltaMove, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает CollectMarkersInRange(PrevPosition, NewPosition, OutMarkersPassedThisTick, TotalDeltaMove, nullptr)
```

<a id="sym-1315399"></a>

## MarkerOrMirroredName

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 323 · prototype

```
FName MarkerOrMirroredName(FName MarkerToFind,const UMirrorDataTable * MirrorTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1315400"></a>

## FMarkerSyncData::CollectMarkersInRange

Source/Runtime/Engine/Private/Animation/AnimTypes.cpp, строка 325 · function

```
void FMarkerSyncData::CollectMarkersInRange(float PrevPosition,float NewPosition,TArray<FPassedMarker> & OutMarkersPassedThisTick,float TotalDeltaMove,const UMirrorDataTable * MirrorDataTable)
```

AST · строки 325–337

```
327 Перебор — for (const FAnimSyncMarker& Marker : AuthoredSyncMarkers)
329   Если (Marker.Time >= PrevPosition && Marker.Time < NewPosition)
331     Объявляет — float TimeToMarker = Marker.Time - PrevPosition;
332     Объявляет — int32 PassedMarker = OutMarkersPassedThisTick.Add(FPassedMarker());
333     Записывает в OutMarkersPassedThisTick[PassedMarker].PassedMarkerName значение MarkerOrMirroredName(Marker.MarkerName, MirrorDataTable)
334     Записывает в OutMarkersPassedThisTick[PassedMarker].DeltaTimeWhenPassed значение TotalDeltaMove - TimeToMarker
```

<a id="sym-1315401"></a>

## UE::Anim::AnimSequenceCookStats::__anond75dffd60102

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 24 · function

```
UE::Anim::AnimSequenceCookStats::__anond75dffd60102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Вызывает UsageStats.LogStats(AddStat, TEXT("AnimationSequence.Usage"), TEXT(""))
```

<a id="sym-1315402"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::FAnimationSequenceAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 31 · function

```
UE::Anim::FAnimationSequenceAsyncCacheTask::FAnimationSequenceAsyncCacheTask(const FIoHash & InKeyHash,FCompressibleAnimPtr InCompressibleAnimPtr,FCompressedAnimSequence * InCompressedData,UAnimSequence & InAnimSequence,const ITargetPlatform * InTargetPlatform)
```

AST · строки 31–44

```
33 Инициализирует — : Owner(UE::DerivedData::EPriority::Highest) , CompressedData(InCompressedData) , WeakAnimSequence(&InAnimSequence) , CompressibleAnimPtr(InCompressibleAnimPtr) , TargetPlatform(InTargetPlatform) , RequiredMemory(0)
40 Вызывает check(!InAnimSequence.IsUnreachable())
41 Вызывает check(!InAnimSequence.GetSkeleton()->IsUnreachable())
43 Вызывает BeginCache(InKeyHash)
```

<a id="sym-1315403"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::~FAnimationSequenceAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 46 · function

```
UE::Anim::FAnimationSequenceAsyncCacheTask::~FAnimationSequenceAsyncCacheTask()
```

AST · строки 46–53

```
48 Если (!Poll())
50   Вызывает Cancel()
51   Вызывает Wait(false)
```

<a id="sym-1315404"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Cancel

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 55 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::Cancel()
```

AST · строки 55–64

```
57 Вызывает CompressibleAnimPtr->IsCancelledSignal.Cancel()
58 Если (BuildTask)
60   Вызывает BuildTask->Cancel()
63 Вызывает Owner.Cancel()
```

<a id="sym-1315405"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Wait

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 66 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::Wait(bool bPerformWork)
```

AST · строки 66–74

```
68 Если (BuildTask != nullptr)
70   Вызывает BuildTask->EnsureCompletion(bPerformWork)
73 Вызывает Owner.Wait()
```

<a id="sym-1315406"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::WaitWithTimeout

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 76 · function

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::WaitWithTimeout(float TimeLimitSeconds)
```

AST · строки 76–84

```
78 Если (BuildTask != nullptr && !BuildTask->WaitCompletionWithTimeout(TimeLimitSeconds))
80   Возвращает false
83 Возвращает Owner.Poll()
```

<a id="sym-1315407"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Poll

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 86 · function

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::Poll() const
```

AST · строки 86–94

```
88 Если (BuildTask && !BuildTask->IsDone())
90   Возвращает false
93 Возвращает Owner.Poll()
```

<a id="sym-1315408"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Reschedule

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 96 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority) const
```

AST · строки 96–102

```
98 Если (BuildTask)
100   Вызывает BuildTask->Reschedule(InThreadPool, InPriority)
```

<a id="sym-1315409"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::BeginCache

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 104 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::BeginCache(const FIoHash & KeyHash)
```

AST · строки 104–120

```
106 Объявляет — using namespace UE::DerivedData;
108 Если (const UAnimSequence* AnimSequence = WeakAnimSequence.Get())
110   Объявляет — FQueuedThreadPool* ThreadPool = Anim::FAnimSequenceCompilingManager::Get().GetThreadPool();
111   Объявляет — const EQueuedWorkPriority BasePriority = Anim::FAnimSequenceCompilingManager::Get().GetBasePriority(AnimSequence);
112   Вызывает CalculateRequiredMemoryEstimate()
114   Записывает в CompressionStartTime значение FPlatformTime::Seconds()
116   Вызывает check(BuildTask == nullptr)
117   Записывает в BuildTask значение MakeUnique<FAnimationSequenceAsyncBuildTask>(this, KeyHash)
118   Вызывает BuildTask->StartBackgroundTask(ThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("AnimationCompression"))
```

<a id="sym-1315410"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::EndCache

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 122 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

AST с фрагментами · строки 122–186

```
124 Объявляет — using namespace UE::DerivedData;
126 Если (Response.Status == EStatus::Ok)
128   Вызывает Owner.LaunchTask(TEXT("AnimationSequenceSerialize"), [this, Name = Response.Name, Key = Response.Key, Value = MoveTemp(Response.Value)] { bool bIsDataValid = true; { // Release execution resource as soon as the task is done ON_SCOPE_EXIT{ if (bIsDataValid) { ExecutionResource = nullptr; } }; if (UAnimSequence* AnimSequence = WeakAnimSequence.Get()) { COOK_STAT(auto Timer = AnimSequenceCookStats::UsageStats.TimeSyncWork()); UE_COMPRESSED_DATA_WRITE_SCOPE(AnimSequence); const FSharedBuffer RecordData = Value.GetData().Decompress(); FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true); CompressedData->SerializeCompressedData(Ar, true, AnimSequence, AnimSequence->GetSkeleton(), CompressibleAnimPtr->BoneCompressionSettings, CompressibleAnimPtr->CurveCompressionSettings); if (!CompressedData->IsValid(AnimSequence, true)) { UE_LOGF(LogAnimationCompression, Warning, "Fetched invalid compressed animation data for %ls", *CompressibleAnimPtr->FullName); CompressedData->Reset(); bIsDataValid = false; } else { UE_LOGF(LogAnimationCompression, Verbose, "Fetched compressed animation data for %ls", *CompressibleAnimPtr->FullName); COOK_STAT(Timer.AddHit(int64(Ar.TotalSize()))); } if (Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults()) { const double CompressionEndTime = FPlatformTime::Seconds(); const double CompressionTime = CompressionEndTime - CompressionStartTime; TArray<FBoneData> BoneData; FAnimationUtils::BuildSkeletonMetaData(AnimSequence->GetSkeleton(), BoneData); Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary().GatherPostCompressionStats(*CompressedData, BoneData, AnimSequence->GetFName(), CompressionTime, false); } } } if (!bIsDataValid) { // Our DDC data appears to be corrupted, launch a new compression task to refresh it LaunchCompressionTask(Name, Key); } })
177 Иначе
177   Если (Response.Status == EStatus::Error)
179     Вызывает LaunchCompressionTask(Response.Name, Response.Key)
181   Иначе
184     Записывает в ExecutionResource значение nullptr
```

<a id="sym-1315411"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::EndCache::__anond75dffd60202

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 129 · function

```
UE::Anim::FAnimationSequenceAsyncCacheTask::EndCache::__anond75dffd60202
```

Лямбда AST с фрагментами · строки 129–175

```
128 Захват лямбды — [this, Name = Response.Name, Key = Response.Key, Value = MoveTemp(Response.Value)]
130 Объявляет — bool bIsDataValid = true;
134 Операция — ON_SCOPE_EXIT{ if (bIsDataValid) { ExecutionResource = nullptr; } }
136 Если (UAnimSequence* AnimSequence = WeakAnimSequence.Get())
138   Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AnimSequenceCookStats::UsageStats.TimeSyncWork())
138   Операция — ;
140   Вызывает UE_COMPRESSED_DATA_WRITE_SCOPE(AnimSequence)
141   Объявляет — const FSharedBuffer RecordData = Value.GetData().Decompress();
142   Объявляет — FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true);
143   Вызывает CompressedData->SerializeCompressedData(Ar, true, AnimSequence, AnimSequence->GetSkeleton(), CompressibleAnimPtr->BoneCompressionSettings, CompressibleAnimPtr->CurveCompressionSettings)
145   Если (!CompressedData->IsValid(AnimSequence, true))
147     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Fetched invalid compressed animation data for %ls", *CompressibleAnimPtr->FullName)
148     Вызывает CompressedData->Reset()
150     Записывает в bIsDataValid значение false
152   Иначе
154     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "Fetched compressed animation data for %ls", *CompressibleAnimPtr->FullName)
155     Вызывает COOK_STAT(Timer.AddHit(int64(Ar.TotalSize())))
158   Если (Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults())
160     Объявляет — const double CompressionEndTime = FPlatformTime::Seconds();
161     Объявляет — const double CompressionTime = CompressionEndTime - CompressionStartTime;
163     Объявляет — TArray<FBoneData> BoneData;
164     Вызывает FAnimationUtils::BuildSkeletonMetaData(AnimSequence->GetSkeleton(), BoneData)
165     Вызывает Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary().GatherPostCompressionStats(*CompressedData, BoneData, AnimSequence->GetFName(), CompressionTime, false)
170 Если (!bIsDataValid)
173   Вызывает LaunchCompressionTask(Name, Key)
```

<a id="sym-1315412"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::BuildData

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 188 · function

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::BuildData() const
```

AST · строки 188–263

```
191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*(FString(TEXT("FAnimationSequenceAsyncCacheTask::BuildData ") + CompressibleAnimPtr->Name)))
194 Если (Owner.IsCanceled())
196   Возвращает false
199 Вызывает UE_LOGF(LogAnimationCompression, Display, "Building compressed animation data for %ls (Required Memory Estimate: %.2f MB)", *CompressibleAnimPtr->FullName, double(RequiredMemory) / (1024.0 * 1024.0))
202 Вызывает check(CompressibleAnimPtr.IsValid())
203 Объявляет — FCompressibleAnimData& DataToCompress = *CompressibleAnimPtr.Get();
204 Объявляет — FCompressedAnimSequence& OutData = *CompressedData;
206 Если (Owner.IsCanceled())
208   Возвращает false
211 Объявляет — FCompressibleAnimDataResult CompressionResult;
212 Если (DataToCompress.FetchData(TargetPlatform))
214   Если (Owner.IsCanceled())
216     Возвращает false
219   Объявляет — const FString BoneCompressionName = DataToCompress.BoneCompressionSettings ? DataToCompress.BoneCompressionSettings->GetFullName() : TEXT("NONE");
220   Объявляет — const FString CurveCompressionName = DataToCompress.CurveCompressionSettings ? DataToCompress.CurveCompressionSettings->GetFullName() : TEXT("NONE");
222   Объявляет — const UAnimSequence* AnimSequence = WeakAnimSequence.Get();
223   Если (!Owner.IsCanceled() && AnimSequence)
225     Вызывает UE_COMPRESSED_DATA_WRITE_SCOPE(AnimSequence)
229     Объявляет — const bool bBoneCompressionOk = FAnimationUtils::CompressAnimBones(DataToCompress, CompressionResult);
230     Если (Owner.IsCanceled())
232       Возвращает false
235     Объявляет — const bool bCurveCompressionOk = FAnimationUtils::CompressAnimCurves(DataToCompress, OutData);
236     Если (bBoneCompressionOk && bCurveCompressionOk && !Owner.IsCanceled())
238       Вызывает DataToCompress.Update(OutData)
239       Записывает в OutData.CompressedByteStream значение MoveTemp(CompressionResult.CompressedByteStream)
240       Записывает в OutData.CompressedDataStructure значение MoveTemp(CompressionResult.AnimData)
241       Записывает в OutData.BoneCompressionCodec значение CompressionResult.Codec
242       Записывает в OutData.CompressedRawData значение DataToCompress.RawAnimationData
243       Записывает в OutData.OwnerName значение DataToCompress.AnimFName
245       Возвращает true
247     Иначе
247       Если (!bBoneCompressionOk || !bCurveCompressionOk)
249         Вызывает UE_LOGF(LogAnimationCompression, Error, "Failed to generate compressed animation data for %ls with bone compression scheme %ls [%i] and curve compression scheme %ls [%i] for target platform %ls", *CompressibleAnimPtr->FullName, *BoneCompressionName, bBoneCompressionOk ? 1 : 0, *CurveCompressionName, bCurveCompressionOk ? 1 : 0, *TargetPlatform->DisplayName().ToString())
252   Иначе
252     Если (!AnimSequence)
254       Вызывает UE_LOGF(LogAnimationCompression, Warning, "Failed to apply compressed animation data for %ls as it has previously been garbage collected", *CompressibleAnimPtr->FullName)
257 Иначе
259   Вызывает UE_LOGF(LogAnimationCompression, Log, "Failed to fetch FCompressibleAnimData data for %ls", *CompressibleAnimPtr->FullName)
262 Возвращает false
```

<a id="sym-1315413"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::LaunchCompressionTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 265 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::LaunchCompressionTask(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

AST с фрагментами · строки 265–308

```
267 Вызывает Owner.LaunchTask(TEXT("AnimationSequenceCompression"), [this, Name, Key] { COOK_STAT(auto Timer = AnimSequenceCookStats::UsageStats.TimeSyncWork()); // Release execution resource as soon as the task is done ON_SCOPE_EXIT{ ExecutionResource = nullptr; }; if (!BuildData()) { return; } if (const UAnimSequence* AnimSequence = WeakAnimSequence.Get()) { if (!CompressedData->IsBoneDataValid(AnimSequence, true) || !CompressedData->IsCurveDataValid(AnimSequence, true)) { CompressedData->Reset(); UE_LOGF(LogAnimationCompression, Warning, "Generated invalid compressed animation data for %ls", *CompressibleAnimPtr->FullName); } else { CompressedData->bHasValidCompressedData = true; UE_COMPRESSED_DATA_READ_SCOPE(AnimSequence); TArray64<uint8> RecordData; FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true); CompressedData->SerializeCompressedData(Ar, true, const_cast<UAnimSequence*>(AnimSequence), nullptr, CompressibleAnimPtr->BoneCompressionSettings, CompressibleAnimPtr->CurveCompressionSettings); UE_LOGF(LogAnimationCompression, Display, "Storing compressed animation data for %ls, at %ls/%ls", *Name, *FString(Key.Bucket.ToString()), *LexToString(Key.Hash)); UE::DerivedData::GetCache().PutValue({ {Name, Key, UE::DerivedData::FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner); COOK_STAT(Timer.AddMiss(int64(Ar.Tell()))); } if (Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults()) { const double CompressionEndTime = FPlatformTime::Seconds(); const double CompressionTime = CompressionEndTime - CompressionStartTime; Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary().GatherPostCompressionStats(*CompressedData, CompressibleAnimPtr->BoneData, AnimSequence->GetFName(), CompressionTime, true); } } })
```

<a id="sym-1315414"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::LaunchCompressionTask::__anond75dffd60302

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 268 · function

```
UE::Anim::FAnimationSequenceAsyncCacheTask::LaunchCompressionTask::__anond75dffd60302
```

Лямбда AST с фрагментами · строки 268–307

```
267 Захват лямбды — [this, Name, Key]
269 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AnimSequenceCookStats::UsageStats.TimeSyncWork())
269 Операция — ;
272 Операция — ON_SCOPE_EXIT{ ExecutionResource = nullptr; }
274 Если (!BuildData())
276   Завершает вызов без значения
279 Если (const UAnimSequence* AnimSequence = WeakAnimSequence.Get())
281   Если (!CompressedData->IsBoneDataValid(AnimSequence, true) || !CompressedData->IsCurveDataValid(AnimSequence, true))
283     Вызывает CompressedData->Reset()
284     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Generated invalid compressed animation data for %ls", *CompressibleAnimPtr->FullName)
286   Иначе
288     Записывает в CompressedData->bHasValidCompressedData значение true
290     Вызывает UE_COMPRESSED_DATA_READ_SCOPE(AnimSequence)
291     Объявляет — TArray64<uint8> RecordData;
292     Объявляет — FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true);
293     Вызывает CompressedData->SerializeCompressedData(Ar, true, const_cast<UAnimSequence*>(AnimSequence), nullptr, CompressibleAnimPtr->BoneCompressionSettings, CompressibleAnimPtr->CurveCompressionSettings)
294     Вызывает UE_LOGF(LogAnimationCompression, Display, "Storing compressed animation data for %ls, at %ls/%ls", *Name, *FString(Key.Bucket.ToString()), *LexToString(Key.Hash))
295     Вызывает UE::DerivedData::GetCache().PutValue({ {Name, Key, UE::DerivedData::FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner)
297     Вызывает COOK_STAT(Timer.AddMiss(int64(Ar.Tell())))
300   Если (Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults())
302     Объявляет — const double CompressionEndTime = FPlatformTime::Seconds();
303     Объявляет — const double CompressionTime = CompressionEndTime - CompressionStartTime;
304     Вызывает Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary().GatherPostCompressionStats(*CompressedData, CompressibleAnimPtr->BoneData, AnimSequence->GetFName(), CompressionTime, true)
```

<a id="sym-1315415"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::CalculateRequiredMemoryEstimate

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 310 · function

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::CalculateRequiredMemoryEstimate()
```

AST · строки 310–374

```
312 Записывает в RequiredMemory значение 0
313 Если (const UAnimSequence* AnimSequence = WeakAnimSequence.Get())
316   Объявляет — const int64 AdditiveAnimSize = !AnimSequence->IsValidAdditive() ? 0 : [AnimSequence]() { if (const UAnimSequence* RefPoseSeq = AnimSequence->RefPoseSeq) { return RefPoseSeq->GetApproxRawSize(); } return AnimSequence->GetApproxRawSize(); }();
327   Записывает в RequiredMemory значение AnimSequence->GetApproxRawSize() + AdditiveAnimSize
328   Если (Compression::FAnimationCompressionMemorySummaryScope::ShouldStoreCompressionResults())
330     Вызывает Compression::FAnimationCompressionMemorySummaryScope::CompressionResultSummary().GatherPreCompressionStats(AnimSequence->GetApproxRawSize(), AnimSequence->GetApproxCompressedSize_Lockless())
333   Если (const UAnimBoneCompressionSettings* BoneCompressionSettings = AnimSequence->BoneCompressionSettings.Get())
336     Перебор — for (TObjectPtr<UAnimBoneCompressionCodec> Codec : BoneCompressionSettings->Codecs)
338       Если (Codec)
340         Объявляет — const int64 PeakMemoryEstimate = Codec->EstimateCompressionMemoryUsage(*AnimSequence);
341         Если (PeakMemoryEstimate < 0)
344           Вызывает UE_LOGF(LogAnimationCompression, Warning, "Got invalid memory usage estimate from codec %ls for %ls. This can negatively affect the time compression takes.", *Codec->GetFullName(), *AnimSequence->GetFullName())
345           Записывает в RequiredMemory значение -1
346           Выходит из ближайшего цикла или switch — break;
349         Обновляет RequiredMemory операцией += с PeakMemoryEstimate
356   Если (const UAnimCurveCompressionSettings* CurveCompressionSettings = AnimSequence->CurveCompressionSettings.Get())
358     Если (CurveCompressionSettings->Codec)
360       Объявляет — const int64 PeakMemoryEstimate = CurveCompressionSettings->Codec->EstimateCompressionMemoryUsage(*AnimSequence);
361       Если (PeakMemoryEstimate < 0)
364         Вызывает UE_LOGF(LogAnimationCompression, Warning, "Got invalid memory usage estimate from codec %ls for %ls. This can negatively affect the time compression takes.", *CurveCompressionSettings->Codec->GetFullName(), *AnimSequence->GetFullName())
365         Записывает в RequiredMemory значение -1
367       Иначе
369         Обновляет RequiredMemory операцией += с PeakMemoryEstimate
```

<a id="sym-1315416"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::CalculateRequiredMemoryEstimate::__anond75dffd60402

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 317 · function

```
UE::Anim::FAnimationSequenceAsyncCacheTask::CalculateRequiredMemoryEstimate::__anond75dffd60402()
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — [AnimSequence]
318 Если (const UAnimSequence* RefPoseSeq = AnimSequence->RefPoseSeq)
320   Возвращает RefPoseSeq->GetApproxRawSize()
323 Возвращает AnimSequence->GetApproxRawSize()
```

<a id="sym-1315417"></a>

## UE::Anim::FAnimationSequenceAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 382 · function

```
void UE::Anim::FAnimationSequenceAsyncBuildWorker::DoWork() const
```

AST · строки 382–396

```
384 Объявляет — using namespace UE::DerivedData;
385 Если (const UAnimSequence* AnimSequence = Owner->WeakAnimSequence.Get())
389   Записывает в Owner->ExecutionResource значение FExecutionResourceContext::Get()
391   Объявляет — const ECachePolicy Policy = GSkipDDC ? ECachePolicy::None : ECachePolicy::Default;
392   Объявляет — static const FCacheBucket Bucket("AnimationSequence");
393   Вызывает GetCache().GetValue({ {{AnimSequence->GetPathName()}, {Bucket, IoHash}, Policy} }, Owner->Owner, [Task = Owner](FCacheGetValueResponse&& Response) { Task->EndCache(MoveTemp(Response)); })
```

<a id="sym-1315418"></a>

## UE::Anim::FAnimationSequenceAsyncBuildWorker::DoWork::__anond75dffd60502

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.cpp, строка 394 · function

```
UE::Anim::FAnimationSequenceAsyncBuildWorker::DoWork::__anond75dffd60502(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [Task = Owner]
394 Вызывает Task->EndCache(MoveTemp(Response))
```

<a id="sym-1315419"></a>

## UE::Anim::FAnimationSequenceAsyncBuildWorker::FAnimationSequenceAsyncBuildWorker

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 43 · function

```
UE::Anim::FAnimationSequenceAsyncBuildWorker::FAnimationSequenceAsyncBuildWorker(FAnimationSequenceAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 43–49

```
46 Инициализирует — : Owner(InOwner) , IoHash(InIoHash)
48 Пустое тело функции.
```

<a id="sym-1315420"></a>

## UE::Anim::FAnimationSequenceAsyncBuildWorker::GetStatId

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 51 · function

```
TStatId UE::Anim::FAnimationSequenceAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimationSequenceAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimationSequenceAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1315421"></a>

## UE::Anim::FAnimationSequenceAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 56 · prototype

```
void UE::Anim::FAnimationSequenceAsyncBuildWorker::DoWork() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315417)

<a id="sym-1315422"></a>

## UE::Anim::FAnimationSequenceAsyncBuildTask::FAnimationSequenceAsyncBuildTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 61 · function

```
UE::Anim::FAnimationSequenceAsyncBuildTask::FAnimationSequenceAsyncBuildTask(FAnimationSequenceAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 61–66

```
64 Инициализирует — : FAsyncTask<FAnimationSequenceAsyncBuildWorker>(InOwner, InIoHash)
65 Пустое тело функции.
```

<a id="sym-1315423"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::FAnimationSequenceAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 72 · prototype

```
UE::Anim::FAnimationSequenceAsyncCacheTask::FAnimationSequenceAsyncCacheTask(const FIoHash & InKeyHash,FCompressibleAnimPtr InCompressibleAnimPtr,FCompressedAnimSequence * InCompressedData,UAnimSequence & InAnimSequence,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315402)

<a id="sym-1315424"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::~FAnimationSequenceAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 78 · prototype

```
UE::Anim::FAnimationSequenceAsyncCacheTask::~FAnimationSequenceAsyncCacheTask()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315403)

<a id="sym-1315425"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Cancel

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 80 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::Cancel()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315404)

<a id="sym-1315426"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Wait

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 81 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::Wait(bool bPerformWork=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315405)

<a id="sym-1315427"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::WaitWithTimeout

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 82 · prototype

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::WaitWithTimeout(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315406)

<a id="sym-1315428"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Poll

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 83 · prototype

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::Poll() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315407)

<a id="sym-1315429"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::Reschedule

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 84 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315408)

<a id="sym-1315430"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::WasCancelled

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 85 · function

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::WasCancelled() const
```

AST · строки 85–85

```
85 Возвращает CompressibleAnimPtr->IsCancelled() || Owner.IsCanceled()
```

<a id="sym-1315431"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::GetTargetCompressedData

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 86 · function

```
FCompressedAnimSequence * UE::Anim::FAnimationSequenceAsyncCacheTask::GetTargetCompressedData() const
```

AST · строки 86–86

```
86 Возвращает CompressedData
```

<a id="sym-1315432"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::GetTargetPlatform

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 87 · function

```
const ITargetPlatform * UE::Anim::FAnimationSequenceAsyncCacheTask::GetTargetPlatform() const
```

AST · строки 87–87

```
87 Возвращает TargetPlatform
```

<a id="sym-1315433"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::BeginCache

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 89 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::BeginCache(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315409)

<a id="sym-1315434"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::EndCache

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 90 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::EndCache(DerivedData::FCacheGetValueResponse && Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1315435"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::BuildData

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 91 · prototype

```
bool UE::Anim::FAnimationSequenceAsyncCacheTask::BuildData() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315412)

<a id="sym-1315436"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::LaunchCompressionTask

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 92 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::LaunchCompressionTask(const FSharedString & Name,const DerivedData::FCacheKey & Key)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-1316.md#sym-1315410)

<a id="sym-1315437"></a>

## UE::Anim::FAnimationSequenceAsyncCacheTask::CalculateRequiredMemoryEstimate

Source/Runtime/Engine/Private/Animation/AnimationCompressionDerivedData.h, строка 93 · prototype

```
void UE::Anim::FAnimationSequenceAsyncCacheTask::CalculateRequiredMemoryEstimate()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315415)

<a id="sym-1315438"></a>

## UE::Anim::Decompression::DecompressPose

Source/Runtime/Engine/Private/Animation/AnimationDecompression.cpp, строка 31 · function

```
void UE::Anim::Decompression::DecompressPose(FCompactPose & OutPose,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,FName RetargetSource,const FRootMotionReset & RootMotionReset)
```

AST · строки 31–40

```
38 Объявляет — const TArray<FTransform>& RetargetTransforms = DecompressionContext.GetSourceSkeleton()->GetRefLocalPoses(RetargetSource);
39 Вызывает DecompressPose(OutPose, CompressedData, ExtractionContext, DecompressionContext, RetargetTransforms, RootMotionReset)
```

<a id="sym-1315439"></a>

## UE::Anim::Decompression::DecompressPose

Source/Runtime/Engine/Private/Animation/AnimationDecompression.cpp, строка 42 · function

```
void UE::Anim::Decompression::DecompressPose(FCompactPose & OutPose,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,const TArray<FTransform> & RetargetTransforms,const FRootMotionReset & RootMotionReset)
```

AST · строки 42–394

```
49 Объявляет — const int32 NumCompactBones = OutPose.GetNumBones();
50 Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
51 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackToSkeletonMapTable.Num();
53 Объявляет — const USkeleton* SourceSkeleton = DecompressionContext.GetSourceSkeleton();
54 Объявляет — const USkeleton* TargetSkeleton = RequiredBones.GetSkeletonAsset();
55 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
56 Объявляет — const bool bIsSkeletonRemappingValid = SkeletonRemapping.IsValid();
58 Объявляет — FGetBonePoseScratchArea& ScratchArea = FGetBonePoseScratchArea::Get();
59 Объявляет — BoneTrackArray& RotationScalePairs = ScratchArea.RotationScalePairs;
60 Объявляет — BoneTrackArray& TranslationPairs = ScratchArea.TranslationPairs;
61 Объявляет — BoneTrackArray& AnimScaleRetargetingPairs = ScratchArea.AnimScaleRetargetingPairs;
62 Объявляет — BoneTrackArray& AnimRelativeRetargetingPairs = ScratchArea.AnimRelativeRetargetingPairs;
63 Объявляет — BoneTrackArray& OrientAndScaleRetargetingPairs = ScratchArea.OrientAndScaleRetargetingPairs;
66 Вызывает RotationScalePairs.Reset()
67 Вызывает TranslationPairs.Reset()
68 Вызывает AnimScaleRetargetingPairs.Reset()
69 Вызывает AnimRelativeRetargetingPairs.Reset()
70 Вызывает OrientAndScaleRetargetingPairs.Reset()
72 Объявляет — const bool bUseSourceRetargetModes = TargetSkeleton->GetUseRetargetModesFromCompatibleSkeleton();
73 Объявляет — const bool bDisableRetargeting = RequiredBones.GetDisableRetargeting();
75 Объявляет — const bool bIsMeshSpaceAdditive = DecompressionContext.GetAdditiveType() == AAT_RotationOffsetMeshSpace;
76 Объявляет — TBitArray<>& AnimatedCompactRotations = ScratchArea.AnimatedCompactRotations;
77 Если (bIsMeshSpaceAdditive)
79   Вызывает AnimatedCompactRotations.Init(false, NumCompactBones)
83 Вызывает checkSlow((RequiredBones.GetMeshPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(0)) == FMeshPoseBoneIndex(0)))
85 Объявляет — const bool bFirstTrackIsRootBone = (CompressedData.GetSkeletonIndexFromTrackIndex(0) == 0);
88 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuildAnimTrackPairs)
91 Цикл — for (int32 TrackIndex = (bFirstTrackIsRootBone ? 1 : 0); TrackIndex < NumTracks; TrackIndex++)
93   Объявляет — const int32 SourceSkeletonBoneIndex = CompressedData.GetSkeletonIndexFromTrackIndex(TrackIndex);
94   Объявляет — const int32 TargetSkeletonBoneIndex = bIsSkeletonRemappingValid ? SkeletonRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex) : SourceSkeletonBoneIndex;
96   Если (TargetSkeletonBoneIndex != INDEX_NONE)
98     Объявляет — const FSkeletonPoseBoneIndex SkeletonPoseBoneIndex(TargetSkeletonBoneIndex);
99     Объявляет — const FCompactPoseBoneIndex BoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonPoseBoneIndex);
101     Объявляет — const int32 CompactPoseBoneIndex = BoneIndex.GetInt();
102     Если (CompactPoseBoneIndex != INDEX_NONE)
104       Вызывает RotationScalePairs.Add(BoneTrackPair(CompactPoseBoneIndex, TrackIndex))
106       Если (bIsMeshSpaceAdditive)
108         Записывает в AnimatedCompactRotations[CompactPoseBoneIndex] значение true
112       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
121       Выбор ветви — switch (RetargetMode)
123         Ветка EBoneTranslationRetargetingMode::Animation
124           Вызывает TranslationPairs.Add(BoneTrackPair(CompactPoseBoneIndex, TrackIndex))
125           Выходит из ближайшего цикла или switch — break;
126         Ветка EBoneTranslationRetargetingMode::AnimationScaled
127           Вызывает TranslationPairs.Add(BoneTrackPair(CompactPoseBoneIndex, TrackIndex))
128           Вызывает AnimScaleRetargetingPairs.Add(BoneTrackPair(CompactPoseBoneIndex, SourceSkeletonBoneIndex))
129           Выходит из ближайшего цикла или switch — break;
130         Ветка EBoneTranslationRetargetingMode::AnimationRelative
131           Вызывает TranslationPairs.Add(BoneTrackPair(CompactPoseBoneIndex, TrackIndex))
135           Если (!DecompressionContext.IsAdditiveAnimation())
137             Вызывает AnimRelativeRetargetingPairs.Add(BoneTrackPair(CompactPoseBoneIndex, SourceSkeletonBoneIndex))
139           Выходит из ближайшего цикла или switch — break;
140         Ветка EBoneTranslationRetargetingMode::OrientAndScale
141           Вызывает TranslationPairs.Add(BoneTrackPair(CompactPoseBoneIndex, TrackIndex))
144           Если (!DecompressionContext.IsAdditiveAnimation())
146             Вызывает OrientAndScaleRetargetingPairs.Add(BoneTrackPair(CompactPoseBoneIndex, SourceSkeletonBoneIndex))
148           Выходит из ближайшего цикла или switch — break;
156 Вызывает SCOPE_CYCLE_COUNTER(STAT_ExtractPoseFromAnimData)
157 Вызывает CSV_SCOPED_TIMING_STAT(Animation, ExtractPoseFromAnimData)
158 Вызывает CSV_CUSTOM_STAT(Animation, NumberOfExtractedAnimations, 1, ECsvCustomStatOp::Accumulate)
160 Вызывает DecompressionContext.Seek(ExtractionContext.CurrentTime)
163 Если (bFirstTrackIsRootBone)
165   Объявляет — const int32 TrackIndex = 0;
166   Объявляет — FCompactPoseBoneIndex RootBone(0);
167   Объявляет — FTransform& RootAtom = OutPose[RootBone];
169   Вызывает CompressedData.BoneCompressionCodec->DecompressBone(DecompressionContext, TrackIndex, RootAtom)
172   Если (SkeletonRemapping.RequiresReferencePoseRetarget())
175     Если (!DecompressionContext.IsAdditiveAnimation())
177       Объявляет — constexpr int32 SkeletonBoneIndex = 0;
180       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SkeletonBoneIndex, SkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
188       Вызывает RootAtom.SetRotation(SkeletonRemapping.RetargetBoneRotationToTargetSkeleton(SkeletonBoneIndex, RootAtom.GetRotation()))
189       Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
191         Вызывает RootAtom.SetTranslation(SkeletonRemapping.RetargetBoneTranslationToTargetSkeleton(SkeletonBoneIndex, RootAtom.GetTranslation()))
197   Вызывает FAnimationRuntime::RetargetBoneTransform(DecompressionContext.GetSourceSkeleton(), DecompressionContext.AnimName, RetargetTransforms, RootAtom, 0, RootBone, RequiredBones, DecompressionContext.IsAdditiveAnimation())
200 Если (RotationScalePairs.Num() > 0)
203   Объявляет — TArrayView<FTransform> OutPoseBones = OutPose.GetMutableBones();
204   Вызывает CompressedData.BoneCompressionCodec->DecompressPose(DecompressionContext, RotationScalePairs, TranslationPairs, RotationScalePairs, OutPoseBones)
209 Если (SkeletonRemapping.RequiresReferencePoseRetarget())
211   Если (DecompressionContext.IsAdditiveAnimation())
213     Цикл — for (FCompactPoseBoneIndex BoneIndex(bFirstTrackIsRootBone ? 1 : 0); BoneIndex < NumCompactBones; ++BoneIndex)
215       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = RequiredBones.GetSkeletonPoseIndexFromCompactPoseIndex(BoneIndex);
216       Если (!TargetSkeletonBoneIndex.IsValid())
218         Переходит к следующей итерации — continue;
222       Если (DecompressionContext.GetAdditiveType() == AAT_LocalSpaceBase)
224         Вызывает OutPose[BoneIndex].SetRotation(SkeletonRemapping.RetargetAdditiveRotationToTargetSkeleton(TargetSkeletonBoneIndex.GetInt(), OutPose[BoneIndex].GetRotation()))
228       Объявляет — const int32 SourceSkeletonBoneIndex = SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt());
229       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex.GetInt(), SourceSkeleton, TargetSkeleton, bDisableRetargeting);
237       Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
239         Вызывает OutPose[BoneIndex].SetTranslation(SkeletonRemapping.RetargetAdditiveTranslationToTargetSkeleton(TargetSkeletonBoneIndex.GetInt(), OutPose[BoneIndex].GetTranslation()))
243   Иначе
245     Цикл — for (FCompactPoseBoneIndex BoneIndex(bFirstTrackIsRootBone ? 1 : 0); BoneIndex < NumCompactBones; ++BoneIndex)
247       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = RequiredBones.GetSkeletonPoseIndexFromCompactPoseIndex(BoneIndex);
248       Если (!TargetSkeletonBoneIndex.IsValid())
250         Переходит к следующей итерации — continue;
253       Вызывает OutPose[BoneIndex].SetRotation(SkeletonRemapping.RetargetBoneRotationToTargetSkeleton(TargetSkeletonBoneIndex.GetInt(), OutPose[BoneIndex].GetRotation()))
256       Объявляет — const int32 SourceSkeletonBoneIndex = SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt());
257       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex.GetInt(), SourceSkeleton, TargetSkeleton, bDisableRetargeting);
265       Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
267         Вызывает OutPose[BoneIndex].SetTranslation(SkeletonRemapping.RetargetBoneTranslationToTargetSkeleton(TargetSkeletonBoneIndex.GetInt(), OutPose[BoneIndex].GetTranslation()))
274 Если ((ExtractionContext.bExtractRootMotion && RootMotionReset.bEnableRootMotion) || RootMotionReset.bForceRootLock)
276   Вызывает RootMotionReset.ResetRootBoneForRootMotion(OutPose[FCompactPoseBoneIndex(0)], RequiredBones)
280 Объявляет — int32 const NumBonesToScaleRetarget = AnimScaleRetargetingPairs.Num();
281 Если (NumBonesToScaleRetarget > 0)
283   Объявляет — TArray<FTransform> const& AuthoredOnRefSkeleton = RetargetTransforms;
285   Перебор — for (const BoneTrackPair& BonePair : AnimScaleRetargetingPairs)
287     Объявляет — const FCompactPoseBoneIndex BoneIndex(BonePair.AtomIndex);
288     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
289     Если (!AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
291       Переходит к следующей итерации — continue;
295     Объявляет — float const SourceTranslationLength = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation().Size();
296     Если (SourceTranslationLength > UE_KINDA_SMALL_NUMBER)
298       Объявляет — float const TargetTranslationLength = RequiredBones.GetRefPoseTransform(BoneIndex).GetTranslation().Size();
299       Вызывает OutPose[BoneIndex].ScaleTranslation(TargetTranslationLength / SourceTranslationLength)
305 Объявляет — int32 const NumBonesToRelativeRetarget = AnimRelativeRetargetingPairs.Num();
306 Если (NumBonesToRelativeRetarget > 0)
308   Объявляет — TArray<FTransform> const& AuthoredOnRefSkeleton = RetargetTransforms;
310   Перебор — for (const BoneTrackPair& BonePair : AnimRelativeRetargetingPairs)
312     Объявляет — const FCompactPoseBoneIndex BoneIndex(BonePair.AtomIndex);
313     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
314     Если (!AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
316       Переходит к следующей итерации — continue;
319     Объявляет — const FTransform& RefPoseTransform = RequiredBones.GetRefPoseTransform(BoneIndex);
322     Объявляет — const FTransform& RefBaseTransform = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex];
323     Объявляет — const FTransform* BaseTransform = &RefBaseTransform;
324     Объявляет — FTransform RetargetBaseTransform;
325     Если (SkeletonRemapping.RequiresReferencePoseRetarget())
327       Объявляет — const int32 TargetSkeletonBoneIndex = SkeletonRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex);
328       Записывает в RetargetBaseTransform значение SkeletonRemapping.RetargetBoneTransformToTargetSkeleton(TargetSkeletonBoneIndex, RefBaseTransform)
329       Записывает в BaseTransform значение &RetargetBaseTransform
333     Вызывает OutPose[BoneIndex].SetRotation(OutPose[BoneIndex].GetRotation() * BaseTransform->GetRotation().Inverse() * RefPoseTransform.GetRotation())
334     Вызывает OutPose[BoneIndex].SetTranslation(OutPose[BoneIndex].GetTranslation() + (RefPoseTransform.GetTranslation() - BaseTransform->GetTranslation()))
335     Вызывает OutPose[BoneIndex].SetScale3D(OutPose[BoneIndex].GetScale3D() * (RefPoseTransform.GetScale3D() * BaseTransform->GetSafeScaleReciprocal(BaseTransform->GetScale3D())))
336     Вызывает OutPose[BoneIndex].NormalizeRotation()
341 Объявляет — const int32 NumBonesToOrientAndScaleRetarget = OrientAndScaleRetargetingPairs.Num();
342 Если (NumBonesToOrientAndScaleRetarget > 0)
344   Объявляет — const FRetargetSourceCachedData& RetargetSourceCachedData = RequiredBones.GetRetargetSourceCachedData(DecompressionContext.AnimName, SkeletonRemapping, RetargetTransforms);
345   Объявляет — const TArray<FOrientAndScaleRetargetingCachedData>& OrientAndScaleDataArray = RetargetSourceCachedData.OrientAndScaleData;
346   Объявляет — const TArray<int32>& CompactPoseIndexToOrientAndScaleIndex = RetargetSourceCachedData.CompactPoseIndexToOrientAndScaleIndex;
349   Если (OrientAndScaleDataArray.Num() > 0 && CompactPoseIndexToOrientAndScaleIndex.Num() == NumCompactBones)
351     Цикл — for (int32 Index = 0; Index < NumBonesToOrientAndScaleRetarget; Index++)
353       Объявляет — const BoneTrackPair& BonePair = OrientAndScaleRetargetingPairs[Index];
354       Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex(BonePair.AtomIndex);
355       Объявляет — const int32 OrientAndScaleIndex = CompactPoseIndexToOrientAndScaleIndex[CompactPoseBoneIndex.GetInt()];
356       Если (OrientAndScaleIndex != INDEX_NONE)
358         Объявляет — const FOrientAndScaleRetargetingCachedData& OrientAndScaleData = OrientAndScaleDataArray[OrientAndScaleIndex];
359         Объявляет — FTransform& BoneTransform = OutPose[CompactPoseBoneIndex];
360         Объявляет — const FVector AnimatedTranslation = BoneTransform.GetTranslation();
363         Объявляет — const FVector NewTranslation = (AnimatedTranslation - OrientAndScaleData.SourceTranslation).IsNearlyZero(BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION) ? OrientAndScaleData.TargetTranslation : OrientAndScaleData.TranslationDeltaOrient.RotateVector(AnimatedTranslation) * OrientAndScaleData.TranslationScale;
367         Вызывает BoneTransform.SetTranslation(NewTranslation)
373 Если (bIsMeshSpaceAdditive)
384   Цикл — for (FCompactPoseBoneIndex CompactBoneIndex(1); CompactBoneIndex < NumCompactBones; ++CompactBoneIndex)
386     Если (!AnimatedCompactRotations[CompactBoneIndex.GetInt()])
389       Объявляет — const FCompactPoseBoneIndex CompactParentIndex = RequiredBones.GetParentBoneIndex(CompactBoneIndex);
390       Вызывает OutPose[CompactBoneIndex].SetRotation(OutPose[CompactParentIndex].GetRotation())
```

<a id="sym-1315440"></a>

## UE::Anim::IMPLEMENT_NOTIFY_CONTEXT_INTERFACE

Source/Runtime/Engine/Private/Animation/AnimationInstanceScope.cpp, строка 8 · function

```
UE::Anim::IMPLEMENT_NOTIFY_CONTEXT_INTERFACE(FAnimNotifyAssetPlayerInstanceContext)
```

Границы Ctags · строки 8–13

```
12 Пустое тело функции.
```

<a id="sym-1315441"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 8 · function

```
FAnimationPoseData::FAnimationPoseData(FPoseContext & InPoseContext)
```

AST · строки 8–11

```
9 Инициализирует — : Pose(InPoseContext.Pose), Curve(InPoseContext.Curve), Attributes(InPoseContext.CustomAttributes)
10 Пустое тело функции.
```

<a id="sym-1315442"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 13 · function

```
FAnimationPoseData::FAnimationPoseData(FSlotEvaluationPose & InSlotPoseContext)
```

AST · строки 13–16

```
14 Инициализирует — : Pose(InSlotPoseContext.Pose), Curve(InSlotPoseContext.Curve), Attributes(InSlotPoseContext.Attributes)
15 Пустое тело функции.
```

<a id="sym-1315443"></a>

## FAnimationPoseData::FAnimationPoseData

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 18 · function

```
FAnimationPoseData::FAnimationPoseData(FCompactPose & InPose,FBlendedCurve & InCurve,UE::Anim::FStackAttributeContainer & InAttributes)
```

AST · строки 18–20

```
18 Инициализирует — : Pose(InPose), Curve(InCurve), Attributes(InAttributes)
19 Пустое тело функции.
```

<a id="sym-1315444"></a>

## FAnimationPoseData::GetPose

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 22 · function

```
FCompactPose & FAnimationPoseData::GetPose()
```

Границы Ctags · строки 22–25

```
24 Возвращает Pose
```

<a id="sym-1315445"></a>

## FAnimationPoseData::GetPose

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 27 · function

```
const FCompactPose & FAnimationPoseData::GetPose() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Pose
```

<a id="sym-1315446"></a>

## FAnimationPoseData::GetCurve

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 32 · function

```
FBlendedCurve & FAnimationPoseData::GetCurve()
```

Границы Ctags · строки 32–35

```
34 Возвращает Curve
```

<a id="sym-1315447"></a>

## FAnimationPoseData::GetCurve

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 37 · function

```
const FBlendedCurve & FAnimationPoseData::GetCurve() const
```

Границы Ctags · строки 37–40

```
39 Возвращает Curve
```

<a id="sym-1315448"></a>

## FAnimationPoseData::GetAttributes

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 42 · function

```
UE::Anim::FStackAttributeContainer & FAnimationPoseData::GetAttributes()
```

Границы Ctags · строки 42–45

```
44 Возвращает Attributes
```

<a id="sym-1315449"></a>

## FAnimationPoseData::GetAttributes

Source/Runtime/Engine/Private/Animation/AnimationPoseData.cpp, строка 47 · function

```
const UE::Anim::FStackAttributeContainer & FAnimationPoseData::GetAttributes() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Attributes
```

<a id="sym-1315450"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1315451"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogRootMotion)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1315452"></a>

## FAnimationRuntime::NormalizeRotations

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 112 · function

```
void FAnimationRuntime::NormalizeRotations(const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms)
```

AST · строки 112–121

```
114 Вызывает check( Atoms.Num() == RequiredBones.GetNumBones() )
115 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
116 Цикл — for (int32 j = 0; j < RequiredBoneIndices.Num(); ++j)
118   Объявляет — const int32 BoneIndex = RequiredBoneIndices[j];
119   Вызывает Atoms[BoneIndex].NormalizeRotation()
```

<a id="sym-1315453"></a>

## FAnimationRuntime::NormalizeRotations

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 123 · function

```
void FAnimationRuntime::NormalizeRotations(FTransformArrayA2 & Atoms)
```

AST · строки 123–129

```
125 Цикл — for (int32 BoneIndex = 0; BoneIndex < Atoms.Num(); BoneIndex++)
127   Вызывает Atoms[BoneIndex].NormalizeRotation()
```

<a id="sym-1315454"></a>

## FAnimationRuntime::InitializeTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 131 · function

```
void FAnimationRuntime::InitializeTransform(const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms)
```

AST · строки 131–140

```
133 Вызывает check( Atoms.Num() == RequiredBones.GetNumBones() )
134 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
135 Цикл — for (int32 j = 0; j < RequiredBoneIndices.Num(); ++j)
137   Объявляет — const int32 BoneIndex = RequiredBoneIndices[j];
138   Вызывает Atoms[BoneIndex].SetIdentity()
```

<a id="sym-1315455"></a>

## BlendPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 143 · function

```
void BlendPose(const FTransformArrayA2 & SourcePoses,FTransformArrayA2 & ResultAtoms,const TArray<FBoneIndexType> & RequiredBoneIndices,const float BlendWeight)
```

AST · строки 143–150

```
145 Цикл — for (int32 i = 0; i < RequiredBoneIndices.Num(); ++i)
147   Объявляет — const int32 BoneIndex = RequiredBoneIndices[i];
148   Вызывает BlendTransform<TRANSFORM_BLEND_MODE>(SourcePoses[BoneIndex], ResultAtoms[BoneIndex], BlendWeight)
```

<a id="sym-1315456"></a>

## BlendPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 153 · function

```
void BlendPose(const FCompactPose & SourcePose,FCompactPose & ResultPose,const float BlendWeight)
```

AST · строки 153–159

```
155 Перебор — for (FCompactPoseBoneIndex BoneIndex : SourcePose.ForEachBoneIndex())
157   Вызывает BlendTransform<TRANSFORM_BLEND_MODE>(SourcePose[BoneIndex], ResultPose[BoneIndex], BlendWeight)
```

<a id="sym-1315457"></a>

## BlendPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 162 · function

```
void BlendPose(const FCompactPose & SourcePose,FCompactPose & ResultPose,const float BlendWeight)
```

AST с фрагментами · строки 162–187

```
164 Ветка препроцессора — #if INTEL_ISPC
165   Если (bAnim_BlendPoseOverwrite_ISPC_Enabled)
167     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( ResultPose.GetMutableBones().GetData(), ResultPose.GetNumBones() * sizeof(FTransform))
172     Вызывает ispc::BlendTransformOverwrite( reinterpret_cast<const ispc::FTransform*>(SourcePose.GetBones().GetData()), reinterpret_cast<ispc::FTransform*>(ResultPose.GetMutableBones().GetData()), BlendWeight, SourcePose.GetNumBones())
177   Операция — ;
```

<a id="sym-1315458"></a>

## BlendPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 190 · function

```
void BlendPose(const FCompactPose & SourcePose,FCompactPose & ResultPose,const float BlendWeight)
```

AST с фрагментами · строки 190–215

```
192 Ветка препроцессора — #if INTEL_ISPC
193   Если (bAnim_BlendPoseAccumulate_ISPC_Enabled)
195     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( ResultPose.GetMutableBones().GetData(), ResultPose.GetNumBones() * sizeof(FTransform))
200     Вызывает ispc::BlendTransformAccumulate( reinterpret_cast<const ispc::FTransform*>(SourcePose.GetBones().GetData()), reinterpret_cast<ispc::FTransform*>(ResultPose.GetMutableBones().GetData()), BlendWeight, SourcePose.GetNumBones())
205   Операция — ;
```

<a id="sym-1315459"></a>

## BlendCurves

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 217 · function

```
void BlendCurves(const TArrayView<const FBlendedCurve> SourceCurves,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,FBlendedCurve & OutCurve)
```

AST · строки 217–228

```
219 Если (SourceCurves.Num() > 0)
221   Вызывает OutCurve.Override(SourceCurves[0], SourceWeights[SourceWeightsIndices[0]])
223   Цикл — for (int32 CurveIndex = 1; CurveIndex<SourceCurves.Num(); ++CurveIndex)
225     Вызывает OutCurve.Accumulate(SourceCurves[CurveIndex], SourceWeights[SourceWeightsIndices[CurveIndex]])
```

<a id="sym-1315460"></a>

## BlendCurves

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 230 · function

```
void BlendCurves(const TArrayView<const FBlendedCurve * const> SourceCurves,const TArrayView<const float> SourceWeights,FBlendedCurve & OutCurve)
```

AST · строки 230–241

```
232 Если (SourceCurves.Num() > 0)
234   Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
236   Цикл — for(int32 CurveIndex=1; CurveIndex<SourceCurves.Num(); ++CurveIndex)
238     Вызывает OutCurve.Accumulate(*SourceCurves[CurveIndex], SourceWeights[CurveIndex])
```

<a id="sym-1315461"></a>

## BlendCurves

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 243 · function

```
void BlendCurves(const TArrayView<const FBlendedCurve> SourceCurves,const TArrayView<const float> SourceWeights,FBlendedCurve & OutCurve)
```

AST · строки 243–274

```
245 Если (SourceCurves.Num() > 0)
267   Вызывает OutCurve.Override(SourceCurves[0], SourceWeights[0])
268   Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
270     Вызывает OutCurve.Accumulate(SourceCurves[CurveIndex], SourceWeights[CurveIndex])
```

<a id="sym-1315462"></a>

## BlendCurves

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 276 · function

```
void BlendCurves(const TArrayView<const FBlendedCurve * const> SourceCurves,const TArrayView<const float> SourceWeights,FBlendedCurve & OutCurve,ECurveBlendOption::Type BlendOption)
```

AST · строки 276–349

```
278 Если (SourceCurves.Num() > 0)
280   Если (BlendOption == ECurveBlendOption::Type::BlendByWeight)
282     Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
284   Иначе
284     Если (BlendOption == ECurveBlendOption::Type::NormalizeByWeight)
286       Объявляет — float SumOfWeight = 0.f;
287       Перебор — for (const auto& Weight : SourceWeights)
289         Обновляет SumOfWeight операцией += с Weight
292       Если (FAnimWeight::IsRelevant(SumOfWeight))
294         Объявляет — TArray<float> NormalizeSourceWeights;
295         Вызывает NormalizeSourceWeights.AddUninitialized(SourceWeights.Num())
296         Цикл — for(int32 Idx=0; Idx<SourceWeights.Num(); ++Idx)
298           Записывает в NormalizeSourceWeights[Idx] значение SourceWeights[Idx] / SumOfWeight
301         Вызывает BlendCurves(SourceCurves, NormalizeSourceWeights, OutCurve)
303       Иначе
305         Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
308     Иначе
308       Если (BlendOption == ECurveBlendOption::Type::UseMaxValue)
310         Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
312         Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
314           Вызывает OutCurve.UseMaxValue(*SourceCurves[CurveIndex])
317       Иначе
317         Если (BlendOption == ECurveBlendOption::Type::UseMinValue)
319           Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
321           Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
323             Вызывает OutCurve.UseMinValue(*SourceCurves[CurveIndex])
326         Иначе
326           Если (BlendOption == ECurveBlendOption::Type::UseBasePose)
328             Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
330           Иначе
330             Если (BlendOption == ECurveBlendOption::Type::DoNotOverride)
332               Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
334               Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
336                 Вызывает OutCurve.CombinePreserved(*SourceCurves[CurveIndex])
339             Иначе
341               Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
343               Цикл — for(int32 CurveIndex=1; CurveIndex<SourceCurves.Num(); ++CurveIndex)
345                 Вызывает OutCurve.Combine(*SourceCurves[CurveIndex])
```

<a id="sym-1315463"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 351 · function

```
void FAnimationRuntime::BlendPosesTogether(const TArrayView<const FCompactPose> SourcePoses,const TArrayView<const FBlendedCurve> SourceCurves,const TArrayView<const float> SourceWeights,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 351–362

```
358 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
359 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
361 Вызывает BlendPosesTogether(SourcePoses, SourceCurves, {}, SourceWeights, AnimationPoseData)
```

<a id="sym-1315464"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 364 · function

```
void FAnimationRuntime::BlendPosesTogether(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,TArrayView<const float> SourceWeights,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 364–395

```
366 Вызывает check(SourcePoses.Num() > 0)
368 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
369 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
370 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
372 Вызывает BlendPose<ETransformBlendMode::Overwrite>(SourcePoses[0], OutPose, SourceWeights[0])
374 Цикл — for (int32 PoseIndex = 1; PoseIndex < SourcePoses.Num(); ++PoseIndex)
376   Вызывает BlendPose<ETransformBlendMode::Accumulate>(SourcePoses[PoseIndex], OutPose, SourceWeights[PoseIndex])
380 Если (SourcePoses.Num() > 1)
382   Вызывает OutPose.NormalizeRotations()
386 Если (SourceCurves.Num() > 0)
388   Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
391 Если (SourceAttributes.Num() > 0)
393   Вызывает UE::Anim::Attributes::BlendAttributes(SourceAttributes, SourceWeights, OutAttributes)
```

<a id="sym-1315465"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 397 · function

```
void FAnimationRuntime::BlendPosesTogether(const TArrayView<const FCompactPose> SourcePoses,const TArrayView<const FBlendedCurve> SourceCurves,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 397–409

```
405 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
406 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
408 Вызывает BlendPosesTogether(SourcePoses, SourceCurves, {}, SourceWeights, SourceWeightsIndices, AnimationPoseData)
```

<a id="sym-1315466"></a>

## FAnimationRuntime::BlendPosesTogether

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 412 · function

```
void FAnimationRuntime::BlendPosesTogether(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,TArrayView<const float> SourceWeights,TArrayView<const int32> SourceWeightsIndices,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 412–443

```
414 Вызывает check(SourcePoses.Num() > 0)
416 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
417 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
418 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
420 Вызывает BlendPose<ETransformBlendMode::Overwrite>(SourcePoses[0], OutPose, SourceWeights[SourceWeightsIndices[0]])
422 Цикл — for (int32 PoseIndex = 1; PoseIndex < SourcePoses.Num(); ++PoseIndex)
424   Вызывает BlendPose<ETransformBlendMode::Accumulate>(SourcePoses[PoseIndex], OutPose, SourceWeights[SourceWeightsIndices[PoseIndex]])
428 Если (SourcePoses.Num() > 1)
430   Вызывает OutPose.NormalizeRotations()
434 Если (SourceCurves.Num() > 0)
436   Вызывает BlendCurves(SourceCurves, SourceWeights, SourceWeightsIndices, OutCurve)
439 Если (SourceAttributes.Num() > 0)
441   Вызывает UE::Anim::Attributes::BlendAttributes(SourceAttributes, SourceWeights, SourceWeightsIndices, OutAttributes)
```

<a id="sym-1315467"></a>

## FAnimationRuntime::BlendPosesTogetherIndirect

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 445 · function

```
void FAnimationRuntime::BlendPosesTogetherIndirect(const TArrayView<const FCompactPose * const> SourcePoses,const TArrayView<const FBlendedCurve * const> SourceCurves,const TArrayView<const float> SourceWeights,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 445–456

```
452 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
453 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
455 Вызывает BlendPosesTogetherIndirect(SourcePoses, SourceCurves, {}, SourceWeights, AnimationPoseData)
```

<a id="sym-1315468"></a>

## FAnimationRuntime::BlendPosesTogetherIndirect

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 458 · function

```
void FAnimationRuntime::BlendPosesTogetherIndirect(TArrayView<const FCompactPose * const> SourcePoses,TArrayView<const FBlendedCurve * const> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer * const> SourceAttributes,TArrayView<const float> SourceWeights,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 458–488

```
460 Вызывает check(SourcePoses.Num() > 0)
462 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
463 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
464 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
466 Вызывает BlendPose<ETransformBlendMode::Overwrite>(*SourcePoses[0], OutPose, SourceWeights[0])
468 Цикл — for (int32 PoseIndex = 1; PoseIndex < SourcePoses.Num(); ++PoseIndex)
470   Вызывает BlendPose<ETransformBlendMode::Accumulate>(*SourcePoses[PoseIndex], OutPose, SourceWeights[PoseIndex])
474 Если (SourcePoses.Num() > 1)
476   Вызывает OutPose.NormalizeRotations()
479 Если (SourceCurves.Num() > 0)
481   Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
484 Если (SourceAttributes.Num() > 0)
486   Вызывает UE::Anim::Attributes::BlendAttributes(SourceAttributes, SourceWeights, OutAttributes)
```

<a id="sym-1315469"></a>

## FAnimationRuntime::BlendTwoPosesTogether

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 490 · function

```
void FAnimationRuntime::BlendTwoPosesTogether(const FCompactPose & SourcePose1,const FCompactPose & SourcePose2,const FBlendedCurve & SourceCurve1,const FBlendedCurve & SourceCurve2,const float WeightOfPose1,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 490–507

```
499 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
501 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
503 Объявляет — const FAnimationPoseData SourceOnePoseData(const_cast<FCompactPose&>(SourcePose1), const_cast<FBlendedCurve&>(SourceCurve1), TempAttributes);
504 Объявляет — const FAnimationPoseData SourceTwoPosedata(const_cast<FCompactPose&>(SourcePose2), const_cast<FBlendedCurve&>(SourceCurve2), TempAttributes);
506 Вызывает BlendTwoPosesTogether(SourceOnePoseData, SourceTwoPosedata, WeightOfPose1, AnimationPoseData)
```

<a id="sym-1315470"></a>

## FAnimationRuntime::BlendTwoPosesTogether

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 509 · function

```
void FAnimationRuntime::BlendTwoPosesTogether(const FAnimationPoseData & SourcePoseOneData,const FAnimationPoseData & SourcePoseTwoData,const float WeightOfPoseOne,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 509–525

```
511 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
512 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
513 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
515 Объявляет — const float WeightOfPoseTwo = 1.f - WeightOfPoseOne;
517 Вызывает BlendPose<ETransformBlendMode::Overwrite>(SourcePoseOneData.GetPose(), OutPose, WeightOfPoseOne)
518 Вызывает BlendPose<ETransformBlendMode::Accumulate>(SourcePoseTwoData.GetPose(), OutPose, WeightOfPoseTwo)
521 Вызывает OutPose.NormalizeRotations()
523 Вызывает OutCurve.Lerp(SourcePoseOneData.GetCurve(), SourcePoseTwoData.GetCurve(), WeightOfPoseTwo)
524 Вызывает UE::Anim::Attributes::BlendAttributes({ SourcePoseOneData.GetAttributes(), SourcePoseTwoData.GetAttributes() }, { WeightOfPoseOne, WeightOfPoseTwo }, { 0, 1 }, OutAttributes)
```

<a id="sym-1315471"></a>

## FAnimationRuntime::BlendTwoPosesTogetherInPlace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 527 · function

```
void FAnimationRuntime::BlendTwoPosesTogetherInPlace(FAnimationPoseData & InOutPoseOneData,const FAnimationPoseData & SourcePoseTwoData,const float WeightOfPoseOne)
```

AST · строки 527–551

```
529 Объявляет — FCompactPose& InOutPose = InOutPoseOneData.GetPose();
530 Объявляет — FBlendedCurve& InOutCurve = InOutPoseOneData.GetCurve();
531 Объявляет — UE::Anim::FStackAttributeContainer& InOutAttributes = InOutPoseOneData.GetAttributes();
533 Объявляет — const float WeightOfPoseTwo = 1.f - WeightOfPoseOne;
536 Вызывает BlendPose<ETransformBlendMode::Overwrite>(InOutPose, InOutPose, WeightOfPoseOne)
537 Вызывает BlendPose<ETransformBlendMode::Accumulate>(SourcePoseTwoData.GetPose(), InOutPose, WeightOfPoseTwo)
540 Вызывает InOutPose.NormalizeRotations()
543 Объявляет — FBlendedCurve TempCurve;
544 Вызывает TempCurve.Lerp(InOutCurve, SourcePoseTwoData.GetCurve(), WeightOfPoseTwo)
545 Записывает в InOutCurve значение MoveTemp(TempCurve)
548 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
549 Вызывает UE::Anim::Attributes::BlendAttributes({ InOutPoseOneData.GetAttributes(), SourcePoseTwoData.GetAttributes() }, { WeightOfPoseOne, WeightOfPoseTwo }, { 0, 1 }, TempAttributes)
550 Записывает в InOutAttributes значение MoveTemp(TempAttributes)
```

<a id="sym-1315472"></a>

## FAnimationRuntime::BlendTwoPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 553 · function

```
void FAnimationRuntime::BlendTwoPosesTogetherPerBone(const FCompactPose & SourcePose,const FCompactPose & TargetPose,const TArray<float> & TargetWeights,FCompactPose & OutPose)
```

AST · строки 553–580

```
559 Перебор — for (FCompactPoseBoneIndex BoneIndex : OutPose.ForEachBoneIndex())
561   Объявляет — const float BlendWeight = TargetWeights[BoneIndex.GetInt()];
562   Если (FAnimationRuntime::IsFullWeight(BlendWeight))
564     Записывает в OutPose[BoneIndex] значение TargetPose[BoneIndex]
567   Иначе
567     Если (FAnimationRuntime::HasWeight(BlendWeight))
569       Вызывает BlendTransform<ETransformBlendMode::Overwrite>(SourcePose[BoneIndex], OutPose[BoneIndex], 1.f - BlendWeight)
570       Вызывает BlendTransform<ETransformBlendMode::Accumulate>(TargetPose[BoneIndex], OutPose[BoneIndex], BlendWeight)
572     Иначе
574       Записывает в OutPose[BoneIndex] значение SourcePose[BoneIndex]
579 Вызывает OutPose.NormalizeRotations()
```

<a id="sym-1315473"></a>

## FAnimationRuntime::BlendTwoPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 582 · function

```
void FAnimationRuntime::BlendTwoPosesTogetherPerBone(const FCompactPose & SourcePose1,const FCompactPose & SourcePose2,const FBlendedCurve & SourceCurve1,const FBlendedCurve & SourceCurve2,const TArray<float> & WeightsOfSource2,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 582–598

```
591 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
593 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
594 Объявляет — const FAnimationPoseData SourceOnePoseData(const_cast<FCompactPose&>(SourcePose1), const_cast<FBlendedCurve&>(SourceCurve1), TempAttributes);
595 Объявляет — const FAnimationPoseData SourceTwoPosedata(const_cast<FCompactPose&>(SourcePose2), const_cast<FBlendedCurve&>(SourceCurve2), TempAttributes);
597 Вызывает BlendTwoPosesTogetherPerBone(SourceOnePoseData, SourceTwoPosedata, WeightsOfSource2, AnimationPoseData)
```

<a id="sym-1315474"></a>

## FAnimationRuntime::BlendTwoPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 600 · function

```
void FAnimationRuntime::BlendTwoPosesTogetherPerBone(const FAnimationPoseData & SourcePoseOneData,const FAnimationPoseData & SourcePoseTwoData,const TArray<float> & WeightsOfSource2,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 600–621

```
602 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
603 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
604 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
606 Объявляет — const FCompactPose& SourcePoseOne = SourcePoseOneData.GetPose();
607 Объявляет — const FCompactPose& SourcePoseTwo = SourcePoseTwoData.GetPose();
608 Вызывает BlendTwoPosesTogetherPerBone(SourcePoseOne, SourcePoseTwo, WeightsOfSource2, OutPose)
615 Объявляет — const FBlendedCurve& SourceCurveOne = SourcePoseOneData.GetCurve();
616 Объявляет — const FBlendedCurve& SourceCurveTwo = SourcePoseTwoData.GetCurve();
617 Вызывает OutCurve.Override(SourceCurveOne)
618 Вызывает OutCurve.Combine(SourceCurveTwo)
620 Вызывает UE::Anim::Attributes::BlendAttributesPerBone(SourcePoseOneData.GetAttributes(), SourcePoseTwoData.GetAttributes(), WeightsOfSource2, OutAttributes)
```

<a id="sym-1315475"></a>

## BlendPosePerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 624 · function

```
void BlendPosePerBone(const TArrayView<int32> RequiredBoneIndices,const TArrayView<int32> PerBoneIndices,const FBlendSampleData & BlendSampleDataCache,FTransformArrayA2 & ResultAtoms,const FTransformArrayA2 & SourceAtoms)
```

AST · строки 624–640

```
626 Объявляет — const float BlendWeight = BlendSampleDataCache.GetClampedWeight();
627 Цикл — for (int32 i = 0; i < RequiredBoneIndices.Num(); ++i)
629   Объявляет — const int32 BoneIndex = RequiredBoneIndices[i];
630   Объявляет — const int32 PerBoneIndex = PerBoneIndices[i];
631   Если (PerBoneIndex == INDEX_NONE || !BlendSampleDataCache.PerBoneBlendData.IsValidIndex(PerBoneIndex))
633     Вызывает BlendTransform<TRANSFORM_BLEND_MODE>(SourceAtoms[BoneIndex], ResultAtoms[BoneIndex], BlendWeight)
635   Иначе
637     Вызывает BlendTransform<TRANSFORM_BLEND_MODE>(SourceAtoms[BoneIndex], ResultAtoms[BoneIndex], BlendSampleDataCache.PerBoneBlendData[PerBoneIndex])
```

<a id="sym-1315476"></a>

## BlendPosePerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 643 · function

```
void BlendPosePerBone(const TArrayView<int32> PerBoneIndices,const FBlendSampleData & BlendSampleDataCache,FCompactPose & ResultPose,const FCompactPose & SourcePose)
```

AST · строки 643–658

```
645 Объявляет — const float BlendWeight = BlendSampleDataCache.GetClampedWeight();
646 Перебор — for (FCompactPoseBoneIndex BoneIndex : SourcePose.ForEachBoneIndex())
648   Объявляет — const int32 PerBoneIndex = PerBoneIndices[BoneIndex.GetInt()];
649   Если (PerBoneIndex == INDEX_NONE || !BlendSampleDataCache.PerBoneBlendData.IsValidIndex(PerBoneIndex))
651     Вызывает BlendTransform<TRANSFORM_BLEND_MODE>(SourcePose[BoneIndex], ResultPose[BoneIndex], BlendWeight)
653   Иначе
655     Вызывает BlendTransform<TRANSFORM_BLEND_MODE>(SourcePose[BoneIndex], ResultPose[BoneIndex], BlendSampleDataCache.PerBoneBlendData[PerBoneIndex])
```

<a id="sym-1315477"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 660 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBone(const TArrayView<const FCompactPose> SourcePoses,const TArrayView<const FBlendedCurve> SourceCurves,const IInterpolationIndexProvider * InterpolationIndexProvider,const TArrayView<const FBlendSampleData> BlendSampleDataCache,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 660–672

```
668 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
669 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
671 Вызывает BlendPosesTogetherPerBone(SourcePoses, SourceCurves, {}, InterpolationIndexProvider, BlendSampleDataCache, AnimationPoseData)
```

<a id="sym-1315478"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 680 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBone(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 680–723

```
682 Вызывает check(SourcePoses.Num() > 0)
684 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
685 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
686 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
688 Объявляет — TArray<int32>& PerBoneIndices = PerBoneScratch::PerBoneIndices;
689 Вызывает PerBoneIndices.SetNumUninitialized(OutPose.GetNumBones(), EAllowShrinking::No)
691 Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
692 Объявляет — TSharedPtr<IInterpolationIndexProvider::FPerBoneInterpolationData> Data = InterpolationIndexProvider->GetPerBoneInterpolationData(RequiredBones.GetSkeletonAsset());
693 Перебор — for(FCompactPoseBoneIndex BoneIndex : OutPose.ForEachBoneIndex())
695   Записывает в PerBoneIndices[BoneIndex.GetInt()] значение InterpolationIndexProvider->GetPerBoneInterpolationIndex(BoneIndex, RequiredBones, Data.Get())
698 Вызывает BlendPosePerBone<ETransformBlendMode::Overwrite>(PerBoneIndices, BlendSampleDataCache[0], OutPose, SourcePoses[0])
699 Цикл — for (int32 i = 1; i < SourcePoses.Num(); ++i)
701   Вызывает BlendPosePerBone<ETransformBlendMode::Accumulate>(PerBoneIndices, BlendSampleDataCache[i], OutPose, SourcePoses[i])
705 Вызывает OutPose.NormalizeRotations()
707 Если (SourceCurves.Num() > 0)
709   Объявляет — TArray<float>& SourceWeights = PerBoneScratch::SourceWeights;
710   Вызывает SourceWeights.SetNumUninitialized(BlendSampleDataCache.Num(), EAllowShrinking::No)
711   Цикл — for (int32 CacheIndex = 0; CacheIndex < BlendSampleDataCache.Num(); ++CacheIndex)
713     Записывает в SourceWeights[CacheIndex] значение BlendSampleDataCache[CacheIndex].TotalWeight
716   Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
719 Если (SourceAttributes.Num() > 0)
721   Вызывает UE::Anim::Attributes::BlendAttributesPerBone(SourceAttributes, PerBoneIndices, BlendSampleDataCache, OutAttributes)
```

<a id="sym-1315479"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 725 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBone(const TArrayView<const FCompactPose> SourcePoses,const TArrayView<const FBlendedCurve> SourceCurves,const IInterpolationIndexProvider * InterpolationIndexProvider,const TArrayView<const FBlendSampleData> BlendSampleDataCache,const TArrayView<const int32> BlendSampleDataCacheIndices,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 725–738

```
734 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
735 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
737 Вызывает BlendPosesTogetherPerBone(SourcePoses, SourceCurves, {}, InterpolationIndexProvider, BlendSampleDataCache, BlendSampleDataCacheIndices, AnimationPoseData)
```

<a id="sym-1315480"></a>

## FAnimationRuntime::BlendPosesTogetherPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 740 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBone(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 740–785

```
742 Вызывает check(SourcePoses.Num() > 0)
744 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
745 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
746 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
748 Объявляет — TArray<int32>& PerBoneIndices = PerBoneScratch::PerBoneIndices;
749 Вызывает PerBoneIndices.SetNumUninitialized(OutPose.GetNumBones(), EAllowShrinking::No)
751 Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
753 Объявляет — TSharedPtr<IInterpolationIndexProvider::FPerBoneInterpolationData> Data = InterpolationIndexProvider->GetPerBoneInterpolationData(OutPose.GetBoneContainer().GetSkeletonAsset());
754 Перебор — for(FCompactPoseBoneIndex BoneIndex : OutPose.ForEachBoneIndex())
756   Записывает в PerBoneIndices[BoneIndex.GetInt()] значение InterpolationIndexProvider->GetPerBoneInterpolationIndex(BoneIndex, RequiredBones, Data.Get())
759 Вызывает BlendPosePerBone<ETransformBlendMode::Overwrite>(PerBoneIndices, BlendSampleDataCache[BlendSampleDataCacheIndices[0]], OutPose, SourcePoses[0])
761 Цикл — for (int32 i = 1; i < SourcePoses.Num(); ++i)
763   Вызывает BlendPosePerBone<ETransformBlendMode::Accumulate>(PerBoneIndices, BlendSampleDataCache[BlendSampleDataCacheIndices[i]], OutPose, SourcePoses[i])
767 Вызывает OutPose.NormalizeRotations()
769 Если (SourceCurves.Num() > 0)
771   Объявляет — TArray<float>& SourceWeights = PerBoneScratch::SourceWeights;
772   Вызывает SourceWeights.SetNumUninitialized(BlendSampleDataCacheIndices.Num(), EAllowShrinking::No)
773   Цикл — for (int32 CacheIndex = 0; CacheIndex < BlendSampleDataCacheIndices.Num(); ++CacheIndex)
775     Записывает в SourceWeights[CacheIndex] значение BlendSampleDataCache[BlendSampleDataCacheIndices[CacheIndex]].TotalWeight
778   Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
781 Если (SourceAttributes.Num() > 0)
783   Вызывает UE::Anim::Attributes::BlendAttributesPerBone(SourceAttributes, PerBoneIndices, BlendSampleDataCache, BlendSampleDataCacheIndices, OutAttributes)
```

<a id="sym-1315481"></a>

## FAnimationRuntime::BlendPosesTogetherPerBoneRemapped

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 787 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBoneRemapped(TArrayView<const FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const IInterpolationIndexProvider * InterpolationIndexProvider,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,const FSkeletonRemapping & SkeletonRemapping,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 787–833

```
789 Вызывает check(SourcePoses.Num() > 0)
790 Вызывает check(SkeletonRemapping.IsValid())
792 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
793 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
794 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
796 Объявляет — const FBoneContainer& RequiredBones = OutPose.GetBoneContainer();
797 Объявляет — TArray<int32>& PerBoneIndices = PerBoneScratch::PerBoneIndices;
798 Вызывает PerBoneIndices.SetNumUninitialized(OutPose.GetNumBones(), EAllowShrinking::No)
799 Объявляет — TSharedPtr<IInterpolationIndexProvider::FPerBoneInterpolationData> Data = InterpolationIndexProvider->GetPerBoneInterpolationData(OutPose.GetBoneContainer().GetSkeletonAsset());
800 Перебор — for (FCompactPoseBoneIndex BoneIndex : OutPose.ForEachBoneIndex())
802   Объявляет — const FSkeletonPoseBoneIndex SourceSkelBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(BoneIndex.GetInt()));
803   Объявляет — const FCompactPoseBoneIndex SourceBoneIndex = FCompactPoseBoneIndex(RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(SourceSkelBoneIndex));
804   Записывает в PerBoneIndices[BoneIndex.GetInt()] значение (SourceBoneIndex != INDEX_NONE) ? InterpolationIndexProvider->GetPerBoneInterpolationIndex(SourceBoneIndex, RequiredBones, Data.Get()) : INDEX_NONE
807 Вызывает BlendPosePerBone<ETransformBlendMode::Overwrite>(PerBoneIndices, BlendSampleDataCache[BlendSampleDataCacheIndices[0]], OutPose, SourcePoses[0])
809 Цикл — for (int32 i = 1; i < SourcePoses.Num(); ++i)
811   Вызывает BlendPosePerBone<ETransformBlendMode::Accumulate>(PerBoneIndices, BlendSampleDataCache[BlendSampleDataCacheIndices[i]], OutPose, SourcePoses[i])
815 Вызывает OutPose.NormalizeRotations()
817 Если (SourceCurves.Num() > 0)
819   Объявляет — TArray<float>& SourceWeights = PerBoneScratch::SourceWeights;
820   Вызывает SourceWeights.SetNumUninitialized(BlendSampleDataCacheIndices.Num(), EAllowShrinking::No)
821   Цикл — for (int32 CacheIndex = 0; CacheIndex < BlendSampleDataCacheIndices.Num(); ++CacheIndex)
823     Записывает в SourceWeights[CacheIndex] значение BlendSampleDataCache[BlendSampleDataCacheIndices[CacheIndex]].TotalWeight
826   Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
829 Если (SourceAttributes.Num() > 0)
831   Вызывает UE::Anim::Attributes::BlendAttributesPerBone(SourceAttributes, PerBoneIndices, BlendSampleDataCache, BlendSampleDataCacheIndices, OutAttributes)
```

<a id="sym-1315482"></a>

## FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 836 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace(const TArrayView<FCompactPose> SourcePoses,const TArrayView<const FBlendedCurve> SourceCurves,const UBlendSpace * BlendSpace,const TArrayView<const FBlendSampleData> BlendSampleDataCache,FCompactPose & ResultPose,FBlendedCurve & ResultCurve)
```

AST · строки 836–849

```
844 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
845 Объявляет — FAnimationPoseData AnimationPoseData = { ResultPose, ResultCurve, TempAttributes };
847 Вызывает BlendPosesTogetherPerBoneInMeshSpace( SourcePoses, SourceCurves, {}, BlendSpace, BlendSampleDataCache, AnimationPoseData)
```

<a id="sym-1315483"></a>

## FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 851 · function

```
void FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace(TArrayView<FCompactPose> SourcePoses,TArrayView<const FBlendedCurve> SourceCurves,TArrayView<const UE::Anim::FStackAttributeContainer> SourceAttributes,const UBlendSpace * BlendSpace,TArrayView<const FBlendSampleData> BlendSampleDataCache,FAnimationPoseData & OutAnimationPoseData)
```

AST · строки 851–893

```
859 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
865 Перебор — for (FCompactPose& Pose : SourcePoses)
867   Перебор — for (const FCompactPoseBoneIndex BoneIndex : Pose.ForEachBoneIndex())
869     Объявляет — const FCompactPoseBoneIndex ParentIndex = Pose.GetParentBoneIndex(BoneIndex);
870     Если (ParentIndex != INDEX_NONE)
872       Объявляет — FQuat NewRotation = Pose[ParentIndex].GetRotation() * Pose[BoneIndex].GetRotation();
873       Вызывает NewRotation.Normalize()
874       Вызывает Pose[BoneIndex].SetRotation(NewRotation)
880 Вызывает BlendPosesTogetherPerBone(SourcePoses, SourceCurves, SourceAttributes, BlendSpace, BlendSampleDataCache, OutAnimationPoseData)
883 Перебор — for (const FCompactPoseBoneIndex BoneIndex : OutPose.ForEachBoneIndexReverse())
885   Объявляет — const FCompactPoseBoneIndex ParentIndex = OutPose.GetParentBoneIndex(BoneIndex);
886   Если (ParentIndex != INDEX_NONE)
888     Объявляет — const FQuat LocalBlendQuat = OutPose[ParentIndex].GetRotation().Inverse() * OutPose[BoneIndex].GetRotation();
889     Вызывает OutPose[BoneIndex].SetRotation(LocalBlendQuat)
890     Вызывает OutPose[BoneIndex].NormalizeRotation()
```

<a id="sym-1315484"></a>

## FAnimationRuntime::LerpPoses

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 895 · function

```
void FAnimationRuntime::LerpPoses(FCompactPose & PoseA,const FCompactPose & PoseB,FBlendedCurve & CurveA,const FBlendedCurve & CurveB,float Alpha)
```

AST · строки 895–927

```
898 Если (FAnimWeight::IsRelevant(Alpha))
901   Вызывает check(&PoseA.GetBoneContainer() == &PoseB.GetBoneContainer())
904   Если (FAnimWeight::IsFullWeight(Alpha))
906     Вызывает PoseA.CopyBonesFrom(PoseB)
907     Вызывает CurveA.CopyFrom(CurveB)
909   Иначе
911     Объявляет — const ScalarRegister VWeightOfPose1(1.f - Alpha);
912     Объявляет — const ScalarRegister VWeightOfPose2(Alpha);
913     Перебор — for (FCompactPoseBoneIndex BoneIndex : PoseA.ForEachBoneIndex())
915       Объявляет — FTransform& InOutBoneTransform1 = PoseA[BoneIndex];
916       Обновляет InOutBoneTransform1 операцией *= с VWeightOfPose1
918       Объявляет — const FTransform& BoneTransform2 = PoseB[BoneIndex];
919       Вызывает InOutBoneTransform1.AccumulateWithShortestRotation(BoneTransform2, VWeightOfPose2)
921       Вызывает InOutBoneTransform1.NormalizeRotation()
924     Вызывает CurveA.LerpTo(CurveB, Alpha)
```

<a id="sym-1315485"></a>

## FAnimationRuntime::LerpPosesPerBone

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 929 · function

```
void FAnimationRuntime::LerpPosesPerBone(FCompactPose & PoseA,const FCompactPose & PoseB,FBlendedCurve & CurveA,const FBlendedCurve & CurveB,float Alpha,const TArray<float> & PerBoneWeights)
```

AST · строки 929–961

```
932 Если (FAnimWeight::IsRelevant(Alpha))
935   Вызывает check(&PoseA.GetBoneContainer() == &PoseB.GetBoneContainer())
937   Перебор — for (FCompactPoseBoneIndex BoneIndex : PoseA.ForEachBoneIndex())
939     Объявляет — const float BoneAlpha = Alpha * PerBoneWeights[BoneIndex.GetInt()];
940     Если (FAnimWeight::IsRelevant(BoneAlpha))
942       Объявляет — const ScalarRegister VWeightOfPose1(1.f - BoneAlpha);
943       Объявляет — const ScalarRegister VWeightOfPose2(BoneAlpha);
945       Объявляет — FTransform& InOutBoneTransform1 = PoseA[BoneIndex];
946       Обновляет InOutBoneTransform1 операцией *= с VWeightOfPose1
948       Объявляет — const FTransform& BoneTransform2 = PoseB[BoneIndex];
949       Вызывает InOutBoneTransform1.AccumulateWithShortestRotation(BoneTransform2, VWeightOfPose2)
951       Вызывает InOutBoneTransform1.NormalizeRotation()
959   Вызывает CurveA.Combine(CurveB)
```

<a id="sym-1315486"></a>

## FAnimationRuntime::LerpPosesWithBoneIndexList

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 963 · function

```
void FAnimationRuntime::LerpPosesWithBoneIndexList(FCompactPose & PoseA,const FCompactPose & PoseB,FBlendedCurve & CurveA,const FBlendedCurve & CurveB,float Alpha,const TArray<FCompactPoseBoneIndex> & BoneIndices)
```

AST · строки 963–1006

```
966 Если (FAnimWeight::IsRelevant(Alpha))
969   Вызывает check(&PoseA.GetBoneContainer() == &PoseB.GetBoneContainer())
972   Если (FAnimWeight::IsFullWeight(Alpha))
974     Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); Index++)
976       Объявляет — const FCompactPoseBoneIndex& BoneIndex = BoneIndices[Index];
977       Записывает в PoseA[BoneIndex] значение PoseB[BoneIndex]
980     Вызывает CurveA.CopyFrom(CurveB)
982   Иначе
984     Объявляет — const ScalarRegister VWeightOfPose1(1.f - Alpha);
985     Объявляет — const ScalarRegister VWeightOfPose2(Alpha);
987     Цикл — for (int32 Index = 0; Index < BoneIndices.Num(); Index++)
989       Объявляет — const FCompactPoseBoneIndex& BoneIndex = BoneIndices[Index];
991       Объявляет — FTransform& InOutBoneTransform1 = PoseA[BoneIndex];
992       Обновляет InOutBoneTransform1 операцией *= с VWeightOfPose1
994       Объявляет — const FTransform& BoneTransform2 = PoseB[BoneIndex];
995       Вызывает InOutBoneTransform1.AccumulateWithShortestRotation(BoneTransform2, VWeightOfPose2)
996       Вызывает InOutBoneTransform1.NormalizeRotation()
1003     Вызывает CurveA.Combine(CurveB)
```

<a id="sym-1315487"></a>

## FAnimationRuntime::LerpBoneTransforms

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1008 · function

```
void FAnimationRuntime::LerpBoneTransforms(TArray<FTransform> & A,const TArray<FTransform> & B,float Alpha,const TArray<FBoneIndexType> & RequiredBonesArray)
```

AST с фрагментами · строки 1008–1056

```
1010 Если (FAnimWeight::IsFullWeight(Alpha))
1012   Записывает в A значение B
1013   Завершает вызов без значения
1016 Если (!FAnimWeight::IsRelevant(Alpha))
1018   Завершает вызов без значения
1021 Ветка препроцессора — #if INTEL_ISPC
1022   Если (bAnim_LerpBoneTransforms_ISPC_Enabled)
1024     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( A.GetData(), A.Num() * sizeof(FTransform))
1029     Вызывает ispc::LerpBoneTransforms( reinterpret_cast<ispc::FTransform*>(A.GetData()), reinterpret_cast<const ispc::FTransform*>(B.GetData()), Alpha, RequiredBonesArray.GetData(), RequiredBonesArray.Num())
1035   Операция — ;
```

<a id="sym-1315488"></a>

## FAnimationRuntime::BlendTransformsByWeight

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1058 · function

```
void FAnimationRuntime::BlendTransformsByWeight(FTransform & OutTransform,const TArray<FTransform> & Transforms,const TArray<float> & Weights)
```

AST · строки 1058–1090

```
1060 Объявляет — int32 NumBlends = Transforms.Num();
1061 Вызывает check(Transforms.Num() == Weights.Num())
1063 Если (NumBlends == 0)
1065   Записывает в OutTransform значение FTransform::Identity
1067 Иначе
1067   Если (NumBlends == 1)
1069     Записывает в OutTransform значение Transforms[0]
1071   Иначе
1074     Объявляет — FVector OutTranslation = Transforms[0].GetTranslation() * Weights[0];
1075     Объявляет — FQuat OutRotation = Transforms[0].GetRotation() * Weights[0];
1076     Объявляет — FVector OutScale = Transforms[0].GetScale3D() * Weights[0];
1079     Цикл — for (int32 Index = 1; Index < NumBlends; ++Index)
1082       Записывает в OutTranslation значение FMath::Lerp(OutTranslation, Transforms[Index].GetTranslation(), Weights[Index])
1083       Записывает в OutScale значение FMath::Lerp(OutScale, Transforms[Index].GetScale3D(), Weights[Index])
1084       Записывает в OutRotation значение FQuat::FastLerp(OutRotation, Transforms[Index].GetRotation(), Weights[Index])
1087     Вызывает OutRotation.Normalize()
1088     Записывает в OutTransform значение FTransform(OutRotation, OutTranslation, OutScale)
```

<a id="sym-1315489"></a>

## FAnimationRuntime::CombineWithAdditiveAnimations

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1092 · function

```
void FAnimationRuntime::CombineWithAdditiveAnimations(int32 NumAdditivePoses,const FTransformArrayA2 ** SourceAdditivePoses,const float * SourceAdditiveWeights,const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms)
```

AST · строки 1092–1107

```
1094 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
1095 Цикл — for (int32 PoseIndex = 0; PoseIndex < NumAdditivePoses; ++PoseIndex)
1097   Объявляет — const ScalarRegister VBlendWeight(SourceAdditiveWeights[PoseIndex]);
1098   Объявляет — const FTransformArrayA2& SourceAtoms = *SourceAdditivePoses[PoseIndex];
1100   Цикл — for (int32 j = 0; j < RequiredBoneIndices.Num(); ++j)
1102     Объявляет — const int32 BoneIndex = RequiredBoneIndices[j];
1103     Объявляет — FTransform SourceAtom = SourceAtoms[BoneIndex];
1104     Вызывает FTransform::BlendFromIdentityAndAccumulate(Atoms[BoneIndex], SourceAtom, VBlendWeight)
```

<a id="sym-1315490"></a>

## FAnimationRuntime::ConvertTransformToAdditive

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1109 · function

```
void FAnimationRuntime::ConvertTransformToAdditive(FTransform & TargetTransform,const FTransform & BaseTransform)
```

AST · строки 1109–1119

```
1111 Вызывает TargetTransform.SetRotation(TargetTransform.GetRotation() * BaseTransform.GetRotation().Inverse())
1112 Вызывает TargetTransform.SetTranslation(TargetTransform.GetTranslation() - BaseTransform.GetTranslation())
1117 Вызывает TargetTransform.SetScale3D(TargetTransform.GetScale3D() * BaseTransform.GetSafeScaleReciprocal(BaseTransform.GetScale3D()) - 1.f)
1118 Вызывает TargetTransform.NormalizeRotation()
```

<a id="sym-1315491"></a>

## FAnimationRuntime::ConvertPoseToAdditive

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1121 · function

```
void FAnimationRuntime::ConvertPoseToAdditive(FCompactPose & TargetPose,const FCompactPose & BasePose)
```

AST с фрагментами · строки 1121–1148

```
1123 Ветка препроцессора — #if INTEL_ISPC
1124   Если (bAnim_ConvertPoseToAdditive_ISPC_Enabled)
1126     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( TargetPose.GetMutableBones().GetData(), TargetPose.GetNumBones() * sizeof(FTransform))
1131     Вызывает ispc::ConvertPoseToAdditive( reinterpret_cast<ispc::FTransform*>(TargetPose.GetMutableBones().GetData()), reinterpret_cast<const ispc::FTransform*>(BasePose.GetBones().GetData()), BasePose.GetNumBones())
1135   Операция — ;
```

<a id="sym-1315492"></a>

## FAnimationRuntime::ConvertPoseToMeshRotation

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1150 · function

```
void FAnimationRuntime::ConvertPoseToMeshRotation(FCompactPose & LocalPose)
```

AST с фрагментами · строки 1150–1179

```
1152 Вызывает SCOPE_CYCLE_COUNTER(STAT_ConvertPoseToMeshRot)
1154 Ветка препроцессора — #if INTEL_ISPC
1155   Если (bAnim_ConvertPoseToMeshRotation_ISPC_Enabled)
1157     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( LocalPose.GetMutableBones().GetData(), LocalPose.GetNumBones() * sizeof(FTransform))
1162     Вызывает ispc::ConvertPoseToMeshRotation( reinterpret_cast<ispc::FTransform*>(LocalPose.GetMutableBones().GetData()), reinterpret_cast<const int32*>(LocalPose.GetBoneContainer().GetCompactPoseParentBoneArray().GetData()), LocalPose.GetNumBones())
1166   Операция — ;
```

<a id="sym-1315493"></a>

## FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1181 · function

```
void FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace(FCompactPose & Pose)
```

AST с фрагментами · строки 1181–1210

```
1183 Вызывает SCOPE_CYCLE_COUNTER(STAT_ConvertMeshRotPoseToLocalSpace)
1185 Ветка препроцессора — #if INTEL_ISPC
1186   Если (bAnim_ConvertMeshRotationPoseToLocalSpace_ISPC_Enabled)
1188     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( Pose.GetMutableBones().GetData(), Pose.GetNumBones() * sizeof(FTransform))
1193     Вызывает ispc::ConvertMeshRotationPoseToLocalSpace( reinterpret_cast<ispc::FTransform*>(Pose.GetMutableBones().GetData()), reinterpret_cast<const int32*>(Pose.GetBoneContainer().GetCompactPoseParentBoneArray().GetData()), Pose.GetNumBones())
1197   Операция — ;
```

<a id="sym-1315494"></a>

## FAnimationRuntime::AccumulateAdditivePose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1212 · function

```
void FAnimationRuntime::AccumulateAdditivePose(FCompactPose & BasePose,const FCompactPose & AdditivePose,FBlendedCurve & BaseCurve,const FBlendedCurve & AdditiveCurve,float Weight,enum EAdditiveAnimationType AdditiveType)
```

AST · строки 1212–1219

```
1214 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
1215 Объявляет — FAnimationPoseData BaseAnimationPoseData = { BasePose, BaseCurve, TempAttributes };
1216 Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(const_cast<FCompactPose&>(AdditivePose), const_cast<FBlendedCurve&>(AdditiveCurve), TempAttributes);
1218 Вызывает AccumulateAdditivePose(BaseAnimationPoseData, AdditiveAnimationPoseData, Weight, AdditiveType)
```

<a id="sym-1315495"></a>

## FAnimationRuntime::AccumulateLocalSpaceAdditivePose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1222 · function

```
void FAnimationRuntime::AccumulateLocalSpaceAdditivePose(FCompactPose & BasePose,const FCompactPose & AdditivePose,FBlendedCurve & BaseCurve,const FBlendedCurve & AdditiveCurve,float Weight)
```

AST · строки 1222–1229

```
1224 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
1225 Объявляет — FAnimationPoseData BaseAnimationPoseData = { BasePose, BaseCurve, TempAttributes };
1226 Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(const_cast<FCompactPose&>(AdditivePose), const_cast<FBlendedCurve&>(AdditiveCurve), TempAttributes);
1228 Вызывает AccumulateAdditivePose(BaseAnimationPoseData, AdditiveAnimationPoseData, Weight, EAdditiveAnimationType::AAT_LocalSpaceBase)
```

<a id="sym-1315496"></a>

## FAnimationRuntime::AccumulateLocalSpaceAdditivePose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1231 · function

```
void FAnimationRuntime::AccumulateLocalSpaceAdditivePose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & AdditiveAnimationPoseData,float Weight)
```

Передаёт управление AccumulateAdditivePose с аргументами BaseAnimationPoseData, AdditiveAnimationPoseData, Weight, EAdditiveAnimationType::AAT_LocalSpaceBase. Сам вызов записан как отдельная инструкция.

AST · строки 1231–1234

```
1233 Вызывает AccumulateAdditivePose(BaseAnimationPoseData, AdditiveAnimationPoseData, Weight, EAdditiveAnimationType::AAT_LocalSpaceBase)
```

<a id="sym-1315497"></a>

## FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1236 · function

```
void FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(FCompactPose & BasePose,const FCompactPose & MeshSpaceRotationAdditive,FBlendedCurve & BaseCurve,const FBlendedCurve & AdditiveCurve,float Weight)
```

AST · строки 1236–1243

```
1238 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
1239 Объявляет — FAnimationPoseData BaseAnimationPoseData = { BasePose, BaseCurve, TempAttributes };
1240 Объявляет — const FAnimationPoseData AdditiveAnimationPoseData(const_cast<FCompactPose&>(MeshSpaceRotationAdditive), const_cast<FBlendedCurve&>(AdditiveCurve), TempAttributes);
1242 Вызывает AccumulateAdditivePose(BaseAnimationPoseData, AdditiveAnimationPoseData, Weight, EAdditiveAnimationType::AAT_RotationOffsetMeshSpace)
```

<a id="sym-1315498"></a>

## FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1245 · function

```
void FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & MeshSpaceRotationAdditiveAnimationPoseData,float Weight)
```

Передаёт управление AccumulateAdditivePose с аргументами BaseAnimationPoseData, MeshSpaceRotationAdditiveAnimationPoseData, Weight, EAdditiveAnimationType::AAT_RotationOffsetMeshSpace. Сам вызов записан как отдельная инструкция.

AST · строки 1245–1248

```
1247 Вызывает AccumulateAdditivePose(BaseAnimationPoseData, MeshSpaceRotationAdditiveAnimationPoseData, Weight, EAdditiveAnimationType::AAT_RotationOffsetMeshSpace)
```

<a id="sym-1315499"></a>

## FAnimationRuntime::AccumulateRootSpaceRotationAdditiveToLocalPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1250 · function

```
void FAnimationRuntime::AccumulateRootSpaceRotationAdditiveToLocalPose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & RootSpaceRotationAdditiveAnimationPoseData,float Weight)
```

AST · строки 1250–1261

```
1252 Вызывает AccumulateRootSpaceAdditivePoseInternal(BaseAnimationPoseData.GetPose(), RootSpaceRotationAdditiveAnimationPoseData.GetPose(), Weight)
1255 Вызывает BaseAnimationPoseData.GetCurve().Accumulate(RootSpaceRotationAdditiveAnimationPoseData.GetCurve(), Weight)
1257 Вызывает UE::Anim::Attributes::AccumulateAttributes(RootSpaceRotationAdditiveAnimationPoseData.GetAttributes(), BaseAnimationPoseData.GetAttributes(), Weight, EAdditiveAnimationType::AAT_RotationOffsetMeshSpace)
1260 Вызывает BaseAnimationPoseData.GetPose().NormalizeRotations()
```

<a id="sym-1315500"></a>

## FAnimationRuntime::AccumulateAdditivePose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1263 · function

```
void FAnimationRuntime::AccumulateAdditivePose(FAnimationPoseData & BaseAnimationPoseData,const FAnimationPoseData & AdditiveAnimationPoseData,float Weight,enum EAdditiveAnimationType AdditiveType)
```

AST · строки 1263–1281

```
1265 Если (AdditiveType == AAT_RotationOffsetMeshSpace)
1267   Вызывает AccumulateMeshSpaceRotationAdditiveToLocalPoseInternal(BaseAnimationPoseData.GetPose(), AdditiveAnimationPoseData.GetPose(), Weight)
1269 Иначе
1271   Вызывает AccumulateLocalSpaceAdditivePoseInternal(BaseAnimationPoseData.GetPose(), AdditiveAnimationPoseData.GetPose(), Weight)
1275 Вызывает BaseAnimationPoseData.GetCurve().Accumulate(AdditiveAnimationPoseData.GetCurve(), Weight)
1277 Вызывает UE::Anim::Attributes::AccumulateAttributes(AdditiveAnimationPoseData.GetAttributes(), BaseAnimationPoseData.GetAttributes(), Weight, AdditiveType)
1280 Вызывает BaseAnimationPoseData.GetPose().NormalizeRotations()
```

<a id="sym-1315501"></a>

## FAnimationRuntime::AccumulateLocalSpaceAdditivePoseInternal

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1283 · function

```
void FAnimationRuntime::AccumulateLocalSpaceAdditivePoseInternal(FCompactPose & BasePose,const FCompactPose & AdditivePose,float Weight)
```

AST с фрагментами · строки 1283–1326

```
1285 Если (FAnimWeight::IsRelevant(Weight))
1287   Объявляет — const ScalarRegister VBlendWeight(Weight);
1288   Если (FAnimWeight::IsFullWeight(Weight))
1290     Ветка препроцессора — #if INTEL_ISPC
1291       Если (bAnim_AccumulateLocalSpaceAdditivePose_ISPC_Enabled)
1293         Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( BasePose.GetMutableBones().GetData(), BasePose.GetNumBones() * sizeof(FTransform))
1298         Вызывает ispc::AccumulateWithAdditiveScale( reinterpret_cast<ispc::FTransform*>(BasePose.GetMutableBones().GetData()), reinterpret_cast<const ispc::FTransform*>(AdditivePose.GetBones().GetData()), Weight, BasePose.GetNumBones())
1303       Операция — ;
1305   Иначе
1306     Фрагмент с неоднозначным синтаксисом — #endif
1309     Перебор — for (FCompactPoseBoneIndex BoneIndex : BasePose.ForEachBoneIndex())
1311       Вызывает BasePose[BoneIndex].AccumulateWithAdditiveScale(AdditivePose[BoneIndex], VBlendWeight)
1315 Иначе
1318   Перебор — for (FCompactPoseBoneIndex BoneIndex : BasePose.ForEachBoneIndex())
1321     Объявляет — FTransform Additive = AdditivePose[BoneIndex];
1322     Вызывает FTransform::BlendFromIdentityAndAccumulate(BasePose[BoneIndex], Additive, VBlendWeight)
```

<a id="sym-1315502"></a>

## FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPoseInternal

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1328 · function

```
void FAnimationRuntime::AccumulateMeshSpaceRotationAdditiveToLocalPoseInternal(FCompactPose & BasePose,const FCompactPose & MeshSpaceRotationAdditive,float Weight)
```

AST · строки 1328–1343

```
1330 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccumulateMeshSpaceRotAdditiveToLocalPose)
1332 Если (FAnimWeight::IsRelevant(Weight))
1335   Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(BasePose)
1338   Вызывает FAnimationRuntime::AccumulateLocalSpaceAdditivePoseInternal(BasePose, MeshSpaceRotationAdditive, Weight)
1341   Вызывает FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace(BasePose)
```

<a id="sym-1315503"></a>

## FAnimationRuntime::AccumulateRootSpaceAdditivePoseInternal

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1345 · function

```
void FAnimationRuntime::AccumulateRootSpaceAdditivePoseInternal(FCompactPose & BasePose,const FCompactPose & RootSpaceAdditivePose,float Weight)
```

AST · строки 1345–1366

```
1347 Если (FAnimWeight::IsRelevant(Weight))
1350   Объявляет — FCompactPoseBoneIndex BoneIndex(0);
1351   Объявляет — FTransform RootTransform = BasePose[BoneIndex];
1352   Записывает в BasePose[BoneIndex] значение FTransform::Identity
1355   Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(BasePose)
1358   Вызывает FAnimationRuntime::AccumulateLocalSpaceAdditivePoseInternal(BasePose, RootSpaceAdditivePose, Weight)
1361   Вызывает FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace(BasePose)
1364   Записывает в BasePose[BoneIndex] значение RootTransform
```

<a id="sym-1315504"></a>

## FAnimationRuntime::MirrorCurves

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1368 · function

```
void FAnimationRuntime::MirrorCurves(FBlendedCurve & Curves,const UMirrorDataTable & MirrorDataTable)
```

AST · строки 1368–1374

```
1370 Перебор — for(const TPair<FName, FName>& MirrorPair : MirrorDataTable.CurveToMirrorCurveMap)
1372   Вызывает Curves.Mirror(MirrorPair.Key, MirrorPair.Value)
```

<a id="sym-1315505"></a>

## FAnimationRuntime::MirrorVector

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1376 · function

```
FVector FAnimationRuntime::MirrorVector(const FVector & V,EAxis::Type MirrorAxis)
```

AST · строки 1376–1394

```
1378 Объявляет — FVector MirrorV(V);
1380 Выбор ветви — switch (MirrorAxis)
1382   Ветка EAxis::X
1383     Записывает в MirrorV.X значение -MirrorV.X
1384     Выходит из ближайшего цикла или switch — break;
1385   Ветка EAxis::Y
1386     Записывает в MirrorV.Y значение -MirrorV.Y
1387     Выходит из ближайшего цикла или switch — break;
1388   Ветка EAxis::Z
1389     Записывает в MirrorV.Z значение -MirrorV.Z
1390     Выходит из ближайшего цикла или switch — break;
1393 Возвращает MirrorV
```

<a id="sym-1315506"></a>

## FAnimationRuntime::MirrorQuat

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1396 · function

```
FQuat FAnimationRuntime::MirrorQuat(const FQuat & Q,EAxis::Type MirrorAxis)
```

AST · строки 1396–1429

```
1398 Объявляет — FQuat MirrorQ(Q);
1412 Выбор ветви — switch (MirrorAxis)
1414   Ветка EAxis::X
1415     Записывает в MirrorQ.Y значение -MirrorQ.Y
1416     Записывает в MirrorQ.Z значение -MirrorQ.Z
1417     Выходит из ближайшего цикла или switch — break;
1418   Ветка EAxis::Y
1419     Записывает в MirrorQ.X значение -MirrorQ.X
1420     Записывает в MirrorQ.Z значение -MirrorQ.Z
1421     Выходит из ближайшего цикла или switch — break;
1422   Ветка EAxis::Z
1423     Записывает в MirrorQ.X значение -MirrorQ.X
1424     Записывает в MirrorQ.Y значение -MirrorQ.Y
1425     Выходит из ближайшего цикла или switch — break;
1428 Возвращает MirrorQ
```

<a id="sym-1315507"></a>

## FAnimationRuntime::MirrorPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1432 · function

```
void FAnimationRuntime::MirrorPose(FCompactPose & Pose,EAxis::Type MirrorAxis,const TArray<FCompactPoseBoneIndex> & CompactPoseMirrorBones,const TCustomBoneIndexArray<FQuat,FCompactPoseBoneIndex> & ComponentSpaceRefRotations)
```

AST · строки 1432–1530

```
1434 Объявляет — const FBoneContainer& BoneContainer = Pose.GetBoneContainer();
1435 Если (MirrorAxis == EAxis::None)
1437   Завершает вызов без значения
1460 Объявляет — auto MirrorTransform = [&ComponentSpaceRefRotations, MirrorAxis](const FTransform& SourceTransform, const FCompactPoseBoneIndex& SourceParentIndex, const FCompactPoseBoneIndex& SourceBoneIndex, const FCompactPoseBoneIndex& TargetParentIndex, const FCompactPoseBoneIndex& TargetBoneIndex) -> FTransform { const FQuat TargetParentRefRotation = ComponentSpaceRefRotations[TargetParentIndex]; const FQuat TargetBoneRefRotation = ComponentSpaceRefRotations[TargetBoneIndex]; const FQuat SourceParentRefRotation = ComponentSpaceRefRotations[SourceParentIndex]; const FQuat SourceBoneRefRotation = ComponentSpaceRefRotations[SourceBoneIndex]; // Mirror the translation component: Rotate the translation into the space of the mirror plane, mirror across the mirror plane, and rotate into the space of its new parent FVector T = SourceTransform.GetTranslation(); T = SourceParentRefRotation.RotateVector(T); T = MirrorVector(T, MirrorAxis); T = TargetParentRefRotation.UnrotateVector(T); // Mirror the rotation component:- Rotate into the space of the mirror plane, mirror across the plane, apply corrective rotation to align result with target space's rest orientation, // then rotate into the space of its new parent FQuat Q = SourceTransform.GetRotation(); Q = SourceParentRefRotation * Q; Q = MirrorQuat(Q, MirrorAxis); Q *= MirrorQuat(SourceBoneRefRotation, MirrorAxis).Inverse() * TargetBoneRefRotation; Q = TargetParentRefRotation.Inverse() * Q; FVector S = SourceTransform.GetScale3D(); return FTransform(Q, T, S); };
1490 Объявляет — const FCompactPoseBoneIndex RootBoneIndex(0);
1491 Объявляет — const FCompactPoseBoneIndex MirrorRootBoneIndex = CompactPoseMirrorBones[RootBoneIndex.GetInt()];
1492 Если (MirrorRootBoneIndex.IsValid())
1494   Объявляет — const FQuat RootBoneRefRotation = ComponentSpaceRefRotations[RootBoneIndex];
1496   Объявляет — FVector T = Pose[RootBoneIndex].GetTranslation();
1497   Записывает в T значение MirrorVector(T, MirrorAxis)
1499   Объявляет — FQuat Q = Pose[RootBoneIndex].GetRotation();
1500   Записывает в Q значение MirrorQuat(Q, MirrorAxis)
1501   Обновляет Q операцией *= с MirrorQuat(RootBoneRefRotation, MirrorAxis).Inverse() * RootBoneRefRotation
1503   Объявляет — FVector S = Pose[RootBoneIndex].GetScale3D();
1505   Записывает в Pose[RootBoneIndex] значение FTransform(Q, T, S)
1509 Объявляет — const int32 NumBones = BoneContainer.GetCompactPoseNumBones();
1512 Цикл — for (FCompactPoseBoneIndex TargetBoneIndex(1); TargetBoneIndex < NumBones; ++TargetBoneIndex)
1514   Объявляет — const FCompactPoseBoneIndex SourceBoneIndex = CompactPoseMirrorBones[TargetBoneIndex.GetInt()];
1515   Если (SourceBoneIndex == TargetBoneIndex)
1517     Объявляет — const FCompactPoseBoneIndex TargetParentIndex = BoneContainer.GetParentBoneIndex(TargetBoneIndex);
1518     Записывает в Pose[TargetBoneIndex] значение MirrorTransform(Pose[TargetBoneIndex], TargetParentIndex, TargetBoneIndex, TargetParentIndex, TargetBoneIndex)
1520   Иначе
1520     Если (SourceBoneIndex > TargetBoneIndex)
1522       Объявляет — const FCompactPoseBoneIndex TargetParentIndex = BoneContainer.GetParentBoneIndex(TargetBoneIndex);
1523       Объявляет — const FCompactPoseBoneIndex SourceParentIndex = BoneContainer.GetParentBoneIndex(SourceBoneIndex);
1524       Объявляет — const FTransform NewTargetBoneTransform = MirrorTransform(Pose[SourceBoneIndex], SourceParentIndex, SourceBoneIndex, TargetParentIndex, TargetBoneIndex);
1525       Объявляет — const FTransform NewSourceBoneTransform = MirrorTransform(Pose[TargetBoneIndex], TargetParentIndex, TargetBoneIndex, SourceParentIndex, SourceBoneIndex);
1526       Записывает в Pose[TargetBoneIndex] значение NewTargetBoneTransform
1527       Записывает в Pose[SourceBoneIndex] значение NewSourceBoneTransform
```

<a id="sym-1315508"></a>

## FAnimationRuntime::MirrorPose::__anon850bb00b0102

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1460 · function

```
FTransform FAnimationRuntime::MirrorPose::__anon850bb00b0102(const FTransform& SourceTransform, const FCompactPoseBoneIndex& SourceParentIndex, const FCompactPoseBoneIndex& SourceBoneIndex, const FCompactPoseBoneIndex& TargetParentIndex, const FCompactPoseBoneIndex& TargetBoneIndex)
```

Лямбда AST · строки 1460–1486

```
1460 Захват лямбды — [&ComponentSpaceRefRotations, MirrorAxis]
1462 Объявляет — const FQuat TargetParentRefRotation = ComponentSpaceRefRotations[TargetParentIndex];
1463 Объявляет — const FQuat TargetBoneRefRotation = ComponentSpaceRefRotations[TargetBoneIndex];
1464 Объявляет — const FQuat SourceParentRefRotation = ComponentSpaceRefRotations[SourceParentIndex];
1465 Объявляет — const FQuat SourceBoneRefRotation = ComponentSpaceRefRotations[SourceBoneIndex];
1469 Объявляет — FVector T = SourceTransform.GetTranslation();
1470 Записывает в T значение SourceParentRefRotation.RotateVector(T)
1471 Записывает в T значение MirrorVector(T, MirrorAxis)
1472 Записывает в T значение TargetParentRefRotation.UnrotateVector(T)
1477 Объявляет — FQuat Q = SourceTransform.GetRotation();
1478 Записывает в Q значение SourceParentRefRotation * Q
1479 Записывает в Q значение MirrorQuat(Q, MirrorAxis)
1480 Обновляет Q операцией *= с MirrorQuat(SourceBoneRefRotation, MirrorAxis).Inverse() * TargetBoneRefRotation
1481 Записывает в Q значение TargetParentRefRotation.Inverse() * Q
1483 Объявляет — FVector S = SourceTransform.GetScale3D();
1485 Возвращает FTransform(Q, T, S)
```

<a id="sym-1315509"></a>

## FAnimationRuntime::MirrorPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1532 · function

```
void FAnimationRuntime::MirrorPose(FCompactPose & Pose,const UMirrorDataTable & MirrorDataTable)
```

AST · строки 1532–1557

```
1534 Объявляет — const FBoneContainer& BoneContainer = Pose.GetBoneContainer();
1535 Объявляет — USkeleton* Skeleton = BoneContainer.GetSkeletonAsset();
1536 Если (Skeleton)
1538   Объявляет — TCustomBoneIndexArray<FSkeletonPoseBoneIndex, FSkeletonPoseBoneIndex> MirrorBoneIndexes;
1539   Вызывает MirrorDataTable.FillMirrorBoneIndexes(Skeleton, MirrorBoneIndexes)
1542   Объявляет — TCustomBoneIndexArray<FCompactPoseBoneIndex, FCompactPoseBoneIndex> CompactPoseMirrorBones;
1543   Вызывает MirrorDataTable.FillCompactPoseMirrorBones(BoneContainer, MirrorBoneIndexes, CompactPoseMirrorBones)
1545   Объявляет — const int32 NumBones = BoneContainer.GetCompactPoseNumBones();
1547   Объявляет — TCustomBoneIndexArray<FQuat, FCompactPoseBoneIndex> ComponentSpaceRefRotations;
1548   Вызывает ComponentSpaceRefRotations.SetNumUninitialized(NumBones)
1549   Записывает в ComponentSpaceRefRotations[FCompactPoseBoneIndex(0)] значение BoneContainer.GetRefPoseTransform(FCompactPoseBoneIndex(0)).GetRotation()
1550   Цикл — for (FCompactPoseBoneIndex BoneIndex(1); BoneIndex < NumBones; ++BoneIndex)
1552     Объявляет — const FCompactPoseBoneIndex ParentBoneIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
1553     Записывает в ComponentSpaceRefRotations[BoneIndex] значение ComponentSpaceRefRotations[ParentBoneIndex] * BoneContainer.GetRefPoseTransform(BoneIndex).GetRotation()
1555   Вызывает MirrorPose(Pose, MirrorDataTable.MirrorAxis, CompactPoseMirrorBones, ComponentSpaceRefRotations)
```

<a id="sym-1315510"></a>

## FAnimationRuntime::AdvanceTime

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1562 · function

```
ETypeAdvanceAnim FAnimationRuntime::AdvanceTime(const bool bAllowLooping,const float MoveDelta,float & InOutTime,const float EndTime)
```

AST · строки 1562–1599

```
1564 Объявляет — float NewTime = InOutTime + MoveDelta;
1566 Если (NewTime < 0.f || NewTime > EndTime)
1568   Если (bAllowLooping)
1570     Если (EndTime != 0.f)
1572       Записывает в NewTime значение FMath::Fmod(NewTime, EndTime)
1574       Если (NewTime < 0.f)
1576         Обновляет NewTime операцией += с EndTime
1579     Иначе
1582       Записывает в NewTime значение 0.f
1586     Записывает в InOutTime значение NewTime
1587     Возвращает ETAA_Looped
1589   Иначе
1592     Записывает в InOutTime значение FMath::Clamp(NewTime, 0.f, EndTime)
1593     Возвращает ETAA_Finished
1597 Записывает в InOutTime значение NewTime
1598 Возвращает ETAA_Default
```

<a id="sym-1315511"></a>

## FAnimationRuntime::ApplyWeightToTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1605 · function

```
void FAnimationRuntime::ApplyWeightToTransform(const FBoneContainer & RequiredBones,FTransformArrayA2 & Atoms,float Weight)
```

AST · строки 1605–1614

```
1607 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
1608 Объявляет — ScalarRegister MultWeight(Weight);
1609 Цикл — for (int32 j = 0; j < RequiredBoneIndices.Num(); ++j)
1611   Объявляет — const int32 BoneIndex = RequiredBoneIndices[j];
1612   Обновляет Atoms[BoneIndex] операцией *= с MultWeight
```

<a id="sym-1315512"></a>

## FAnimationRuntime::GetKeyIndicesFromTime

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1617 · function

```
void FAnimationRuntime::GetKeyIndicesFromTime(int32 & OutKeyIndex1,int32 & OutKeyIndex2,float & OutAlpha,const double Time,const int32 NumKeys,const double SequenceLength,double FramesPerSecond)
```

AST · строки 1617–1663

```
1620 Если (Time <= 0.0 || NumKeys == 1)
1622   Записывает в OutKeyIndex1 значение 0
1623   Записывает в OutKeyIndex2 значение 0
1624   Записывает в OutAlpha значение 0.0f
1625   Завершает вызов без значения
1628 Объявляет — const int32 LastIndex = NumKeys - 1;
1629 Если (Time >= SequenceLength)
1631   Записывает в OutKeyIndex1 значение LastIndex
1632   Записывает в OutKeyIndex2 значение 0
1633   Записывает в OutAlpha значение 0.0f
1634   Завершает вызов без значения
1638 Если (FramesPerSecond <= 0.0)
1640   Объявляет — const int32 NumFrames = NumKeys - 1;
1641   Записывает в FramesPerSecond значение NumFrames / SequenceLength
1644 Объявляет — const double KeyPos = Time * FramesPerSecond;
1647 Объявляет — const int32 KeyIndex1 = FMath::Clamp<int32>( FMath::FloorToInt(KeyPos), 0, NumKeys - 1 );
1650 Объявляет — const double Alpha = KeyPos - (double)KeyIndex1;
1652 Объявляет — int32 KeyIndex2 = KeyIndex1 + 1;
1655 Если (KeyIndex2 == NumKeys)
1657   Записывает в KeyIndex2 значение KeyIndex1
1660 Записывает в OutKeyIndex1 значение KeyIndex1
1661 Записывает в OutKeyIndex2 значение KeyIndex2
1662 Записывает в OutAlpha значение (float)Alpha
```

<a id="sym-1315513"></a>

## FAnimationRuntime::GetKeyIndicesFromTime

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1665 · function

```
void FAnimationRuntime::GetKeyIndicesFromTime(int32 & OutKeyIndex1,int32 & OutKeyIndex2,float & OutAlpha,const double Time,const FFrameRate & FrameRate,const int32 NumberOfKeys)
```

AST · строки 1665–1703

```
1668 Если (Time <= 0.0 || NumberOfKeys == 1)
1670   Записывает в OutKeyIndex1 значение 0
1671   Записывает в OutKeyIndex2 значение 0
1672   Записывает в OutAlpha значение 0.0f
1673   Завершает вызов без значения
1676 Объявляет — const FFrameTime FrameTime = FrameRate.AsFrameTime(Time);
1677 Объявляет — const FFrameTime LastFrameTimeIndex = FFrameTime(NumberOfKeys - 1);
1678 Если (FrameTime >= LastFrameTimeIndex)
1680   Записывает в OutKeyIndex1 значение LastFrameTimeIndex.FrameNumber.Value
1681   Записывает в OutKeyIndex2 значение 0
1682   Записывает в OutAlpha значение 0.0f
1683   Завершает вызов без значения
1687 Объявляет — const int32 KeyIndex1 = FMath::Clamp<int32>(FrameTime.GetFrame().Value, 0, NumberOfKeys - 1);
1690 Объявляет — const float Alpha = FrameTime.GetSubFrame();
1692 Объявляет — int32 KeyIndex2 = KeyIndex1 + 1;
1695 Если (KeyIndex2 == NumberOfKeys)
1697   Записывает в KeyIndex2 значение KeyIndex1
1700 Записывает в OutKeyIndex1 значение KeyIndex1
1701 Записывает в OutKeyIndex2 значение KeyIndex2
1702 Записывает в OutAlpha значение Alpha
```

<a id="sym-1315514"></a>

## FAnimationRuntime::GetComponentSpaceRefPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1705 · function

```
FTransform FAnimationRuntime::GetComponentSpaceRefPose(const FCompactPoseBoneIndex & CompactPoseBoneIndex,const FBoneContainer & BoneContainer)
```

AST · строки 1705–1716

```
1707 Объявляет — FCompactPoseBoneIndex CurrentIndex = CompactPoseBoneIndex;
1708 Объявляет — FTransform CSTransform = FTransform::Identity;
1709 Цикл с условием — while (CurrentIndex.GetInt() != INDEX_NONE)
1711   Обновляет CSTransform операцией *= с BoneContainer.GetRefPoseTransform(CurrentIndex)
1712   Записывает в CurrentIndex значение BoneContainer.GetParentBoneIndex(CurrentIndex)
1715 Возвращает CSTransform
```

<a id="sym-1315515"></a>

## FAnimationRuntime::FillWithRefPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1718 · function

```
void FAnimationRuntime::FillWithRefPose(TArray<FTransform> & OutAtoms,const FBoneContainer & RequiredBones)
```

AST · строки 1718–1745

```
1721 Записывает в OutAtoms значение RequiredBones.GetRefPoseArray()
1725 Если ( RequiredBones.GetDisableRetargeting() )
1727   Вызывает checkSlow( RequiredBones.IsValid() )
1729   Если ( RequiredBones.GetSkeletalMeshAsset() )
1731     Объявляет — TArray<FBoneIndexType> const& RequireBonesIndexArray = RequiredBones.GetBoneIndicesArray();
1732     Объявляет — TArray<FTransform> const& SkeletonRefPose = RequiredBones.GetSkeletonAsset()->GetRefLocalPoses();
1734     Цикл — for (int32 ArrayIndex = 0; ArrayIndex<RequireBonesIndexArray.Num(); ArrayIndex++)
1736       Объявляет — int32 const PoseBoneIndex = RequireBonesIndexArray[ArrayIndex];
1737       Объявляет — FSkeletonPoseBoneIndex const SkeletonBoneIndex = RequiredBones.GetSkeletonPoseIndexFromMeshPoseIndex(FMeshPoseBoneIndex(PoseBoneIndex));
1740       Вызывает checkSlow(SkeletonBoneIndex.IsValid())
1741       Записывает в OutAtoms[PoseBoneIndex] значение SkeletonRefPose[SkeletonBoneIndex.GetInt()]
```

<a id="sym-1315516"></a>

## FAnimationRuntime::ConvertPoseToMeshSpace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1747 · function

```
void FAnimationRuntime::ConvertPoseToMeshSpace(const TArray<FTransform> & LocalTransforms,TArray<FTransform> & MeshSpaceTransforms,const FBoneContainer & RequiredBones)
```

AST · строки 1747–1780

```
1749 Объявляет — const int32 NumBones = RequiredBones.GetNumBones();
1752 Вызывает check( NumBones == LocalTransforms.Num() )
1753 Вызывает check( NumBones == MeshSpaceTransforms.Num() )
1755 Объявляет — const FTransform* LocalTransformsData = LocalTransforms.GetData();
1756 Объявляет — FTransform* SpaceBasesData = MeshSpaceTransforms.GetData();
1757 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndexArray = RequiredBones.GetBoneIndicesArray();
1761 Вызывает check( RequiredBoneIndexArray[0] == 0 )
1762 Записывает в MeshSpaceTransforms[0] значение LocalTransforms[0]
1765 Объявляет — const int32 NumRequiredBones = RequiredBoneIndexArray.Num();
1766 Цикл — for(int32 i=1; i<NumRequiredBones; i++)
1768   Объявляет — const int32 BoneIndex = RequiredBoneIndexArray[i];
1769   Вызывает FPlatformMisc::Prefetch(SpaceBasesData + BoneIndex)
1772   Объявляет — const int32 ParentIndex = RequiredBones.GetParentBoneIndex(BoneIndex);
1773   Вызывает FPlatformMisc::Prefetch(SpaceBasesData + ParentIndex)
1775   Вызывает FTransform::Multiply(SpaceBasesData + BoneIndex, LocalTransformsData + BoneIndex, SpaceBasesData + ParentIndex)
1777   Вызывает checkSlow( MeshSpaceTransforms[BoneIndex].IsRotationNormalized() )
1778   Вызывает checkSlow( !MeshSpaceTransforms[BoneIndex].ContainsNaN() )
```

<a id="sym-1315517"></a>

## FAnimationRuntime::EnsureParentsPresent

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1787 · function

```
void FAnimationRuntime::EnsureParentsPresent(TArray<FBoneIndexType> & BoneIndices,const FReferenceSkeleton & RefSkeleton)
```

Передаёт управление RefSkeleton.EnsureParentsExist с аргументами BoneIndices. Сам вызов записан как отдельная инструкция.

AST · строки 1787–1790

```
1789 Вызывает RefSkeleton.EnsureParentsExist(BoneIndices)
```

<a id="sym-1315518"></a>

## FAnimationRuntime::ExcludeBonesWithNoParents

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1792 · function

```
void FAnimationRuntime::ExcludeBonesWithNoParents(const TArray<int32> & BoneIndices,const FReferenceSkeleton & RefSkeleton,TArray<int32> & FilteredRequiredBones)
```

AST · строки 1792–1819

```
1795 Вызывает FilteredRequiredBones.Reset(BoneIndices.Num())
1797 Цикл — for (int32 Index=0; Index<BoneIndices.Num(); Index++)
1799   Объявляет — const int32& BoneIndex = BoneIndices[Index];
1801   Если ( BoneIndex == 0 )
1803     Вызывает FilteredRequiredBones.Add(BoneIndex)
1805   Иначе
1807     Объявляет — const int32 ParentBoneIndex = RefSkeleton.GetParentIndex(BoneIndex);
1808     Если ( FilteredRequiredBones.Contains(ParentBoneIndex) )
1810       Вызывает FilteredRequiredBones.Add(BoneIndex)
1812     Иначе
1814       Вызывает UE_LOGF(LogAnimation, Warning, "ExcludeBonesWithNoParents: Filtering out bone (%ls) since parent (%ls) is missing", *RefSkeleton.GetBoneName(BoneIndex).ToString(), *RefSkeleton.GetBoneName(ParentBoneIndex).ToString())
```

<a id="sym-1315519"></a>

## FAnimationRuntime::UpdateDesiredBoneWeight

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1821 · function

```
void FAnimationRuntime::UpdateDesiredBoneWeight(const TArrayView<FPerBoneBlendWeight> SrcBoneBlendWeights,TArrayView<FPerBoneBlendWeight> TargetBoneBlendWeights,const TArrayView<float> BlendWeights)
```

AST · строки 1821–1841

```
1824 Вызывает ensure (TargetBoneBlendWeights.Num() == SrcBoneBlendWeights.Num())
1826 Вызывает FMemory::Memzero(TargetBoneBlendWeights.GetData(), TargetBoneBlendWeights.Num() * sizeof(FPerBoneBlendWeight))
1828 Цикл — for (int32 BoneIndex = 0; BoneIndex < SrcBoneBlendWeights.Num(); ++BoneIndex)
1830   Объявляет — const int32 PoseIndex = SrcBoneBlendWeights[BoneIndex].SourceIndex;
1831   Вызывает check(PoseIndex < BlendWeights.Num())
1832   Объявляет — float TargetBlendWeight = BlendWeights[PoseIndex] * SrcBoneBlendWeights[BoneIndex].BlendWeight;
1835   Если (FAnimWeight::IsRelevant(TargetBlendWeight))
1837     Записывает в TargetBoneBlendWeights[BoneIndex].SourceIndex значение PoseIndex
1838     Записывает в TargetBoneBlendWeights[BoneIndex].BlendWeight значение TargetBlendWeight
```

<a id="sym-1315520"></a>

## GetTransformFromArray

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1863 · function

```
const uint8 * GetTransformFromArray(const uint8 * BlendPoseBase,const int32 PoseIndex,const int32 BoneIndex)
```

AST · строки 1863–1868

```
1865 Объявляет — const TConstArrayView<struct FCompactPose>& BlendPoses = *reinterpret_cast<const TConstArrayView<struct FCompactPose>*>(BlendPoseBase);
1866 Объявляет — const FTransform* BlendPose = &BlendPoses[PoseIndex][FCompactPoseBoneIndex(BoneIndex)];
1867 Возвращает reinterpret_cast<const uint8*>(BlendPose)
```

<a id="sym-1315521"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1870 · function

```
void FAnimationRuntime::BlendPosesPerBoneFilter(FCompactPose & BasePose,const TConstArrayView<FCompactPose> BlendPoses,FBlendedCurve & BaseCurve,const TConstArrayView<FBlendedCurve> BlendedCurves,UE::Anim::FStackAttributeContainer & BaseAttributes,const TArrayView<UE::Anim::FStackAttributeContainer> BlendAttributes,FAnimationPoseData & OutAnimationPoseData,const TArrayView<FPerBoneBlendWeight> BoneBlendWeights,EBlendPosesPerBoneFilterFlags BlendFlags,enum ECurveBlendOption::Type CurveBlendOption)
```

AST с фрагментами · строки 1870–2419

```
1881 Вызывает SCOPE_CYCLE_COUNTER(STAT_BlendPosesPerBoneFilter)
1883 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
1884 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
1885 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
1888 Если (BlendPoses.Num() == 0)
1890   Записывает в OutPose значение BasePose
1891   Записывает в OutAttributes значение BaseAttributes
1892   Завершает вызов без значения
1895 Объявляет — const int32 NumBones = BasePose.GetNumBones();
1896 Вызывает check(BoneBlendWeights.Num() == NumBones)
1897 Вызывает check(OutPose.GetNumBones() == NumBones)
1899 Объявляет — const int32 NumPoses = BlendPoses.Num();
1900 Перебор — for (const FPerBoneBlendWeight& PerBoneBlendWeight : BoneBlendWeights)
1902   Вызывает check(PerBoneBlendWeight.SourceIndex >= 0)
1903   Вызывает check(PerBoneBlendWeight.SourceIndex < NumPoses)
1906 Перебор — for (const FCompactPose& BlendPose : BlendPoses)
1908   Вызывает check(BlendPose.GetNumBones() == NumBones)
1911 Объявляет — FBlendPosesPerBoneFilterScratchArea& ScratchArea = FBlendPosesPerBoneFilterScratchArea::Get();
1912 Объявляет — TArray<float>& MaxPoseWeights = ScratchArea.MaxPoseWeights;
1913 Вызывает MaxPoseWeights.Reset()
1914 Вызывает MaxPoseWeights.AddZeroed(NumPoses)
1916 Операция — using RotationArray = FBlendPosesPerBoneFilterScratchArea::RotationArray;
1917 Операция — using ScaleArray = FBlendPosesPerBoneFilterScratchArea::ScaleArray;
1918 Объявляет — RotationArray& SourceRotations = ScratchArea.SourceRotations;
1919 Объявляет — RotationArray& BlendRotations = ScratchArea.BlendRotations;
1920 Объявляет — RotationArray& TargetRotations = ScratchArea.TargetRotations;
1921 Объявляет — ScaleArray& SourceScales = ScratchArea.SourceScales;
1922 Объявляет — ScaleArray& BlendScales = ScratchArea.BlendScales;
1923 Объявляет — ScaleArray& TargetScales = ScratchArea.TargetScales;
1925 Объявляет — const bool bMeshSpaceRotationBlend = EnumHasAnyFlags(BlendFlags, EBlendPosesPerBoneFilterFlags::MeshSpaceRotation);
1926 Объявляет — const bool bMeshSpaceScaleBlend = EnumHasAnyFlags(BlendFlags, EBlendPosesPerBoneFilterFlags::MeshSpaceScale);
1927 Объявляет — const bool bRootSpaceRotationBlend = EnumHasAnyFlags(BlendFlags, EBlendPosesPerBoneFilterFlags::RootSpaceRotation);
1929 Если (bRootSpaceRotationBlend || bMeshSpaceRotationBlend)
1931   Вызывает SourceRotations.Reset()
1932   Вызывает SourceRotations.AddUninitialized(NumBones)
1933   Вызывает BlendRotations.Reset()
1934   Вызывает BlendRotations.AddUninitialized(NumBones)
1935   Вызывает TargetRotations.Reset()
1936   Вызывает TargetRotations.AddUninitialized(NumBones)
1939 Если (bMeshSpaceScaleBlend)
1941   Вызывает SourceScales.Reset()
1942   Вызывает SourceScales.AddUninitialized(NumBones)
1943   Вызывает BlendScales.Reset()
1944   Вызывает BlendScales.AddUninitialized(NumBones)
1945   Вызывает TargetScales.Reset()
1946   Вызывает TargetScales.AddUninitialized(NumBones)
1950 Объявляет — auto AccumulateMeshSpaceRotation = [&](int32 PoseIndex, FCompactPoseBoneIndex BoneIndex, const FQuat& ParentSourceRotation, const FQuat& ParentTargetRotation) { SourceRotations[BoneIndex] = ParentSourceRotation * BasePose[BoneIndex].GetRotation(); TargetRotations[BoneIndex] = ParentTargetRotation * BlendPoses[PoseIndex][BoneIndex].GetRotation(); };
1955 Объявляет — auto AccumulateMeshSpaceScale = [&](int32 PoseIndex, FCompactPoseBoneIndex BoneIndex, const FVector& ParentSourceScale, const FVector& ParentTargetScale) { SourceScales[BoneIndex] = ParentSourceScale * BasePose[BoneIndex].GetScale3D(); TargetScales[BoneIndex] = ParentTargetScale * BlendPoses[PoseIndex][BoneIndex].GetScale3D(); };
1963 Объявляет — auto ConvertMeshToLocalSpaceRotation = [&](FTransform& BlendAtom, FCompactPoseBoneIndex ParentIndex, FCompactPoseBoneIndex BoneIndex) { // local -> mesh -> local transformations can cause loss of precision for long bone chains, we have to normalize rotation there. FQuat LocalBlendQuat = BlendRotations[ParentIndex].Inverse() * BlendRotations[BoneIndex]; LocalBlendQuat.Normalize(); BlendAtom.SetRotation(LocalBlendQuat); };
1970 Объявляет — auto ConvertMeshToLocalSpaceScale = [&](FTransform& BlendAtom, FCompactPoseBoneIndex ParentIndex, FCompactPoseBoneIndex BoneIndex) { FVector ParentScaleInv = FTransform::GetSafeScaleReciprocal(BlendScales[ParentIndex], UE_SMALL_NUMBER); FVector LocalBlendScale = ParentScaleInv * BlendScales[BoneIndex]; BlendAtom.SetScale3D(LocalBlendScale); };
1979 Объявляет — auto LerpMeshSpaceRotation = [&](FCompactPoseBoneIndex BoneIndex, float BlendWeight) { // Fast lerp produces un-normalized quaternions, so we'll re-normalize. BlendRotations[BoneIndex] = FQuat::FastLerp(SourceRotations[BoneIndex], TargetRotations[BoneIndex], BlendWeight); BlendRotations[BoneIndex].Normalize(); };
1985 Объявляет — auto LerpMeshSpaceScale = [&](FCompactPoseBoneIndex BoneIndex, float BlendWeight) { BlendScales[BoneIndex] = FMath::Lerp(SourceScales[BoneIndex], TargetScales[BoneIndex], BlendWeight); };
1990 Объявляет — const FBoneContainer& BoneContainer = BasePose.GetBoneContainer();
1992 Если (bRootSpaceRotationBlend && bMeshSpaceScaleBlend)
1994   Перебор — for (const FCompactPoseBoneIndex BoneIndex : BasePose.ForEachBoneIndex())
1996     Объявляет — const int32 PoseIndex = BoneBlendWeights[BoneIndex.GetInt()].SourceIndex;
1997     Объявляет — const FCompactPoseBoneIndex ParentIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
1999     Если (ParentIndex != INDEX_NONE)
2001       Вызывает AccumulateMeshSpaceRotation(PoseIndex, BoneIndex, SourceRotations[ParentIndex], TargetRotations[ParentIndex])
2002       Вызывает AccumulateMeshSpaceScale(PoseIndex, BoneIndex, SourceScales[ParentIndex], TargetScales[ParentIndex])
2004     Иначе
2006       Вызывает AccumulateMeshSpaceScale(PoseIndex, BoneIndex, FVector(1.0f), FVector(1.0f))
2008       Записывает в SourceRotations[BoneIndex] значение FQuat::Identity
2009       Записывает в TargetRotations[BoneIndex] значение FQuat::Identity
2012     Объявляет — const FTransform& BaseAtom = BasePose[BoneIndex];
2013     Объявляет — const FTransform& TargetAtom = BlendPoses[PoseIndex][BoneIndex];
2014     Объявляет — FTransform BlendAtom;
2016     Объявляет — const float BlendWeight = FMath::Clamp(BoneBlendWeights[BoneIndex.GetInt()].BlendWeight, 0.f, 1.f);
2017     Записывает в MaxPoseWeights[PoseIndex] значение FMath::Max(MaxPoseWeights[PoseIndex], BlendWeight)
2019     Если (!FAnimWeight::IsRelevant(BlendWeight))
2021       Записывает в BlendAtom значение BaseAtom
2022       Записывает в BlendRotations[BoneIndex] значение SourceRotations[BoneIndex]
2023       Записывает в BlendScales[BoneIndex] значение SourceScales[BoneIndex]
2025     Иначе
2025       Если (FAnimWeight::IsFullWeight(BlendWeight))
2027         Записывает в BlendAtom значение TargetAtom
2028         Записывает в BlendRotations[BoneIndex] значение TargetRotations[BoneIndex]
2029         Записывает в BlendScales[BoneIndex] значение TargetScales[BoneIndex]
2031       Иначе
2033         Записывает в BlendAtom значение BaseAtom
2034         Вызывает BlendAtom.BlendWith(TargetAtom, BlendWeight)
2035         Вызывает LerpMeshSpaceRotation(BoneIndex, BlendWeight)
2036         Вызывает LerpMeshSpaceScale(BoneIndex, BlendWeight)
2039     Если (ParentIndex != INDEX_NONE)
2041       Вызывает ConvertMeshToLocalSpaceRotation(BlendAtom, ParentIndex, BoneIndex)
2042       Вызывает ConvertMeshToLocalSpaceScale(BlendAtom, ParentIndex, BoneIndex)
2045     Записывает в OutPose[BoneIndex] значение BlendAtom
2048 Иначе
2048   Если (bRootSpaceRotationBlend)
2050     Перебор — for (const FCompactPoseBoneIndex BoneIndex : BasePose.ForEachBoneIndex())
2052       Объявляет — const int32 PoseIndex = BoneBlendWeights[BoneIndex.GetInt()].SourceIndex;
2053       Объявляет — const FCompactPoseBoneIndex ParentIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
2055       Если (ParentIndex != INDEX_NONE)
2057         Вызывает AccumulateMeshSpaceRotation(PoseIndex, BoneIndex, SourceRotations[ParentIndex], TargetRotations[ParentIndex])
2059       Иначе
2062         Записывает в SourceRotations[BoneIndex] значение FQuat::Identity
2063         Записывает в TargetRotations[BoneIndex] значение FQuat::Identity
2066       Объявляет — const FTransform& BaseAtom = BasePose[BoneIndex];
2067       Объявляет — const FTransform& TargetAtom = BlendPoses[PoseIndex][BoneIndex];
2068       Объявляет — FTransform BlendAtom;
2070       Объявляет — const float BlendWeight = FMath::Clamp(BoneBlendWeights[BoneIndex.GetInt()].BlendWeight, 0.f, 1.f);
2071       Записывает в MaxPoseWeights[PoseIndex] значение FMath::Max(MaxPoseWeights[PoseIndex], BlendWeight)
2073       Если (!FAnimWeight::IsRelevant(BlendWeight))
2075         Записывает в BlendAtom значение BaseAtom
2076         Записывает в BlendRotations[BoneIndex] значение SourceRotations[BoneIndex]
2078       Иначе
2078         Если (FAnimWeight::IsFullWeight(BlendWeight))
2080           Записывает в BlendAtom значение TargetAtom
2081           Записывает в BlendRotations[BoneIndex] значение TargetRotations[BoneIndex]
2083         Иначе
2085           Записывает в BlendAtom значение BaseAtom
2086           Вызывает BlendAtom.BlendWith(TargetAtom, BlendWeight)
2087           Вызывает LerpMeshSpaceRotation(BoneIndex, BlendWeight)
2090       Если (ParentIndex != INDEX_NONE)
2092         Вызывает ConvertMeshToLocalSpaceRotation(BlendAtom, ParentIndex, BoneIndex)
2095       Записывает в OutPose[BoneIndex] значение BlendAtom
2099   Иначе
2099     Если (bMeshSpaceRotationBlend && bMeshSpaceScaleBlend)
2101       Ветка препроцессора — #if INTEL_ISPC
2102         Если (bAnim_BlendPosesPerBoneFilter_ISPC_Enabled)
2104           Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( OutPose.GetMutableBones().GetData(), OutPose.GetNumBones() * sizeof(FTransform))
2111           Вызывает ispc::BlendPosesPerBoneFilterScaleRotation( reinterpret_cast<ispc::FTransform*>(OutPose.GetMutableBones().GetData()), reinterpret_cast<const ispc::FTransform*>(BasePose.GetBones().GetData()), reinterpret_cast<const uint8*>(&BlendPoses), reinterpret_cast<ispc::FVector4*>(SourceRotations.GetData()), reinterpret_cast<ispc::FVector*>(SourceScales.GetData()), reinterpret_cast<ispc::FVector4*>(TargetRotations.GetData()), reinterpret_cast<ispc::FVector*>(TargetScales.GetData()), reinterpret_cast<ispc::FVector4*>(BlendRotations.GetData()), reinterpret_cast<ispc::FVector*>(BlendScales.GetData()), MaxPoseWeights.GetData(), reinterpret_cast<const ispc::FPerBoneBlendWeight*>(BoneBlendWeights.GetData()), reinterpret_cast<const int32*>(BoneContainer.GetCompactPoseParentBoneArray().GetData()), BasePose.GetNumBones())
2125         Операция — ;
2127     Иначе
2128       Фрагмент с неоднозначным синтаксисом — #endif
2130       Перебор — for (const FCompactPoseBoneIndex BoneIndex : BasePose.ForEachBoneIndex())
2132         Объявляет — const int32 PoseIndex = BoneBlendWeights[BoneIndex.GetInt()].SourceIndex;
2133         Объявляет — const FCompactPoseBoneIndex ParentIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
2135         Если (ParentIndex != INDEX_NONE)
2137           Вызывает AccumulateMeshSpaceRotation(PoseIndex, BoneIndex, SourceRotations[ParentIndex], TargetRotations[ParentIndex])
2138           Вызывает AccumulateMeshSpaceScale(PoseIndex, BoneIndex, SourceScales[ParentIndex], TargetScales[ParentIndex])
2140         Иначе
2142           Вызывает AccumulateMeshSpaceRotation(PoseIndex, BoneIndex, FQuat::Identity, FQuat::Identity)
2143           Вызывает AccumulateMeshSpaceScale(PoseIndex, BoneIndex, FVector(1.0f), FVector(1.0f))
2146         Объявляет — const FTransform& BaseAtom = BasePose[BoneIndex];
2147         Объявляет — const FTransform& TargetAtom = BlendPoses[PoseIndex][BoneIndex];
2148         Объявляет — FTransform BlendAtom;
2150         Объявляет — const float BlendWeight = FMath::Clamp(BoneBlendWeights[BoneIndex.GetInt()].BlendWeight, 0.f, 1.f);
2151         Записывает в MaxPoseWeights[PoseIndex] значение FMath::Max(MaxPoseWeights[PoseIndex], BlendWeight)
2153         Если (!FAnimWeight::IsRelevant(BlendWeight))
2155           Записывает в BlendAtom значение BaseAtom
2156           Записывает в BlendRotations[BoneIndex] значение SourceRotations[BoneIndex]
2157           Записывает в BlendScales[BoneIndex] значение SourceScales[BoneIndex]
2159         Иначе
2159           Если (FAnimWeight::IsFullWeight(BlendWeight))
2161             Записывает в BlendAtom значение TargetAtom
2162             Записывает в BlendRotations[BoneIndex] значение TargetRotations[BoneIndex]
2163             Записывает в BlendScales[BoneIndex] значение TargetScales[BoneIndex]
2165           Иначе
2167             Записывает в BlendAtom значение BaseAtom
2168             Вызывает BlendAtom.BlendWith(TargetAtom, BlendWeight)
2169             Вызывает LerpMeshSpaceRotation(BoneIndex, BlendWeight)
2170             Вызывает LerpMeshSpaceScale(BoneIndex, BlendWeight)
2173         Если (ParentIndex != INDEX_NONE)
2175           Вызывает ConvertMeshToLocalSpaceRotation(BlendAtom, ParentIndex, BoneIndex)
2176           Вызывает ConvertMeshToLocalSpaceScale(BlendAtom, ParentIndex, BoneIndex)
2179         Записывает в OutPose[BoneIndex] значение BlendAtom
```

<a id="sym-1315522"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0202

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1951 · function

```
FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0202(int32 PoseIndex, FCompactPoseBoneIndex BoneIndex, const FQuat& ParentSourceRotation, const FQuat& ParentTargetRotation)
```

Лямбда AST · строки 1951–1954

```
1950 Захват лямбды — [&]
1952 Записывает в SourceRotations[BoneIndex] значение ParentSourceRotation * BasePose[BoneIndex].GetRotation()
1953 Записывает в TargetRotations[BoneIndex] значение ParentTargetRotation * BlendPoses[PoseIndex][BoneIndex].GetRotation()
```

<a id="sym-1315523"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0302

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1956 · function

```
FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0302(int32 PoseIndex, FCompactPoseBoneIndex BoneIndex, const FVector& ParentSourceScale, const FVector& ParentTargetScale)
```

Лямбда AST · строки 1956–1959

```
1955 Захват лямбды — [&]
1957 Записывает в SourceScales[BoneIndex] значение ParentSourceScale * BasePose[BoneIndex].GetScale3D()
1958 Записывает в TargetScales[BoneIndex] значение ParentTargetScale * BlendPoses[PoseIndex][BoneIndex].GetScale3D()
```

<a id="sym-1315524"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0402

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1964 · function

```
FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0402(FTransform& BlendAtom, FCompactPoseBoneIndex ParentIndex, FCompactPoseBoneIndex BoneIndex)
```

Лямбда AST · строки 1964–1969

```
1963 Захват лямбды — [&]
1966 Объявляет — FQuat LocalBlendQuat = BlendRotations[ParentIndex].Inverse() * BlendRotations[BoneIndex];
1967 Вызывает LocalBlendQuat.Normalize()
1968 Вызывает BlendAtom.SetRotation(LocalBlendQuat)
```

<a id="sym-1315525"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0502

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1971 · function

```
FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0502(FTransform& BlendAtom, FCompactPoseBoneIndex ParentIndex, FCompactPoseBoneIndex BoneIndex)
```

Лямбда AST · строки 1971–1975

```
1970 Захват лямбды — [&]
1972 Объявляет — FVector ParentScaleInv = FTransform::GetSafeScaleReciprocal(BlendScales[ParentIndex], UE_SMALL_NUMBER);
1973 Объявляет — FVector LocalBlendScale = ParentScaleInv * BlendScales[BoneIndex];
1974 Вызывает BlendAtom.SetScale3D(LocalBlendScale)
```

<a id="sym-1315526"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0602

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1980 · function

```
FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0602(FCompactPoseBoneIndex BoneIndex, float BlendWeight)
```

Лямбда AST · строки 1980–1984

```
1979 Захват лямбды — [&]
1982 Записывает в BlendRotations[BoneIndex] значение FQuat::FastLerp(SourceRotations[BoneIndex], TargetRotations[BoneIndex], BlendWeight)
1983 Вызывает BlendRotations[BoneIndex].Normalize()
```

<a id="sym-1315527"></a>

## FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0702

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 1986 · function

```
FAnimationRuntime::BlendPosesPerBoneFilter::__anon850bb00b0702(FCompactPoseBoneIndex BoneIndex, float BlendWeight)
```

Лямбда AST · строки 1986–1988

```
1985 Захват лямбды — [&]
1987 Записывает в BlendScales[BoneIndex] значение FMath::Lerp(SourceScales[BoneIndex], TargetScales[BoneIndex], BlendWeight)
```

<a id="sym-1315528"></a>

## FAnimationRuntime::CreateMaskWeights

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2421 · function

```
void FAnimationRuntime::CreateMaskWeights(TArray<FPerBoneBlendWeight> & BoneBlendWeights,const TArray<FInputBlendPose> & BlendFilters,const USkeleton * Skeleton)
```

AST · строки 2421–2466

```
2423 Если ( Skeleton )
2425   Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
2427   Объявляет — const int32 NumBones = RefSkeleton.GetNum();
2428   Вызывает BoneBlendWeights.Reset(NumBones)
2429   Вызывает BoneBlendWeights.AddZeroed(NumBones)
2432   Цикл — for (int32 PoseIndex=0; PoseIndex<BlendFilters.Num(); ++PoseIndex)
2434     Объявляет — const FInputBlendPose& BlendPose = BlendFilters[PoseIndex];
2436     Цикл — for (int32 BranchIndex=0; BranchIndex<BlendPose.BranchFilters.Num(); ++BranchIndex)
2438       Объявляет — const FBranchFilter& BranchFilter = BlendPose.BranchFilters[BranchIndex];
2439       Объявляет — const int32 MaskBoneIndex = RefSkeleton.FindBoneIndex(BranchFilter.BoneName);
2441       Если (MaskBoneIndex != INDEX_NONE)
2444         Объявляет — const float IncreaseWeightPerDepth = (BranchFilter.BlendDepth != 0) ? (1.f/((float)BranchFilter.BlendDepth)) : 1.f;
2448         Цикл — for (int32 BoneIndex = MaskBoneIndex; BoneIndex < NumBones; ++BoneIndex)
2451           Объявляет — const int32 Depth = RefSkeleton.GetDepthBetweenBones(BoneIndex, MaskBoneIndex);
2452           Если (Depth != -1)
2455             Объявляет — FPerBoneBlendWeight& BoneBlendWeight = BoneBlendWeights[BoneIndex];
2457             Записывает в BoneBlendWeight.SourceIndex значение PoseIndex
2458             Объявляет — const float BlendIncrease = IncreaseWeightPerDepth * (float)(Depth + 1);
2459             Записывает в BoneBlendWeight.BlendWeight значение FMath::Clamp<float>(BoneBlendWeight.BlendWeight + BlendIncrease, 0.f, 1.f)
```

<a id="sym-1315529"></a>

## FAnimationRuntime::CreateMaskWeights

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2468 · function

```
void FAnimationRuntime::CreateMaskWeights(TArray<FPerBoneBlendWeight> & BoneBlendWeights,const TArray<class UBlendProfile * > & BlendMasks,const USkeleton * Skeleton)
```

AST · строки 2468–2504

```
2470 Если (Skeleton)
2472   Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
2474   Объявляет — const int32 NumBones = RefSkeleton.GetNum();
2475   Вызывает BoneBlendWeights.Reset(NumBones)
2477   Вызывает BoneBlendWeights.AddZeroed(NumBones)
2479   Цикл — for (int32 MaskIndex = 0; MaskIndex < BlendMasks.Num(); ++MaskIndex)
2481     Объявляет — const UBlendProfile* BlendMask = BlendMasks[MaskIndex];
2483     Если (!BlendMask || BlendMask->Mode != EBlendProfileMode::BlendMask)
2485       Переходит к следующей итерации — continue;
2488     Объявляет — const USkeleton* MaskSkeleton = BlendMask->OwningSkeleton;
2489     Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(MaskSkeleton, Skeleton);
2490     Цикл — for (int32 EntryIndex = 0; EntryIndex < BlendMask->GetNumBlendEntries(); EntryIndex++)
2492       Объявляет — const int32 BoneIndex = SkeletonRemapping.IsValid() ? SkeletonRemapping.GetTargetSkeletonBoneIndex(BlendMask->ProfileEntries[EntryIndex].BoneReference.BoneIndex) : BlendMask->ProfileEntries[EntryIndex].BoneReference.BoneIndex;
2493       Если (BoneBlendWeights.IsValidIndex(BoneIndex))
2496         Объявляет — FPerBoneBlendWeight& BoneBlendWeight = BoneBlendWeights[BoneIndex];
2498         Записывает в BoneBlendWeight.SourceIndex значение MaskIndex
2499         Записывает в BoneBlendWeight.BlendWeight значение BlendMask->ProfileEntries[EntryIndex].BlendScale
```

<a id="sym-1315530"></a>

## FAnimationRuntime::ConvertCSTransformToBoneSpace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2506 · function

```
void FAnimationRuntime::ConvertCSTransformToBoneSpace(const FTransform & ComponentTransform,FCSPose<FCompactPose> & MeshBases,FTransform & InOutCSBoneTM,FCompactPoseBoneIndex BoneIndex,EBoneControlSpace Space)
```

AST · строки 2506–2541

```
2508 Выбор ветви — switch( Space )
2510   Ветка BCS_WorldSpace
2512     Обновляет InOutCSBoneTM операцией *= с ComponentTransform
2513     Выходит из ближайшего цикла или switch — break;
2515   Ветка BCS_ComponentSpace
2517     Выходит из ближайшего цикла или switch — break;
2519   Ветка BCS_ParentBoneSpace
2521     Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
2522     Если (ParentIndex != INDEX_NONE)
2524       Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
2525       Вызывает InOutCSBoneTM.SetToRelativeTransform(ParentTM)
2528     Выходит из ближайшего цикла или switch — break;
2530   Ветка BCS_BoneSpace
2532     Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
2533     Вызывает InOutCSBoneTM.SetToRelativeTransform(BoneTM)
2535     Выходит из ближайшего цикла или switch — break;
2537   Ветка default
2538     Вызывает UE_LOGF(LogAnimation, Warning, "ConvertCSTransformToBoneSpace: Unknown BoneSpace %d", (int32)Space)
2539     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315531"></a>

## FAnimationRuntime::ConvertBoneSpaceTransformToCS

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2543 · function

```
void FAnimationRuntime::ConvertBoneSpaceTransformToCS(const FTransform & ComponentTransform,FCSPose<FCompactPose> & MeshBases,FTransform & InOutBoneSpaceTM,FCompactPoseBoneIndex BoneIndex,EBoneControlSpace Space)
```

AST · строки 2543–2579

```
2545 Выбор ветви — switch( Space )
2547   Ветка BCS_WorldSpace
2548     Вызывает InOutBoneSpaceTM.SetToRelativeTransform(ComponentTransform)
2549     Выходит из ближайшего цикла или switch — break;
2551   Ветка BCS_ComponentSpace
2553     Выходит из ближайшего цикла или switch — break;
2555   Ветка BCS_ParentBoneSpace
2556     Если ( BoneIndex != INDEX_NONE )
2558       Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
2559       Если ( ParentIndex != INDEX_NONE )
2561         Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
2562         Обновляет InOutBoneSpaceTM операцией *= с ParentTM
2565     Выходит из ближайшего цикла или switch — break;
2567   Ветка BCS_BoneSpace
2568     Если ( BoneIndex != INDEX_NONE )
2570       Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
2571       Обновляет InOutBoneSpaceTM операцией *= с BoneTM
2573     Выходит из ближайшего цикла или switch — break;
2575   Ветка default
2576     Вызывает UE_LOGF(LogAnimation, Warning, "ConvertBoneSpaceTransformToCS: Unknown BoneSpace %d", (int32)Space)
2577     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315532"></a>

## FAnimationRuntime::GetSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2585 · function

```
FTransform FAnimationRuntime::GetSpaceTransform(FA2Pose & Pose,int32 Index)
```

Возвращает результат индексирования Pose.Bones значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Pose.Bones.

AST · строки 2585–2588

```
2587 Возвращает Pose.Bones[Index]
```

<a id="sym-1315533"></a>

## FAnimationRuntime::GetSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2590 · function

```
FTransform FAnimationRuntime::GetSpaceTransform(FA2CSPose & Pose,int32 Index)
```

Возвращает результат Pose.GetComponentSpaceTransform с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2590–2593

```
2592 Возвращает Pose.GetComponentSpaceTransform(Index)
```

<a id="sym-1315534"></a>

## FAnimationRuntime::SetSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2595 · function

```
void FAnimationRuntime::SetSpaceTransform(FA2Pose & Pose,int32 Index,FTransform & NewTransform)
```

AST · строки 2595–2598

```
2597 Записывает в Pose.Bones[Index] значение NewTransform
```

<a id="sym-1315535"></a>

## FAnimationRuntime::SetSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2600 · function

```
void FAnimationRuntime::SetSpaceTransform(FA2CSPose & Pose,int32 Index,FTransform & NewTransform)
```

Передаёт управление Pose.SetComponentSpaceTransform с аргументами Index, NewTransform. Сам вызов записан как отдельная инструкция.

AST · строки 2600–2603

```
2602 Вызывает Pose.SetComponentSpaceTransform(Index, NewTransform)
```

<a id="sym-1315536"></a>

## FAnimationRuntime::TickBlendWeight

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2605 · function

```
void FAnimationRuntime::TickBlendWeight(float DeltaTime,float DesiredWeight,float & Weight,float & BlendTime)
```

AST · строки 2605–2633

```
2608 Если (DesiredWeight != Weight)
2610   Если (BlendTime == 0.f)
2613     Записывает в Weight значение DesiredWeight
2615   Иначе
2617     Объявляет — float WeightChangePerTime = (DesiredWeight-Weight)/BlendTime;
2618     Обновляет Weight операцией += с WeightChangePerTime*DeltaTime
2621     Если (WeightChangePerTime > 0.f)
2623       Записывает в Weight значение FMath::Clamp<float>(Weight, 0.f, DesiredWeight)
2625     Иначе
2627       Записывает в Weight значение FMath::Clamp<float>(Weight, DesiredWeight, 1.f)
2630     Обновляет BlendTime операцией -= с DeltaTime
```

<a id="sym-1315537"></a>

## FAnimationRuntime::ContainsNaN

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2637 · function

```
bool FAnimationRuntime::ContainsNaN(TArray<FBoneIndexType> & RequiredBoneIndices,FA2Pose & Pose)
```

AST · строки 2637–2649

```
2639 Цикл — for (int32 Iter = 0; Iter < RequiredBoneIndices.Num(); ++Iter)
2641   Объявляет — const int32 BoneIndex = RequiredBoneIndices[Iter];
2642   Если (Pose.Bones[BoneIndex].ContainsNaN())
2644     Возвращает true
2648 Возвращает false
```

<a id="sym-1315538"></a>

## FAnimationRuntime::GetComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2652 · function

```
FTransform FAnimationRuntime::GetComponentSpaceTransform(const FReferenceSkeleton & RefSkeleton,const TArrayView<const FTransform> & BoneSpaceTransforms,int32 BoneIndex)
```

AST · строки 2652–2675

```
2654 Если (RefSkeleton.IsValidIndex(BoneIndex))
2657   Объявляет — int32 IterBoneIndex = BoneIndex;
2658   Объявляет — FTransform CompTransform = BoneSpaceTransforms[BoneIndex];
2660   Тело цикла — do
2662     Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(IterBoneIndex);
2663     Если (ParentIndex != INDEX_NONE)
2665       Записывает в CompTransform значение CompTransform * BoneSpaceTransforms[ParentIndex]
2668     Записывает в IterBoneIndex значение ParentIndex
2660   Условие продолжения — (RefSkeleton.IsValidIndex(IterBoneIndex))
2671   Возвращает CompTransform
2674 Возвращает FTransform::Identity
```

<a id="sym-1315539"></a>

## FAnimationRuntime::GetComponentSpaceTransformRefPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2677 · function

```
FTransform FAnimationRuntime::GetComponentSpaceTransformRefPose(const FReferenceSkeleton & RefSkeleton,int32 BoneIndex)
```

AST · строки 2677–2680

```
2679 Возвращает GetComponentSpaceTransform(RefSkeleton, RefSkeleton.GetRefBonePose(), BoneIndex)
```

<a id="sym-1315540"></a>

## FAnimationRuntime::GetComponentSpaceTransformWithCache

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2682 · function

```
const FTransform & FAnimationRuntime::GetComponentSpaceTransformWithCache(const FReferenceSkeleton & RefSkeleton,const TArray<FTransform> & BoneSpaceTransforms,int32 BoneIndex,TArray<FTransform> & CachedTransforms,TArray<bool> & CachedTransformReady)
```

Границы Ctags · строки 2682–2704

```
2684 Если (!CachedTransformReady[BoneIndex])
2686   Записывает в CachedTransformReady[BoneIndex] значение true
2687   Записывает в CachedTransforms[BoneIndex] значение FTransform::Identity
2689   Если (RefSkeleton.IsValidIndex(BoneIndex))
2691     Объявляет — int32 ParentBoneIndex = RefSkeleton.GetParentIndex(BoneIndex);
2692     Если (ParentBoneIndex != INDEX_NONE)
2694       Объявляет — const FTransform& ParentComponentSpaceTransform = GetComponentSpaceTransformWithCache(RefSkeleton, BoneSpaceTransforms, ParentBoneIndex, CachedTransforms, CachedTransformReady);
2695       Записывает в CachedTransforms[BoneIndex] значение BoneSpaceTransforms[BoneIndex] * ParentComponentSpaceTransform
2697     Иначе
2699       Записывает в CachedTransforms[BoneIndex] значение BoneSpaceTransforms[BoneIndex]
2703 Возвращает CachedTransforms[BoneIndex]
```

<a id="sym-1315541"></a>

## FAnimationRuntime::FillUpComponentSpaceTransforms

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2706 · function

```
void FAnimationRuntime::FillUpComponentSpaceTransforms(const FReferenceSkeleton & RefSkeleton,const TArrayView<const FTransform> & BoneSpaceTransforms,TArray<FTransform> & ComponentSpaceTransforms)
```

AST · строки 2706–2724

```
2708 Вызывает ComponentSpaceTransforms.Reset(BoneSpaceTransforms.Num())
2709 Вызывает ComponentSpaceTransforms.AddUninitialized(BoneSpaceTransforms.Num())
2712 Цикл — for (int Index = 0; Index < ComponentSpaceTransforms.Num(); ++Index)
2714   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(Index);
2715   Если (ParentIndex != INDEX_NONE)
2717     Записывает в ComponentSpaceTransforms[Index] значение BoneSpaceTransforms[Index] * ComponentSpaceTransforms[ParentIndex]
2719   Иначе
2721     Записывает в ComponentSpaceTransforms[Index] значение BoneSpaceTransforms[Index]
```

<a id="sym-1315542"></a>

## FAnimationRuntime::MakeSkeletonRefPoseFromMesh

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2726 · function

```
void FAnimationRuntime::MakeSkeletonRefPoseFromMesh(const USkeletalMesh * InMesh,const USkeleton * InSkeleton,TArray<FTransform> & OutBoneBuffer)
```

AST · строки 2726–2750

```
2728 Вызывает check(InMesh && InSkeleton)
2730 Объявляет — const TArray<FTransform>& MeshRefPose = InMesh->GetRefSkeleton().GetRefBonePose();
2731 Объявляет — const TArray<FTransform>& SkeletonRefPose = InSkeleton->GetReferenceSkeleton().GetRefBonePose();
2732 Объявляет — const TArray<FMeshBoneInfo> & SkeletonBoneInfo = InSkeleton->GetReferenceSkeleton().GetRefBoneInfo();
2734 Вызывает OutBoneBuffer.Reset(SkeletonRefPose.Num())
2735 Вызывает OutBoneBuffer.AddUninitialized(SkeletonRefPose.Num())
2737 Цикл — for (int32 SkeletonBoneIndex = 0; SkeletonBoneIndex < SkeletonRefPose.Num(); ++SkeletonBoneIndex)
2739   Объявляет — FName SkeletonBoneName = SkeletonBoneInfo[SkeletonBoneIndex].Name;
2740   Объявляет — int32 MeshBoneIndex = InMesh->GetRefSkeleton().FindBoneIndex(SkeletonBoneName);
2741   Если (MeshBoneIndex != INDEX_NONE)
2743     Записывает в OutBoneBuffer[SkeletonBoneIndex] значение MeshRefPose[MeshBoneIndex]
2745   Иначе
2747     Записывает в OutBoneBuffer[SkeletonBoneIndex] значение FTransform::Identity
```

<a id="sym-1315543"></a>

## FAnimationRuntime::FillUpComponentSpaceTransformsRefPose

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2753 · function

```
void FAnimationRuntime::FillUpComponentSpaceTransformsRefPose(const USkeleton * Skeleton,TArray<FTransform> & ComponentSpaceTransforms)
```

AST · строки 2753–2760

```
2755 Вызывает check(Skeleton)
2757 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
2758 Объявляет — const TArray<FTransform>& ReferencePose = RefSkeleton.GetRefBonePose();
2759 Вызывает FillUpComponentSpaceTransforms(RefSkeleton, ReferencePose, ComponentSpaceTransforms)
```

<a id="sym-1315544"></a>

## FAnimationRuntime::AppendActiveMorphTargets

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2763 · function

```
void FAnimationRuntime::AppendActiveMorphTargets(const USkeletalMesh * InSkeletalMesh,const TMap<FName,float> & MorphCurveAnims,FMorphTargetWeightMap & InOutActiveMorphTargets,TArray<float> & InOutMorphTargetWeights)
```

AST · строки 2763–2841

```
2770 Если (!InSkeletalMesh)
2772   Завершает вызов без значения
2787 Если (MorphCurveAnims.IsEmpty())
2789   Завершает вызов без значения
2792 Объявляет — const int32 NumMorphTargets = InSkeletalMesh->GetMorphTargets().Num();
2793 Вызывает InOutMorphTargetWeights.SetNumZeroed(NumMorphTargets)
2795 Если (NumMorphTargets == 0)
2797   Завершает вызов без значения
2800 Объявляет — const float MorphTargetMaxBlendWeight = UE::SkeletalRender::Settings::GetMorphTargetMaxBlendWeight();
2803 Перебор — for(const TPair<FName, float>& MorphCurveAnim : MorphCurveAnims)
2805   Объявляет — const FName& CurveName = MorphCurveAnim.Key;
2806   Объявляет — const float Weight = MorphCurveAnim.Value;
2809   Объявляет — int32 SkeletalMorphIndex = INDEX_NONE;
2810   Объявляет — const UMorphTarget* Target = InSkeletalMesh->FindMorphTargetAndIndex(CurveName, SkeletalMorphIndex);
2811   Если (Target != nullptr)
2814     Объявляет — const int32* FoundMorphIndex = InOutActiveMorphTargets.Find(Target);
2817     Если (FMath::Abs(Weight) > MinMorphTargetBlendWeight)
2819       Объявляет — const float ClampedWeight = FMath::Clamp(Weight, -MorphTargetMaxBlendWeight, MorphTargetMaxBlendWeight);
2821       Если (FoundMorphIndex == nullptr)
2823         Вызывает InOutActiveMorphTargets.Add(Target, SkeletalMorphIndex)
2824         Записывает в InOutMorphTargetWeights[SkeletalMorphIndex] значение ClampedWeight
2826       Иначе
2829         Вызывает check(SkeletalMorphIndex == *FoundMorphIndex)
2830         Записывает в InOutMorphTargetWeights[SkeletalMorphIndex] значение ClampedWeight
2833     Иначе
2833       Если (FoundMorphIndex != nullptr)
2836         Вызывает check(SkeletalMorphIndex == *FoundMorphIndex)
2837         Записывает в InOutMorphTargetWeights[SkeletalMorphIndex] значение 0.f
```

<a id="sym-1315545"></a>

## FAnimationRuntime::GetStringDistance

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2843 · function

```
int32 FAnimationRuntime::GetStringDistance(const FString & First,const FString & Second)
```

AST · строки 2843–2897

```
2849 Объявляет — const int32 FirstLength = First.Len();
2850 Объявляет — const int32 SecondLength = Second.Len();
2853 Если (First == Second)
2855   Возвращает 0
2859 Если (FirstLength == 0)
2861   Возвращает SecondLength
2865 Если (SecondLength == 0)
2867   Возвращает FirstLength
2870 Объявляет — TArray<int32> PrevRow;
2871 Объявляет — TArray<int32> NextRow;
2872 Вызывает PrevRow.AddZeroed(SecondLength + 1)
2873 Вызывает NextRow.AddZeroed(SecondLength + 1)
2876 Цикл — for (int32 I = 0; I < PrevRow.Num(); ++I)
2878   Записывает в PrevRow[I] значение I
2881 Цикл — for (int32 I = 0; I < FirstLength; ++I)
2884   Записывает в NextRow[0] значение I + 1
2886   Цикл — for (int32 J = 0; J < SecondLength; ++J)
2888     Объявляет — int32 Indicator = (First[I] == Second[J]) ? 0 : 1;
2889     Записывает в NextRow[J + 1] значение FMath::Min3(NextRow[J] + 1, PrevRow[J + 1] + 1, PrevRow[J] + Indicator)
2893   Записывает в PrevRow значение NextRow
2896 Возвращает NextRow[SecondLength]
```

<a id="sym-1315546"></a>

## FAnimationRuntime::RetargetBoneTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2899 · function

```
void FAnimationRuntime::RetargetBoneTransform(const USkeleton * SourceSkeleton,const FName & RetargetSource,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FBoneContainer & RequiredBones,const bool bIsBakedAdditive)
```

AST · строки 2899–2906

```
2901 Если (SourceSkeleton)
2903   Объявляет — const TArray<FTransform>& RetargetTransforms = SourceSkeleton->GetRefLocalPoses(RetargetSource);
2904   Вызывает RetargetBoneTransform(SourceSkeleton, RetargetSource, RetargetTransforms, BoneTransform, SkeletonBoneIndex, BoneIndex, RequiredBones, bIsBakedAdditive)
```

<a id="sym-1315547"></a>

## FAnimationRuntime::GetBoneTranslationRetargetingMode

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2908 · function

```
EBoneTranslationRetargetingMode::Type FAnimationRuntime::GetBoneTranslationRetargetingMode(const bool bUseSourceRetargetModes,const int32 SourceSkeletonBoneIndex,const int32 TargetSkeletonBoneIndex,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const bool bDisableRetargeting)
```

AST · строки 2908–2920

```
2910 Если (bUseSourceRetargetModes)
2912   Возвращает (SourceSkeletonBoneIndex != INDEX_NONE) ? SourceSkeleton->GetBoneTranslationRetargetingMode(SourceSkeletonBoneIndex, bDisableRetargeting) : TargetSkeleton->GetBoneTranslationRetargetingMode(TargetSkeletonBoneIndex, bDisableRetargeting)
2916 Иначе
2918   Возвращает TargetSkeleton->GetBoneTranslationRetargetingMode(TargetSkeletonBoneIndex, bDisableRetargeting)
```

<a id="sym-1315548"></a>

## FAnimationRuntime::RetargetBoneTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2922 · function

```
void FAnimationRuntime::RetargetBoneTransform(const USkeleton * SourceSkeleton,const FName & SourceName,const TArray<FTransform> & RetargetTransforms,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FBoneContainer & RequiredBones,const bool bIsBakedAdditive)
```

AST · строки 2922–2926

```
2924 Объявляет — FBoneContainerRetargetBoneTransformContext Context(RequiredBones);
2925 Вызывает RetargetBoneTransform(SourceSkeleton, SourceName, RetargetTransforms, BoneTransform, SkeletonBoneIndex, BoneIndex, &Context, bIsBakedAdditive)
```

<a id="sym-1315549"></a>

## FAnimationRuntime::RetargetBoneTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 2928 · function

```
void FAnimationRuntime::RetargetBoneTransform(const USkeleton * SourceSkeleton,const FName & SourceName,const TArray<FTransform> & RetargetTransforms,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const FCompactPoseBoneIndex & BoneIndex,const FAnimationRuntimeRetargetBoneTransformContext * InContext,const bool bIsBakedAdditive)
```

AST · строки 2928–3059

```
2930 Вызывает check(InContext)
2931 Вызывает check(!RetargetTransforms.IsEmpty())
2932 Если (SourceSkeleton)
2935   Объявляет — constexpr bool bEvenIfUnreachable = true;
2936   Объявляет — const USkeleton* TargetSkeleton = InContext->GetSkeleton(bEvenIfUnreachable);
2937   Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
2939   Объявляет — const int32 TargetSkeletonBoneIndex = InContext->GetSkeletonBoneIndex(BoneIndex.GetInt());
2940   Объявляет — int32 SourceSkeletonBoneIndex = SkeletonBoneIndex;
2943   Если (SkeletonRemapping.IsValid() && SkeletonRemapping.RequiresReferencePoseRetarget())
2945     Объявляет — const int32 SourceIndex = SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex);
2946     Если (SourceIndex != INDEX_NONE)
2948       Записывает в SourceSkeletonBoneIndex значение SourceIndex
2949       Записывает в BoneTransform значение SkeletonRemapping.RetargetBoneTransformToTargetSkeleton(TargetSkeletonBoneIndex, BoneTransform)
2954   Объявляет — const bool bUseSourceRetargetModes = TargetSkeleton->GetUseRetargetModesFromCompatibleSkeleton();
2955   Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, InContext->IsRetargetingDisabled());
2963   Выбор ветви — switch (RetargetMode)
2965     Ветка EBoneTranslationRetargetingMode::AnimationScaled
2968       Если (RetargetTransforms.IsValidIndex(SourceSkeletonBoneIndex))
2970         Объявляет — const TArray<FTransform>& SkeletonRefPoseArray = RetargetTransforms;
2971         Объявляет — const float SourceTranslationLength = SkeletonRefPoseArray[SourceSkeletonBoneIndex].GetTranslation().Size();
2972         Если (SourceTranslationLength > UE_KINDA_SMALL_NUMBER)
2974           Объявляет — const float TargetTranslationLength = InContext->GetRefPoseTransform(BoneIndex.GetInt()).GetTranslation().Size();
2975           Вызывает BoneTransform.ScaleTranslation(TargetTranslationLength / SourceTranslationLength)
2978       Выходит из ближайшего цикла или switch — break;
2981     Ветка EBoneTranslationRetargetingMode::Skeleton
2983       Вызывает BoneTransform.SetTranslation(bIsBakedAdditive ? FVector::ZeroVector : InContext->GetRefPoseTransform(BoneIndex.GetInt()).GetTranslation())
2984       Выходит из ближайшего цикла или switch — break;
2987     Ветка EBoneTranslationRetargetingMode::AnimationRelative
2991       Если (!bIsBakedAdditive)
2993         Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = RetargetTransforms;
2994         Объявляет — const FTransform& RefPoseTransform = InContext->GetRefPoseTransform(BoneIndex.GetInt());
2997         Если (AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
2999           Объявляет — FTransform BaseTransform = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex];
3000           Если (SkeletonRemapping.RequiresReferencePoseRetarget())
3002             Записывает в BaseTransform значение SkeletonRemapping.RetargetBoneTransformToTargetSkeleton(TargetSkeletonBoneIndex, BaseTransform)
3006           Вызывает BoneTransform.SetRotation(BoneTransform.GetRotation() * BaseTransform.GetRotation().Inverse() * RefPoseTransform.GetRotation())
3007           Вызывает BoneTransform.SetTranslation(BoneTransform.GetTranslation() + (RefPoseTransform.GetTranslation() - BaseTransform.GetTranslation()))
3008           Вызывает BoneTransform.SetScale3D(BoneTransform.GetScale3D() * (RefPoseTransform.GetScale3D() * BaseTransform.GetSafeScaleReciprocal(BaseTransform.GetScale3D())))
3009           Вызывает BoneTransform.NormalizeRotation()
3011         Иначе
3013           Объявляет — static bool bLogOnce = true;
3014           Если (bLogOnce)
3016             Вызывает UE_LOGF(LogAnimation, Error, "RetargetBoneTransform: Trying to retarget an additive bone (%ls) from SourceName (%ls) with Source Skeleton (%ls) and Target Skeleton (%ls) that does not exist at RetargetTransforms Array. Please check the animation and its Base Pose Aimation and re-save them.", *SourceSkeleton->GetReferenceSkeleton().GetBoneName(SourceSkeletonBoneIndex).ToString() , *SourceName.ToString() , *SourceSkeleton->GetFullName() , *TargetSkeleton->GetFullName())
3022             Записывает в bLogOnce значение false
3026       Выходит из ближайшего цикла или switch — break;
3029     Ветка EBoneTranslationRetargetingMode::OrientAndScale
3031       Если (!bIsBakedAdditive)
3033         Объявляет — const FRetargetSourceCachedData& RetargetSourceCachedData = InContext->GetRetargetSourceCachedData(SourceName, SkeletonRemapping, RetargetTransforms);
3034         Объявляет — const TArray<FOrientAndScaleRetargetingCachedData>& OrientAndScaleDataArray = RetargetSourceCachedData.OrientAndScaleData;
3035         Объявляет — const TArray<int32>& CompactPoseIndexToOrientAndScaleIndex = RetargetSourceCachedData.CompactPoseIndexToOrientAndScaleIndex;
3038         Если ((OrientAndScaleDataArray.Num() > 0) && (CompactPoseIndexToOrientAndScaleIndex.Num() == InContext->GetNumBonesInContext()))
3040           Объявляет — const int32 OrientAndScaleIndex = CompactPoseIndexToOrientAndScaleIndex[BoneIndex.GetInt()];
3041           Если (OrientAndScaleIndex != INDEX_NONE)
3043             Объявляет — const FOrientAndScaleRetargetingCachedData& OrientAndScaleData = OrientAndScaleDataArray[OrientAndScaleIndex];
3044             Объявляет — const FVector AnimatedTranslation = BoneTransform.GetTranslation();
3047             Объявляет — const FVector NewTranslation = (AnimatedTranslation - OrientAndScaleData.SourceTranslation).IsNearlyZero(BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION) ? OrientAndScaleData.TargetTranslation : OrientAndScaleData.TranslationDeltaOrient.RotateVector(AnimatedTranslation) * OrientAndScaleData.TranslationScale;
3051             Вызывает BoneTransform.SetTranslation(NewTranslation)
3055       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315550"></a>

## FA2CSPose::AllocateLocalPoses

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3065 · function

```
void FA2CSPose::AllocateLocalPoses(const FBoneContainer & InBoneContainer,const FA2Pose & LocalPose)
```

Передаёт управление AllocateLocalPoses с аргументами InBoneContainer, LocalPose.Bones. Сам вызов записан как отдельная инструкция.

AST · строки 3065–3068

```
3067 Вызывает AllocateLocalPoses(InBoneContainer, LocalPose.Bones)
```

<a id="sym-1315551"></a>

## FA2CSPose::AllocateLocalPoses

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3070 · function

```
void FA2CSPose::AllocateLocalPoses(const FBoneContainer & InBoneContainer,const FTransformArrayA2 & LocalBones)
```

AST · строки 3070–3081

```
3072 Вызывает check( InBoneContainer.IsValid() )
3073 Записывает в BoneContainer значение &InBoneContainer
3075 Записывает в Bones значение LocalBones
3076 Вызывает ComponentSpaceFlags.Init(0, Bones.Num())
3079 Вызывает check(ComponentSpaceFlags.Num() > 0)
3080 Записывает в ComponentSpaceFlags[0] значение 1
```

<a id="sym-1315552"></a>

## FA2CSPose::IsValid

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3083 · function

```
bool FA2CSPose::IsValid() const
```

AST · строки 3083–3086

```
3085 Возвращает (BoneContainer && BoneContainer->IsValid())
```

<a id="sym-1315553"></a>

## FA2CSPose::GetParentBoneIndex

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3088 · function

```
int32 FA2CSPose::GetParentBoneIndex(const int32 BoneIndex) const
```

AST · строки 3088–3092

```
3090 Вызывает checkSlow( IsValid() )
3091 Возвращает BoneContainer->GetParentBoneIndex(BoneIndex)
```

<a id="sym-1315554"></a>

## FA2CSPose::GetComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3097 · function

```
FTransform FA2CSPose::GetComponentSpaceTransform(int32 BoneIndex)
```

AST · строки 3097–3108

```
3099 Вызывает check(Bones.IsValidIndex(BoneIndex))
3102 Если ( ComponentSpaceFlags[BoneIndex] == 0 )
3104   Вызывает CalculateComponentSpaceTransform(BoneIndex)
3107 Возвращает Bones[BoneIndex]
```

<a id="sym-1315555"></a>

## FA2CSPose::SetComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3110 · function

```
void FA2CSPose::SetComponentSpaceTransform(int32 BoneIndex,const FTransform & NewTransform)
```

AST · строки 3110–3117

```
3112 Вызывает check (Bones.IsValidIndex(BoneIndex))
3115 Записывает в Bones[BoneIndex] значение NewTransform
3116 Записывает в ComponentSpaceFlags[BoneIndex] значение 1
```

<a id="sym-1315556"></a>

## FA2CSPose::ConvertBoneToLocalSpace

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3122 · function

```
void FA2CSPose::ConvertBoneToLocalSpace(int32 BoneIndex)
```

AST · строки 3122–3139

```
3124 Вызывает checkSlow( IsValid() )
3128 Если ( BoneIndex > 0 && ComponentSpaceFlags[BoneIndex] == 1 )
3130   Объявляет — const int32 ParentIndex = BoneContainer->GetParentBoneIndex(BoneIndex);
3133   Вызывает check( ComponentSpaceFlags[ParentIndex] == 1 )
3136   Вызывает Bones[BoneIndex].SetToRelativeTransform( Bones[ParentIndex] )
3137   Записывает в ComponentSpaceFlags[BoneIndex] значение 0
```

<a id="sym-1315557"></a>

## FA2CSPose::GetLocalSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3145 · function

```
FTransform FA2CSPose::GetLocalSpaceTransform(int32 BoneIndex)
```

AST · строки 3145–3164

```
3147 Вызывает check( Bones.IsValidIndex(BoneIndex) )
3148 Вызывает checkSlow( IsValid() )
3151 Если ( ComponentSpaceFlags[BoneIndex] )
3153   Объявляет — const int32 ParentIndex = BoneContainer->GetParentBoneIndex(BoneIndex);
3154   Если (ParentIndex != INDEX_NONE)
3156     Объявляет — const FTransform ParentTransform = GetComponentSpaceTransform(ParentIndex);
3157     Объявляет — const FTransform& BoneTransform = Bones[BoneIndex];
3159     Возвращает BoneTransform.GetRelativeTransform(ParentTransform)
3163 Возвращает Bones[BoneIndex]
```

<a id="sym-1315558"></a>

## FA2CSPose::SetLocalSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3166 · function

```
void FA2CSPose::SetLocalSpaceTransform(int32 BoneIndex,const FTransform & NewTransform)
```

AST · строки 3166–3173

```
3168 Вызывает check (Bones.IsValidIndex(BoneIndex))
3171 Записывает в Bones[BoneIndex] значение NewTransform
3172 Записывает в ComponentSpaceFlags[BoneIndex] значение 0
```

<a id="sym-1315559"></a>

## FA2CSPose::CalculateComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3176 · function

```
void FA2CSPose::CalculateComponentSpaceTransform(int32 BoneIndex)
```

AST · строки 3176–3196

```
3178 Вызывает check( ComponentSpaceFlags[BoneIndex] == 0 )
3179 Вызывает checkSlow( IsValid() )
3183 Объявляет — const int32 ParentIndex = BoneContainer->GetParentBoneIndex(BoneIndex);
3186 Если ( ComponentSpaceFlags[ParentIndex] == 0 )
3189   Вызывает CalculateComponentSpaceTransform(ParentIndex)
3193 Записывает в Bones[BoneIndex] значение Bones[BoneIndex] * Bones[ParentIndex]
3194 Вызывает Bones[BoneIndex].NormalizeRotation()
3195 Записывает в ComponentSpaceFlags[BoneIndex] значение 1
```

<a id="sym-1315560"></a>

## FA2CSPose::ConvertToLocalPoses

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3198 · function

```
void FA2CSPose::ConvertToLocalPoses(FA2Pose & LocalPoses) const
```

AST · строки 3198–3223

```
3200 Вызывает checkSlow(IsValid())
3201 Записывает в LocalPoses.Bones значение Bones
3210 Цикл — for(int32 BoneIndex=ComponentSpaceFlags.Num()-1; BoneIndex>0; --BoneIndex)
3214   Объявляет — const int32 ParentIndex = BoneContainer->GetParentBoneIndex(BoneIndex);
3217   Если ( ComponentSpaceFlags[BoneIndex] )
3219     Вызывает LocalPoses.Bones[BoneIndex].SetToRelativeTransform( LocalPoses.Bones[ParentIndex] )
3220     Вызывает LocalPoses.Bones[BoneIndex].NormalizeRotation()
```

<a id="sym-1315561"></a>

## IInterpolationIndexProvider::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Private/Animation/AnimationRuntime.cpp, строка 3225 · function

```
int32 IInterpolationIndexProvider::GetPerBoneInterpolationIndex(int32 BoneIndex,const FBoneContainer & RequiredBones,const FPerBoneInterpolationData * Data) const
```

AST · строки 3225–3228

```
3227 Возвращает GetPerBoneInterpolationIndex(RequiredBones.MakeCompactPoseIndex(FMeshPoseBoneIndex(BoneIndex)), RequiredBones, Data)
```

<a id="sym-1315562"></a>

## UE::Anim::FAnimSequenceCompilingManager::Get

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 24 · function

```
FAnimSequenceCompilingManager & UE::Anim::FAnimSequenceCompilingManager::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FAnimSequenceCompilingManager Singleton;
27 Возвращает Singleton
```

<a id="sym-1315563"></a>

## UE::Anim::IAnimSequenceCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 30 · function

```
void UE::Anim::IAnimSequenceCompilingManager::FinishCompilation(TArrayView<UAnimSequence * const> InAnimSequences)
```

AST · строки 30–33

```
32 Вызывает FAnimSequenceCompilingManager::Get().FinishCompilation(InAnimSequences)
```

<a id="sym-1315564"></a>

## UE::Anim::FAnimSequenceCompilingManager::FAnimSequenceCompilingManager

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 35 · function

```
UE::Anim::FAnimSequenceCompilingManager::FAnimSequenceCompilingManager()
```

AST · строки 35–39

```
36 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(FAnimSequenceCompilingManager::GetAssetNameFormat()))
38 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FAnimSequenceCompilingManager::OnPostReachabilityAnalysis)
```

<a id="sym-1315565"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 43 · function

```
void UE::Anim::FAnimSequenceCompilingManager::FinishAllCompilation()
```

AST с фрагментами · строки 43–63

```
45 Вызывает check(IsInGameThread())
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimSequenceCompilingManager::FinishAllCompilation)
48 Если (GetNumRemainingAssets())
50   Объявляет — TArray<UAnimSequence*> PendingAnimationSequences;
51   Вызывает PendingAnimationSequences.Reserve(GetNumRemainingAssets())
53   Перебор — for (TWeakObjectPtr<UAnimSequence>& WeakAnimationSequence : RegisteredAnimSequences)
55     Если (WeakAnimationSequence.IsValid())
57       Вызывает PendingAnimationSequences.Add(WeakAnimationSequence.Get())
61   Вызывает FinishCompilation(PendingAnimationSequences)
```

<a id="sym-1315566"></a>

## UE::Anim::FAnimSequenceCompilingManager::Shutdown

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 65 · function

```
void UE::Anim::FAnimSequenceCompilingManager::Shutdown()
```

AST · строки 65–91

```
67 Если (GetNumRemainingAssets())
69   Вызывает check(IsInGameThread())
70   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimSequenceCompilingManager::Shutdown)
72   Объявляет — TArray<UAnimSequence*> PendingAnimationSequences;
73   Вызывает PendingAnimationSequences.Reserve(GetNumRemainingAssets())
75   Перебор — for (TWeakObjectPtr<UAnimSequence>& WeakAnimationSequence : RegisteredAnimSequences)
77     Если (WeakAnimationSequence.IsValid())
79       Объявляет — UAnimSequence* AnimSequence = WeakAnimationSequence.Get();
80       Если (!AnimSequence->TryCancelAsyncTasks())
82         Вызывает PendingAnimationSequences.Add(AnimSequence)
87   Вызывает FinishCompilation(PendingAnimationSequences)
90 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-1315567"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 93 · function

```
FName UE::Anim::FAnimSequenceCompilingManager::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-AnimationSequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает TEXT("UE-AnimationSequence")
```

<a id="sym-1315568"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 98 · function

```
FName UE::Anim::FAnimSequenceCompilingManager::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1315569"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 103 · function

```
FTextFormat UE::Anim::FAnimSequenceCompilingManager::GetAssetNameFormat() const
```

AST · строки 103–106

```
105 Возвращает LOCTEXT("AnimationSequenceNameFormat", "{0}|plural(one=Animation Sequence,other=Animation Sequences)")
```

<a id="sym-1315570"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 108 · function

```
TArrayView<FName> UE::Anim::FAnimSequenceCompilingManager::GetDependentTypeNames() const
```

AST · строки 108–111

```
110 Возвращает TArrayView<FName>()
```

<a id="sym-1315571"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 113 · function

```
int32 UE::Anim::FAnimSequenceCompilingManager::GetNumRemainingAssets() const
```

Возвращает результат RegisteredAnimSequences.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает RegisteredAnimSequences.Num()
```

<a id="sym-1315572"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 118 · function

```
FQueuedThreadPool * UE::Anim::FAnimSequenceCompilingManager::GetThreadPool() const
```

AST · строки 118–127

```
120 Объявляет — static FQueuedThreadPoolDynamicWrapper* GAnimationSequenceCompressionThreadPool = nullptr;
121 Если (GAnimationSequenceCompressionThreadPool == nullptr && FAssetCompilingManager::Get().GetThreadPool() != nullptr)
123   Записывает в GAnimationSequenceCompressionThreadPool значение new FQueuedThreadPoolDynamicWrapper(FAssetCompilingManager::Get().GetThreadPool(), -1, [](EQueuedWorkPriority) { return EQueuedWorkPriority::Low; })
126 Возвращает GAnimationSequenceCompressionThreadPool
```

<a id="sym-1315573"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetThreadPool::__anon917e989b0102

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 123 · function

```
UE::Anim::FAnimSequenceCompilingManager::GetThreadPool::__anon917e989b0102(EQueuedWorkPriority)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-1315574"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 129 · function

```
EQueuedWorkPriority UE::Anim::FAnimSequenceCompilingManager::GetBasePriority(const UAnimSequence * InAnimSequence) const
```

AST · строки 129–132

```
131 Возвращает EQueuedWorkPriority::Normal
```

<a id="sym-1315575"></a>

## UE::Anim::FAnimSequenceCompilingManager::AddAnimSequences

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 134 · function

```
void UE::Anim::FAnimSequenceCompilingManager::AddAnimSequences(TArrayView<UAnimSequence * const> InAnimSequences)
```

AST · строки 134–145

```
136 Вызывает check(IsInGameThread())
138 Перебор — for (UAnimSequence* AnimSequence : InAnimSequences)
140   Вызывает check(!RegisteredAnimSequences.Find(AnimSequence))
141   Вызывает RegisteredAnimSequences.Emplace(AnimSequence)
144 Вызывает TRACE_COUNTER_SET(QueuedAnimationSequenceCompilation, GetNumRemainingAssets())
```

<a id="sym-1315576"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 147 · function

```
void UE::Anim::FAnimSequenceCompilingManager::FinishCompilation(TArrayView<UAnimSequence * const> InAnimSequences)
```

AST с фрагментами · строки 147–206

```
149 Объявляет — check(IsInGameThread())
151 Объявляет — TArray<UAnimSequence*> PendingAnimationSequences;
152 Вызывает PendingAnimationSequences.Reserve(InAnimSequences.Num())
154 Перебор — for (UAnimSequence* AnimSequence : InAnimSequences)
156   Если (AnimSequence && RegisteredAnimSequences.Contains(AnimSequence))
158     Вызывает PendingAnimationSequences.Emplace(AnimSequence)
162 Если (PendingAnimationSequences.Num())
164   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimSequenceCompilingManager_FinishCompilation)
166   Операция — class FCompilableAnimationSequence: public AsyncCompilationHelpers::ICompilable { public: FCompilableAnimationSequence(UAnimSequence* InAnimSequence) : AnimSequence(InAnimSequence) { } virtual void Reschedule(FQueuedThreadPool* InThreadPool, EQueuedWorkPriority InPriority) override { AnimSequence->Reschedule(InThreadPool, InPriority); } virtual bool WaitCompletionWithTimeout(float TimeLimitSeconds) override { return AnimSequence->WaitForAsyncTasks(TimeLimitSeconds); } TStrongObjectPtr<UAnimSequence> AnimSequence; virtual FName GetName() override { return AnimSequence->GetOutermost()->GetFName(); } }
188   Объявляет — TArray<FCompilableAnimationSequence> CompilableAnimationSequences(PendingAnimationSequences);
189   Объявляет — FObjectCacheContextScope ObjectCacheScope;
190   Вызывает AsyncCompilationHelpers::FinishCompilation( [&CompilableAnimationSequences](int32 Index) -> AsyncCompilationHelpers::ICompilable& { return CompilableAnimationSequences[Index]; }, CompilableAnimationSequences.Num(), LOCTEXT("AnimationSequences", "Animation Sequences"), LogAnimation, [this](AsyncCompilationHelpers::ICompilable* Object) { UAnimSequence* AnimSequence = static_cast<FCompilableAnimationSequence*>(Object)->AnimSequence.Get(); ApplyCompilation(AnimSequence); RegisteredAnimSequences.Remove(AnimSequence); } )
203   Вызывает PostCompilation(PendingAnimationSequences)
```

<a id="sym-1315577"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::FCompilableAnimationSequence

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 169 · function

```
UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::FCompilableAnimationSequence(UAnimSequence * InAnimSequence)
```

AST · строки 169–172

```
170 Инициализирует — : AnimSequence(InAnimSequence)
171 Пустое тело функции.
```

<a id="sym-1315578"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::Reschedule

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 174 · function

```
void UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

Передаёт управление AnimSequence->Reschedule с аргументами InThreadPool, InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает AnimSequence->Reschedule(InThreadPool, InPriority)
```

<a id="sym-1315579"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::WaitCompletionWithTimeout

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 179 · function

```
bool UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::WaitCompletionWithTimeout(float TimeLimitSeconds)
```

Возвращает результат AnimSequence->WaitForAsyncTasks с аргументами TimeLimitSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает AnimSequence->WaitForAsyncTasks(TimeLimitSeconds)
```

<a id="sym-1315580"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::GetName

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 185 · function

```
FName UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::FCompilableAnimationSequence::GetName()
```

AST · строки 185–185

```
185 Возвращает AnimSequence->GetOutermost()->GetFName()
```

<a id="sym-1315581"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::__anon917e989b0202

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 191 · function

```
AsyncCompilationHelpers::ICompilable & UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::__anon917e989b0202(int32 Index)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [&CompilableAnimationSequences]
191 Возвращает CompilableAnimationSequences[Index]
```

<a id="sym-1315582"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::__anon917e989b0302

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 196 · function

```
UE::Anim::FAnimSequenceCompilingManager::FinishCompilation::__anon917e989b0302(AsyncCompilationHelpers::ICompilable* Object)
```

Лямбда AST · строки 196–200

```
195 Захват лямбды — [this]
197 Объявляет — UAnimSequence* AnimSequence = static_cast<FCompilableAnimationSequence*>(Object)->AnimSequence.Get();
198 Вызывает ApplyCompilation(AnimSequence)
199 Вызывает RegisteredAnimSequences.Remove(AnimSequence)
```

<a id="sym-1315583"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 208 · function

```
void UE::Anim::FAnimSequenceCompilingManager::FinishCompilation(TArrayView<USkeleton * const> InSkeletons)
```

AST · строки 208–223

```
210 Объявляет — TArray<UAnimSequence*> PendingAnimationSequences;
211 Перебор — for (const TWeakObjectPtr<UAnimSequence>& WeakAnimSequence : RegisteredAnimSequences)
213   Если (UAnimSequence* AnimSequence = WeakAnimSequence.GetEvenIfUnreachable())
215     Если (InSkeletons.Contains(AnimSequence->GetSkeleton()))
217       Вызывает PendingAnimationSequences.Add(AnimSequence)
222 Вызывает FinishCompilation(PendingAnimationSequences)
```

<a id="sym-1315584"></a>

## UE::Anim::FAnimSequenceCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 225 · function

```
void UE::Anim::FAnimSequenceCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 225–232

```
227 Объявляет — FObjectCacheContextScope ObjectCacheScope;
229 Вызывает ProcessAnimSequences(bLimitExecutionTime)
231 Вызывает UpdateCompilationNotification()
```

<a id="sym-1315585"></a>

## UE::Anim::FAnimSequenceCompilingManager::ProcessAnimSequences

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 234 · function

```
void UE::Anim::FAnimSequenceCompilingManager::ProcessAnimSequences(bool bLimitExecutionTime,int32 MinBatchSize)
```

AST · строки 234–280

```
236 Объявляет — const int32 NumRemaining = GetNumRemainingAssets();
238 Объявляет — const int32 MaxToProcess = bLimitExecutionTime ? FMath::Max(64, NumRemaining / 10) : INT32_MAX;
240 Объявляет — FObjectCacheContextScope ObjectCacheScope;
241 Если (NumRemaining && NumRemaining >= MinBatchSize)
243   Объявляет — TSet<UAnimSequence*> SequencesToProcess;
244   Перебор — for (TWeakObjectPtr<UAnimSequence>& AnimSequence : RegisteredAnimSequences)
246     Если (AnimSequence.IsValid())
248       Вызывает SequencesToProcess.Add(AnimSequence.Get())
253   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessAnimSequences)
255   Объявляет — TSet<TWeakObjectPtr<UAnimSequence>> AnimSequencesToPostpone;
256   Объявляет — TArray<UAnimSequence*> ProcessedAnimSequences;
257   Если (SequencesToProcess.Num())
259     Перебор — for (UAnimSequence* AnimSequence : SequencesToProcess)
261       Объявляет — const bool bHasMeshUpdateLeft = ProcessedAnimSequences.Num() <= MaxToProcess;
262       Если (bHasMeshUpdateLeft && AnimSequence->IsAsyncTaskComplete())
264         Вызывает ApplyCompilation(AnimSequence)
265         Вызывает ProcessedAnimSequences.Add(AnimSequence)
267       Иначе
269         Вызывает AnimSequencesToPostpone.Emplace(AnimSequence)
274   Записывает в RegisteredAnimSequences значение MoveTemp(AnimSequencesToPostpone)
276   Вызывает PostCompilation(ProcessedAnimSequences)
```

<a id="sym-1315586"></a>

## UE::Anim::FAnimSequenceCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 282 · function

```
void UE::Anim::FAnimSequenceCompilingManager::PostCompilation(TArrayView<UAnimSequence * const> InAnimSequences)
```

AST · строки 282–305

```
284 Если (InAnimSequences.Num())
286   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnAssetPostCompileEvent)
288   Объявляет — TArray<FAssetCompileData> AssetsData;
289   Вызывает AssetsData.Reserve(InAnimSequences.Num())
290   Вызывает check(IsInGameThread())
291   Перебор — for (UAnimSequence* AnimSequence : InAnimSequences)
294     Если (!AnimSequence->IsUnreachable())
296       Вызывает AssetsData.Emplace(AnimSequence)
300   Если (AssetsData.Num())
302     Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast(AssetsData)
```

<a id="sym-1315587"></a>

## UE::Anim::FAnimSequenceCompilingManager::ApplyCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 307 · function

```
void UE::Anim::FAnimSequenceCompilingManager::ApplyCompilation(UAnimSequence * InAnimSequence)
```

AST · строки 307–324

```
310 Если (!IsEngineExitRequested())
312   Вызывает check(IsInGameThread())
313   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCompilation)
314   Если (InAnimSequence && !InAnimSequence->IsUnreachable() && InAnimSequence->GetSkeleton() && !InAnimSequence->GetSkeleton()->IsUnreachable())
316     Вызывает InAnimSequence->FinishAsyncTasks()
318   Иначе
318     Если (InAnimSequence)
320       Вызывает UE_LOGF(LogAnimation, Display, "Failed to finish Async Animation Compression for %ls, as it is either unreachable (%i) has a null skeleton (%i) or its skeleton (%ls) is unreachable (%i)", *InAnimSequence->GetName(), InAnimSequence->IsUnreachable(), InAnimSequence->GetSkeleton() == nullptr, InAnimSequence->GetSkeleton() == nullptr ? TEXT("null") : *InAnimSequence->GetName(), InAnimSequence->GetSkeleton()->IsUnreachable())
```

<a id="sym-1315588"></a>

## UE::Anim::FAnimSequenceCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 325 · function

```
void UE::Anim::FAnimSequenceCompilingManager::UpdateCompilationNotification()
```

AST · строки 325–329

```
327 Вызывает TRACE_COUNTER_SET(QueuedAnimationSequenceCompilation, GetNumRemainingAssets())
328 Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1315589"></a>

## UE::Anim::FAnimSequenceCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.cpp, строка 331 · function

```
void UE::Anim::FAnimSequenceCompilingManager::OnPostReachabilityAnalysis()
```

AST · строки 331–367

```
333 Если (GetNumRemainingAssets())
335   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimSequenceCompilingManager::CancelUnreachableMeshes)
337   Объявляет — TArray<UAnimSequence*> PendingAnimationSequences;
338   Вызывает PendingAnimationSequences.Reserve(GetNumRemainingAssets())
340   Цикл — for (auto Iterator = RegisteredAnimSequences.CreateIterator(); Iterator; ++Iterator)
342     Если (UAnimSequence* AnimSequence = Iterator->GetEvenIfUnreachable())
344       Объявляет — const bool bAnimSequenceUnreachable = AnimSequence->IsUnreachable();
345       Объявляет — const bool bNullSkeleton = AnimSequence->GetSkeleton() == nullptr;
346       Объявляет — const bool bSkeletonUnreachable = bNullSkeleton ? true : AnimSequence->GetSkeleton()->IsUnreachable();
348       Если (bAnimSequenceUnreachable||bNullSkeleton||bSkeletonUnreachable)
350         Если (AnimSequence->TryCancelAsyncTasks())
352           Вызывает Iterator.RemoveCurrent()
354         Иначе
356           Вызывает PendingAnimationSequences.Add(AnimSequence)
359         Вызывает UE_LOGF(LogAnimation, Display, "Cancelling Async Animation Compression for %ls, as it is either unreachable (%i) has a null skeleton (%i) or its skeleton (%ls) is unreachable (%i)", *AnimSequence->GetName(), AnimSequence->IsUnreachable(), AnimSequence->GetSkeleton() == nullptr, AnimSequence->GetSkeleton() == nullptr ? TEXT("null") : *AnimSequence->GetName(), AnimSequence->GetSkeleton()->IsUnreachable())
365   Вызывает FinishCompilation(PendingAnimationSequences)
```

<a id="sym-1315590"></a>

## UE::Anim::FAnimSequenceCompilingManager::Get

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 22 · prototype

```
FAnimSequenceCompilingManager & UE::Anim::FAnimSequenceCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315562)

<a id="sym-1315591"></a>

## UE::Anim::FAnimSequenceCompilingManager::FAnimSequenceCompilingManager

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 24 · prototype

```
UE::Anim::FAnimSequenceCompilingManager::FAnimSequenceCompilingManager()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315564)

<a id="sym-1315592"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 26 · prototype

```
FName UE::Anim::FAnimSequenceCompilingManager::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315567)

<a id="sym-1315593"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 28 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315565)

<a id="sym-1315594"></a>

## UE::Anim::FAnimSequenceCompilingManager::Shutdown

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 29 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315566)

<a id="sym-1315595"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 30 · prototype

```
FName UE::Anim::FAnimSequenceCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315568)

<a id="sym-1315596"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 31 · prototype

```
FTextFormat UE::Anim::FAnimSequenceCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315569)

<a id="sym-1315597"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 32 · prototype

```
TArrayView<FName> UE::Anim::FAnimSequenceCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315570)

<a id="sym-1315598"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 33 · prototype

```
int32 UE::Anim::FAnimSequenceCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315571)

<a id="sym-1315599"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 35 · prototype

```
FQueuedThreadPool * UE::Anim::FAnimSequenceCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315572)

<a id="sym-1315600"></a>

## UE::Anim::FAnimSequenceCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 36 · prototype

```
EQueuedWorkPriority UE::Anim::FAnimSequenceCompilingManager::GetBasePriority(const UAnimSequence * InAnimSequence) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315574)

<a id="sym-1315601"></a>

## UE::Anim::FAnimSequenceCompilingManager::AddAnimSequences

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 38 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::AddAnimSequences(TArrayView<UAnimSequence * const> InAnimSequences)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315575)

<a id="sym-1315602"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 39 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::FinishCompilation(TArrayView<UAnimSequence * const> InAnimSequences)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315576)

<a id="sym-1315603"></a>

## UE::Anim::FAnimSequenceCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 40 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::FinishCompilation(TArrayView<USkeleton * const> InSkeletons)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315583)

<a id="sym-1315604"></a>

## UE::Anim::FAnimSequenceCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 43 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315584)

<a id="sym-1315605"></a>

## UE::Anim::FAnimSequenceCompilingManager::ProcessAnimSequences

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 44 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::ProcessAnimSequences(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315585)

<a id="sym-1315606"></a>

## UE::Anim::FAnimSequenceCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 46 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::PostCompilation(TArrayView<UAnimSequence * const> InAnimSequences)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315586)

<a id="sym-1315607"></a>

## UE::Anim::FAnimSequenceCompilingManager::ApplyCompilation

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 47 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::ApplyCompilation(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315587)

<a id="sym-1315608"></a>

## UE::Anim::FAnimSequenceCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 49 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315588)

<a id="sym-1315609"></a>

## UE::Anim::FAnimSequenceCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/Animation/AnimationSequenceCompiler.h, строка 51 · prototype

```
void UE::Anim::FAnimSequenceCompilingManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315589)

<a id="sym-1315610"></a>

## UAnimationSettings::UAnimationSettings

Source/Runtime/Engine/Private/Animation/AnimationSettings.cpp, строка 11 · function

```
UAnimationSettings::UAnimationSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–49

```
12 Инициализирует — : Super(ObjectInitializer) , CompressCommandletVersion(2) // Bump this up to trigger full recompression. Otherwise only new animations imported will be recompressed. , ForceRecompression(false) , bForceBelowThreshold(false) , bFirstRecompressUsingCurrentOrDefault(true) , bRaiseMaxErrorToExisting(false) , bEnablePerformanceLog(false) , bTickAnimationOnSkeletalMeshInit(true) , DefaultAttributeBlendMode(ECustomAttributeBlendType::Blend)
22 Записывает в SectionName значение TEXT("Animation")
24 Вызывает KeyEndEffectorsMatchNameArray.Add(TEXT("IK"))
25 Вызывает KeyEndEffectorsMatchNameArray.Add(TEXT("eye"))
26 Вызывает KeyEndEffectorsMatchNameArray.Add(TEXT("weapon"))
27 Вызывает KeyEndEffectorsMatchNameArray.Add(TEXT("hand"))
28 Вызывает KeyEndEffectorsMatchNameArray.Add(TEXT("attach"))
29 Вызывает KeyEndEffectorsMatchNameArray.Add(TEXT("camera"))
31 Записывает в MirrorFindReplaceExpressions значение { FMirrorFindReplaceExpression("r_", "l_", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("l_", "r_", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("R_", "L_", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("L_", "R_", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("_l", "_r", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("_r", "_l", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("_R", "_L", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("_L", "_R", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("right", "left", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("left", "right", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("Right", "Left", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("Left", "Right", EMirrorFindReplaceMethod::Prefix), FMirrorFindReplaceExpression("right", "left", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("left", "right", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("Right", "Left", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("Left", "Right", EMirrorFindReplaceMethod::Suffix), FMirrorFindReplaceExpression("([^}]*)_l_([^}]*)", "$1_r_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_r_([^}]*)", "$1_l_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_L_([^}]*)", "$1_R_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_R_([^}]*)", "$1_L_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_left_([^}]*)", "$1_right_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_right_([^}]*)", "$1_left_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_Left_([^}]*)", "$1_Right_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("([^}]*)_Right_([^}]*)", "$1_Left_$2", EMirrorFindReplaceMethod::RegularExpression), FMirrorFindReplaceExpression("((?:^[sS]pine|^[rR]oot|^[pP]elvis|^[nN]eck|^[hH]ead|^ik_hand_gun).*)", "$1", EMirrorFindReplaceMethod::RegularExpression) }
47 Записывает в DefaultFrameRate значение FFrameRate(30,1)
48 Записывает в bEnforceSupportedFrameRates значение false
```

<a id="sym-1315611"></a>

## UAnimationSettings::GetBoneCustomAttributeNamesToImport

Source/Runtime/Engine/Private/Animation/AnimationSettings.cpp, строка 51 · function

```
TArray<FString> UAnimationSettings::GetBoneCustomAttributeNamesToImport() const
```

AST · строки 51–69

```
53 Объявляет — TArray<FString> AttributeNames = { BoneTimecodeCustomAttributeNameSettings.HourAttributeName.ToString(), BoneTimecodeCustomAttributeNameSettings.MinuteAttributeName.ToString(), BoneTimecodeCustomAttributeNameSettings.SecondAttributeName.ToString(), BoneTimecodeCustomAttributeNameSettings.FrameAttributeName.ToString(), BoneTimecodeCustomAttributeNameSettings.SubframeAttributeName.ToString(), BoneTimecodeCustomAttributeNameSettings.RateAttributeName.ToString(), BoneTimecodeCustomAttributeNameSettings.TakenameAttributeName.ToString() };
63 Перебор — for (const FCustomAttributeSetting& Setting : BoneCustomAttributesNames)
65   Вызывает AttributeNames.AddUnique(Setting.Name)
68 Возвращает AttributeNames
```

<a id="sym-1315612"></a>

## UAnimationSettings::GetDefaultFrameRate

Source/Runtime/Engine/Private/Animation/AnimationSettings.cpp, строка 71 · function

```
const FFrameRate & UAnimationSettings::GetDefaultFrameRate() const
```

Границы Ctags · строки 71–75

```
73 Вызывает checkf(DefaultFrameRate.IsValid(), TEXT("Invalid default frame-rate set in Project Settings"))
74 Возвращает DefaultFrameRate
```

<a id="sym-1315613"></a>

## UAnimationSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimationSettings.cpp, строка 78 · function

```
void UAnimationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 78–108

```
80 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
82 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
84 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimationSettings, UserDefinedStructAttributes))
86   Объявляет — TArray<UScriptStruct*> NewListOfStructs;
87   Перебор — for (const TSoftObjectPtr<UUserDefinedStruct>& UserDefinedStruct : UAnimationSettings::Get()->UserDefinedStructAttributes)
89     Если (UserDefinedStruct.IsValid())
91       Вызывает NewListOfStructs.Add(UserDefinedStruct.Get())
92       Вызывает UE::Anim::AttributeTypes::RegisterNonBlendableType(UserDefinedStruct.Get())
96   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> RegisteredTypes = UE::Anim::AttributeTypes::GetRegisteredTypes();
97   Перебор — for (const TWeakObjectPtr<const UScriptStruct>& RegisteredStruct : RegisteredTypes)
99     Если (RegisteredStruct.IsValid() && RegisteredStruct->IsA<UUserDefinedStruct>())
101       Если (!NewListOfStructs.Contains(RegisteredStruct.Get()))
103         Вызывает UE::Anim::AttributeTypes::UnregisterType(RegisteredStruct.Get())
```

<a id="sym-1315614"></a>

## FLoadedAnimationChunk::CleanUpIORequest

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 24 · function

```
void FLoadedAnimationChunk::CleanUpIORequest()
```

AST · строки 24–32

```
26 Если (IORequest)
28   Вызывает IORequest->WaitCompletion()
29   Операция — delete IORequest
30   Записывает в IORequest значение nullptr
```

<a id="sym-1315615"></a>

## FStreamingAnimationData::FStreamingAnimationData

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 38 · function

```
FStreamingAnimationData::FStreamingAnimationData()
```

AST · строки 38–43

```
39 Инициализирует — : StreamableAnim(NULL) , AnimationStreamingManager(nullptr)
42 Вызывает ResetRequestedChunks()
```

<a id="sym-1315616"></a>

## FStreamingAnimationData::~FStreamingAnimationData

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 45 · function

```
FStreamingAnimationData::~FStreamingAnimationData()
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-1315617"></a>

## FStreamingAnimationData::FreeResources

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 50 · function

```
void FStreamingAnimationData::FreeResources()
```

AST · строки 50–67

```
53 Цикл — for (int32 Pass = 0; Pass < 3; Pass++)
55   Вызывает BlockTillAllRequestsFinished()
56   Если (!UpdateStreamingStatus())
58     Выходит из ближайшего цикла или switch — break;
60   Вызывает check(Pass < 2)
63 Перебор — for (FLoadedAnimationChunk& LoadedChunk : LoadedChunks)
65   Вызывает FreeLoadedChunk(LoadedChunk)
```

<a id="sym-1315618"></a>

## FStreamingAnimationData::Initialize

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 69 · function

```
bool FStreamingAnimationData::Initialize(UAnimStreamable * InStreamableAnim,FAnimationStreamingManager * InAnimationStreamingManager)
```

AST · строки 69–92

```
71 Вызывает check(InStreamableAnim && InStreamableAnim->HasRunningPlatformData())
73 Объявляет — FStreamableAnimPlatformData& RunningAnimPlatformData = InStreamableAnim->GetRunningPlatformData();
75 Если (!RunningAnimPlatformData.Chunks.Num())
77   Вызывает UE_LOGF(LogAnimation, Error, "Failed to initialize streaming animation due to lack of anim or serialized stream chunks. '%ls'", *InStreamableAnim->GetFullName())
78   Возвращает false
81 Записывает в StreamableAnim значение InStreamableAnim
82 Записывает в AnimationStreamingManager значение InAnimationStreamingManager
85 Вызывает check(LoadedChunks.Num() == 0)
86 Вызывает check(LoadedChunkIndices.Num() == 0)
88 Вызывает AddNewLoadedChunk(0, RunningAnimPlatformData.Chunks[0].CompressedAnimSequence)
89 Вызывает LoadedChunkIndices.Add(0)
91 Возвращает true
```

<a id="sym-1315619"></a>

## FStreamingAnimationData::UpdateStreamingStatus

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 94 · function

```
bool FStreamingAnimationData::UpdateStreamingStatus()
```

AST · строки 94–149

```
96 Если (!StreamableAnim)
98   Возвращает false
102 Цикл — for (int32 LoadedChunkIndex = 0; LoadedChunkIndex < LoadedChunks.Num(); ++LoadedChunkIndex)
104   Объявляет — FLoadedAnimationChunk& LoadedChunk = LoadedChunks[LoadedChunkIndex];
105   Если (LoadFailedChunks.Contains(LoadedChunk.Index))
108     Вызывает LoadedChunkIndices.Remove(LoadedChunk.Index)
111     Вызывает FreeLoadedChunk(LoadedChunk)
113     Объявляет — FScopeLock LoadedChunksLock(&LoadedChunksCritcalSection);
114     Вызывает LoadedChunks.RemoveAtSwap(LoadedChunkIndex, EAllowShrinking::No)
118 Вызывает LoadFailedChunks.Reset()
120 Объявляет — bool bHasPendingRequestInFlight = false;
122 Объявляет — TArray<uint32> IndicesToLoad;
123 Объявляет — TArray<uint32> IndicesToFree;
125 Если (HasPendingRequests(IndicesToLoad, IndicesToFree))
128   Перебор — for (FLoadedAnimationChunk& LoadedChunk : LoadedChunks)
130     Если (LoadedChunk.IORequest)
132       Объявляет — const bool bRequestFinished = LoadedChunk.IORequest->PollCompletion();
133       Обновляет bHasPendingRequestInFlight операцией |= с !bRequestFinished
134       Если (bRequestFinished)
136         Вызывает LoadedChunk.CleanUpIORequest()
141   Записывает в LoadedChunkIndices значение RequestedChunks
143   Вызывает BeginPendingRequests(IndicesToLoad, IndicesToFree)
146 Вызывает ResetRequestedChunks()
148 Возвращает bHasPendingRequestInFlight
```

<a id="sym-1315620"></a>

## FStreamingAnimationData::HasPendingRequests

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 151 · function

```
bool FStreamingAnimationData::HasPendingRequests(TArray<uint32> & IndicesToLoad,TArray<uint32> & IndicesToFree) const
```

AST · строки 151–175

```
153 Вызывает IndicesToLoad.Reset()
154 Вызывает IndicesToFree.Reset()
157 Перебор — for (uint32 NeededIndex : RequestedChunks)
159   Если (!LoadedChunkIndices.Contains(NeededIndex))
161     Вызывает IndicesToLoad.AddUnique(NeededIndex)
166 Перебор — for (uint32 CurrentIndex : LoadedChunkIndices)
168   Если (!RequestedChunks.Contains(CurrentIndex))
170     Вызывает IndicesToFree.AddUnique(CurrentIndex)
174 Возвращает IndicesToLoad.Num() > 0 || IndicesToFree.Num() > 0
```

<a id="sym-1315621"></a>

## FStreamingAnimationData::BeginPendingRequests

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 177 · function

```
void FStreamingAnimationData::BeginPendingRequests(const TArray<uint32> & IndicesToLoad,const TArray<uint32> & IndicesToFree)
```

AST с фрагментами · строки 177–236

```
179 Объявляет — TArray<uint32> FreeChunkIndices;
183 Перебор — for (uint32 Index : IndicesToFree)
185   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < LoadedChunks.Num(); ++ChunkIndex)
187     Вызывает check(Index != 0)
188     Если (LoadedChunks[ChunkIndex].Index == Index)
190       Вызывает FreeLoadedChunk(LoadedChunks[ChunkIndex])
192       Объявляет — FScopeLock LoadedChunksLock(&LoadedChunksCritcalSection);
193       Вызывает LoadedChunks.RemoveAtSwap(ChunkIndex,EAllowShrinking::No)
194       Выходит из ближайшего цикла или switch — break;
202 Объявляет — const EAsyncIOPriorityAndFlags AsyncIOPriority = AIOP_CriticalPath;
204 Перебор — for (uint32 ChunkIndex : IndicesToLoad)
206   Объявляет — const FAnimStreamableChunk& Chunk = StreamableAnim->GetRunningPlatformData().Chunks[ChunkIndex];
208   Объявляет — FCompressedAnimSequence* ExistingCompressedData = Chunk.CompressedAnimSequence;
210   Объявляет — FLoadedAnimationChunk& ChunkStorage = AddNewLoadedChunk(ChunkIndex, ExistingCompressedData);
212   Если (!ExistingCompressedData)
214     Вызывает UE_CLOGF(ChunkStorage.CompressedAnimData != nullptr, LogAnimation, Fatal, "Existing compressed data for streaming animation chunk.")
215     Вызывает UE_CLOGF(ChunkStorage.IORequest, LogAnimation, Fatal, "Streaming animation chunk already has IORequest.")
217     Объявляет — int64 ChunkSize = Chunk.BulkData.GetBulkDataSize();
218     Записывает в ChunkStorage.RequestStart значение FPlatformTime::Seconds()
219     Вызывает UE_LOGF(LogAnimation, Warning, "Anim Streaming Request Started %ls Chunk:%i At:%.3f\n", *StreamableAnim->GetName(), ChunkIndex, ChunkStorage.RequestStart)
220     Объявляет — FBulkDataIORequestCallBack AsyncFileCallBack = [this, ChunkIndex, ChunkSize](bool bWasCancelled, IBulkDataIORequest* Req) { AnimationStreamingManager->OnAsyncFileCallback(this, ChunkIndex, ChunkSize, Req, bWasCancelled); };
226     Вызывает UE_LOG(LogAnimation, Warning, TEXT("Loading Stream Anim %s Chunk:%i Length: %.3f Offset:%" INT64_FMT " Size:%" INT64_FMT " File:%s\n"), *StreamableAnim->GetName(), ChunkIndex, Chunk.SequenceLength, Chunk.BulkData.GetBulkDataOffsetInFile(), Chunk.BulkData.GetBulkDataSize(), *Chunk.BulkData.GetDebugName())
228     Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(*StreamableAnim->GetName())
229     Записывает в ChunkStorage.IORequest значение Chunk.BulkData.CreateStreamingRequest(AsyncIOPriority, &AsyncFileCallBack, nullptr)
230     Если (!ChunkStorage.IORequest)
232       Вызывает UE_LOGF(LogAnimation, Error, "Animation streaming read request failed.")
```

<a id="sym-1315622"></a>

## FStreamingAnimationData::BeginPendingRequests::__anon136b7ad10102

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 222 · function

```
FStreamingAnimationData::BeginPendingRequests::__anon136b7ad10102(bool bWasCancelled, IBulkDataIORequest* Req)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this, ChunkIndex, ChunkSize]
223 Вызывает AnimationStreamingManager->OnAsyncFileCallback(this, ChunkIndex, ChunkSize, Req, bWasCancelled)
```

<a id="sym-1315623"></a>

## FStreamingAnimationData::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 238 · function

```
bool FStreamingAnimationData::BlockTillAllRequestsFinished(float TimeLimit)
```

AST · строки 238–267

```
240 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FStreamingAnimData_BlockTillAllRequestsFinished)
241 Если (TimeLimit == 0.0f)
243   Перебор — for (FLoadedAnimationChunk& LoadedChunk : LoadedChunks)
245     Вызывает LoadedChunk.CleanUpIORequest()
248 Иначе
250   Объявляет — const double EndTime = FPlatformTime::Seconds() + TimeLimit;
251   Перебор — for (FLoadedAnimationChunk& LoadedChunk : LoadedChunks)
253     Если (LoadedChunk.IORequest)
255       Объявляет — const float ThisTimeLimit = static_cast<float>(EndTime - FPlatformTime::Seconds());
256       Если (ThisTimeLimit < .001f || // one ms is the granularity of the platform event system !LoadedChunk.IORequest->WaitCompletion(ThisTimeLimit))
259         Возвращает false
262       Вызывает LoadedChunk.CleanUpIORequest()
266 Возвращает true
```

<a id="sym-1315624"></a>

## FStreamingAnimationData::AddNewLoadedChunk

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 269 · function

```
FLoadedAnimationChunk & FStreamingAnimationData::AddNewLoadedChunk(uint32 ChunkIndex,FCompressedAnimSequence * ExistingData)
```

Границы Ctags · строки 269–279

```
271 Объявляет — FScopeLock LoadedChunksLock(&LoadedChunksCritcalSection);
272 Объявляет — int32 NewIndex = LoadedChunks.Num();
273 Вызывает LoadedChunks.AddDefaulted()
275 Записывает в LoadedChunks[NewIndex].CompressedAnimData значение ExistingData
276 Записывает в LoadedChunks[NewIndex].bOwnsCompressedData значение false
277 Записывает в LoadedChunks[NewIndex].Index значение ChunkIndex
278 Возвращает LoadedChunks[NewIndex]
```

<a id="sym-1315625"></a>

## FStreamingAnimationData::FreeLoadedChunk

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 281 · function

```
void FStreamingAnimationData::FreeLoadedChunk(FLoadedAnimationChunk & LoadedChunk)
```

AST · строки 281–299

```
283 Если (LoadedChunk.IORequest)
285   Вызывает LoadedChunk.IORequest->Cancel()
286   Вызывает LoadedChunk.IORequest->WaitCompletion()
287   Операция — delete LoadedChunk.IORequest
288   Записывает в LoadedChunk.IORequest значение nullptr
291 Если (LoadedChunk.bOwnsCompressedData)
293   Операция — delete LoadedChunk.CompressedAnimData.Load()
296 Записывает в LoadedChunk.CompressedAnimData значение NULL
297 Записывает в LoadedChunk.bOwnsCompressedData значение false
298 Записывает в LoadedChunk.Index значение 0
```

<a id="sym-1315626"></a>

## FStreamingAnimationData::ResetRequestedChunks

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 301 · function

```
void FStreamingAnimationData::ResetRequestedChunks()
```

AST · строки 301–305

```
303 Вызывает RequestedChunks.Reset()
304 Вызывает RequestedChunks.Add(0)
```

<a id="sym-1315627"></a>

## FStreamingAnimationData::GetMemorySize

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 307 · function

```
SIZE_T FStreamingAnimationData::GetMemorySize() const
```

AST · строки 307–318

```
309 Объявляет — SIZE_T CurrentSize = 0;
310 Перебор — for (const FLoadedAnimationChunk& Chunk : LoadedChunks)
312   Если (Chunk.CompressedAnimData && Chunk.bOwnsCompressedData)
314     Обновляет CurrentSize операцией += с Chunk.CompressedAnimData.Load()->GetMemorySize()
317 Возвращает CurrentSize
```

<a id="sym-1315628"></a>

## FAnimationStreamingManager::FAnimationStreamingManager

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 324 · function

```
FAnimationStreamingManager::FAnimationStreamingManager()
```

AST · строки 324–326

```
325 Пустое тело функции.
```

<a id="sym-1315629"></a>

## FAnimationStreamingManager::~FAnimationStreamingManager

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 328 · function

```
FAnimationStreamingManager::~FAnimationStreamingManager()
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-1315630"></a>

## FAnimationStreamingManager::OnAsyncFileCallback

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 332 · function

```
void FAnimationStreamingManager::OnAsyncFileCallback(FStreamingAnimationData * StreamingAnimData,int32 ChunkIndex,int64 ReadSize,IBulkDataIORequest * ReadRequest,bool bWasCancelled)
```

AST · строки 332–379

```
335 Объявляет — uint8* Mem = ReadRequest->GetReadResults();
337 Объявляет — FScopeLock Lock(&StreamingAnimData->LoadedChunksCritcalSection);
339 Объявляет — const int32 LoadedChunkIndex = StreamingAnimData->LoadedChunks.IndexOfByPredicate([ChunkIndex](const FLoadedAnimationChunk& Chunk) { return Chunk.Index == ChunkIndex; });
340 Объявляет — FLoadedAnimationChunk& ChunkStorage = StreamingAnimData->LoadedChunks[LoadedChunkIndex];
342 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
343 Объявляет — const double RequestDuration = CurrentTime - ChunkStorage.RequestStart;
345 Если (Mem)
348   Вызывает checkf(ChunkStorage.CompressedAnimData == nullptr, TEXT("Chunk storage already has data. (0x%p) ChunkIndex:%i LoadChunkIndex:%i"), ChunkStorage.CompressedAnimData.Load(), ChunkIndex, LoadedChunkIndex)
350   Объявляет — FCompressedAnimSequence* NewCompressedData = new FCompressedAnimSequence();
352   Объявляет — FMemoryView MemView(Mem, ReadSize);
353   Объявляет — FMemoryReaderView Reader(MemView);
355   Объявляет — UAnimStreamable* Anim = StreamingAnimData->StreamableAnim;
356   Вызывает NewCompressedData->SerializeCompressedData(Reader, false, Anim, Anim->GetSkeleton(), Anim->BoneCompressionSettings, Anim->CurveCompressionSettings)
358   Объявляет — const float SequenceLength = StreamingAnimData->StreamableAnim->GetRunningPlatformData().Chunks[ChunkIndex].SequenceLength;
359   Если (SequenceLength < RequestDuration)
361     Вызывает UE_LOGF(LogAnimation, Warning, "Streaming anim loading slower than needed ChunkIndex %i - Length: %.3f Load Duration:%.3f Anim:%ls\n", ChunkIndex, SequenceLength, RequestDuration, *StreamingAnimData->StreamableAnim->GetName())
364   Записывает в ChunkStorage.CompressedAnimData значение NewCompressedData
365   Записывает в ChunkStorage.bOwnsCompressedData значение true
366   Записывает в ChunkStorage.RequestStart значение -2.0
368   Вызывает UE_LOGF(LogAnimation, Log, "Request Finished %.2f\n Anim Chunk Streamed %.4f\n", CurrentTime, RequestDuration)
370   Вызывает FMemory::Free(Mem)
372 Иначе
374   Объявляет — const TCHAR* WasCancelledText = bWasCancelled ? TEXT("Yes") : TEXT("No");
375   Вызывает UE_LOGF(LogAnimation, Warning, "Streaming anim failed to load chunk: %i Load Duration:%.3f, Anim:%ls WasCancelled: %ls\n", ChunkIndex, RequestDuration, *StreamingAnimData->StreamableAnim->GetName(), WasCancelledText)
377   Вызывает StreamingAnimData->LoadFailedChunks.AddUnique(ChunkIndex)
```

<a id="sym-1315631"></a>

## FAnimationStreamingManager::OnAsyncFileCallback::__anon136b7ad10202

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 339 · function

```
FAnimationStreamingManager::OnAsyncFileCallback::__anon136b7ad10202(const FLoadedAnimationChunk& Chunk)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [ChunkIndex]
339 Возвращает Chunk.Index == ChunkIndex
```

<a id="sym-1315632"></a>

## FAnimationStreamingManager::GetMemorySizeForAnim

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 381 · function

```
SIZE_T FAnimationStreamingManager::GetMemorySizeForAnim(const UAnimStreamable * Anim)
```

AST · строки 381–394

```
383 Объявляет — SIZE_T AnimSize = 0;
385 Объявляет — FScopeLock Lock(&CriticalSection);
387 Объявляет — FStreamingAnimationData* AnimData = StreamingAnimations.FindRef(Anim);
388 Если (AnimData)
390   Возвращает AnimData->GetMemorySize()
393 Возвращает AnimSize
```

<a id="sym-1315633"></a>

## FAnimationStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 396 · function

```
void FAnimationStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST · строки 396–406

```
398 Вызывает LLM_SCOPE(ELLMTag::Animation)
400 Объявляет — FScopeLock Lock(&CriticalSection);
402 Перебор — for (TPair<UAnimStreamable*, FStreamingAnimationData*>& AnimData : StreamingAnimations)
404   Вызывает AnimData.Value->UpdateStreamingStatus()
```

<a id="sym-1315634"></a>

## FAnimationStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 408 · function

```
int32 FAnimationStreamingManager::BlockTillAllRequestsFinished(float TimeLimit,bool)
```

AST · строки 408–440

```
411 Объявляет — FScopeLock Lock(&CriticalSection);
413 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FAnimStreamingManager_BlockTillAllRequestsFinished)
414 Объявляет — int32 Result = 0;
416 Если (TimeLimit == 0.0f)
418   Перебор — for (TPair<UAnimStreamable*, FStreamingAnimationData*>& AnimPair : StreamingAnimations)
420     Вызывает AnimPair.Value->BlockTillAllRequestsFinished()
423 Иначе
425   Объявляет — const double EndTime = FPlatformTime::Seconds() + TimeLimit;
426   Перебор — for (TPair<UAnimStreamable*, FStreamingAnimationData*>& AnimPair : StreamingAnimations)
428     Объявляет — const float ThisTimeLimit = static_cast<float>(EndTime - FPlatformTime::Seconds());
429     Если (ThisTimeLimit < .001f || // one ms is the granularity of the platform event system !AnimPair.Value->BlockTillAllRequestsFinished(ThisTimeLimit))
432       Записывает в Result значение 1
433       Выходит из ближайшего цикла или switch — break;
438 Возвращает Result
```

<a id="sym-1315635"></a>

## FAnimationStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 442 · function

```
void FAnimationStreamingManager::CancelForcedResources()
```

AST · строки 442–444

```
443 Пустое тело функции.
```

<a id="sym-1315636"></a>

## FAnimationStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 446 · function

```
void FAnimationStreamingManager::NotifyLevelChange()
```

AST · строки 446–448

```
447 Пустое тело функции.
```

<a id="sym-1315637"></a>

## FAnimationStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 450 · function

```
void FAnimationStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 450–452

```
451 Пустое тело функции.
```

<a id="sym-1315638"></a>

## FAnimationStreamingManager::AddLevel

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 454 · function

```
void FAnimationStreamingManager::AddLevel(class ULevel * Level)
```

AST · строки 454–456

```
455 Пустое тело функции.
```

<a id="sym-1315639"></a>

## FAnimationStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 458 · function

```
void FAnimationStreamingManager::RemoveLevel(class ULevel * Level)
```

AST · строки 458–460

```
459 Пустое тело функции.
```

<a id="sym-1315640"></a>

## FAnimationStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 462 · function

```
void FAnimationStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

AST · строки 462–464

```
463 Пустое тело функции.
```

<a id="sym-1315641"></a>

## FAnimationStreamingManager::AddStreamingAnim

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 466 · function

```
void FAnimationStreamingManager::AddStreamingAnim(UAnimStreamable * Anim)
```

AST · строки 466–482

```
468 Объявляет — FScopeLock Lock(&CriticalSection);
469 Если (StreamingAnimations.FindRef(Anim) == nullptr)
471   Объявляет — FStreamingAnimationData* NewStreamingAnim = new FStreamingAnimationData;
472   Если (NewStreamingAnim->Initialize(Anim, this))
474     Вызывает StreamingAnimations.Add(Anim, NewStreamingAnim)
476   Иначе
479     Операция — delete NewStreamingAnim
```

<a id="sym-1315642"></a>

## FAnimationStreamingManager::RemoveStreamingAnim

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 484 · function

```
bool FAnimationStreamingManager::RemoveStreamingAnim(UAnimStreamable * Anim)
```

AST · строки 484–498

```
486 Объявляет — FScopeLock Lock(&CriticalSection);
487 Объявляет — FStreamingAnimationData* AnimData = StreamingAnimations.FindRef(Anim);
488 Если (AnimData)
490   Вызывает StreamingAnimations.Remove(Anim)
493   Вызывает AnimData->FreeResources()
494   Операция — delete AnimData
495   Возвращает true
497 Возвращает false
```

<a id="sym-1315643"></a>

## FAnimationStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Private/Animation/AnimationStreaming.cpp, строка 500 · function

```
const FCompressedAnimSequence * FAnimationStreamingManager::GetLoadedChunk(const UAnimStreamable * Anim,uint32 ChunkIndex,bool bTrackAsRequested) const
```

AST · строки 500–543

```
503 Если (SpoofFailedAnimationChunkLoad > 0)
505   Возвращает nullptr
509 Объявляет — FScopeLock MapLock(&CriticalSection);
511 Объявляет — FStreamingAnimationData* AnimData = StreamingAnimations.FindRef(Anim);
512 Если (AnimData)
514   Если (bTrackAsRequested)
516     Вызывает AnimData->RequestedChunks.AddUnique(ChunkIndex)
517     Вызывает AnimData->RequestedChunks.AddUnique((ChunkIndex + 1) % Anim->GetRunningPlatformData().Chunks.Num())
520   Если (AnimData->LoadedChunkIndices.Contains(ChunkIndex))
522     Если (const FLoadedAnimationChunk* Chunk = Algo::FindBy(AnimData->LoadedChunks, ChunkIndex, &FLoadedAnimationChunk::Index))
524       Если (Chunk->CompressedAnimData == nullptr)
526         Объявляет — const double RequestTimer = Chunk->RequestStart < 0.f ? Chunk->RequestStart : FPlatformTime::Seconds() - Chunk->RequestStart;
527         Вызывает UE_LOGF(LogAnimation, Warning, "No Animation Data for loaded chunk: %i, Anim: %ls Request timer : %.3f", ChunkIndex, *Anim->GetFullName(), RequestTimer)
529       Возвращает Chunk->CompressedAnimData
531     Иначе
533       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find requested Chunk: %i, Anim: %ls - Is in LoadedChunkIndices however", ChunkIndex, *Anim->GetFullName())
536   Иначе
538     Вызывает UE_LOGF(LogAnimation, Warning, "Requested Previously Unknown Chunk: %i, Anim: %ls", ChunkIndex, *Anim->GetFullName())
542 Возвращает nullptr
```

<a id="sym-1315644"></a>

## FAnimationUtils::BuildSkeletonMetaData

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 27 · function

```
void FAnimationUtils::BuildSkeletonMetaData(USkeleton * Skeleton,TArray<FBoneData> & OutBoneData)
```

AST · строки 27–178

```
30 Объявляет — bool bEnableLogging = false;
38 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
39 Объявляет — const TArray<FTransform> & SkeletonRefPose = Skeleton->GetRefLocalPoses();
40 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
43 Вызывает OutBoneData.Empty()
44 Вызывает OutBoneData.AddZeroed( NumBones )
46 Объявляет — const TArray<FString>& KeyEndEffectorsMatchNameArray = UAnimationSettings::Get()->KeyEndEffectorsMatchNameArray;
48 Цикл — for (int32 BoneIndex = 0 ; BoneIndex<NumBones; ++BoneIndex )
50   Объявляет — FBoneData& BoneData = OutBoneData[BoneIndex];
53   Объявляет — const FTransform& SrcTransform = SkeletonRefPose[BoneIndex];
55   Вызывает ensure(!SrcTransform.ContainsNaN())
56   Вызывает ensure(SrcTransform.IsRotationNormalized())
58   Записывает в BoneData.Orientation значение SrcTransform.GetRotation()
59   Записывает в BoneData.Position значение (FVector3f)SrcTransform.GetTranslation()
60   Записывает в BoneData.Scale значение (FVector3f)SrcTransform.GetScale3D()
61   Записывает в BoneData.Name значение RefSkeleton.GetBoneName(BoneIndex)
63   Если ( BoneIndex > 0 )
66     Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
67     Вызывает BoneData.BonesToRoot.Add( ParentIndex )
68     Цикл с условием — while ( ParentIndex > 0 )
70       Записывает в ParentIndex значение RefSkeleton.GetParentIndex(ParentIndex)
71       Вызывает BoneData.BonesToRoot.Add( ParentIndex )
76   Записывает в BoneData.bHasSocket значение false
78   Цикл — for(int32 SocketIndex=0; SocketIndex<Skeleton->Sockets.Num(); SocketIndex++)
80     Объявляет — USkeletalMeshSocket* Socket = Skeleton->Sockets[SocketIndex];
81     Если ( Socket && Socket->BoneName == RefSkeleton.GetBoneName(BoneIndex) )
83       Записывает в BoneData.bHasSocket значение true
84       Выходит из ближайшего цикла или switch — break;
90 Цикл — for(int32 BoneIndex = 1; BoneIndex < OutBoneData.Num(); ++BoneIndex)
92   Объявляет — const int32 ParentIndex = OutBoneData[BoneIndex].GetParent();
93   Если (OutBoneData.IsValidIndex(ParentIndex))
95     Вызывает OutBoneData[ParentIndex].Children.Add(BoneIndex)
100 Если ( bEnableLogging )
102   Вызывает UE_LOGF(LogAnimationCompression, Log, "Enumerate End Effectors for %ls", *Skeleton->GetFName().ToString())
104 Цикл — for ( int32 BoneIndex = 0 ; BoneIndex < OutBoneData.Num() ; ++BoneIndex )
106   Объявляет — FBoneData& BoneData = OutBoneData[BoneIndex];
107   Если ( BoneData.IsEndEffector() )
110     Вызывает BoneData.EndEffectors.Add( BoneIndex )
112     Цикл — for ( int32 i = 0 ; i < BoneData.BonesToRoot.Num() ; ++i )
114       Объявляет — const int32 AncestorIndex = BoneData.BonesToRoot[i];
115       Вызывает OutBoneData[AncestorIndex].EndEffectors.Add( BoneIndex )
118     Цикл — for(int32 MatchIndex=0; MatchIndex<KeyEndEffectorsMatchNameArray.Num(); MatchIndex++)
121       Объявляет — FString BoneString(BoneData.Name.ToString());
122       Если ( BoneString.Contains(KeyEndEffectorsMatchNameArray[MatchIndex]) )
124         Записывает в BoneData.bKeyEndEffector значение true
125         Выходит из ближайшего цикла или switch — break;
128     Если ( bEnableLogging )
130       Вызывает UE_LOGF(LogAnimationCompression, Log, "\t %ls bKeyEndEffector: %d", *BoneData.Name.ToString(), BoneData.bKeyEndEffector)
134 Ветка препроцессора — #if 0
135   Вызывает UE_LOGF(LogAnimationCompression, Log, "====END EFFECTORS:" )
136   Объявляет — int32 NumEndEffectors = 0;
137   Цикл — for ( int32 BoneIndex = 0 ; BoneIndex < OutBoneData.Num() ; ++BoneIndex )
139     Объявляет — const FBoneData& BoneData = OutBoneData(BoneIndex);
140     Если ( BoneData.IsEndEffector() )
142       Объявляет — FString Message( FString::Printf(TEXT("%s(%i): "), *BoneData.Name, BoneData.GetDepth()) );
143       Цикл — for ( int32 i = 0 ; i < BoneData.BonesToRoot.Num() ; ++i )
145         Объявляет — const int32 AncestorIndex = BoneData.BonesToRoot(i);
146         Обновляет Message операцией += с FString::Printf( TEXT("%s "), *OutBoneData(AncestorIndex).Name )
148       Вызывает UE_LOG(LogAnimation, Log, *Message )
149       Операция — ++NumEndEffectors
152   Вызывает UE_LOGF(LogAnimationCompression, Log, "====NUM EFFECTORS %i(%i)", NumEndEffectors, OutBoneData(0).Children.Num() )
153   Вызывает UE_LOGF(LogAnimationCompression, Log, "====NON END EFFECTORS:" )
154   Цикл — for ( int32 BoneIndex = 0 ; BoneIndex < OutBoneData.Num() ; ++BoneIndex )
156     Объявляет — const FBoneData& BoneData = OutBoneData(BoneIndex);
157     Если ( !BoneData.IsEndEffector() )
159       Объявляет — FString Message( FString::Printf(TEXT("%s(%i): "), *BoneData.Name, BoneData.GetDepth()) );
160       Обновляет Message операцией += с TEXT("Children: ")
161       Цикл — for ( int32 i = 0 ; i < BoneData.Children.Num() ; ++i )
163         Объявляет — const int32 ChildIndex = BoneData.Children(i);
164         Обновляет Message операцией += с FString::Printf( TEXT("%s "), *OutBoneData(ChildIndex).Name )
166       Обновляет Message операцией += с TEXT("  EndEffectors: ")
167       Цикл — for ( int32 i = 0 ; i < BoneData.EndEffectors.Num() ; ++i )
169         Объявляет — const int32 EndEffectorIndex = BoneData.EndEffectors(i);
170         Обновляет Message операцией += с FString::Printf( TEXT("%s "), *OutBoneData(EndEffectorIndex).Name )
171         Вызывает check( OutBoneData(EndEffectorIndex).IsEndEffector() )
173       Вызывает UE_LOG(LogAnimationCompression, Log, *Message )
176   Вызывает UE_LOGF(LogAnimationCompression, Log, "===================" )
```

<a id="sym-1315645"></a>

## FAnimationUtils::BuildComponentSpaceTransform

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 183 · function

```
void FAnimationUtils::BuildComponentSpaceTransform(FTransform & OutTransform,int32 BoneIndex,const TArray<FTransform> & BoneSpaceTransforms,const TArray<FBoneData> & BoneData)
```

AST · строки 183–210

```
189 Записывает в OutTransform значение BoneSpaceTransforms[0]
191 Если (BoneIndex > 0)
193   Объявляет — const FBoneData& Bone = BoneData[BoneIndex];
195   Вызывает checkSlow((Bone.BonesToRoot.Num() - 1) == 0)
198   Цикл — for (int32 i = Bone.BonesToRoot.Num()-2; i >=0; --i)
200     Объявляет — const int32 AncestorIndex = Bone.BonesToRoot[i];
201     Вызывает ensure(AncestorIndex != INDEX_NONE)
202     Записывает в OutTransform значение BoneSpaceTransforms[AncestorIndex] * OutTransform
203     Вызывает OutTransform.NormalizeRotation()
207   Записывает в OutTransform значение BoneSpaceTransforms[BoneIndex] * OutTransform
208   Вызывает OutTransform.NormalizeRotation()
```

<a id="sym-1315646"></a>

## FAnimationUtils::GetAnimTrackIndexForSkeletonBone

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 212 · function

```
int32 FAnimationUtils::GetAnimTrackIndexForSkeletonBone(const int32 InSkeletonBoneIndex,const TArray<FTrackToSkeletonMap> & TrackToSkelMap)
```

AST · строки 212–218

```
214 Возвращает TrackToSkelMap.IndexOfByPredicate([&](const FTrackToSkeletonMap& TrackToSkel) { return TrackToSkel.BoneTreeIndex == InSkeletonBoneIndex; })
```

<a id="sym-1315647"></a>

## FAnimationUtils::GetAnimTrackIndexForSkeletonBone::__anon0304ccf80102

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 215 · function

```
FAnimationUtils::GetAnimTrackIndexForSkeletonBone::__anon0304ccf80102(const FTrackToSkeletonMap& TrackToSkel)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [&]
216 Возвращает TrackToSkel.BoneTreeIndex == InSkeletonBoneIndex
```

<a id="sym-1315648"></a>

## FAnimationUtils::ComputeCompressionError

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 230 · function

```
void FAnimationUtils::ComputeCompressionError(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & CompressedData,AnimationErrorStats & ErrorStats)
```

AST · строки 230–388

```
232 Записывает в ErrorStats.AverageError значение 0.0f
233 Записывает в ErrorStats.MaxError значение 0.0f
234 Записывает в ErrorStats.MaxErrorBone значение 0
235 Записывает в ErrorStats.MaxErrorTime значение 0.0f
236 Объявляет — int32 MaxErrorTrack = -1;
238 Если (CompressedData.AnimData != nullptr && CompressedData.AnimData->CompressedNumberOfKeys > 0)
240   Объявляет — const bool bCanUseCompressedData = CompressedData.AnimData->IsValid();
241   Если (!bCanUseCompressedData)
244     Завершает вызов без значения
247   Объявляет — const int32 NumBones = CompressibleAnimData.BoneData.Num();
249   Объявляет — float ErrorCount = 0.0f;
250   Объявляет — float ErrorTotal = 0.0f;
252   Объявляет — const TArray<FTransform>& RefPose = CompressibleAnimData.RefLocalPoses;
254   Объявляет — TArray<FTransform> RawTransforms;
255   Объявляет — TArray<FTransform> NewTransforms;
256   Вызывает RawTransforms.AddZeroed(NumBones)
257   Вызывает NewTransforms.AddZeroed(NumBones)
261   Операция — struct FCachedBoneIndexData { int32 TrackIndex; int32 ParentIndex; }
266   Объявляет — TArray<FCachedBoneIndexData> CachedBoneIndexData;
267   Вызывает CachedBoneIndexData.AddZeroed(NumBones)
268   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
270     Объявляет — FCachedBoneIndexData& BoneIndexData = CachedBoneIndexData[BoneIndex];
271     Записывает в BoneIndexData.TrackIndex значение GetAnimTrackIndexForSkeletonBone(BoneIndex, CompressibleAnimData.TrackToSkeletonMapTable)
272     Записывает в BoneIndexData.ParentIndex значение CompressibleAnimData.RefSkeleton.GetParentIndex(BoneIndex)
276   Цикл — for (int32 BoneIndex = 1; BoneIndex < NumBones; ++BoneIndex)
278     Объявляет — const FCachedBoneIndexData& BoneIndexData = CachedBoneIndexData[BoneIndex];
279     Вызывает check(BoneIndexData.ParentIndex != INDEX_NONE)
280     Вызывает check(BoneIndexData.ParentIndex < BoneIndex)
283   Объявляет — const FTransform EndEffectorDummyBoneSocket(FQuat::Identity, FVector(END_EFFECTOR_DUMMY_BONE_LENGTH_SOCKET));
284   Объявляет — const FTransform EndEffectorDummyBone(FQuat::Identity, FVector(END_EFFECTOR_DUMMY_BONE_LENGTH));
286   Объявляет — FAnimSequenceDecompressionContext DecompContext(CompressibleAnimData.SampledFrameRate, CompressibleAnimData.GetNumberOfFrames(), CompressibleAnimData.Interpolation, CompressibleAnimData.AnimFName, *CompressedData.AnimData, RefPose, CompressibleAnimData.TrackToSkeletonMapTable, nullptr, CompressibleAnimData.bIsValidAdditive, CompressibleAnimData.AdditiveType);
289   Объявляет — const TArray<FBoneData>& BoneData = CompressibleAnimData.BoneData;
291   Цикл — for (int32 KeyIndex = 0; KeyIndex< CompressedData.AnimData->CompressedNumberOfKeys; KeyIndex++)
293     Объявляет — const double Time = CompressibleAnimData.SampledFrameRate.AsSeconds(KeyIndex);
294     Вызывает DecompContext.Seek(Time)
297     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
299       Объявляет — const FCachedBoneIndexData& BoneIndexData = CachedBoneIndexData[BoneIndex];
300       Если (BoneIndexData.TrackIndex == INDEX_NONE)
303         Объявляет — const FTransform& RefPoseTransform = RefPose[BoneIndex];
304         Записывает в RawTransforms[BoneIndex] значение RefPoseTransform
305         Записывает в NewTransforms[BoneIndex] значение RefPoseTransform
307       Иначе
313         Если (CompressibleAnimData.bIsValidAdditive)
315           Объявляет — const FTransform& RefPoseTransform = RefPose[BoneIndex];
316           Записывает в RawTransforms[BoneIndex] значение RefPoseTransform
317           Записывает в NewTransforms[BoneIndex] значение RefPoseTransform
319           Объявляет — FTransform AdditiveRawTransform;
320           Объявляет — FTransform AdditiveNewTransform;
321           Вызывает FAnimationUtils::ExtractTransformFromTrack(CompressibleAnimData.RawAnimationData[BoneIndexData.TrackIndex], Time, CompressibleAnimData.NumberOfKeys, CompressibleAnimData.SequenceLength, CompressibleAnimData.Interpolation, AdditiveRawTransform)
322           Вызывает CompressedData.Codec->DecompressBone(DecompContext, BoneIndexData.TrackIndex, AdditiveNewTransform)
324           Объявляет — const ScalarRegister VBlendWeight(1.f);
325           Вызывает RawTransforms[BoneIndex].AccumulateWithAdditiveScale(AdditiveRawTransform, VBlendWeight)
326           Вызывает NewTransforms[BoneIndex].AccumulateWithAdditiveScale(AdditiveNewTransform, VBlendWeight)
328         Иначе
330           Вызывает FAnimationUtils::ExtractTransformFromTrack(CompressibleAnimData.RawAnimationData[BoneIndexData.TrackIndex], Time, CompressibleAnimData.NumberOfKeys, CompressibleAnimData.SequenceLength, CompressibleAnimData.Interpolation, RawTransforms[BoneIndex])
331           Вызывает CompressedData.Codec->DecompressBone(DecompContext, BoneIndexData.TrackIndex, NewTransforms[BoneIndex])
335       Вызывает ensure(!RawTransforms[BoneIndex].ContainsNaN())
336       Вызывает ensure(!NewTransforms[BoneIndex].ContainsNaN())
339       Если (BoneIndex > 0)
341         Обновляет RawTransforms[BoneIndex] операцией *= с RawTransforms[BoneIndexData.ParentIndex]
342         Обновляет NewTransforms[BoneIndex] операцией *= с NewTransforms[BoneIndexData.ParentIndex]
346       Если (BoneData[BoneIndex].IsEndEffector())
349         Если (BoneData[BoneIndex].bHasSocket || BoneData[BoneIndex].bKeyEndEffector)
351           Записывает в RawTransforms[BoneIndex] значение EndEffectorDummyBoneSocket * RawTransforms[BoneIndex]
352           Записывает в NewTransforms[BoneIndex] значение EndEffectorDummyBoneSocket * NewTransforms[BoneIndex]
354         Иначе
356           Записывает в RawTransforms[BoneIndex] значение EndEffectorDummyBone * RawTransforms[BoneIndex]
357           Записывает в NewTransforms[BoneIndex] значение EndEffectorDummyBone * NewTransforms[BoneIndex]
362       Вызывает RawTransforms[BoneIndex].NormalizeRotation()
363       Вызывает NewTransforms[BoneIndex].NormalizeRotation()
365       Если (BoneData[BoneIndex].IsEndEffector())
367         Объявляет — float Error = (RawTransforms[BoneIndex].GetLocation() - NewTransforms[BoneIndex].GetLocation()).Size();
369         Обновляет ErrorTotal операцией += с Error
370         Обновляет ErrorCount операцией += с 1.0f
372         Если (Error > ErrorStats.MaxError)
374           Записывает в ErrorStats.MaxError значение Error
375           Записывает в ErrorStats.MaxErrorBone значение BoneIndex
376           Записывает в MaxErrorTrack значение BoneIndexData.TrackIndex
377           Записывает в ErrorStats.MaxErrorTime значение Time
383   Если (ErrorCount > 0.0f)
385     Записывает в ErrorStats.AverageError значение ErrorTotal / ErrorCount
```

<a id="sym-1315649"></a>

## FAnimationUtils::GetForcedRecompressionSetting

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 397 · function

```
bool FAnimationUtils::GetForcedRecompressionSetting()
```

AST · строки 397–404

```
400 Объявляет — bool ForcedRecompressionSetting = false;
401 Вызывает GConfig->GetBool( TEXT("AnimationCompression"), TEXT("ForceRecompression"), (bool&)ForcedRecompressionSetting, GEngineIni )
403 Возвращает ForcedRecompressionSetting
```

<a id="sym-1315650"></a>

## GetBindPoseAtom

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 406 · function

```
void GetBindPoseAtom(FTransform & OutBoneAtom,int32 BoneIndex,USkeleton * Skeleton)
```

AST · строки 406–412

```
408 Записывает в OutBoneAtom значение Skeleton->GetRefLocalPoses()[BoneIndex]
```

<a id="sym-1315651"></a>

## FAnimationUtils::GetDefaultAnimSequenceOuter

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 419 · function

```
UObject * FAnimationUtils::GetDefaultAnimSequenceOuter(UAnimSet * InAnimSet,bool bCreateIfNotFound)
```

AST · строки 419–454

```
421 Вызывает check( InAnimSet )
423 Ветка препроцессора — #if WITH_EDITORONLY_DATA
424   Цикл — for(int32 i=0; i<InAnimSet->Sequences.Num(); i++)
426     Объявляет — UAnimSequence* TestAnimSeq = InAnimSet->Sequences[i];
428     Если ( TestAnimSeq && TestAnimSeq->GetOuter() != InAnimSet && TestAnimSeq->GetOutermost() == InAnimSet->GetOutermost() )
430       Возвращает TestAnimSeq->GetOuter()
436 Если ( bCreateIfNotFound )
439   Вызывает check(GIsEditor)
441   Объявляет — UPackage* AnimSetPackage = InAnimSet->GetOutermost();
443   Вызывает AnimSetPackage->FullyLoad()
446   Объявляет — FString NewPackageString = FString::Printf(TEXT("%s.%s_Group"), *AnimSetPackage->GetFName().ToString(), *InAnimSet->GetFName().ToString());
447   Объявляет — UPackage* NewPackage = CreatePackage( *NewPackageString );
450   Возвращает NewPackage
453 Возвращает nullptr
```

<a id="sym-1315652"></a>

## FAnimationUtils::GetAnimationCompressionFormatString

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 463 · function

```
FString FAnimationUtils::GetAnimationCompressionFormatString(AnimationCompressionFormat InFormat)
```

AST · строки 463–486

```
465 Выбор ветви — switch(InFormat)
467   Ветка ACF_None
468     Возвращает FString("ACF_None")
469   Ветка ACF_Float96NoW
470     Возвращает FString("ACF_Float96NoW")
471   Ветка ACF_Fixed48NoW
472     Возвращает FString("ACF_Fixed48NoW")
473   Ветка ACF_IntervalFixed32NoW
474     Возвращает FString("ACF_IntervalFixed32NoW")
475   Ветка ACF_Fixed32NoW
476     Возвращает FString("ACF_Fixed32NoW")
477   Ветка ACF_Float32NoW
478     Возвращает FString("ACF_Float32NoW")
479   Ветка ACF_Identity
480     Возвращает FString("ACF_Identity")
481   Ветка default
482     Вызывает UE_LOGF(LogAnimationCompression, Warning, "AnimationCompressionFormat was not found:  %i", static_cast<int32>(InFormat) )
485 Возвращает FString("Unknown")
```

<a id="sym-1315653"></a>

## FAnimationUtils::GetAnimationKeyFormatString

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 494 · function

```
FString FAnimationUtils::GetAnimationKeyFormatString(AnimationKeyFormat InFormat)
```

AST · строки 494–509

```
496 Выбор ветви — switch(InFormat)
498   Ветка AKF_ConstantKeyLerp
499     Возвращает FString("AKF_ConstantKeyLerp")
500   Ветка AKF_VariableKeyLerp
501     Возвращает FString("AKF_VariableKeyLerp")
502   Ветка AKF_PerTrackCompression
503     Возвращает FString("AKF_PerTrackCompression")
504   Ветка default
505     Вызывает UE_LOGF(LogAnimationCompression, Warning, "AnimationKeyFormat was not found:  %i", static_cast<int32>(InFormat) )
508 Возвращает FString("Unknown")
```

<a id="sym-1315654"></a>

## FAnimationUtils::CalculateTrackHeights

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 523 · function

```
void FAnimationUtils::CalculateTrackHeights(const FCompressibleAnimData & CompressibleAnimData,int32 NumTracks,TArray<int32> & TrackHeights)
```

AST · строки 523–556

```
525 Вызывает TrackHeights.Empty()
526 Вызывает TrackHeights.AddUninitialized(NumTracks)
527 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; ++TrackIndex)
529   Записывает в TrackHeights[TrackIndex] значение 0
532 Объявляет — const TArray<FBoneData>& BoneData = CompressibleAnimData.BoneData;
536 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneData.Num(); ++BoneIndex)
539   Объявляет — const FBoneData& Bone = BoneData[BoneIndex];
540   Если (Bone.IsEndEffector())
542     Объявляет — const FBoneData& EffectorBoneData = BoneData[BoneIndex];
544     Цикл — for (int32 FamilyIndex = 0; FamilyIndex < EffectorBoneData.BonesToRoot.Num(); ++FamilyIndex)
546       Объявляет — const int32 NextParentBoneIndex = EffectorBoneData.BonesToRoot[FamilyIndex];
547       Объявляет — const int32 NextParentTrackIndex = GetAnimTrackIndexForSkeletonBone(NextParentBoneIndex, CompressibleAnimData.TrackToSkeletonMapTable);
548       Если (NextParentTrackIndex != INDEX_NONE)
550         Объявляет — const int32 CurHeight = TrackHeights[NextParentTrackIndex];
551         Записывает в TrackHeights[NextParentTrackIndex] значение (CurHeight > 0) ? FMath::Min<int32>(CurHeight, (FamilyIndex+1)) : (FamilyIndex+1)
```

<a id="sym-1315655"></a>

## FAnimationUtils::HasUniformKeySpacing

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 569 · function

```
bool FAnimationUtils::HasUniformKeySpacing(int32 NumFrames,const TArray<float> & Times)
```

AST · строки 569–588

```
571 Если ((Times.Num() <= 2) || (Times.Num() == NumFrames))
573   Возвращает true
576 Объявляет — float FirstDelta = Times[1] - Times[0];
577 Цикл — for (int32 i = 2; i < Times.Num(); ++i)
579   Объявляет — float DeltaTime = Times[i] - Times[i-1];
581   Если (fabs(DeltaTime - FirstDelta) > UE_KINDA_SMALL_NUMBER)
583     Возвращает false
587 Возвращает false
```

<a id="sym-1315656"></a>

## CalcErrorValues

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 601 · prototype

```
void CalcErrorValues(FAnimPerturbationError & TrackError,const FTransform & RawTransform,const FTransform & NewTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1315657"></a>

## CalcErrorValues

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 604 · function

```
void CalcErrorValues(FAnimPerturbationError & TrackError,const FTransform & RawTransform,const FTransform & NewTransform)
```

AST · строки 604–609

```
606 Записывает в TrackError.MaxErrorInTransDueToTrans значение FMath::Max(TrackError.MaxErrorInTransDueToTrans, (RawTransform.GetLocation() - NewTransform.GetLocation()).SizeSquared())
607 Записывает в TrackError.MaxErrorInRotDueToTrans значение FMath::Max(TrackError.MaxErrorInRotDueToTrans, FQuat::ErrorAutoNormalize(RawTransform.GetRotation(), NewTransform.GetRotation()))
```

<a id="sym-1315658"></a>

## CalcErrorValues

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 612 · function

```
void CalcErrorValues(FAnimPerturbationError & TrackError,const FTransform & RawTransform,const FTransform & NewTransform)
```

AST · строки 612–617

```
614 Записывает в TrackError.MaxErrorInTransDueToRot значение FMath::Max(TrackError.MaxErrorInTransDueToRot, (RawTransform.GetLocation() - NewTransform.GetLocation()).SizeSquared())
615 Записывает в TrackError.MaxErrorInRotDueToRot значение FMath::Max(TrackError.MaxErrorInRotDueToRot, FQuat::ErrorAutoNormalize(RawTransform.GetRotation(), NewTransform.GetRotation()))
```

<a id="sym-1315659"></a>

## CalcErrorValues

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 620 · function

```
void CalcErrorValues(FAnimPerturbationError & TrackError,const FTransform & RawTransform,const FTransform & NewTransform)
```

AST · строки 620–629

```
626 Записывает в TrackError.MaxErrorInTransDueToScale значение TrackError.MaxErrorInTransDueToRot
627 Записывает в TrackError.MaxErrorInRotDueToScale значение TrackError.MaxErrorInRotDueToRot
```

<a id="sym-1315660"></a>

## FBoneTestItem::FBoneTestItem

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 635 · function

```
FBoneTestItem::FBoneTestItem(int32 InBoneIndex,const TArray<FBoneData> & BoneData)
```

AST · строки 635–638

```
636 Инициализирует — : BoneIndex(InBoneIndex) , bIsEndEffector(BoneData[BoneIndex].IsEndEffector())
638 Пустое тело функции.
```

<a id="sym-1315661"></a>

## CalcErrorsLoop

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 643 · function

```
void CalcErrorsLoop(const TArray<FBoneTestItem> & BonesToTest,const FCompressibleAnimData & CompressibleAnimData,const TArray<FTransform> & RawAtoms,const TArray<FTransform> & RawTransforms,TArray<FTransform> & NewTransforms,FAnimPerturbationError & ThisBoneError)
```

AST · строки 643–655

```
645 Перебор — for (const FBoneTestItem& BoneTest : BonesToTest)
647   Объявляет — const int32 ParentIndex = CompressibleAnimData.RefSkeleton.GetParentIndex(BoneTest.BoneIndex);
648   Записывает в NewTransforms[BoneTest.BoneIndex] значение RawAtoms[BoneTest.BoneIndex] * NewTransforms[ParentIndex]
650   Если (BoneTest.bIsEndEffector)
652     Вызывает CalcErrorValues<PERTURBATION_ERROR_MODE>(ThisBoneError, RawTransforms[BoneTest.BoneIndex], NewTransforms[BoneTest.BoneIndex])
```

<a id="sym-1315662"></a>

## FAnimationUtils::TallyErrorsFromPerturbation

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 660 · function

```
void FAnimationUtils::TallyErrorsFromPerturbation(const FCompressibleAnimData & CompressibleAnimData,int32 NumTracks,const FVector & PositionNudge,const FQuat & RotationNudge,const FVector & ScaleNudge,TArray<FAnimPerturbationError> & InducedErrors)
```

AST · строки 660–843

```
668 Объявляет — const int32 NumBones = CompressibleAnimData.BoneData.Num();
670 Объявляет — const TArray<FTransform>& RefPose = CompressibleAnimData.RefLocalPoses;
672 Объявляет — TArray<FTransform> RawAtoms;
673 Объявляет — TArray<FTransform> RawTransforms;
674 Объявляет — TArray<FTransform> NewTransforms;
676 Вызывает RawAtoms.AddZeroed(NumBones)
677 Вызывает RawTransforms.AddZeroed(NumBones)
678 Вызывает NewTransforms.AddZeroed(NumBones)
680 Вызывает InducedErrors.AddZeroed(NumTracks)
682 Объявляет — FTransform Perturbation(RotationNudge, PositionNudge, ScaleNudge);
685 Операция — struct FTrackBoneMapping { int32 TrackIndex; int32 BoneIndex; bool bIsEndEffector; FTrackBoneMapping(int32 InTrackIndex, int32 InBoneIndex, const TArray<FBoneData>& BoneData) : TrackIndex(InTrackIndex) , BoneIndex(InBoneIndex) , bIsEndEffector(BoneData[BoneIndex].IsEndEffector()) {} }
697 Объявляет — TArray<FTrackBoneMapping> TracksAndBonesToTest;
698 Вызывает TracksAndBonesToTest.Reserve(NumTracks)
700 Цикл — for (int32 TrackToTest = 0; TrackToTest < NumTracks; TrackToTest++)
702   Объявляет — const int32 BoneIndex = CompressibleAnimData.TrackToSkeletonMapTable[TrackToTest].BoneTreeIndex;
703   Если (BoneIndex != INDEX_NONE)
705     Вызывает TracksAndBonesToTest.Emplace(TrackToTest, BoneIndex, CompressibleAnimData.BoneData)
709 Вызывает Algo::SortBy(TracksAndBonesToTest, &FTrackBoneMapping::BoneIndex)
712 Объявляет — TArray<TArray<FBoneTestItem>> BonesToTestMap;
713 Вызывает BonesToTestMap.AddDefaulted(NumTracks)
715 Объявляет — TArray<int32> TempBonesToTest;
716 Вызывает TempBonesToTest.Reserve(NumBones)
718 Перебор — for (FTrackBoneMapping& TrackBonePair : TracksAndBonesToTest)
720   Вызывает TempBonesToTest.Reset()
721   Вызывает TempBonesToTest.Append(CompressibleAnimData.BoneData[TrackBonePair.BoneIndex].Children)
723   Объявляет — int32 BoneToTestIndex = 0;
724   Цикл с условием — while (BoneToTestIndex < TempBonesToTest.Num())
726     Объявляет — const int32 ThisBoneIndex = TempBonesToTest[BoneToTestIndex++];
727     Вызывает TempBonesToTest.Append(CompressibleAnimData.BoneData[ThisBoneIndex].Children)
730   Объявляет — TArray<FBoneTestItem>& BonesToTest = BonesToTestMap[TrackBonePair.TrackIndex];
731   Вызывает BonesToTest.Reserve(TempBonesToTest.Num())
733   Перебор — for (const int32 BoneToTest : TempBonesToTest)
735     Вызывает BonesToTest.Emplace(BoneToTest, CompressibleAnimData.BoneData)
740 Цикл — for (int32 KeyIndex = 0; KeyIndex < CompressibleAnimData.NumberOfKeys; ++KeyIndex)
743   Если (CompressibleAnimData.IsCancelled())
745     Завершает вызов без значения
747   Записывает в RawAtoms значение RefPose
748   Перебор — for (const FTrackBoneMapping& TrackAndBone : TracksAndBonesToTest)
750     Объявляет — const FRawAnimSequenceTrack& RawTrack = CompressibleAnimData.RawAnimationData[TrackAndBone.TrackIndex];
751     Вызывает ExtractTransformForFrameFromTrackSafe(RawTrack, KeyIndex, RawAtoms[TrackAndBone.BoneIndex])
755   Записывает в RawTransforms[0] значение RawAtoms[0]
756   Цикл — for (int32 BoneIndex = 1; BoneIndex < NumBones; ++BoneIndex)
758     Объявляет — const int32 ParentIndex = CompressibleAnimData.RefSkeleton.GetParentIndex(BoneIndex);
759     Записывает в RawTransforms[BoneIndex] значение RawAtoms[BoneIndex] * RawTransforms[ParentIndex]
763   Объявляет — int32 PreviousCopyPoint = 0;
765   Перебор — for (const FTrackBoneMapping& TrackBonePair : TracksAndBonesToTest)
767     Объявляет — const int32 BoneToModify = TrackBonePair.BoneIndex;
769     Объявляет — TArray<FBoneTestItem>& BonesToTest = BonesToTestMap[TrackBonePair.TrackIndex];
771     Объявляет — FAnimPerturbationError& ThisBoneError = InducedErrors[TrackBonePair.TrackIndex];
774     Цикл — for (int32 BoneIndex = PreviousCopyPoint; BoneIndex < BoneToModify; ++BoneIndex)
776       Записывает в NewTransforms[BoneIndex] значение RawTransforms[BoneIndex]
780     Записывает в PreviousCopyPoint значение BoneToModify
783     Записывает в NewTransforms[BoneToModify] значение RawAtoms[BoneToModify]
784     Вызывает NewTransforms[BoneToModify].AddToTranslation(PositionNudge)
786     Объявляет — const int32 ModifiedParentIndex = CompressibleAnimData.RefSkeleton.GetParentIndex(BoneToModify);
788     Если (ModifiedParentIndex != INDEX_NONE)
790       Записывает в NewTransforms[BoneToModify] значение NewTransforms[BoneToModify] * NewTransforms[ModifiedParentIndex]
793     Если (TrackBonePair.bIsEndEffector)
795       Вызывает CalcErrorValues<EPerturbationErrorMode::Transform>(ThisBoneError, RawTransforms[BoneToModify], NewTransforms[BoneToModify])
797     Вызывает CalcErrorsLoop<EPerturbationErrorMode::Transform>(BonesToTest, CompressibleAnimData, RawAtoms, RawTransforms, NewTransforms, ThisBoneError)
800     Записывает в NewTransforms[BoneToModify] значение RawAtoms[BoneToModify]
801     Объявляет — FQuat NewR = RawAtoms[BoneToModify].GetRotation();
802     Обновляет NewR операцией += с RotationNudge
803     Вызывает NewR.Normalize()
804     Вызывает NewTransforms[BoneToModify].SetRotation(NewR)
806     Если (ModifiedParentIndex != INDEX_NONE)
808       Записывает в NewTransforms[BoneToModify] значение NewTransforms[BoneToModify] * NewTransforms[ModifiedParentIndex]
811     Если (TrackBonePair.bIsEndEffector)
813       Вызывает CalcErrorValues<EPerturbationErrorMode::Rotation>(ThisBoneError, RawTransforms[BoneToModify], NewTransforms[BoneToModify])
815     Вызывает CalcErrorsLoop<EPerturbationErrorMode::Rotation>(BonesToTest, CompressibleAnimData, RawAtoms, RawTransforms, NewTransforms, ThisBoneError)
818     Записывает в NewTransforms[BoneToModify] значение RawAtoms[BoneToModify]
819     Вызывает NewTransforms[BoneToModify].SetScale3D(RawAtoms[BoneToModify].GetScale3D() + ScaleNudge)
821     Если (ModifiedParentIndex != INDEX_NONE)
823       Записывает в NewTransforms[BoneToModify] значение NewTransforms[BoneToModify] * NewTransforms[ModifiedParentIndex]
826     Если (TrackBonePair.bIsEndEffector)
828       Вызывает CalcErrorValues<EPerturbationErrorMode::Scale>(ThisBoneError, RawTransforms[BoneToModify], NewTransforms[BoneToModify])
830     Вызывает CalcErrorsLoop<EPerturbationErrorMode::Scale>(BonesToTest, CompressibleAnimData, RawAtoms, RawTransforms, NewTransforms, ThisBoneError)
834 Перебор — for (FAnimPerturbationError& Error : InducedErrors)
836   Записывает в Error.MaxErrorInTransDueToTrans значение FMath::Sqrt(Error.MaxErrorInTransDueToTrans)
837   Записывает в Error.MaxErrorInTransDueToRot значение FMath::Sqrt(Error.MaxErrorInTransDueToRot)
838   Записывает в Error.MaxErrorInTransDueToScale значение FMath::Sqrt(Error.MaxErrorInTransDueToScale)
```

<a id="sym-1315663"></a>

## FAnimationUtils::TallyErrorsFromPerturbation::FTrackBoneMapping::FTrackBoneMapping

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 690 · function

```
FAnimationUtils::TallyErrorsFromPerturbation::FTrackBoneMapping::FTrackBoneMapping(int32 InTrackIndex,int32 InBoneIndex,const TArray<FBoneData> & BoneData)
```

AST · строки 690–694

```
691 Инициализирует — : TrackIndex(InTrackIndex) , BoneIndex(InBoneIndex) , bIsEndEffector(BoneData[BoneIndex].IsEndEffector())
694 Пустое тело функции.
```

<a id="sym-1315664"></a>

## EnsureDependenciesAreLoaded

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 851 · function

```
void EnsureDependenciesAreLoaded(UObject * Object)
```

AST · строки 851–891

```
853 Если (Object == nullptr)
855   Завершает вызов без значения
858 Если (Object->HasAnyFlags(RF_NeedLoad))
860   Вызывает UE_LOGF(LogAnimationCompression, Warning, "EnsureDependenciesAreLoaded: [Preload] %ls", *Object->GetPathName())
864 Вызывает Object->ConditionalPreload()
866 Если (Object->HasAnyFlags(RF_NeedPostLoad))
868   Вызывает UE_LOGF(LogAnimationCompression, Warning, "EnsureDependenciesAreLoaded: [ConditionalPostLoad] %ls", *Object->GetPathName())
869   Вызывает Object->ConditionalPostLoad()
872 Объявляет — TArray<UObject*> ObjectReferences;
873 Вызывает FReferenceFinder(ObjectReferences, Object, false, true, true, true).FindReferences(Object)
875 Перебор — for (UObject* Dependency : ObjectReferences)
877   Если (Dependency->HasAnyFlags(RF_NeedLoad))
879     Вызывает UE_LOGF(LogAnimationCompression, Warning, "EnsureDependenciesAreLoaded: [Preload Dependency] %ls", *Dependency->GetPathName())
883   Вызывает Dependency->ConditionalPreload()
885   Если (Dependency->HasAnyFlags(RF_NeedPostLoad))
887     Вызывает UE_LOGF(LogAnimationCompression, Warning, "EnsureDependenciesAreLoaded: [ConditionalPostLoad Dependency] %ls", *Dependency->GetPathName())
888     Вызывает Dependency->ConditionalPostLoad()
```

<a id="sym-1315665"></a>

## GetDefaultAnimationCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 895 · function

```
UObject * GetDefaultAnimationCompressionSettings(const TCHAR * IniValueName,bool bIsFatal)
```

AST · строки 895–937

```
897 Объявляет — const FConfigSection* AnimDefaultObjectSettingsSection = GConfig->GetSection(TEXT("Animation.DefaultObjectSettings"), false, GEngineIni);
898 Объявляет — const FConfigValue* Value = AnimDefaultObjectSettingsSection != nullptr ? AnimDefaultObjectSettingsSection->Find(IniValueName) : nullptr;
900 Если (Value == nullptr)
902   Если (bIsFatal)
904     Вызывает UE_LOGF(LogAnimationCompression, Fatal, "Couldn't find default compression setting for '%ls' under '[Animation.DefaultObjectSettings]'", IniValueName)
906   Иначе
908     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Couldn't find default compression setting for '%ls' under '[Animation.DefaultObjectSettings]'", IniValueName)
911   Возвращает nullptr
914 Объявляет — const FString& CompressionSettingsName = Value->GetValue();
915 Объявляет — UObject* DefaultCompressionSettings = LoadObject<UObject>(nullptr, *CompressionSettingsName);
917 Если (DefaultCompressionSettings == nullptr)
919   Если (bIsFatal)
921     Вызывает UE_LOGF(LogAnimationCompression, Fatal, "Couldn't load default compression settings asset with path '%ls'", *CompressionSettingsName)
923   Иначе
925     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Couldn't load default compression settings asset with path '%ls'", *CompressionSettingsName)
928   Возвращает nullptr
932 Вызывает EnsureDependenciesAreLoaded(DefaultCompressionSettings)
934 Вызывает DefaultCompressionSettings->AddToRoot()
936 Возвращает DefaultCompressionSettings
```

<a id="sym-1315666"></a>

## FAnimationUtils::PreloadCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 941 · function

```
void FAnimationUtils::PreloadCompressionSettings()
```

AST · строки 941–947

```
943 Вызывает GetDefaultAnimationBoneCompressionSettings()
944 Вызывает GetDefaultAnimationRecorderBoneCompressionSettings()
945 Вызывает GetDefaultAnimationCurveCompressionSettings()
946 Вызывает GetDefaultVariableFrameStrippingSettings()
```

<a id="sym-1315667"></a>

## FAnimationUtils::GetDefaultAnimationBoneCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 951 · function

```
UAnimBoneCompressionSettings * FAnimationUtils::GetDefaultAnimationBoneCompressionSettings()
```

AST · строки 951–964

```
953 Если (DefaultBoneCompressionSettings == nullptr)
955   Записывает в DefaultBoneCompressionSettings значение Cast<UAnimBoneCompressionSettings>(GetDefaultAnimationCompressionSettings(TEXT("BoneCompressionSettings"), false))
957   Если (DefaultBoneCompressionSettings == nullptr)
959     Записывает в DefaultBoneCompressionSettings значение Cast<UAnimBoneCompressionSettings>(GetDefaultAnimationCompressionSettings(TEXT("BoneCompressionSettingsFallback"), true))
963 Возвращает DefaultBoneCompressionSettings
```

<a id="sym-1315668"></a>

## FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 966 · function

```
UAnimBoneCompressionSettings * FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings()
```

AST · строки 966–979

```
968 Если (DefaultRecorderBoneCompressionSettings == nullptr)
970   Записывает в DefaultRecorderBoneCompressionSettings значение Cast<UAnimBoneCompressionSettings>(GetDefaultAnimationCompressionSettings(TEXT("AnimationRecorderBoneCompressionSettings"), false))
972   Если (DefaultRecorderBoneCompressionSettings == nullptr)
974     Записывает в DefaultRecorderBoneCompressionSettings значение Cast<UAnimBoneCompressionSettings>(GetDefaultAnimationCompressionSettings(TEXT("AnimationRecorderBoneCompressionSettingsFallback"), true))
978 Возвращает DefaultRecorderBoneCompressionSettings
```

<a id="sym-1315669"></a>

## FAnimationUtils::GetDefaultAnimationCurveCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 981 · function

```
UAnimCurveCompressionSettings * FAnimationUtils::GetDefaultAnimationCurveCompressionSettings()
```

AST · строки 981–994

```
983 Если (DefaultCurveCompressionSettings == nullptr)
985   Записывает в DefaultCurveCompressionSettings значение Cast<UAnimCurveCompressionSettings>(GetDefaultAnimationCompressionSettings(TEXT("CurveCompressionSettings"), false))
987   Если (DefaultCurveCompressionSettings == nullptr)
989     Записывает в DefaultCurveCompressionSettings значение Cast<UAnimCurveCompressionSettings>(GetDefaultAnimationCompressionSettings(TEXT("CurveCompressionSettingsFallback"), true))
993 Возвращает DefaultCurveCompressionSettings
```

<a id="sym-1315670"></a>

## FAnimationUtils::GetDefaultVariableFrameStrippingSettings

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 996 · function

```
UVariableFrameStrippingSettings * FAnimationUtils::GetDefaultVariableFrameStrippingSettings()
```

AST · строки 996–1004

```
998 Если (DefaultVariableFrameStrippingSettings == nullptr)
1000   Записывает в DefaultVariableFrameStrippingSettings значение Cast<UVariableFrameStrippingSettings>(GetDefaultAnimationCompressionSettings(TEXT("VariableFrameStrippingSettings"), true))
1003 Возвращает DefaultVariableFrameStrippingSettings
```

<a id="sym-1315671"></a>

## FAnimationUtils::EnsureAnimSequenceLoaded

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1006 · function

```
void FAnimationUtils::EnsureAnimSequenceLoaded(UAnimSequence & AnimSeq)
```

AST · строки 1006–1014

```
1008 Вызывает EnsureDependenciesAreLoaded(&AnimSeq)
1009 Вызывает EnsureDependenciesAreLoaded(AnimSeq.GetSkeleton())
1010 Вызывает EnsureDependenciesAreLoaded(AnimSeq.BoneCompressionSettings)
1011 Вызывает EnsureDependenciesAreLoaded(AnimSeq.CurveCompressionSettings)
1012 Вызывает EnsureDependenciesAreLoaded(AnimSeq.RefPoseSeq)
1013 Вызывает EnsureDependenciesAreLoaded(AnimSeq.VariableFrameStrippingSettings)
```

<a id="sym-1315672"></a>

## FAnimationUtils::ExtractTransformForFrameFromTrackSafe

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1016 · function

```
void FAnimationUtils::ExtractTransformForFrameFromTrackSafe(const FRawAnimSequenceTrack & RawTrack,int32 Frame,FTransform & OutAtom)
```

AST · строки 1016–1026

```
1019 Если (RawTrack.PosKeys.Num() == 0 || RawTrack.RotKeys.Num() == 0)
1021   Вызывает OutAtom.SetIdentity()
1022   Завершает вызов без значения
1025 Вызывает ExtractTransformForFrameFromTrack(RawTrack, Frame, OutAtom)
```

<a id="sym-1315673"></a>

## FAnimationUtils::ExtractTransformForFrameFromTrack

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1028 · function

```
void FAnimationUtils::ExtractTransformForFrameFromTrack(const FRawAnimSequenceTrack & RawTrack,int32 Frame,FTransform & OutAtom)
```

AST · строки 1028–1044

```
1030 Объявляет — static const FVector DefaultScale3D = FVector(1.f);
1032 Объявляет — const int32 PosKeyIndex1 = FMath::Min(Frame, RawTrack.PosKeys.Num() - 1);
1033 Объявляет — const int32 RotKeyIndex1 = FMath::Min(Frame, RawTrack.RotKeys.Num() - 1);
1035 Если (RawTrack.ScaleKeys.Num() > 0)
1037   Объявляет — const int32 ScaleKeyIndex1 = FMath::Min(Frame, RawTrack.ScaleKeys.Num() - 1);
1038   Записывает в OutAtom значение FTransform(FQuat(RawTrack.RotKeys[RotKeyIndex1]), FVector(RawTrack.PosKeys[PosKeyIndex1]), FVector(RawTrack.ScaleKeys[ScaleKeyIndex1]))
1040 Иначе
1042   Записывает в OutAtom значение FTransform(FQuat(RawTrack.RotKeys[RotKeyIndex1]), FVector(RawTrack.PosKeys[PosKeyIndex1]), FVector(DefaultScale3D))
```

<a id="sym-1315674"></a>

## FAnimationUtils::ExtractTransformFromTrack

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1046 · function

```
void FAnimationUtils::ExtractTransformFromTrack(float Time,int32 NumFrames,float SequenceLength,const FRawAnimSequenceTrack & RawTrack,EAnimInterpolationType Interpolation,FTransform & OutAtom)
```

AST · строки 1046–1049

```
1048 Вызывает ExtractTransformFromTrack(RawTrack, static_cast<double>(Time), NumFrames, static_cast<double>(SequenceLength), Interpolation, OutAtom)
```

<a id="sym-1315675"></a>

## FAnimationUtils::ExtractTransformFromTrack

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1051 · function

```
void FAnimationUtils::ExtractTransformFromTrack(const FRawAnimSequenceTrack & RawTrack,double Time,int32 NumFrames,double SequenceLength,EAnimInterpolationType Interpolation,FTransform & OutAtom)
```

AST · строки 1051–1115

```
1054 Если (RawTrack.PosKeys.Num() == 0 || RawTrack.RotKeys.Num() == 0)
1056   Вызывает OutAtom.SetIdentity()
1057   Завершает вызов без значения
1060 Объявляет — int32 KeyIndex1, KeyIndex2;
1061 Объявляет — float Alpha;
1062 Вызывает FAnimationRuntime::GetKeyIndicesFromTime(KeyIndex1, KeyIndex2, Alpha, Time, NumFrames, SequenceLength)
1065 Объявляет — static const FVector DefaultScale3D = FVector(1.f);
1067 Если (Interpolation == EAnimInterpolationType::Step)
1069   Записывает в Alpha значение 0.f
1072 Если (Alpha <= 0.f)
1074   Вызывает ExtractTransformForFrameFromTrack(RawTrack, KeyIndex1, OutAtom)
1075   Завершает вызов без значения
1077 Иначе
1077   Если (Alpha >= 1.f)
1079     Вызывает ExtractTransformForFrameFromTrack(RawTrack, KeyIndex2, OutAtom)
1080     Завершает вызов без значения
1083 Объявляет — const int32 PosKeyIndex1 = FMath::Min(KeyIndex1, RawTrack.PosKeys.Num() - 1);
1084 Объявляет — const int32 RotKeyIndex1 = FMath::Min(KeyIndex1, RawTrack.RotKeys.Num() - 1);
1086 Объявляет — const int32 PosKeyIndex2 = FMath::Min(KeyIndex2, RawTrack.PosKeys.Num() - 1);
1087 Объявляет — const int32 RotKeyIndex2 = FMath::Min(KeyIndex2, RawTrack.RotKeys.Num() - 1);
1089 Объявляет — FTransform KeyAtom1, KeyAtom2;
1091 Объявляет — const bool bHasScaleKey = (RawTrack.ScaleKeys.Num() > 0);
1092 Если (bHasScaleKey)
1094   Объявляет — const int32 ScaleKeyIndex1 = FMath::Min(KeyIndex1, RawTrack.ScaleKeys.Num() - 1);
1095   Объявляет — const int32 ScaleKeyIndex2 = FMath::Min(KeyIndex2, RawTrack.ScaleKeys.Num() - 1);
1097   Записывает в KeyAtom1 значение FTransform(FQuat(RawTrack.RotKeys[RotKeyIndex1]), FVector(RawTrack.PosKeys[PosKeyIndex1]), FVector(RawTrack.ScaleKeys[ScaleKeyIndex1]))
1098   Записывает в KeyAtom2 значение FTransform(FQuat(RawTrack.RotKeys[RotKeyIndex2]), FVector(RawTrack.PosKeys[PosKeyIndex2]), FVector(RawTrack.ScaleKeys[ScaleKeyIndex2]))
1100 Иначе
1102   Записывает в KeyAtom1 значение FTransform(FQuat(RawTrack.RotKeys[RotKeyIndex1]), FVector(RawTrack.PosKeys[PosKeyIndex1]), DefaultScale3D)
1103   Записывает в KeyAtom2 значение FTransform(FQuat(RawTrack.RotKeys[RotKeyIndex2]), FVector(RawTrack.PosKeys[PosKeyIndex2]), DefaultScale3D)
1110 Вызывает KeyAtom1.NormalizeRotation()
1111 Вызывает KeyAtom2.NormalizeRotation()
1113 Вызывает OutAtom.Blend(KeyAtom1, KeyAtom2, Alpha)
1114 Вызывает OutAtom.NormalizeRotation()
```

<a id="sym-1315676"></a>

## FAnimationUtils::ExtractTransformFromCompressionData

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1118 · function

```
void FAnimationUtils::ExtractTransformFromCompressionData(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & CompressedAnimData,float Time,int32 TrackIndex,bool bUseRawData,FTransform & OutBoneTransform)
```

AST · строки 1118–1121

```
1120 Вызывает ExtractTransformFromCompressionData(CompressibleAnimData, CompressedAnimData, (double)Time, TrackIndex, bUseRawData, OutBoneTransform)
```

<a id="sym-1315677"></a>

## FAnimationUtils::ExtractTransformFromCompressionData

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1123 · function

```
void FAnimationUtils::ExtractTransformFromCompressionData(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & CompressedAnimData,double Time,int32 TrackIndex,bool bUseRawData,FTransform & OutBoneTransform)
```

AST · строки 1123–1140

```
1125 Объявляет — FUECompressedAnimDataMutable& AnimDataMutable = static_cast<FUECompressedAnimDataMutable&>(*CompressedAnimData.AnimData);
1128 Если (!bUseRawData && AnimDataMutable.IsValid())
1131   Объявляет — FUECompressedAnimData AnimData(AnimDataMutable);
1133   Объявляет — FAnimSequenceDecompressionContext DecompContext(CompressibleAnimData.SampledFrameRate, CompressibleAnimData.GetNumberOfFrames(), CompressibleAnimData.Interpolation, CompressibleAnimData.AnimFName, AnimData, CompressibleAnimData.RefLocalPoses, CompressibleAnimData.TrackToSkeletonMapTable, nullptr, CompressibleAnimData.bIsValidAdditive, CompressibleAnimData.AdditiveType);
1134   Вызывает DecompContext.Seek(Time)
1135   Вызывает CompressedAnimData.Codec->DecompressBone(DecompContext, TrackIndex, OutBoneTransform)
1136   Завершает вызов без значения
1139 Вызывает FAnimationUtils::ExtractTransformFromTrack(CompressibleAnimData.RawAnimationData[TrackIndex], Time, CompressibleAnimData.NumberOfKeys, CompressibleAnimData.SequenceLength, CompressibleAnimData.Interpolation, OutBoneTransform)
```

<a id="sym-1315678"></a>

## FAnimationUtils::CompressAnimBones

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1142 · function

```
bool FAnimationUtils::CompressAnimBones(FCompressibleAnimData & AnimSeq,FCompressibleAnimDataResult & Target)
```

AST · строки 1142–1153

```
1145 Записывает в Target значение FCompressibleAnimDataResult()
1147 Если (AnimSeq.BoneCompressionSettings == nullptr || !AnimSeq.BoneCompressionSettings->AreSettingsValid())
1149   Возвращает false
1152 Возвращает AnimSeq.BoneCompressionSettings->Compress(AnimSeq, Target)
```

<a id="sym-1315679"></a>

## FAnimationUtils::CompressAnimCurves

Source/Runtime/Engine/Private/Animation/AnimationUtils.cpp, строка 1155 · function

```
bool FAnimationUtils::CompressAnimCurves(FCompressibleAnimData & AnimSeq,FCompressedAnimSequence & Target)
```

AST · строки 1155–1163

```
1157 Если (AnimSeq.CurveCompressionSettings == nullptr || !AnimSeq.CurveCompressionSettings->AreSettingsValid())
1159   Возвращает false
1162 Возвращает AnimSeq.CurveCompressionSettings->Compress(AnimSeq, Target)
```

<a id="sym-1315680"></a>

## FAssetMapping::IsValidMapping

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 16 · function

```
bool FAssetMapping::IsValidMapping() const
```

Возвращает результат IsValidMapping с аргументами SourceAsset, TargetAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает IsValidMapping(SourceAsset, TargetAsset)
```

<a id="sym-1315681"></a>

## FAssetMapping::IsValidMapping

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 21 · function

```
bool FAssetMapping::IsValidMapping(UAnimationAsset * InSourceAsset,UAnimationAsset * InTargetAsset)
```

AST · строки 21–30

```
24 Возвращает ( InSourceAsset && InTargetAsset && InSourceAsset != InTargetAsset && InSourceAsset->GetClass() == InTargetAsset->GetClass() && InSourceAsset->GetSkeleton() == InTargetAsset->GetSkeleton() && InSourceAsset->IsValidAdditive() == InTargetAsset->IsValidAdditive() // @note check if same kind of additive? )
```

<a id="sym-1315682"></a>

## FAssetMapping::SetTargetAsset

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 32 · function

```
bool FAssetMapping::SetTargetAsset(UAnimationAsset * InTargetAsset)
```

AST · строки 32–45

```
34 Если (SourceAsset && InTargetAsset)
37   Если (IsValidMapping(SourceAsset, InTargetAsset))
39     Записывает в TargetAsset значение InTargetAsset
40     Возвращает true
44 Возвращает false
```

<a id="sym-1315683"></a>

## UAssetMappingTable::UAssetMappingTable

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 51 · function

```
UAssetMappingTable::UAssetMappingTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–54

```
52 Инициализирует — : Super(ObjectInitializer)
53 Пустое тело функции.
```

<a id="sym-1315684"></a>

## UAssetMappingTable::Clear

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 56 · function

```
void UAssetMappingTable::Clear()
```

Передаёт управление MappedAssets.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает MappedAssets.Empty()
```

<a id="sym-1315685"></a>

## UAssetMappingTable::FindMappedAsset

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 61 · function

```
int32 UAssetMappingTable::FindMappedAsset(const UAnimationAsset * NewAsset) const
```

AST · строки 61–73

```
63 Цикл — for (int32 ExistingId = 0; ExistingId < MappedAssets.Num(); ++ExistingId)
65   Если (MappedAssets[ExistingId].SourceAsset == NewAsset)
68     Возвращает ExistingId
72 Возвращает INDEX_NONE
```

<a id="sym-1315686"></a>

## UAssetMappingTable::RefreshAssetList

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 78 · function

```
void UAssetMappingTable::RefreshAssetList(const TArray<UAnimationAsset * > & AnimAssets)
```

AST · строки 78–112

```
81 Вызывает RemovedUnusedSources()
84 Объявляет — TArray<bool> bUsedAssetList;
85 Вызывает bUsedAssetList.AddZeroed(MappedAssets.Num())
87 Перебор — for (UAnimationAsset* AnimAsset : AnimAssets)
89   Объявляет — int32 ExistingIndex = FindMappedAsset(AnimAsset);
91   Если (ExistingIndex != INDEX_NONE)
94     Если (bUsedAssetList.IsValidIndex(ExistingIndex))
97       Записывает в bUsedAssetList[ExistingIndex] значение true
104 Цикл — for (int32 OldItemIndex = bUsedAssetList.Num() - 1; OldItemIndex >= 0; --OldItemIndex)
106   Если (!bUsedAssetList[OldItemIndex])
108     Вызывает Modify()
109     Вызывает MappedAssets.RemoveAt(OldItemIndex)
```

<a id="sym-1315687"></a>

## UAssetMappingTable::GetMappedAsset

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 114 · function

```
UAnimationAsset * UAssetMappingTable::GetMappedAsset(UAnimationAsset * SourceAsset) const
```

AST · строки 114–129

```
116 Если (SourceAsset)
118   Объявляет — int32 ExistingIndex = FindMappedAsset(SourceAsset);
120   Если (ExistingIndex != INDEX_NONE)
122     Объявляет — UAnimationAsset* TargetAsset = MappedAssets[ExistingIndex].TargetAsset;
123     Возвращает (TargetAsset)? TargetAsset: SourceAsset
128 Возвращает SourceAsset
```

<a id="sym-1315688"></a>

## UAssetMappingTable::RemovedUnusedSources

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 131 · function

```
void UAssetMappingTable::RemovedUnusedSources()
```

AST · строки 131–142

```
133 Цикл — for (int32 ExistingId = 0; ExistingId < MappedAssets.Num(); ++ExistingId)
135   Если (MappedAssets[ExistingId].IsValidMapping() == false)
137     Вызывает Modify()
138     Вызывает MappedAssets.RemoveAt(ExistingId)
139     Операция — --ExistingId
```

<a id="sym-1315689"></a>

## UAssetMappingTable::RemapAsset

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 144 · function

```
bool UAssetMappingTable::RemapAsset(UAnimationAsset * SourceAsset,UAnimationAsset * TargetAsset)
```

AST · строки 144–170

```
146 Если (SourceAsset)
148   Объявляет — bool bValidAsset = FAssetMapping::IsValidMapping(SourceAsset, TargetAsset);
149   Объявляет — int32 ExistingIndex = FindMappedAsset(SourceAsset);
150   Если (bValidAsset)
152     Вызывает Modify()
153     Если (ExistingIndex == INDEX_NONE)
155       Записывает в ExistingIndex значение MappedAssets.Add(FAssetMapping(SourceAsset))
158     Возвращает MappedAssets[ExistingIndex].SetTargetAsset(TargetAsset)
160   Иначе
160     Если (ExistingIndex != INDEX_NONE)
162       Вызывает Modify()
163       Вызывает MappedAssets.RemoveAtSwap(ExistingIndex)
166   Возвращает true
169 Возвращает false
```

<a id="sym-1315690"></a>

## UAssetMappingTable::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 172 · function

```
bool UAssetMappingTable::GetAllAnimationSequencesReferred(TArray<class UAnimationAsset * > & AnimationSequences,bool bRecursive)
```

AST · строки 172–190

```
174 Перебор — for (FAssetMapping& AssetMapping : MappedAssets)
176   Объявляет — UAnimationAsset* AnimAsset = AssetMapping.SourceAsset;
177   Если (AnimAsset)
179     Вызывает AnimAsset->HandleAnimReferenceCollection(AnimationSequences, bRecursive)
182   Записывает в AnimAsset значение AssetMapping.TargetAsset
183   Если (AnimAsset)
185     Вызывает AnimAsset->HandleAnimReferenceCollection(AnimationSequences, bRecursive)
189 Возвращает (AnimationSequences.Num() > 0)
```

<a id="sym-1315691"></a>

## UAssetMappingTable::ReplaceReferredAnimations

Source/Runtime/Engine/Private/Animation/AssetMappingTable.cpp, строка 192 · function

```
void UAssetMappingTable::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 192–218

```
194 Перебор — for (FAssetMapping& AssetMapping : MappedAssets)
196   Объявляет — TObjectPtr<UAnimationAsset>& AnimAsset = AssetMapping.SourceAsset;
197   Если (AnimAsset)
200     Объявляет — UAnimationAsset* const* ReplacementAsset = ReplacementMap.Find(AnimAsset);
201     Если (ReplacementAsset)
203       Записывает в AnimAsset значение *ReplacementAsset
207   Записывает в AnimAsset значение AssetMapping.TargetAsset
208   Если (AnimAsset)
211     Объявляет — UAnimationAsset* const* ReplacementAsset = ReplacementMap.Find(AnimAsset);
212     Если (ReplacementAsset)
214       Записывает в AnimAsset значение *ReplacementAsset
```

<a id="sym-1315692"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 10 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData()
```

AST · строки 10–10

```
10 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
10 Пустое тело функции.
```

<a id="sym-1315693"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 12 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 12–20

```
12 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
14 Записывает в Weights значение SourceWeights
15 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
17   Объявляет — const FStackAttributeContainer& CustomAttributes = SourceAttributes[SourceAttributesIndex];
18   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
```

<a id="sym-1315694"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 22 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TArrayView<const float> SourceWeights,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 22–30

```
22 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
24 Записывает в Weights значение SourceWeights
25 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
27   Объявляет — const FStackAttributeContainer& CustomAttributes = *SourceAttributes[SourceAttributesIndex];
28   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
```

<a id="sym-1315695"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 32 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const float InUniformWeight,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 32–39

```
32 Инициализирует — : UniformWeight(InUniformWeight), AdditiveType(AAT_None)
34 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
36   Объявляет — const FStackAttributeContainer& CustomAttributes = *SourceAttributes[SourceAttributesIndex];
37   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
```

<a id="sym-1315696"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 41 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const float InUniformWeight,EAdditiveAnimationType InAdditiveType,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 41–48

```
41 Инициализирует — : UniformWeight(InUniformWeight), AdditiveType(InAdditiveType)
43 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
45   Объявляет — const FStackAttributeContainer& CustomAttributes = *SourceAttributes[SourceAttributesIndex];
46   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
```

<a id="sym-1315697"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 50 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TMap<UE::Anim::FAttributeId,float> & InAttributeWeightOverrides,const float InUniformWeight,EAdditiveAnimationType InAdditiveType,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 50–59

```
50 Инициализирует — : UniformWeight(InUniformWeight), AdditiveType(InAdditiveType)
52 Записывает в AttributeWeightOverrides значение InAttributeWeightOverrides
54 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
56   Объявляет — const FStackAttributeContainer& CustomAttributes = *SourceAttributes[SourceAttributesIndex];
57   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
```

<a id="sym-1315698"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 61 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const FPerBoneBlendWeight> InPerBoneBlendWeights,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 61–84

```
61 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
63 Записывает в PerBoneWeights значение InPerBoneBlendWeights
65 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
67   Объявляет — const FStackAttributeContainer& CustomAttributes = SourceAttributes[SourceAttributesIndex];
68   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
71 Вызывает HighestBoneWeightedIndices.SetNum(InPerBoneBlendWeights.Num())
72 Цикл — for (int32 BoneIndex = 0; BoneIndex < HighestBoneWeightedIndices.Num(); ++BoneIndex)
74   Объявляет — const FPerBoneBlendWeight& Weight = InPerBoneBlendWeights[BoneIndex];
75   Если (Weight.BlendWeight > .5f)
77     Записывает в HighestBoneWeightedIndices[BoneIndex] значение Weight.SourceIndex
79   Иначе
81     Записывает в HighestBoneWeightedIndices[BoneIndex] значение 0
```

<a id="sym-1315699"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 86 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> InPerBoneInterpolationIndices,const TArrayView<const FBlendSampleData> InBlendSampleDataCache,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 86–115

```
86 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
88 Записывает в PerBoneInterpolationIndices значение InPerBoneInterpolationIndices
89 Записывает в BlendSampleDataCache значение InBlendSampleDataCache
91 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
93   Объявляет — const FStackAttributeContainer& CustomAttributes = SourceAttributes[SourceAttributesIndex];
94   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
97 Вызывает HighestBoneWeightedIndices.Reserve(InPerBoneInterpolationIndices.Num())
98 Цикл — for (int32 Index = 0; Index < InPerBoneInterpolationIndices.Num(); ++Index)
100   Объявляет — float Weight = -1.f;
101   Объявляет — int32 HighestIndex = INDEX_NONE;
102   Цикл — for (int32 EntryIndex = 0; EntryIndex < SourceAttributes.Num(); ++EntryIndex)
104     Объявляет — const int32 BoneIndex = HighestBoneWeightedIndices.Num();
105     Объявляет — const float BoneWeight = GetBoneWeight(EntryIndex, BoneIndex);
106     Если (BoneWeight > Weight)
108       Записывает в Weight значение BoneWeight
109       Записывает в HighestIndex значение EntryIndex
113   Вызывает HighestBoneWeightedIndices.Add(HighestIndex)
```

<a id="sym-1315700"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 117 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> InPerBoneInterpolationIndices,const TArrayView<const FBlendSampleData> InBlendSampleDataCache,TArrayView<const int32> InBlendSampleDataCacheIndices,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 117–147

```
117 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
119 Записывает в PerBoneInterpolationIndices значение InPerBoneInterpolationIndices
120 Записывает в BlendSampleDataCache значение InBlendSampleDataCache
121 Записывает в WeightIndices значение InBlendSampleDataCacheIndices
123 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
125   Объявляет — const FStackAttributeContainer& CustomAttributes = SourceAttributes[SourceAttributesIndex];
126   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
129 Вызывает HighestBoneWeightedIndices.Reserve(InPerBoneInterpolationIndices.Num())
130 Цикл — for (int32 Index = 0; Index < InPerBoneInterpolationIndices.Num(); ++Index)
132   Объявляет — float Weight = -1.f;
133   Объявляет — int32 HighestIndex = INDEX_NONE;
134   Цикл — for (int32 EntryIndex = 0; EntryIndex < SourceAttributes.Num(); ++EntryIndex)
136     Объявляет — const int32 BoneIndex = HighestBoneWeightedIndices.Num();
137     Объявляет — const float BoneWeight = GetBoneWeight(EntryIndex, BoneIndex);
138     Если (BoneWeight > Weight)
140       Записывает в Weight значение BoneWeight
141       Записывает в HighestIndex значение EntryIndex
145   Вызывает HighestBoneWeightedIndices.Add(HighestIndex)
```

<a id="sym-1315701"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 149 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const FStackAttributeContainer & BaseAttributes,const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const FPerBoneBlendWeight> InPerBoneBlendWeights,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 149–173

```
149 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None), bPerBoneFilter(true)
151 Записывает в PerBoneWeights значение InPerBoneBlendWeights
152 Вызывает ProcessAttributes(BaseAttributes, 0, AttributeScriptStruct)
154 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
156   Объявляет — const FStackAttributeContainer& CustomAttributes = SourceAttributes[SourceAttributesIndex];
157   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex + 1, AttributeScriptStruct)
160 Вызывает HighestBoneWeightedIndices.Reserve(InPerBoneBlendWeights.Num())
161 Перебор — for (const FPerBoneBlendWeight& BoneWeight : InPerBoneBlendWeights)
164   Если (BoneWeight.BlendWeight > 0.5f)
166     Вызывает HighestBoneWeightedIndices.Add(BoneWeight.SourceIndex + 1)
168   Иначе
170     Вызывает HighestBoneWeightedIndices.Add(0)
```

<a id="sym-1315702"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 175 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const FStackAttributeContainer & SourceAttributes1,const FStackAttributeContainer & SourceAttributes2,const TArrayView<const float> WeightsOfSource2,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 175–195

```
175 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
177 Записывает в Weights значение WeightsOfSource2
179 Вызывает HighestBoneWeightedIndices.Reserve(WeightsOfSource2.Num())
180 Перебор — for (const float& BoneWeight : WeightsOfSource2)
183   Если (BoneWeight > 0.5f)
185     Вызывает HighestBoneWeightedIndices.Add(1)
187   Иначе
189     Вызывает HighestBoneWeightedIndices.Add(0)
193 Вызывает ProcessAttributes(SourceAttributes1, 0, AttributeScriptStruct)
194 Вызывает ProcessAttributes(SourceAttributes2, 1, AttributeScriptStruct)
```

<a id="sym-1315703"></a>

## UE::Anim::FAttributeBlendData::FAttributeBlendData

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 197 · function

```
UE::Anim::FAttributeBlendData::FAttributeBlendData(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 197–207

```
197 Инициализирует — : UniformWeight(0.f), AdditiveType(AAT_None)
199 Записывает в Weights значение SourceWeights
200 Записывает в WeightIndices значение SourceWeightsIndices
202 Цикл — for (int32 SourceAttributesIndex = 0; SourceAttributesIndex < SourceAttributes.Num(); ++SourceAttributesIndex)
204   Объявляет — const FStackAttributeContainer& CustomAttributes = SourceAttributes[SourceAttributesIndex];
205   Вызывает ProcessAttributes(CustomAttributes, SourceAttributesIndex, AttributeScriptStruct)
```

<a id="sym-1315704"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 209 · function

```
void UE::Anim::FAttributeBlendData::ProcessAttributes(const FStackAttributeContainer & AttributeContainers,int32 SourceAttributesIndex,const UScriptStruct * AttributeScriptStruct)
```

AST · строки 209–295

```
211 Объявляет — auto FindExistingUniqueAttribute = [this](const FAttributeId& Identifier) { return UniqueAttributes.IndexOfByPredicate([Identifier](const FUniqueAttribute& Attribute) { return *Attribute.Identifier == Identifier; }); };
219 Объявляет — auto FindExistingAttributeSet = [this](const FAttributeId& Identifier) { return AttributeSets.IndexOfByPredicate([Identifier](const FAttributeSet& AttributeSet) { return *AttributeSet.Identifier == Identifier; }); };
227 Объявляет — auto AddAttributeToSet = [this](FAttributeSet& AttributeSet, const uint8* DataPtr, int32 WeightIndex) { AttributeSet.DataPtrs.Add(DataPtr); AttributeSet.WeightIndices.Add(WeightIndex); // Only track highest-weighted container when using container-level weights (not per-bone) if (HasContainerWeights()) { const float Weight = GetContainerWeight(WeightIndex); if (Weight > AttributeSet.HighestWeight) { AttributeSet.HighestWeight = Weight; AttributeSet.HighestWeightedIndex = AttributeSet.DataPtrs.Num() - 1; } } };
244 Объявляет — const int32 WeightIndex = SourceAttributesIndex;
245 Объявляет — const int32 TypeIndex = AttributeContainers.FindTypeIndex(AttributeScriptStruct);
246 Если (TypeIndex != INDEX_NONE)
248   Объявляет — const TConstArrayView<TWrappedAttribute<FAnimStackAllocator>> ValuesArray = AttributeContainers.GetValues(TypeIndex);
249   Объявляет — const TConstArrayView<FAttributeId> AttributeIdentifiers = AttributeContainers.GetKeys(TypeIndex);
251   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeIdentifiers.Num(); ++AttributeIndex)
253     Объявляет — const FAttributeId& AttributeIdentifier = AttributeIdentifiers[AttributeIndex];
254     Объявляет — const int32 ExistingAttributeSetIndex = FindExistingAttributeSet(AttributeIdentifier);
256     Если (ExistingAttributeSetIndex != INDEX_NONE)
259       Объявляет — FAttributeSet& ExistingSet = AttributeSets[ExistingAttributeSetIndex];
260       Вызывает AddAttributeToSet(ExistingSet, ValuesArray[AttributeIndex].GetPtr<uint8>(), WeightIndex)
262     Иначе
264       Объявляет — const int32 ExistingUniqueAttributeIndex = FindExistingUniqueAttribute(AttributeIdentifier);
265       Если (ExistingUniqueAttributeIndex != INDEX_NONE)
268         Объявляет — const FUniqueAttribute& ExistingUniqueAttribute = UniqueAttributes[ExistingUniqueAttributeIndex];
270         Объявляет — FAttributeSet& AttributeSet = AttributeSets.AddZeroed_GetRef();
271         Записывает в AttributeSet.Identifier значение &AttributeIdentifier
272         Записывает в AttributeSet.HighestWeight значение -1.f
273         Записывает в AttributeSet.HighestWeightedIndex значение -1
276         Вызывает AddAttributeToSet(AttributeSet, ExistingUniqueAttribute.DataPtr, ExistingUniqueAttribute.WeightIndex)
279         Вызывает AddAttributeToSet(AttributeSet, ValuesArray[AttributeIndex].GetPtr<uint8>(), WeightIndex)
282         Вызывает UniqueAttributes.RemoveAtSwap(ExistingUniqueAttributeIndex)
284       Иначе
287         Объявляет — FUniqueAttribute& NewUniqueAttribute = UniqueAttributes.AddZeroed_GetRef();
288         Записывает в NewUniqueAttribute.Identifier значение &AttributeIdentifier
289         Записывает в NewUniqueAttribute.WeightIndex значение WeightIndex
290         Записывает в NewUniqueAttribute.DataPtr значение ValuesArray[AttributeIndex].GetPtr<uint8>()
```

<a id="sym-1315705"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0102

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 212 · function

```
UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0102(const FAttributeId& Identifier)
```

Лямбда AST · строки 212–217

```
211 Захват лямбды — [this]
213 Возвращает UniqueAttributes.IndexOfByPredicate([Identifier](const FUniqueAttribute& Attribute) { return *Attribute.Identifier == Identifier; })
```

<a id="sym-1315706"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0102::__anonbd1677da0202

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 214 · function

```
UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0102::__anonbd1677da0202(const FUniqueAttribute& Attribute)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [Identifier]
215 Возвращает *Attribute.Identifier == Identifier
```

<a id="sym-1315707"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0302

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 220 · function

```
UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0302(const FAttributeId& Identifier)
```

Лямбда AST · строки 220–225

```
219 Захват лямбды — [this]
221 Возвращает AttributeSets.IndexOfByPredicate([Identifier](const FAttributeSet& AttributeSet) { return *AttributeSet.Identifier == Identifier; })
```

<a id="sym-1315708"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0302::__anonbd1677da0402

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 222 · function

```
UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0302::__anonbd1677da0402(const FAttributeSet& AttributeSet)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [Identifier]
223 Возвращает *AttributeSet.Identifier == Identifier
```

<a id="sym-1315709"></a>

## UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0502

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 228 · function

```
UE::Anim::FAttributeBlendData::ProcessAttributes::__anonbd1677da0502(FAttributeSet& AttributeSet, const uint8* DataPtr, int32 WeightIndex)
```

Лямбда AST · строки 228–242

```
227 Захват лямбды — [this]
229 Вызывает AttributeSet.DataPtrs.Add(DataPtr)
230 Вызывает AttributeSet.WeightIndices.Add(WeightIndex)
233 Если (HasContainerWeights())
235   Объявляет — const float Weight = GetContainerWeight(WeightIndex);
236   Если (Weight > AttributeSet.HighestWeight)
238     Записывает в AttributeSet.HighestWeight значение Weight
239     Записывает в AttributeSet.HighestWeightedIndex значение AttributeSet.DataPtrs.Num() - 1
```

<a id="sym-1315710"></a>

## UE::Anim::FAttributeBlendData::GetContainerWeight

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 297 · function

```
float UE::Anim::FAttributeBlendData::GetContainerWeight(int32 ContainerIndex) const
```

AST · строки 297–315

```
300 Если (Weights.Num())
302   Объявляет — int32 WeightIndex = ContainerIndex;
305   Если (WeightIndices.Num())
307     Вызывает check(WeightIndices.IsValidIndex(ContainerIndex))
308     Записывает в WeightIndex значение WeightIndices[ContainerIndex]
311   Возвращает Weights[WeightIndex]
314 Возвращает UniformWeight
```

<a id="sym-1315711"></a>

## UE::Anim::FAttributeBlendData::GetBoneWeight

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 317 · function

```
float UE::Anim::FAttributeBlendData::GetBoneWeight(int32 ContainerIndex,int32 BoneIndex) const
```

AST · строки 317–368

```
320 Если (PerBoneWeights.Num())
322   Вызывает ensure(PerBoneWeights.IsValidIndex(BoneIndex))
325   Если ((PerBoneWeights[BoneIndex].SourceIndex + 1) == ContainerIndex)
327     Возвращает PerBoneWeights[BoneIndex].BlendWeight
330   Иначе
330     Если (ContainerIndex == 0)
332       Возвращает 1.0f - PerBoneWeights[BoneIndex].BlendWeight
337 Если (GetBoneWeights().Num())
339   Вызывает ensure(Weights.IsValidIndex(BoneIndex))
341   Объявляет — float BoneWeight = GetBoneWeights()[BoneIndex];
343   Записывает в BoneWeight значение ContainerIndex == 0 ? 1.f - BoneWeight : BoneWeight
344   Возвращает BoneWeight
348 Если (BlendSampleDataCache.Num())
351   Объявляет — const int32 SampleDataIndex = GetBlendSampleDataCacheIndices().Num() ? GetBlendSampleDataCacheIndices()[ContainerIndex] : ContainerIndex;
353   Объявляет — const FBlendSampleData& BlendSampleData = BlendSampleDataCache[SampleDataIndex];
354   Объявляет — const int32 PerBoneIndex = PerBoneInterpolationIndices[BoneIndex];
357   Если (PerBoneIndex != INDEX_NONE && BlendSampleData.PerBoneBlendData.IsValidIndex(PerBoneIndex))
359     Возвращает BlendSampleData.PerBoneBlendData[PerBoneIndex]
361   Иначе
363     Возвращает BlendSampleData.GetClampedWeight()
367 Возвращает 0.f
```

<a id="sym-1315712"></a>

## UE::Anim::FAttributeBlendData::HasBoneWeights

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 370 · function

```
bool UE::Anim::FAttributeBlendData::HasBoneWeights() const
```

AST · строки 370–373

```
372 Возвращает HighestBoneWeightedIndices.Num() > 0
```

<a id="sym-1315713"></a>

## UE::Anim::FAttributeBlendData::HasContainerWeights

Source/Runtime/Engine/Private/Animation/AttributeBlendData.cpp, строка 374 · function

```
bool UE::Anim::FAttributeBlendData::HasContainerWeights() const
```

AST · строки 374–377

```
376 Возвращает HighestBoneWeightedIndices.Num() == 0
```

<a id="sym-1315714"></a>

## UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier

Source/Runtime/Engine/Private/Animation/AttributeIdentifier.cpp, строка 13 · function

```
FAnimationAttributeIdentifier UAnimationAttributeIdentifierExtensions::CreateAttributeIdentifier(UAnimationAsset * AnimationAsset,const FName AttributeName,const FName BoneName,UScriptStruct * AttributeType,bool bValidateExistsOnAsset)
```

AST · строки 13–84

```
15 Объявляет — FAnimationAttributeIdentifier Identifier;
18 Если (AttributeType)
20   Если (UE::Anim::AttributeTypes::IsTypeRegistered(AttributeType))
22     Если (AnimationAsset)
24       Объявляет — const USkeleton* Skeleton = AnimationAsset->GetSkeleton();
25       Если (Skeleton)
28         Объявляет — const int32 BoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(BoneName);
29         Если (BoneIndex != INDEX_NONE)
31           Записывает в Identifier.Name значение AttributeName
32           Записывает в Identifier.BoneName значение BoneName
33           Записывает в Identifier.BoneIndex значение BoneIndex
34           Записывает в Identifier.ScriptStruct значение AttributeType
35           Записывает в Identifier.ScriptStructPath значение AttributeType
38           Если (bValidateExistsOnAsset)
40             Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimationAsset);
41             Если (AnimSequence)
43               Если (AnimSequence->GetDataModel()->FindAttribute(Identifier) == nullptr)
45                 Записывает в Identifier значение FAnimationAttributeIdentifier()
46                 Вызывает UE_LOGF(LogAnimation, Warning, "Attribute %ls does not exists on AnimationAsset %ls provided for CreateAttributeIdentifier", *Identifier.ToString(), *AnimationAsset->GetName())
49             Иначе
51               Вызывает UE_LOGF(LogAnimation, Warning, "Cannot validate if Attribute %ls exists on AnimationAsset %ls because it is not an AnimationSequence", *Identifier.ToString(), *AnimationAsset->GetName())
52               Записывает в Identifier значение FAnimationAttributeIdentifier()
56           Возвращает Identifier
58         Иначе
60           Вызывает UE_LOGF(LogAnimation, Warning, "Bone name %ls provided for CreateAttributeIdentifier does not exist on the Skeleton %ls", *BoneName.ToString(), *Skeleton->GetName())
63       Иначе
65         Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton for provided Animation Asset %ls in CreateAttributeIdentifier is null", *AnimationAsset->GetName())
68     Иначе
70       Вызывает UE_LOGF(LogAnimation, Warning, "Invalid Animation Asset provided for CreateAttributeIdentifier")
73   Иначе
75     Вызывает UE_LOGF(LogAnimation, Warning, "Attribute type %ls provided for CreateAttributeIdentifier has not been registered see AttributeTypes::RegisterType", *AttributeType->GetName())
78 Иначе
80   Вызывает UE_LOGF(LogAnimation, Warning, "Invalid (null) Attribute type provided for CreateAttributeIdentifier")
83 Возвращает Identifier
```

<a id="sym-1315715"></a>

## UE::Anim::FAttributeTypeRegistrar::RegisterBuiltInTypes

Source/Runtime/Engine/Private/Animation/AttributeTypes.cpp, строка 22 · function

```
void UE::Anim::FAttributeTypeRegistrar::RegisterBuiltInTypes()
```

AST · строки 22–30

```
24 Вызывает AttributeTypes::RegisterType<FFloatAnimationAttribute>()
25 Вызывает AttributeTypes::RegisterType<FIntegerAnimationAttribute>()
26 Вызывает AttributeTypes::RegisterType<FStringAnimationAttribute>()
27 Вызывает AttributeTypes::RegisterType<FTransformAnimationAttribute>()
28 Вызывает AttributeTypes::RegisterType<FVectorAnimationAttribute>()
29 Вызывает AttributeTypes::RegisterType<FQuaternionAnimationAttribute>()
```

<a id="sym-1315716"></a>

## UE::Anim::FAttributeTypeRegistrar::RegisterUserDefinedStructTypes

Source/Runtime/Engine/Private/Animation/AttributeTypes.cpp, строка 32 · function

```
void UE::Anim::FAttributeTypeRegistrar::RegisterUserDefinedStructTypes()
```

AST · строки 32–38

```
34 Перебор — for (const TSoftObjectPtr<UUserDefinedStruct>& UserDefinedStruct : UAnimationSettings::Get()->UserDefinedStructAttributes)
36   Вызывает AttributeTypes::RegisterNonBlendableType(UserDefinedStruct.LoadSynchronous())
```

<a id="sym-1315717"></a>

## UE::Anim::__anon654a15500102

Source/Runtime/Engine/Private/Animation/AttributeTypes.cpp, строка 42 · function

```
UE::Anim::__anon654a15500102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Вызывает FAttributeTypeRegistrar::RegisterBuiltInTypes()
```

<a id="sym-1315718"></a>

## UE::Anim::__anon654a15500202

Source/Runtime/Engine/Private/Animation/AttributeTypes.cpp, строка 47 · function

```
UE::Anim::__anon654a15500202()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Вызывает FAttributeTypeRegistrar::RegisterUserDefinedStructTypes()
```

<a id="sym-1315719"></a>

## UE::Anim::AttributeTypes::RegisterNonBlendableType

Source/Runtime/Engine/Private/Animation/AttributeTypes.cpp, строка 51 · function

```
bool UE::Anim::AttributeTypes::RegisterNonBlendableType(const UScriptStruct * InScriptStruct)
```

AST · строки 51–69

```
53 Если (!InScriptStruct)
55   Возвращает false
58 Если (IsTypeRegistered(InScriptStruct))
60   Возвращает false
63 Вызывает AttributeTypes::RegisteredTypes.Add(InScriptStruct)
64 Вызывает AttributeTypes::Operators.Add(MakeUnique<FNonBlendableAttributeBlendOperator>(InScriptStruct))
66 Вызывает OnAttributeTypesChangedDelegate.Broadcast(InScriptStruct, true)
68 Возвращает true
```

<a id="sym-1315720"></a>

## UE::Anim::AttributeTypes::UnregisterType

Source/Runtime/Engine/Private/Animation/AttributeTypes.cpp, строка 71 · function

```
void UE::Anim::AttributeTypes::UnregisterType(const UScriptStruct * InScriptStruct)
```

AST · строки 71–84

```
73 Если (UObjectInitialized())
75   Объявляет — const int32 Index = AttributeTypes::RegisteredTypes.IndexOfByKey(InScriptStruct);
76   Если (Index != INDEX_NONE)
78     Вызывает AttributeTypes::RegisteredTypes.RemoveAtSwap(Index)
79     Вызывает AttributeTypes::Operators.RemoveAtSwap(Index)
83 Вызывает OnAttributeTypesChangedDelegate.Broadcast(InScriptStruct, false)
```

<a id="sym-1315721"></a>

## UE::Anim::Attributes::GetAttributeValue

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 19 · function

```
void UE::Anim::Attributes::GetAttributeValue(FStackAttributeContainer & OutAttributes,const FCompactPoseBoneIndex & PoseBoneIndex,const FAnimatedBoneAttribute & Attribute,const FAnimExtractContext & ExtractionContext)
```

Передаёт управление GetAttributeValue с аргументами OutAttributes, PoseBoneIndex, Attribute, ExtractionContext.CurrentTime. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает GetAttributeValue(OutAttributes, PoseBoneIndex, Attribute, ExtractionContext.CurrentTime)
```

<a id="sym-1315722"></a>

## UE::Anim::Attributes::GetAttributeValue

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 24 · function

```
void UE::Anim::Attributes::GetAttributeValue(FStackAttributeContainer & OutAttributes,const FCompactPoseBoneIndex & PoseBoneIndex,const FAnimatedBoneAttribute & Attribute,double CurrentTime)
```

AST с фрагментами · строки 24–33

```
27 Если (Attribute.Identifier.IsValid())
29   Объявляет — uint8* AttributeDataPtr = OutAttributes.FindOrAdd(Attribute.Identifier.GetType(), FAttributeId(Attribute.Identifier.GetName(), PoseBoneIndex));
30   Вызывает check(AttributeDataPtr) Attribute.Curve.EvaluateToPtr(Attribute.Identifier.GetType(), CurrentTime, AttributeDataPtr)
```

<a id="sym-1315723"></a>

## UE::Anim::Attributes::BlendAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 36 · function

```
void UE::Anim::Attributes::BlendAttributes(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,FStackAttributeContainer & OutAttributes)
```

AST · строки 36–55

```
38 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributes)
40 Если (SourceAttributes.Num())
42   Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
43   Перебор — for (const FStackAttributeContainer& CustomAttributes : SourceAttributes)
45     Вызывает UniqueStructs.Append(CustomAttributes.GetUniqueTypes())
48   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
50     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
51     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerContainerWeighted(SourceAttributes, SourceWeights, WeakScriptStruct.Get());
52     Вызывает Operator->Blend(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315724"></a>

## UE::Anim::Attributes::BlendAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 57 · function

```
void UE::Anim::Attributes::BlendAttributes(const TArrayView<const FStackAttributeContainer * const> SourceAttributes,const TArrayView<const float> SourceWeights,FStackAttributeContainer & OutAttributes)
```

AST · строки 57–76

```
59 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributes_Indirect)
61 Если (SourceAttributes.Num())
63   Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
64   Перебор — for (const FStackAttributeContainer* CustomAttributes : SourceAttributes)
66     Вызывает UniqueStructs.Append(CustomAttributes->GetUniqueTypes())
69   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
71     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
72     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerContainerPtrWeighted(SourceAttributes, SourceWeights, WeakScriptStruct.Get());
73     Вызывает Operator->Blend(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315725"></a>

## UE::Anim::Attributes::BlendAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 78 · function

```
void UE::Anim::Attributes::BlendAttributes(const TArrayView<const FStackAttributeContainer> SourceAttributes,const TArrayView<const float> SourceWeights,const TArrayView<const int32> SourceWeightsIndices,FStackAttributeContainer & OutAttributes)
```

AST · строки 78–97

```
80 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributes_WeightsIndices)
82 Если (SourceAttributes.Num())
84   Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
85   Перебор — for (const FStackAttributeContainer& CustomAttributes : SourceAttributes)
87     Вызывает UniqueStructs.Append(CustomAttributes.GetUniqueTypes())
90   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
92     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
93     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerContainerRemappedWeighted(SourceAttributes, SourceWeights, SourceWeightsIndices, WeakScriptStruct.Get());
94     Вызывает Operator->Blend(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315726"></a>

## UE::Anim::Attributes::OverrideAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 99 · function

```
void UE::Anim::Attributes::OverrideAttributes(const FStackAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,float Weight)
```

AST · строки 99–116

```
101 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverrideAttributes_Weighted)
103 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
104 Вызывает UniqueStructs.Append(SourceAttributes.GetUniqueTypes())
105 Вызывает UniqueStructs.Append(OutAttributes.GetUniqueTypes())
107 Объявляет — const FStackAttributeContainer* Array[] = { &SourceAttributes };
108 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
110   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
113   Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::SingleContainerUniformWeighted(Array, Weight, WeakScriptStruct.Get());
114   Вызывает Operator->Override(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315727"></a>

## UE::Anim::Attributes::AccumulateAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 118 · function

```
void UE::Anim::Attributes::AccumulateAttributes(const FStackAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 118–133

```
120 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AccumulateAttributes)
122 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
123 Вызывает UniqueStructs.Append(SourceAttributes.GetUniqueTypes())
124 Вызывает UniqueStructs.Append(OutAttributes.GetUniqueTypes())
126 Объявляет — const FStackAttributeContainer* Array[] = { &SourceAttributes };
127 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
129   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
130   Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::SingleAdditiveContainerUniformWeighted(Array, Weight, AdditiveType, WeakScriptStruct.Get());
131   Вызывает Operator->Accumulate(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315728"></a>

## UE::Anim::Attributes::AccumulateAttributesWithOverrideWeights

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 135 · function

```
void UE::Anim::Attributes::AccumulateAttributesWithOverrideWeights(const FStackAttributeContainer & SourceAttributes,FStackAttributeContainer & OutAttributes,const TMap<FAttributeId,float> & AttributeWeightOverrides,float Weight,EAdditiveAnimationType AdditiveType)
```

AST · строки 135–150

```
137 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AccumulateAttributesWithOverrideWeights)
139 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
140 Вызывает UniqueStructs.Append(SourceAttributes.GetUniqueTypes())
141 Вызывает UniqueStructs.Append(OutAttributes.GetUniqueTypes())
143 Объявляет — const FStackAttributeContainer* Array[] = { &SourceAttributes };
144 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
146   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
147   Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::SingleAdditiveContainerWithOverrideWeights(Array, AttributeWeightOverrides, Weight, AdditiveType, WeakScriptStruct.Get());
148   Вызывает Operator->AccumulateWithOverrideWeights(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315729"></a>

## UE::Anim::Attributes::ConvertToAdditive

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 153 · function

```
void UE::Anim::Attributes::ConvertToAdditive(const FStackAttributeContainer & BaseAttributes,FStackAttributeContainer & OutAdditiveAttributes)
```

AST · строки 153–169

```
155 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SubtractAttributes)
157 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
158 Вызывает UniqueStructs.Append(BaseAttributes.GetUniqueTypes())
160 Объявляет — const FStackAttributeContainer* Array[] = { &BaseAttributes };
161 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
163   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
166   Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::SingleContainerUniformWeighted(Array, 1.f, WeakScriptStruct.Get());
167   Вызывает Operator->ConvertToAdditive(AttributeBlendData, &OutAdditiveAttributes)
```

<a id="sym-1315730"></a>

## UE::Anim::Attributes::CopyAndRemapAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 171 · function

```
void UE::Anim::Attributes::CopyAndRemapAttributes(const FMeshAttributeContainer & SourceAttributes,FStackAttributeContainer & TargetAttributes,const TMap<int32,int32> & BoneMapToSource,const FBoneContainer & RequiredBones)
```

AST · строки 171–206

```
173 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CopyAndRemapAttributes)
175 Перебор — for (const TWeakObjectPtr<UScriptStruct> WeakScriptStruct : SourceAttributes.GetUniqueTypes())
177   Объявляет — UScriptStruct* ScriptStruct = WeakScriptStruct.Get();
178   Объявляет — const int32 TypeIndex = SourceAttributes.FindTypeIndex(ScriptStruct);
179   Если (TypeIndex != INDEX_NONE)
181     Объявляет — const TArray<TWrappedAttribute<FDefaultAllocator>, FDefaultAllocator>& SourceValues = SourceAttributes.GetValues(TypeIndex);
182     Объявляет — const TArray<FAttributeId, FDefaultAllocator>& AttributeIds = SourceAttributes.GetKeys(TypeIndex);
185     Цикл — for (int32 EntryIndex = 0; EntryIndex < AttributeIds.Num(); ++EntryIndex)
187       Объявляет — const FAttributeId& AttributeId = AttributeIds[EntryIndex];
189       Объявляет — const int32* Value = BoneMapToSource.Find(AttributeId.GetIndex());
191       Если (Value)
193         Объявляет — const FMeshPoseBoneIndex MeshPoseIndex(*Value);
194         Объявляет — const FSkeletonPoseBoneIndex RemappedPoseBoneIndex = RequiredBones.GetSkeletonPoseIndexFromMeshPoseIndex(MeshPoseIndex);
195         Объявляет — const FCompactPoseBoneIndex CompactPoseIndex = RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(RemappedPoseBoneIndex);
196         Если (CompactPoseIndex.IsValid())
198           Объявляет — const FAttributeId NewInfo(AttributeId.GetName(), CompactPoseIndex.GetInt(), AttributeId.GetNamespace());
199           Объявляет — uint8* NewAttribute = TargetAttributes.FindOrAdd(ScriptStruct, NewInfo);
200           Вызывает ScriptStruct->CopyScriptStruct(NewAttribute, SourceValues[EntryIndex].GetPtr<void>())
```

<a id="sym-1315731"></a>

## UE::Anim::Attributes::InterpolateAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 208 · function

```
void UE::Anim::Attributes::InterpolateAttributes(FMeshAttributeContainer & FromAttributes,const FMeshAttributeContainer & ToAttributes,float Alpha)
```

AST · строки 208–340

```
210 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_InterpolateAttributes)
212 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>> FromUniqueStructs;
213 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>> ToUniqueStructs;
214 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>> OverlappingStructs;
216 Объявляет — const TArray<TWeakObjectPtr<UScriptStruct>, FDefaultAllocator>& SourceUniqueTypes = FromAttributes.GetUniqueTypes();
217 Объявляет — const TArray<TWeakObjectPtr<UScriptStruct>, FDefaultAllocator>& OutUniqueTypes = ToAttributes.GetUniqueTypes();
219 Перебор — for (const auto& Type : SourceUniqueTypes)
221   Если (OutUniqueTypes.Contains(Type))
223     Вызывает OverlappingStructs.Add(Type)
225   Иначе
227     Вызывает FromUniqueStructs.Add(Type)
231 Перебор — for (const auto& Type : OutUniqueTypes)
233   Если (!SourceUniqueTypes.Contains(Type))
235     Вызывает ToUniqueStructs.Add(Type)
243 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : FromUniqueStructs)
245   Объявляет — const int32 TypeIndex = FromAttributes.FindTypeIndex(WeakScriptStruct.Get());
246   Объявляет — const TArray<FAttributeId, FDefaultAllocator>& Identifiers = FromAttributes.GetKeys(TypeIndex);
247   Объявляет — const TArray<TWrappedAttribute<FDefaultAllocator>, FDefaultAllocator>& Values = FromAttributes.GetValues(TypeIndex);
249   Объявляет — FWrappedAttribute DefaultValue(WeakScriptStruct.Get());
250   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
251   Цикл — for (int32 EntryIndex = 0; EntryIndex < Identifiers.Num(); ++EntryIndex)
253     Объявляет — uint8* OutAttributeData = FromAttributes.Find(WeakScriptStruct.Get(), Identifiers[EntryIndex]);
254     Вызывает ensure(OutAttributeData)
257     Вызывает Operator->Interpolate(Values[EntryIndex].GetPtr<void>(), DefaultValue.GetPtr<void>(), 1.f - Alpha, (void*)OutAttributeData)
262 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : ToUniqueStructs)
264   Объявляет — const int32 TypeIndex = ToAttributes.FindTypeIndex(WeakScriptStruct.Get());
265   Объявляет — const TArray<FAttributeId, FDefaultAllocator>& Identifiers = ToAttributes.GetKeys(TypeIndex);
266   Объявляет — const TArray<TWrappedAttribute<FDefaultAllocator>, FDefaultAllocator>& Values = ToAttributes.GetValues(TypeIndex);
268   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
269   Цикл — for (int32 EntryIndex = 0; EntryIndex < Identifiers.Num(); ++EntryIndex)
271     Объявляет — const uint8* AttributeData = ToAttributes.Find(WeakScriptStruct.Get(), Identifiers[EntryIndex]);
272     Вызывает ensure(AttributeData)
274     Объявляет — uint8* OutAttributeData = FromAttributes.Add(WeakScriptStruct.Get(), Identifiers[EntryIndex]);
275     Вызывает ensure(OutAttributeData)
277     Вызывает Operator->Interpolate(OutAttributeData, AttributeData, Alpha, OutAttributeData)
283 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : OverlappingStructs)
285   Объявляет — const int32 FromTypeIndex = FromAttributes.FindTypeIndex(WeakScriptStruct.Get());
286   Объявляет — const TArray<FAttributeId, FDefaultAllocator>& FromIdentifiers = FromAttributes.GetKeys(FromTypeIndex);
287   Объявляет — const TArray<TWrappedAttribute<FDefaultAllocator>, FDefaultAllocator>& FromValues = FromAttributes.GetValues(FromTypeIndex);
289   Объявляет — const int32 ToTypeIndex = ToAttributes.FindTypeIndex(WeakScriptStruct.Get());
290   Объявляет — const TArray<FAttributeId, FDefaultAllocator>& ToIdentifiers = ToAttributes.GetKeys(ToTypeIndex);
291   Объявляет — const TArray<TWrappedAttribute<FDefaultAllocator>, FDefaultAllocator>& ToValues = ToAttributes.GetValues(ToTypeIndex);
293   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
295   Объявляет — FWrappedAttribute DefaultValue(WeakScriptStruct.Get());
297   Цикл — for (int32 EntryIndex = 0; EntryIndex < FromIdentifiers.Num(); ++EntryIndex)
299     Объявляет — const int32 FromValueIndex = EntryIndex;
300     Объявляет — const int32 ToValueIndex = ToIdentifiers.IndexOfByKey(FromIdentifiers[EntryIndex]);
302     Объявляет — uint8* FromAttributeData = FromAttributes.Find(WeakScriptStruct.Get(), FromIdentifiers[FromValueIndex]);
303     Вызывает ensure(FromAttributeData)
305     Объявляет — const uint8* ToAttributeData = nullptr;
306     Если (ToValueIndex != INDEX_NONE)
309       Записывает в ToAttributeData значение ToAttributes.Find(WeakScriptStruct.Get(), ToIdentifiers[ToValueIndex])
310       Вызывает ensure(ToAttributeData)
312     Иначе
315       Записывает в ToAttributeData значение DefaultValue.GetPtr<uint8>()
318     Вызывает ensure(ToAttributeData)
320     Вызывает Operator->Interpolate(FromAttributeData, ToAttributeData, Alpha, FromAttributeData)
323   Цикл — for (int32 EntryIndex = 0; EntryIndex < ToIdentifiers.Num(); ++EntryIndex)
325     Объявляет — const int32 ToValueIndex = EntryIndex;
326     Объявляет — const int32 FromValueIndex = FromIdentifiers.IndexOfByKey(ToIdentifiers[EntryIndex]);
327     Если (FromValueIndex == INDEX_NONE)
330       Объявляет — const uint8* ToAttributeData = ToAttributes.Find(WeakScriptStruct.Get(), ToIdentifiers[ToValueIndex]);
331       Вызывает ensure(ToAttributeData)
333       Объявляет — uint8* FromAttributeData = FromAttributes.Add(WeakScriptStruct.Get(), ToIdentifiers[ToValueIndex]);
334       Вызывает ensure(FromAttributeData)
336       Вызывает Operator->Interpolate(DefaultValue.GetPtr<uint8>(), ToAttributeData, Alpha, FromAttributeData)
```

<a id="sym-1315732"></a>

## UE::Anim::Attributes::BlendAttributesPerBone

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 342 · function

```
void UE::Anim::Attributes::BlendAttributesPerBone(const FStackAttributeContainer & SourceAttributes1,const FStackAttributeContainer & SourceAttributes2,const TArrayView<const float> WeightsOfSource2,FStackAttributeContainer & OutAttributes)
```

AST · строки 342–356

```
344 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributesPerBone)
346 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
347 Вызывает UniqueStructs.Append(SourceAttributes1.GetUniqueTypes())
348 Вызывает UniqueStructs.Append(SourceAttributes2.GetUniqueTypes())
350 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
352   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
353   Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerBoneSingleContainerWeighted(SourceAttributes1, SourceAttributes2, WeightsOfSource2, WeakScriptStruct.Get());
354   Вызывает Operator->BlendPerBone(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315733"></a>

## UE::Anim::Attributes::BlendAttributesPerBone

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 358 · function

```
void UE::Anim::Attributes::BlendAttributesPerBone(TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> PerBoneInterpolationIndices,TArrayView<const FBlendSampleData> BlendSampleDataCache,FStackAttributeContainer & OutAttributes)
```

AST · строки 358–396

```
360 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributesPerBoneBlendSample)
362 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
363 Перебор — for (const FStackAttributeContainer& CustomAttributes : SourceAttributes)
365   Вызывает UniqueStructs.Append(CustomAttributes.GetUniqueTypes())
369 Объявляет — const bool bContainsPerBoneWeights = BlendSampleDataCache[0].PerBoneBlendData.Num() > 0;
370 Если (bContainsPerBoneWeights)
372   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
374     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
376     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerBoneBlendSamples(SourceAttributes, PerBoneInterpolationIndices, BlendSampleDataCache, WeakScriptStruct.Get());
377     Вызывает Operator->BlendPerBone(AttributeBlendData, &OutAttributes)
380 Иначе
382   Объявляет — TArrayView<float> Weights((float*)FMemory_Alloca(BlendSampleDataCache.Num() * sizeof(float)), BlendSampleDataCache.Num());
383   Цикл — for (int32 WeightIndex = 0; WeightIndex < BlendSampleDataCache.Num(); ++WeightIndex)
385     Записывает в Weights[WeightIndex] значение BlendSampleDataCache[WeightIndex].GetClampedWeight()
388   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
390     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
392     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerContainerWeighted(SourceAttributes, Weights, WeakScriptStruct.Get());
393     Вызывает Operator->Blend(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315734"></a>

## UE::Anim::Attributes::BlendAttributesPerBone

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 398 · function

```
void UE::Anim::Attributes::BlendAttributesPerBone(TArrayView<const FStackAttributeContainer> SourceAttributes,TArrayView<const int32> PerBoneInterpolationIndices,TArrayView<const FBlendSampleData> BlendSampleDataCache,TArrayView<const int32> BlendSampleDataCacheIndices,FStackAttributeContainer & OutAttributes)
```

AST · строки 398–436

```
400 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributesPerBoneBlendSample)
402 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
403 Перебор — for (const FStackAttributeContainer& CustomAttributes : SourceAttributes)
405   Вызывает UniqueStructs.Append(CustomAttributes.GetUniqueTypes())
409 Объявляет — const bool bContainsPerBoneWeights = BlendSampleDataCache[0].PerBoneBlendData.Num() > 0;
410 Если (bContainsPerBoneWeights)
412   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
414     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
416     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerBoneRemappedBlendSamples(SourceAttributes, PerBoneInterpolationIndices, BlendSampleDataCache, BlendSampleDataCacheIndices, WeakScriptStruct.Get());
417     Вызывает Operator->BlendPerBone(AttributeBlendData, &OutAttributes)
420 Иначе
422   Объявляет — TArrayView<float> Weights((float*)FMemory_Alloca(BlendSampleDataCacheIndices.Num() * sizeof(float)), BlendSampleDataCacheIndices.Num());
423   Цикл — for (int32 WeightIndex = 0; WeightIndex < BlendSampleDataCacheIndices.Num(); ++WeightIndex)
425     Записывает в Weights[WeightIndex] значение BlendSampleDataCache[BlendSampleDataCacheIndices[WeightIndex]].GetClampedWeight()
428   Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
430     Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
432     Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerContainerWeighted(SourceAttributes, Weights, WeakScriptStruct.Get());
433     Вызывает Operator->Blend(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315735"></a>

## UE::Anim::Attributes::BlendAttributesPerBoneFilter

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 438 · function

```
void UE::Anim::Attributes::BlendAttributesPerBoneFilter(const FStackAttributeContainer & BaseAttributes,const TArrayView<const FStackAttributeContainer> BlendAttributes,const TConstArrayView<FPerBoneBlendWeight> BoneBlendWeights,FStackAttributeContainer & OutAttributes)
```

AST · строки 438–456

```
440 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendAttributesPerBoneFilter)
442 Объявляет — TSet<TWeakObjectPtr<UScriptStruct>, DefaultKeyFuncs<TWeakObjectPtr<UScriptStruct>>, TInlineSetAllocator<4>> UniqueStructs;
443 Перебор — for (const FStackAttributeContainer& CustomAttributes : BlendAttributes)
445   Вызывает UniqueStructs.Append(CustomAttributes.GetUniqueTypes())
448 Вызывает UniqueStructs.Append(BaseAttributes.GetUniqueTypes())
450 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : UniqueStructs)
452   Объявляет — const IAttributeBlendOperator* Operator = AttributeTypes::GetTypeOperator(WeakScriptStruct);
453   Объявляет — FAttributeBlendData AttributeBlendData = FAttributeBlendData::PerBoneFilteredWeighted(BaseAttributes, BlendAttributes, BoneBlendWeights, WeakScriptStruct.Get());
454   Вызывает Operator->BlendPerBone(AttributeBlendData, &OutAttributes)
```

<a id="sym-1315736"></a>

## UE::Anim::Attributes::MirrorAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 458 · function

```
void UE::Anim::Attributes::MirrorAttributes(FStackAttributeContainer & CustomAttributes,const UMirrorDataTable & MirrorTable)
```

AST · строки 458–462

```
460 Объявляет — static const TArray<FCompactPoseBoneIndex> CompactPoseMirrorBones;
461 Вызывает Attributes::MirrorAttributes(CustomAttributes, MirrorTable, CompactPoseMirrorBones)
```

<a id="sym-1315737"></a>

## UE::Anim::Attributes::MirrorAttributes

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 466 · function

```
void UE::Anim::Attributes::MirrorAttributes(FStackAttributeContainer & CustomAttributes,const UMirrorDataTable & MirrorTable,const TArray<FCompactPoseBoneIndex> & CompactPoseMirrorBones)
```

AST · строки 466–618

```
468 Операция — struct FMirrorSet { /** Pointers to attribute values */ TArray<uint8*, FAnimStackAllocator> DataPtrsA; TArray<uint8*, FAnimStackAllocator> DataPtrsB; /** Identifier of the attribute */ TArray <const FAttributeId*, FAnimStackAllocator> IdentifiersA; TArray <const FAttributeId*, FAnimStackAllocator> IdentifiersB; int32 MirrorIndexA; int32 MirrorIndexB; void Reset() { DataPtrsA.Reset(); DataPtrsB.Reset(), IdentifiersA.Reset(); IdentifiersB.Reset(); } }
481 Объявляет — TArray<FMirrorSet, FAnimStackAllocator> MirrorSets;
483 Объявляет — auto AddUnique = [&MirrorSets](int32 IndexA, int32 IndexB) -> bool { for (FMirrorSet& CurSet : MirrorSets) { if ( (CurSet.MirrorIndexA == IndexA && CurSet.MirrorIndexB == IndexB) || (CurSet.MirrorIndexB == IndexA && CurSet.MirrorIndexA == IndexB) ) { return false; } } FMirrorSet& NewSet = MirrorSets.Emplace_GetRef(); NewSet.MirrorIndexA = IndexA; NewSet.MirrorIndexB = IndexB; return true; };
500 Объявляет — TArray<int32> SortedBoneIndices;
501 Перебор — for (const TWeakObjectPtr<UScriptStruct>& WeakScriptStruct : CustomAttributes.GetUniqueTypes())
503   Объявляет — const int32 TypeIndex = CustomAttributes.FindTypeIndex(WeakScriptStruct.Get());
504   Если (TypeIndex != INDEX_NONE)
506     Вызывает MirrorSets.Reset()
507     Объявляет — const TConstArrayView<int32> UniqueBoneIndices = CustomAttributes.GetUniqueTypedBoneIndices(TypeIndex);
508     Записывает в SortedBoneIndices значение UniqueBoneIndices
509     Вызывает SortedBoneIndices.Sort()
511     Если (CompactPoseMirrorBones.Num())
513       Перебор — for (int32 CurBoneIndex : UniqueBoneIndices)
516         Если (CompactPoseMirrorBones.IsValidIndex(CurBoneIndex))
518           Объявляет — int32 MirrorBoneIndex = CompactPoseMirrorBones[CurBoneIndex].GetInt();
519           Если (CurBoneIndex != MirrorBoneIndex && CompactPoseMirrorBones.IsValidIndex(MirrorBoneIndex))
521             Объявляет — int32 SwapCheckBoneIndex = CompactPoseMirrorBones[MirrorBoneIndex].GetInt();
522             Если (SwapCheckBoneIndex == CurBoneIndex && Algo::BinarySearch(SortedBoneIndices, MirrorBoneIndex))
524               Вызывает AddUnique(CurBoneIndex, MirrorBoneIndex)
530     Иначе
533       Перебор — for (int32 CurBoneIndex : UniqueBoneIndices)
536         Объявляет — int32 MirrorBoneIndex = MirrorTable.BoneToMirrorBoneIndex[CurBoneIndex].GetInt();
537         Объявляет — int32 SwapCheckBoneIndex = MirrorTable.BoneToMirrorBoneIndex[MirrorBoneIndex].GetInt();
540         Если (MirrorBoneIndex != INDEX_NONE && CurBoneIndex != INDEX_NONE && CurBoneIndex != MirrorBoneIndex && SwapCheckBoneIndex == CurBoneIndex && Algo::BinarySearch(SortedBoneIndices, MirrorBoneIndex))
543           Вызывает AddUnique(CurBoneIndex, MirrorBoneIndex)
548     Объявляет — TArrayView<TWrappedAttribute<FAnimStackAllocator>> ValuesArray = FStackAttributeContainerAccessor::GetValues(CustomAttributes, TypeIndex);
549     Объявляет — const TConstArrayView<FAttributeId> AttributeIdentifiers = CustomAttributes.GetKeys(TypeIndex);
552     Цикл — for (int32 AttributeIndex = 0; AttributeIndex < AttributeIdentifiers.Num(); ++AttributeIndex)
554       Объявляет — const FAttributeId& AttributeIdentifier = AttributeIdentifiers[AttributeIndex];
555       Объявляет — uint8* DataPtr = ValuesArray[AttributeIndex].GetPtr<uint8>();
556       Перебор — for (FMirrorSet& CurSet : MirrorSets)
558         Если (CurSet.MirrorIndexA == AttributeIdentifier.GetIndex())
560           Вызывает CurSet.IdentifiersA.Emplace(&AttributeIdentifier)
561           Вызывает CurSet.DataPtrsA.Emplace(DataPtr)
563         Иначе
563           Если (CurSet.MirrorIndexB == AttributeIdentifier.GetIndex())
565             Вызывает CurSet.IdentifiersB.Emplace(&AttributeIdentifier)
566             Вызывает CurSet.DataPtrsB.Emplace(DataPtr)
571     Перебор — for (FMirrorSet& CurSet : MirrorSets)
573       Цикл — for (int32 IndexA = 0; IndexA < CurSet.IdentifiersA.Num(); ++IndexA)
575         Объявляет — const FAttributeId* IndexAId = CurSet.IdentifiersA[IndexA];
576         Объявляет — uint8* IndexADataPtr = CurSet.DataPtrsA[IndexA];
577         Цикл — for (int32 IndexB = 0; IndexB < CurSet.IdentifiersB.Num(); ++IndexB)
579           Объявляет — const FAttributeId* IndexBId = CurSet.IdentifiersB[IndexB];
580           Если (IndexAId->GetName() == IndexBId->GetName() && IndexAId->GetNamespace() == IndexBId->GetNamespace())
582             Объявляет — uint8* IndexBDataPtr = CurSet.DataPtrsB[IndexB];
583             Объявляет — TWrappedAttribute<FAnimStackAllocator> SwapStruct(WeakScriptStruct.Get());
584             Вызывает WeakScriptStruct->CopyScriptStruct(SwapStruct.GetPtr<void>(), IndexADataPtr)
585             Вызывает WeakScriptStruct->CopyScriptStruct(IndexADataPtr, IndexBDataPtr)
586             Вызывает WeakScriptStruct->CopyScriptStruct(IndexBDataPtr, SwapStruct.GetPtr<void>())
587             Выходит из ближайшего цикла или switch — break;
595 Объявляет — const IAnimRootMotionProvider* RootMotionProvider = IAnimRootMotionProvider::Get();
597 Если (RootMotionProvider != nullptr && MirrorTable.bMirrorRootMotion)
599   Объявляет — FTransform RootMotionTransformDelta = FTransform::Identity;
600   Если (RootMotionProvider->ExtractRootMotion(CustomAttributes, RootMotionTransformDelta))
602     Объявляет — auto MirrorTransform = [](const FTransform& SourceTransform, EAxis::Type MirrorAxis) { FVector T = SourceTransform.GetTranslation(); T = FAnimationRuntime::MirrorVector(T, MirrorAxis); FQuat Q = SourceTransform.GetRotation(); Q = FAnimationRuntime::MirrorQuat(Q, MirrorAxis); FVector S = SourceTransform.GetScale3D(); return FTransform(Q, T, S); };
614     Записывает в RootMotionTransformDelta значение MirrorTransform(RootMotionTransformDelta, MirrorTable.MirrorAxis)
615     Вызывает RootMotionProvider->OverrideRootMotion(RootMotionTransformDelta, CustomAttributes)
```

<a id="sym-1315738"></a>

## UE::Anim::Attributes::MirrorAttributes::FMirrorSet::Reset

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 478 · function

```
void UE::Anim::Attributes::MirrorAttributes::FMirrorSet::Reset()
```

AST · строки 478–478

```
478 Вызывает DataPtrsA.Reset()
478 Операция — DataPtrsB.Reset(), IdentifiersA.Reset()
478 Вызывает IdentifiersB.Reset()
```

<a id="sym-1315739"></a>

## UE::Anim::Attributes::MirrorAttributes::__anon6dff34f20102

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 484 · function

```
bool UE::Anim::Attributes::MirrorAttributes::__anon6dff34f20102(int32 IndexA, int32 IndexB)
```

Лямбда AST · строки 484–497

```
483 Захват лямбды — [&MirrorSets]
485 Перебор — for (FMirrorSet& CurSet : MirrorSets)
487   Если ( (CurSet.MirrorIndexA == IndexA && CurSet.MirrorIndexB == IndexB) || (CurSet.MirrorIndexB == IndexA && CurSet.MirrorIndexA == IndexB) )
490     Возвращает false
493 Объявляет — FMirrorSet& NewSet = MirrorSets.Emplace_GetRef();
494 Записывает в NewSet.MirrorIndexA значение IndexA
495 Записывает в NewSet.MirrorIndexB значение IndexB
496 Возвращает true
```

<a id="sym-1315740"></a>

## UE::Anim::Attributes::MirrorAttributes::__anon6dff34f20202

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 603 · function

```
UE::Anim::Attributes::MirrorAttributes::__anon6dff34f20202(const FTransform& SourceTransform, EAxis::Type MirrorAxis)
```

Лямбда AST · строки 603–612

```
602 Захват лямбды — []
604 Объявляет — FVector T = SourceTransform.GetTranslation();
605 Записывает в T значение FAnimationRuntime::MirrorVector(T, MirrorAxis)
606 Объявляет — FQuat Q = SourceTransform.GetRotation();
607 Записывает в Q значение FAnimationRuntime::MirrorQuat(Q, MirrorAxis)
609 Объявляет — FVector S = SourceTransform.GetScale3D();
611 Возвращает FTransform(Q, T, S)
```

<a id="sym-1315741"></a>

## UE::Anim::Attributes::GetAttributeBlendType

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 620 · function

```
ECustomAttributeBlendType UE::Anim::Attributes::GetAttributeBlendType(const FName & InName)
```

AST · строки 620–625

```
622 Объявляет — const UAnimationSettings* Settings = UAnimationSettings::Get();
623 Объявляет — const ECustomAttributeBlendType* ModePtr = Settings->AttributeBlendModes.Find(InName);
624 Возвращает ModePtr ? *ModePtr : Settings->DefaultAttributeBlendMode
```

<a id="sym-1315742"></a>

## UE::Anim::Attributes::GetAttributeBlendType

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 627 · function

```
ECustomAttributeBlendType UE::Anim::Attributes::GetAttributeBlendType(const FAttributeId & Info)
```

AST · строки 627–639

```
629 Объявляет — const UAnimationSettings* Settings = UAnimationSettings::Get();
631 Объявляет — TArray<FName> Names;
632 Вызывает Settings->AttributeBlendModes.GenerateKeyArray(Names)
633 Объявляет — const FName* NamePtr = Names.FindByPredicate([Info](const FName& Name) { return Name == Info.GetName(); });
638 Возвращает NamePtr ? Settings->AttributeBlendModes.FindChecked(*NamePtr) : Settings->DefaultAttributeBlendMode
```

<a id="sym-1315743"></a>

## UE::Anim::Attributes::GetAttributeBlendType::__anon6dff34f20302

Source/Runtime/Engine/Private/Animation/AttributesRuntime.cpp, строка 634 · function

```
UE::Anim::Attributes::GetAttributeBlendType::__anon6dff34f20302(const FName& Name)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [Info]
635 Возвращает Name == Info.GetName()
```

<a id="sym-1315744"></a>

## IBlendProfileInterface::UpdateBoneWeights

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 11 · function

```
void IBlendProfileInterface::UpdateBoneWeights(FBlendSampleData & InOutCurrentData,const FAlphaBlend & BlendInfo,float BlendStartAlpha,float MainWeight,bool bInverse) const
```

AST · строки 11–19

```
13 Объявляет — const EBlendProfileMode Mode = GetMode();
15 Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < InOutCurrentData.PerBoneBlendData.Num(); ++PerBoneIndex)
17   Записывает в InOutCurrentData.PerBoneBlendData[PerBoneIndex] значение UBlendProfile::CalculateBoneWeight(GetBoneBlendScale(PerBoneIndex), Mode, BlendInfo, BlendStartAlpha, MainWeight, bInverse)
```

<a id="sym-1315745"></a>

## FBlendProfileInterfaceWrapper::UpdateCachedBlendProfile

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 21 · function

```
void FBlendProfileInterfaceWrapper::UpdateCachedBlendProfile()
```

AST · строки 21–34

```
23 Если (!bIsSkeletonBlendProfile && BlendProfileProvider.GetObject() && BlendProfile)
25   Если (BlendProfileProvider.GetObject() && BlendProfile)
27     Вызывает BlendProfileProvider->ConstructBlendProfile(BlendProfile)
29   Иначе
31     Записывает в BlendProfile значение nullptr
```

<a id="sym-1315746"></a>

## FBlendProfileInterfaceWrapper::SetBlendProfileProvider

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 36 · function

```
void FBlendProfileInterfaceWrapper::SetBlendProfileProvider(TObjectPtr<UObject> Provider,IBlendProfileProviderInterface * ProviderInterface,UObject * Outer)
```

AST · строки 36–53

```
38 Вызывает BlendProfileProvider.SetObject(Provider)
39 Вызывает BlendProfileProvider.SetInterface(ProviderInterface)
41 Если (BlendProfileProvider)
43   Если (!BlendProfile || BlendProfile->GetOuter() != Outer)
45     Записывает в BlendProfile значение NewObject<UBlendProfile>(Outer)
48   Вызывает BlendProfile->ClearEntries()
49   Вызывает BlendProfileProvider->ConstructBlendProfile(BlendProfile)
52 Записывает в bIsSkeletonBlendProfile значение false
```

<a id="sym-1315747"></a>

## FBlendProfileInterfaceWrapper::SetSkeletonBlendProfile

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 55 · function

```
void FBlendProfileInterfaceWrapper::SetSkeletonBlendProfile(TObjectPtr<UBlendProfile> InBlendProfile)
```

AST · строки 55–63

```
57 Вызывает BlendProfileProvider.SetObject(nullptr)
58 Вызывает BlendProfileProvider.SetInterface(nullptr)
60 Записывает в BlendProfile значение InBlendProfile
62 Записывает в bIsSkeletonBlendProfile значение true
```

<a id="sym-1315748"></a>

## UBlendProfile::UBlendProfile

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 65 · function

```
UBlendProfile::UBlendProfile()
```

AST · строки 65–74

```
66 Инициализирует — : OwningSkeleton(nullptr) , Mode(EBlendProfileMode::WeightFactor)
70 Если (USkeleton* OuterAsSkeleton = Cast<USkeleton>(GetOuter()))
72   Вызывает SetSkeleton(OuterAsSkeleton)
```

<a id="sym-1315749"></a>

## UBlendProfile::SetBoneBlendScale

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 76 · function

```
void UBlendProfile::SetBoneBlendScale(int32 InBoneIdx,float InScale,bool bRecurse,bool bCreate)
```

AST · строки 76–93

```
79 Вызывает SetSingleBoneBlendScale(InBoneIdx, InScale, bCreate)
81 Если (bRecurse)
83   Объявляет — const FReferenceSkeleton& RefSkeleton = OwningSkeleton->GetReferenceSkeleton();
84   Объявляет — const int32 NumBones = RefSkeleton.GetNum();
85   Цикл — for(int32 ChildIdx = InBoneIdx + 1 ; ChildIdx < NumBones ; ++ChildIdx)
87     Если (RefSkeleton.BoneIsChildOf(ChildIdx, InBoneIdx))
89       Вызывает SetSingleBoneBlendScale(ChildIdx, InScale, bCreate)
```

<a id="sym-1315750"></a>

## UBlendProfile::SetBoneBlendScale

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 95 · function

```
void UBlendProfile::SetBoneBlendScale(const FName & InBoneName,float InScale,bool bRecurse,bool bCreate)
```

AST · строки 95–100

```
97 Объявляет — int32 BoneIndex = OwningSkeleton->GetReferenceSkeleton().FindBoneIndex(InBoneName);
99 Вызывает SetBoneBlendScale(BoneIndex, InScale, bRecurse, bCreate)
```

<a id="sym-1315751"></a>

## UBlendProfile::RemoveEntry

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 102 · function

```
void UBlendProfile::RemoveEntry(int32 InBoneIdx)
```

AST · строки 102–109

```
104 Вызывает Modify()
105 Вызывает ProfileEntries.RemoveAll([InBoneIdx](const FBlendProfileBoneEntry& Current) { return Current.BoneReference.BoneIndex == InBoneIdx; })
```

<a id="sym-1315752"></a>

## UBlendProfile::RemoveEntry::__anonf2acb09d0102

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 106 · function

```
UBlendProfile::RemoveEntry::__anonf2acb09d0102(const FBlendProfileBoneEntry& Current)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [InBoneIdx]
107 Возвращает Current.BoneReference.BoneIndex == InBoneIdx
```

<a id="sym-1315753"></a>

## UBlendProfile::RefreshBoneEntry

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 111 · function

```
void UBlendProfile::RefreshBoneEntry(int32 InBoneIndex)
```

AST · строки 111–123

```
113 Объявляет — FBlendProfileBoneEntry* FoundEntry = ProfileEntries.FindByPredicate([InBoneIndex](const FBlendProfileBoneEntry& Entry) { return Entry.BoneReference.BoneIndex == InBoneIndex; });
118 Если (FoundEntry)
120   Записывает в FoundEntry->BoneReference.BoneName значение OwningSkeleton->GetReferenceSkeleton().GetBoneName(InBoneIndex)
121   Вызывает FoundEntry->BoneReference.Initialize(OwningSkeleton)
```

<a id="sym-1315754"></a>

## UBlendProfile::RefreshBoneEntry::__anonf2acb09d0202

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 114 · function

```
UBlendProfile::RefreshBoneEntry::__anonf2acb09d0202(const FBlendProfileBoneEntry& Entry)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [InBoneIndex]
115 Возвращает Entry.BoneReference.BoneIndex == InBoneIndex
```

<a id="sym-1315755"></a>

## UBlendProfile::RefreshBoneEntriesFromName

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 125 · function

```
void UBlendProfile::RefreshBoneEntriesFromName()
```

AST · строки 125–131

```
127 Перебор — for (FBlendProfileBoneEntry& Entry : ProfileEntries)
129   Вызывает Entry.BoneReference.Initialize(OwningSkeleton)
```

<a id="sym-1315756"></a>

## UBlendProfile::CleanupBoneEntries

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 133 · function

```
void UBlendProfile::CleanupBoneEntries()
```

AST · строки 133–139

```
135 Вызывает ProfileEntries.RemoveAll([](const FBlendProfileBoneEntry& Entry) { return !Entry.BoneReference.HasValidSetup(); })
```

<a id="sym-1315757"></a>

## UBlendProfile::CleanupBoneEntries::__anonf2acb09d0302

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 136 · function

```
UBlendProfile::CleanupBoneEntries::__anonf2acb09d0302(const FBlendProfileBoneEntry& Entry)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Возвращает !Entry.BoneReference.HasValidSetup()
```

<a id="sym-1315758"></a>

## UBlendProfile::GetEntry

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 141 · function

```
const FBlendProfileBoneEntry & UBlendProfile::GetEntry(const int32 InEntryIdx) const
```

Возвращает результат индексирования ProfileEntries значением InEntryIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ProfileEntries.

Границы Ctags · строки 141–144

```
143 Возвращает ProfileEntries[InEntryIdx]
```

<a id="sym-1315759"></a>

## UBlendProfile::GetBoneBlendScale

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 146 · function

```
float UBlendProfile::GetBoneBlendScale(int32 InBoneIdx) const
```

AST · строки 146–159

```
148 Объявляет — const FBlendProfileBoneEntry* FoundEntry = ProfileEntries.FindByPredicate([InBoneIdx](const FBlendProfileBoneEntry& Entry) { return Entry.BoneReference.BoneIndex == InBoneIdx; });
153 Если (FoundEntry)
155   Возвращает FoundEntry->BlendScale
158 Возвращает GetDefaultBlendScale()
```

<a id="sym-1315760"></a>

## UBlendProfile::GetBoneBlendScale::__anonf2acb09d0402

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 149 · function

```
UBlendProfile::GetBoneBlendScale::__anonf2acb09d0402(const FBlendProfileBoneEntry& Entry)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [InBoneIdx]
150 Возвращает Entry.BoneReference.BoneIndex == InBoneIdx
```

<a id="sym-1315761"></a>

## UBlendProfile::GetBoneBlendScale

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 161 · function

```
float UBlendProfile::GetBoneBlendScale(const FName & InBoneName) const
```

AST · строки 161–174

```
163 Объявляет — const FBlendProfileBoneEntry* FoundEntry = ProfileEntries.FindByPredicate([InBoneName](const FBlendProfileBoneEntry& Entry) { return Entry.BoneReference.BoneName == InBoneName; });
168 Если (FoundEntry)
170   Возвращает FoundEntry->BlendScale
173 Возвращает GetDefaultBlendScale()
```

<a id="sym-1315762"></a>

## UBlendProfile::GetBoneBlendScale::__anonf2acb09d0502

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 164 · function

```
UBlendProfile::GetBoneBlendScale::__anonf2acb09d0502(const FBlendProfileBoneEntry& Entry)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [InBoneName]
165 Возвращает Entry.BoneReference.BoneName == InBoneName
```

<a id="sym-1315763"></a>

## UBlendProfile::SetSkeleton

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 176 · function

```
void UBlendProfile::SetSkeleton(USkeleton * InSkeleton)
```

AST · строки 176–194

```
178 Записывает в OwningSkeleton значение InSkeleton
180 Если (OwningSkeleton)
183   Перебор — for(FBlendProfileBoneEntry& Entry : ProfileEntries)
185     Вызывает Entry.BoneReference.Initialize(OwningSkeleton)
190 Вызывает ProfileEntries.RemoveAll([](const FBlendProfileBoneEntry& Current) { return Current.BoneReference.BoneIndex == INDEX_NONE; })
```

<a id="sym-1315764"></a>

## UBlendProfile::SetSkeleton::__anonf2acb09d0602

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 191 · function

```
UBlendProfile::SetSkeleton::__anonf2acb09d0602(const FBlendProfileBoneEntry& Current)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — []
192 Возвращает Current.BoneReference.BoneIndex == INDEX_NONE
```

<a id="sym-1315765"></a>

## UBlendProfile::PostLoad

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 196 · function

```
void UBlendProfile::PostLoad()
```

AST · строки 196–216

```
198 Вызывает Super::PostLoad()
200 Если (OwningSkeleton)
203   Перебор — for(FBlendProfileBoneEntry& Entry : ProfileEntries)
205     Вызывает Entry.BoneReference.Initialize(OwningSkeleton)
209 Ветка препроцессора — #if WITH_EDITOR
211   Вызывает ProfileEntries.RemoveAll([](const FBlendProfileBoneEntry& Current) { return Current.BoneReference.BoneIndex == INDEX_NONE; })
```

<a id="sym-1315766"></a>

## UBlendProfile::PostLoad::__anonf2acb09d0702

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 212 · function

```
UBlendProfile::PostLoad::__anonf2acb09d0702(const FBlendProfileBoneEntry& Current)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — []
213 Возвращает Current.BoneReference.BoneIndex == INDEX_NONE
```

<a id="sym-1315767"></a>

## UBlendProfile::GetEntryIndex

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 218 · function

```
int32 UBlendProfile::GetEntryIndex(const FSkeletonPoseBoneIndex InBoneIdx) const
```

AST · строки 218–229

```
220 Цикл — for(int32 Idx = 0 ; Idx < ProfileEntries.Num() ; ++Idx)
222   Объявляет — const FBlendProfileBoneEntry& Entry = ProfileEntries[Idx];
223   Если (Entry.BoneReference.BoneIndex == InBoneIdx.GetInt())
225     Возвращает Idx
228 Возвращает INDEX_NONE
```

<a id="sym-1315768"></a>

## UBlendProfile::GetEntryIndex

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 231 · function

```
int32 UBlendProfile::GetEntryIndex(const FName & InBoneName) const
```

AST · строки 231–242

```
233 Цикл — for(int32 Idx = 0 ; Idx < ProfileEntries.Num() ; ++Idx)
235   Объявляет — const FBlendProfileBoneEntry& Entry = ProfileEntries[Idx];
236   Если (Entry.BoneReference.BoneName == InBoneName)
238     Возвращает Idx
241 Возвращает INDEX_NONE
```

<a id="sym-1315769"></a>

## UBlendProfile::GetEntryBlendScale

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 244 · function

```
float UBlendProfile::GetEntryBlendScale(const int32 InEntryIdx) const
```

AST · строки 244–252

```
246 Если (ProfileEntries.IsValidIndex(InEntryIdx))
248   Возвращает ProfileEntries[InEntryIdx].BlendScale
251 Возвращает GetDefaultBlendScale()
```

<a id="sym-1315770"></a>

## UBlendProfile::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 254 · function

```
int32 UBlendProfile::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & BoneContainer,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

AST · строки 254–257

```
256 Возвращает GetEntryIndex(BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(InCompactPoseBoneIndex))
```

<a id="sym-1315771"></a>

## UBlendProfile::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 259 · function

```
int32 UBlendProfile::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

Возвращает результат GetEntryIndex с аргументами InSkeletonBoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает GetEntryIndex(InSkeletonBoneIndex)
```

<a id="sym-1315772"></a>

## UBlendProfile::SetSingleBoneBlendScale

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 264 · function

```
void UBlendProfile::SetSingleBoneBlendScale(int32 InBoneIdx,float InScale,bool bCreate)
```

AST · строки 264–292

```
266 Объявляет — FBlendProfileBoneEntry* Entry = ProfileEntries.FindByPredicate([InBoneIdx](const FBlendProfileBoneEntry& InEntry) { return InEntry.BoneReference.BoneIndex == InBoneIdx; });
271 Если (!Entry && bCreate)
273   Записывает в Entry значение &ProfileEntries[ProfileEntries.AddZeroed()]
274   Записывает в Entry->BoneReference.BoneName значение OwningSkeleton->GetReferenceSkeleton().GetBoneName(InBoneIdx)
275   Вызывает Entry->BoneReference.Initialize(OwningSkeleton)
276   Записывает в Entry->BlendScale значение InScale
279 Если (Entry)
281   Записывает в Entry->BlendScale значение InScale
284   Если (Entry->BlendScale == GetDefaultBlendScale())
286     Вызывает ProfileEntries.RemoveAll([InBoneIdx](const FBlendProfileBoneEntry& Current) { return Current.BoneReference.BoneIndex == InBoneIdx; })
```

<a id="sym-1315773"></a>

## UBlendProfile::SetSingleBoneBlendScale::__anonf2acb09d0802

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 267 · function

```
UBlendProfile::SetSingleBoneBlendScale::__anonf2acb09d0802(const FBlendProfileBoneEntry& InEntry)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [InBoneIdx]
268 Возвращает InEntry.BoneReference.BoneIndex == InBoneIdx
```

<a id="sym-1315774"></a>

## UBlendProfile::SetSingleBoneBlendScale::__anonf2acb09d0902

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 287 · function

```
UBlendProfile::SetSingleBoneBlendScale::__anonf2acb09d0902(const FBlendProfileBoneEntry& Current)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [InBoneIdx]
288 Возвращает Current.BoneReference.BoneIndex == InBoneIdx
```

<a id="sym-1315775"></a>

## UBlendProfile::FillBoneScalesArray

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 294 · function

```
void UBlendProfile::FillBoneScalesArray(TArray<float> & OutBoneBlendProfileFactors,const FBoneContainer & BoneContainer) const
```

AST · строки 294–334

```
296 Объявляет — const int32 NumBones = BoneContainer.GetCompactPoseNumBones();
297 Вызывает OutBoneBlendProfileFactors.Reset(NumBones)
298 Вызывает OutBoneBlendProfileFactors.AddUninitialized(NumBones)
301 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
303   Записывает в OutBoneBlendProfileFactors[Index] значение 1.0f
308 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(OwningSkeleton, BoneContainer.GetSkeletonAsset());
309 Если (SkeletonRemapping.IsValid())
311   Цикл — for (int32 Index = 0; Index < ProfileEntries.Num(); Index++)
313     Объявляет — const int32 SkeletonBoneIndex = ProfileEntries[Index].BoneReference.BoneIndex;
314     Объявляет — const int32 TargetBoneIndex = SkeletonRemapping.GetTargetSkeletonBoneIndex(SkeletonBoneIndex);
315     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonIndex(TargetBoneIndex);
316     Если (PoseBoneIndex.IsValid())
318       Записывает в OutBoneBlendProfileFactors[PoseBoneIndex.GetInt()] значение GetEntryBlendScale(Index)
322 Иначе
324   Цикл — for (int32 Index = 0; Index < ProfileEntries.Num(); Index++)
326     Объявляет — const int32 SkeletonBoneIndex = ProfileEntries[Index].BoneReference.BoneIndex;
327     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonIndex(SkeletonBoneIndex);
328     Если (PoseBoneIndex.IsValid())
330       Записывает в OutBoneBlendProfileFactors[PoseBoneIndex.GetInt()] значение GetEntryBlendScale(Index)
```

<a id="sym-1315776"></a>

## UBlendProfile::FillSkeletonBoneDurationsArray

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 336 · function

```
void UBlendProfile::FillSkeletonBoneDurationsArray(TCustomBoneIndexArrayView<float,FSkeletonPoseBoneIndex> OutDurationPerBone,float Duration,const USkeleton * TargetSkeleton) const
```

AST · строки 336–413

```
338 Вызывает check(OwningSkeleton != nullptr)
339 Если (TargetSkeleton == nullptr)
341   Записывает в TargetSkeleton значение OwningSkeleton
344 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(OwningSkeleton, TargetSkeleton);
346 Перебор — for(float& BoneDuration: OutDurationPerBone)
348   Записывает в BoneDuration значение Duration
351 Выбор ветви — switch (Mode)
353   Ветка EBlendProfileMode::TimeFactor
355     Если (SkeletonRemapping.IsValid())
357       Перебор — for (const FBlendProfileBoneEntry& Entry : ProfileEntries)
359         Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(SkeletonRemapping.GetTargetSkeletonBoneIndex(Entry.BoneReference.BoneIndex));
360         Если (SkeletonBoneIndex != INDEX_NONE)
362           Обновляет OutDurationPerBone[SkeletonBoneIndex] операцией *= с Entry.BlendScale
366     Иначе
368       Перебор — for (const FBlendProfileBoneEntry& Entry : ProfileEntries)
370         Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(Entry.BoneReference.BoneIndex);
371         Если (SkeletonBoneIndex != INDEX_NONE)
373           Обновляет OutDurationPerBone[SkeletonBoneIndex] операцией *= с Entry.BlendScale
378     Выходит из ближайшего цикла или switch — break;
380   Ветка EBlendProfileMode::WeightFactor
382     Если (SkeletonRemapping.IsValid())
384       Перебор — for (const FBlendProfileBoneEntry& Entry : ProfileEntries)
386         Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(SkeletonRemapping.GetTargetSkeletonBoneIndex(Entry.BoneReference.BoneIndex));
387         Если (Entry.BlendScale > UE_SMALL_NUMBER && SkeletonBoneIndex != INDEX_NONE)
389           Обновляет OutDurationPerBone[SkeletonBoneIndex] операцией /= с Entry.BlendScale
393     Иначе
395       Перебор — for (const FBlendProfileBoneEntry& Entry : ProfileEntries)
397         Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(Entry.BoneReference.BoneIndex);
398         Если (Entry.BlendScale > UE_SMALL_NUMBER && SkeletonBoneIndex != INDEX_NONE)
400           Обновляет OutDurationPerBone[SkeletonBoneIndex] операцией /= с Entry.BlendScale
405     Выходит из ближайшего цикла или switch — break;
407   Ветка default
409     Вызывает checkf(false, TEXT("The selected Blend Profile Mode is not supported (Mode=%d)"), EnumToUnderlyingType(Mode))
411     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315777"></a>

## UBlendProfile::CalculateBoneWeight

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 415 · function

```
float UBlendProfile::CalculateBoneWeight(float BoneFactor,EBlendProfileMode Mode,const FAlphaBlend & BlendInfo,float BlendStartAlpha,float MainWeight,bool bInverse)
```

AST · строки 415–476

```
417 Выбор ветви — switch (Mode)
420   Ветка EBlendProfileMode::TimeFactor
424     Если (BoneFactor >= 1.0f - ZERO_ANIMWEIGHT_THRESH)
426       Возвращает !bInverse ? MainWeight : 1.0f - MainWeight
430     Объявляет — const float ClampedFactor = FMath::Clamp(BoneFactor, 0.0f, 1.0f);
435     Объявляет — const float BeginValue = (ClampedFactor > ZERO_ANIMWEIGHT_THRESH) ? FMath::Clamp(BlendStartAlpha / ClampedFactor, 0.0f, 1.0f) : 1.0f;
436     Объявляет — const float RealBeginValue = FAlphaBlend::AlphaToBlendOption(BeginValue, BlendInfo.GetBlendOption(), BlendInfo.GetCustomCurve());
441     Объявляет — const float LinearAlpha = (ClampedFactor > ZERO_ANIMWEIGHT_THRESH) ? FMath::Clamp(BlendInfo.GetAlpha() / ClampedFactor, 0.0f, 1.0f) : 1.0f;
442     Объявляет — const float RealBoneAlpha = FAlphaBlend::AlphaToBlendOption(LinearAlpha, BlendInfo.GetBlendOption(), BlendInfo.GetCustomCurve());
446     Объявляет — const float BoneWeight = RealBeginValue + RealBoneAlpha * (BlendInfo.GetDesiredValue() - RealBeginValue);
447     Объявляет — const float ClampedBoneWeight = FMath::Clamp(BoneWeight, ZERO_ANIMWEIGHT_THRESH, 1.0f);
450     Возвращает !bInverse ? ClampedBoneWeight : (1.0f - ClampedBoneWeight)
454   Ветка EBlendProfileMode::WeightFactor
456     Если (!bInverse)
458       Возвращает FMath::Max(MainWeight * BoneFactor, ZERO_ANIMWEIGHT_THRESH)
462     Объявляет — const float Weight = (BoneFactor > ZERO_ANIMWEIGHT_THRESH) ? MainWeight / BoneFactor : 1.0f;
463     Возвращает FMath::Max(Weight, ZERO_ANIMWEIGHT_THRESH)
468   Ветка default
470     Вызывает checkf(false, TEXT("The selected Blend Profile Mode is not supported (Mode=%d)"), EnumToUnderlyingType(Mode))
471     Выходит из ближайшего цикла или switch — break;
475 Возвращает MainWeight
```

<a id="sym-1315778"></a>

## UBlendProfile::UpdateBoneWeights

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 478 · function

```
void UBlendProfile::UpdateBoneWeights(FBlendSampleData & InOutCurrentData,const FAlphaBlend & BlendInfo,float BlendStartAlpha,float MainWeight,bool bInverse)
```

AST · строки 478–484

```
480 Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < InOutCurrentData.PerBoneBlendData.Num(); ++PerBoneIndex)
482   Записывает в InOutCurrentData.PerBoneBlendData[PerBoneIndex] значение CalculateBoneWeight(GetEntryBlendScale(PerBoneIndex), Mode, BlendInfo, BlendStartAlpha, MainWeight, bInverse)
```

<a id="sym-1315779"></a>

## UBlendProfile::ClearEntries

Source/Runtime/Engine/Private/Animation/BlendProfile.cpp, строка 486 · function

```
void UBlendProfile::ClearEntries()
```

Передаёт управление ProfileEntries.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает ProfileEntries.Empty()
```

<a id="sym-1315780"></a>

## FBlendProfileScratchData::Reset

Source/Runtime/Engine/Private/Animation/BlendProfileScratchData.h, строка 37 · function

```
void FBlendProfileScratchData::Reset()
```

AST · строки 37–50

```
39 Вызывает PerBoneWeights.Reset()
40 Вызывает PerBoneWeightTotals.Reset()
41 Вызывает BoneBlendProfileScales.Reset()
42 Вызывает Poses.Reset()
43 Вызывает AdditivePoses.Reset()
44 Вызывает PoseIndices.Reset()
45 Вызывает AdditivePoseIndices.Reset()
46 Вызывает BlendingWeights.Reset()
47 Вызывает BlendingPoses.Reset()
48 Вызывает BlendingCurves.Reset()
49 Вызывает BlendingAttributes.Reset()
```

<a id="sym-1315781"></a>

## FBlendProfileScratchData::IsEmpty

Source/Runtime/Engine/Private/Animation/BlendProfileScratchData.h, строка 52 · function

```
bool FBlendProfileScratchData::IsEmpty() const
```

AST · строки 52–65

```
54 Возвращает PerBoneWeights.IsEmpty() && PerBoneWeightTotals.IsEmpty() && BoneBlendProfileScales.IsEmpty() && Poses.IsEmpty() && AdditivePoses.IsEmpty() && PoseIndices.IsEmpty() && AdditivePoseIndices.IsEmpty() && BlendingWeights.IsEmpty() && BlendingPoses.IsEmpty() && BlendingCurves.IsEmpty() && BlendingAttributes.IsEmpty()
```

<a id="sym-1315782"></a>

## UBlendSpace::UBlendSpace

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 48 · function

```
UBlendSpace::UBlendSpace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–60

```
49 Инициализирует — : Super(ObjectInitializer)
51 Записывает в SampleIndexWithMarkers значение INDEX_NONE
54 Записывает в NotifyTriggerMode значение ENotifyTriggerMode::HighestWeightedAnimation
56 Если (DimensionIndices.Num() == 0)
58   Записывает в DimensionIndices значение { 0, 1 }
```

<a id="sym-1315783"></a>

## UBlendSpace::PostLoad

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 62 · function

```
void UBlendSpace::PostLoad()
```

AST · строки 62–77

```
64 Вызывает Super::PostLoad()
66 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает ValidateSampleData()
70   Вызывает InitializePerBoneBlend()
72   Если (GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::BlendSpaceUpdatedSamplePointAnimationLengthDerivation)
74     Записывает в bUseLegacySamplePointAnimationLengthCalculations значение true
```

<a id="sym-1315784"></a>

## UBlendSpace::Serialize

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 79 · function

```
void UBlendSpace::Serialize(FArchive & Ar)
```

AST · строки 79–144

```
81 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
82 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
83 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
84 Вызывает Super::Serialize(Ar)
86 Ветка препроцессора — #if WITH_EDITOR
87   Если (Ar.IsLoading() && (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::BlendSpacePostLoadSnapToGrid))
90     Вызывает SnapSamplesToClosestGridPoint()
93   Если (Ar.IsLoading() && (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::SupportBlendSpaceRateScale))
95     Перебор — for (FBlendSample& Sample : SampleData)
97       Записывает в Sample.RateScale значение 1.0f
101   Если (Ar.IsLoading() && (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::BlendSpaceRuntimeTriangulation))
106     Записывает в bInterpolateUsingGrid значение true
108     Вызывает ResampleData()
111     Записывает в bTargetWeightInterpolationEaseInOut значение false
114   Если (Ar.IsLoading() && (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::BlendSpaceSmoothingImprovements))
119     Цикл — for (int Index = 0 ; Index != 3 ; ++Index)
121       Если (InterpolationParam[Index].InterpolationType == EFilterInterpolationType::BSIT_SpringDamper && InterpolationParam[Index].InterpolationTime > 0.0f)
124         Записывает в InterpolationParam[Index].InterpolationType значение EFilterInterpolationType::BSIT_Average
126       Иначе
126         Если (InterpolationParam[Index].InterpolationType == EFilterInterpolationType::BSIT_Cubic)
129           Записывает в InterpolationParam[Index].InterpolationTime значение FMath::Pow( InterpolationParam[Index].InterpolationTime, 1.0f / 3.0f)
135   Если (Ar.IsLoading() && (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::BlendSpaceSampleOrdering))
140     Вызывает ResampleData()
```

<a id="sym-1315785"></a>

## UBlendSpace::PreEditChange

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 147 · function

```
void UBlendSpace::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 147–162

```
149 Вызывает Super::PreEditChange(PropertyAboutToChange)
152 Объявляет — const FName PropertyName = PropertyAboutToChange ? PropertyAboutToChange->GetFName() : NAME_None;
153 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(FBlendParameter, Min) || PropertyName == GET_MEMBER_NAME_CHECKED(FBlendParameter, Max)))
155   Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
157     Записывает в PreviousAxisMinMaxValues[AxisIndex].X значение BlendParameters[AxisIndex].Min
158     Записывает в PreviousAxisMinMaxValues[AxisIndex].Y значение BlendParameters[AxisIndex].Max
159     Записывает в PreviousGridSpacings[AxisIndex] значение (BlendParameters[AxisIndex].Max - BlendParameters[AxisIndex].Min) / BlendParameters[AxisIndex].GridNum
```

<a id="sym-1315786"></a>

## UBlendSpace::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 164 · function

```
void UBlendSpace::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 164–215

```
166 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
167 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
169 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UBlendSpace, ManualPerBoneOverrides) || PropertyName == GET_MEMBER_NAME_CHECKED(FPerBoneInterpolation, InterpolationSpeedPerSec) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UBlendSpace, PerBoneBlendProfile) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UBlendSpace, PerBoneBlendMode) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UBlendSpace, TargetWeightInterpolationSpeedPerSec))
175   Вызывает InitializePerBoneBlend()
178 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UBlendSpace, BlendParameters))
180   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FBlendParameter, GridNum))
183     Вызывает SnapSamplesToClosestGridPoint()
185   Иначе
185     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FBlendParameter, Min))
188       Цикл — for (int32 AxisIndex = 0; AxisIndex != 2; ++AxisIndex)
190         Если (BlendParameters[AxisIndex].bSnapToGrid)
192           Объявляет — float GridDelta = PreviousGridSpacings[AxisIndex];
193           Объявляет — float Range = (BlendParameters[AxisIndex].Max - BlendParameters[AxisIndex].Min);
194           Записывает в BlendParameters[AxisIndex].GridNum значение FMath::Max(1, (int32)(0.5f + Range / GridDelta))
195           Записывает в BlendParameters[AxisIndex].Min значение BlendParameters[AxisIndex].Max - BlendParameters[AxisIndex].GridNum * GridDelta
199     Иначе
199       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FBlendParameter, Max))
202         Цикл — for (int32 AxisIndex = 0; AxisIndex != 2; ++AxisIndex)
204           Если (BlendParameters[AxisIndex].bSnapToGrid)
206             Объявляет — float GridDelta = PreviousGridSpacings[AxisIndex];
207             Объявляет — float Range = (BlendParameters[AxisIndex].Max - BlendParameters[AxisIndex].Min);
208             Записывает в BlendParameters[AxisIndex].GridNum значение FMath::Max(1, (int32)(0.5f + Range / GridDelta))
209             Записывает в BlendParameters[AxisIndex].Max значение BlendParameters[AxisIndex].Min + BlendParameters[AxisIndex].GridNum * GridDelta
214 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1315787"></a>

## UBlendSpace::GetResourceSizeEx

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 219 · function

```
void UBlendSpace::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 219–228

```
221 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
223 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(this->SampleData.GetAllocatedSize())
224 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(this->GridSamples.GetAllocatedSize())
225 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(this->BlendSpaceData.StaticStruct()->GetStructureSize())
226 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(this->BlendSpaceData.Segments.GetAllocatedSize())
227 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(this->BlendSpaceData.Triangles.GetAllocatedSize())
```

<a id="sym-1315788"></a>

## UBlendSpace::UpdateBlendSamples_Internal

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 230 · function

```
bool UBlendSpace::UpdateBlendSamples_Internal(const FVector & InBlendSpacePosition,float InDeltaTime,TArray<FBlendSampleData> & InOutOldSampleDataList,TArray<FBlendSampleData> & InOutSampleDataCache,int32 & InOutCachedTriangulationIndex) const
```

AST · строки 230–301

```
238 Объявляет — TArray<FBlendSampleData>& NewSampleDataList = FBlendSpaceScratchData::Get().NewSampleDataList;
239 Вызывает check(!NewSampleDataList.Num())
241 Вызывает InOutOldSampleDataList.Append(InOutSampleDataCache)
243 Ветка препроцессора — #if WITH_EDITOR
256   Цикл — for (int32 Index = 0; Index < InOutOldSampleDataList.Num(); ++Index)
258     Если (!SampleData.IsValidIndex(InOutOldSampleDataList[Index].SampleDataIndex))
260       Вызывает InOutOldSampleDataList.Empty()
261       Выходит из ближайшего цикла или switch — break;
268 Вызывает InOutSampleDataCache.Reset()
271 Объявляет — bool bSuccessfullySampled = false;
272 Если (GetSamplesFromBlendInput(InBlendSpacePosition, NewSampleDataList, InOutCachedTriangulationIndex, true))
275   Если (TargetWeightInterpolationSpeedPerSec > 0.f || PerBoneBlendValues.Num() > 0)
278     Если (InterpolateWeightOfSampleData(InDeltaTime, InOutOldSampleDataList, NewSampleDataList, InOutSampleDataCache))
281       Вызывает FBlendSampleData::NormalizeDataWeight(InOutSampleDataCache)
283     Иначе
286       Записывает в InOutSampleDataCache значение NewSampleDataList
289   Иначе
292     Вызывает InOutSampleDataCache.Append(NewSampleDataList)
295   Записывает в bSuccessfullySampled значение true
298 Вызывает NewSampleDataList.Reset()
300 Возвращает bSuccessfullySampled
```

<a id="sym-1315789"></a>

## UBlendSpace::GetEffectiveMirrorDataTableForSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 303 · function

```
const UMirrorDataTable * UBlendSpace::GetEffectiveMirrorDataTableForSample(const FAnimTickRecord & InInstance,const FBlendSample & InBlendSample) const
```

Возвращает результат GetEffectiveMirrorDataTableForSample с аргументами InBlendSample, InInstance.MirrorDataTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает GetEffectiveMirrorDataTableForSample(InBlendSample, InInstance.MirrorDataTable)
```

<a id="sym-1315790"></a>

## UBlendSpace::GetEffectiveMirrorDataTableForSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 308 · function

```
const UMirrorDataTable * UBlendSpace::GetEffectiveMirrorDataTableForSample(const FBlendSample & InBlendSample,const UMirrorDataTable * InUpStreamMirrorDataTable) const
```

AST · строки 308–327

```
310 Объявляет — const bool bInstanceIsMirrored = InUpStreamMirrorDataTable != nullptr;
311 Объявляет — const bool bSampleIsMirrored = InBlendSample.bMirror;
314 Если (bInstanceIsMirrored && !bSampleIsMirrored)
316   Возвращает InUpStreamMirrorDataTable
320 Если (!bInstanceIsMirrored && bSampleIsMirrored)
322   Возвращает MirrorDataTable
326 Возвращает nullptr
```

<a id="sym-1315791"></a>

## UBlendSpace::UpdateBlendSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 330 · function

```
bool UBlendSpace::UpdateBlendSamples(const FVector & InBlendSpacePosition,float InDeltaTime,TArray<FBlendSampleData> & InOutSampleDataCache,int32 & InOutCachedTriangulationIndex) const
```

AST · строки 330–337

```
332 Объявляет — TArray<FBlendSampleData>& OldSampleDataList = FBlendSpaceScratchData::Get().OldSampleDataList;
333 Вызывает check(!OldSampleDataList.Num())
334 Объявляет — const bool bResult = UpdateBlendSamples_Internal(InBlendSpacePosition, InDeltaTime, OldSampleDataList, InOutSampleDataCache, InOutCachedTriangulationIndex);
335 Вызывает OldSampleDataList.Reset()
336 Возвращает bResult
```

<a id="sym-1315792"></a>

## UBlendSpace::ResetBlendSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 339 · function

```
void UBlendSpace::ResetBlendSamples(TArray<FBlendSampleData> & InOutSampleDataCache,float InNormalizedCurrentTime,bool bLooping,bool bMatchSyncPhases) const
```

AST · строки 339–449

```
341 Объявляет — const bool bCanDoMarkerSync = SampleIndexWithMarkers != INDEX_NONE && SampleData.Num() > SampleIndexWithMarkers;
344 Записывает в InNormalizedCurrentTime значение bLooping ? FMath::Wrap(InNormalizedCurrentTime, 0.0f, 1.0f) : FMath::Clamp(InNormalizedCurrentTime, 0.0f, 1.0f)
347 Объявляет — const int32 HighestMarkerSyncWeightIndex = bCanDoMarkerSync ? FBlendSpaceUtilities::GetHighestWeightMarkerSyncSample(InOutSampleDataCache, SampleData) : INDEX_NONE;
349 Если (HighestMarkerSyncWeightIndex != INDEX_NONE)
352   Объявляет — FBlendSampleData& LeaderSampleData = InOutSampleDataCache[HighestMarkerSyncWeightIndex];
353   Объявляет — const FBlendSample& LeaderSample = SampleData[LeaderSampleData.SampleDataIndex];
355   Вызывает ensure(LeaderSample.Animation != nullptr)
358   Объявляет — FAnimAssetTickContext Context = { 0.0f, ERootMotionMode::NoRootMotionExtraction, true, *LeaderSampleData.Animation->GetUniqueMarkerNames()};
361   Вызывает LeaderSampleData.MarkerTickRecord.Reset()
362   Записывает в LeaderSampleData.PreviousTime значение InNormalizedCurrentTime * LeaderSample.GetSamplePlayLength()
363   Записывает в LeaderSampleData.Time значение InNormalizedCurrentTime * LeaderSample.GetSamplePlayLength()
366   Вызывает LeaderSample.Animation->GetMarkerIndicesForTime(LeaderSampleData.Time, bLooping, Context.MarkerTickContext.GetValidMarkerNames(), LeaderSampleData.MarkerTickRecord.PreviousMarker, LeaderSampleData.MarkerTickRecord.NextMarker)
369   Если (bMatchSyncPhases)
371     Объявляет — FMarkerTickRecord StartMarkerTickRecord;
374     Вызывает LeaderSample.Animation->GetMarkerIndicesForTime(0, bLooping, Context.MarkerTickContext.GetValidMarkerNames(), StartMarkerTickRecord.PreviousMarker, StartMarkerTickRecord.NextMarker)
375     Вызывает Context.MarkerTickContext.SetMarkerSyncStartPosition(LeaderSample.Animation->GetMarkerSyncPositionFromMarkerIndicies(StartMarkerTickRecord.PreviousMarker.MarkerIndex, StartMarkerTickRecord.NextMarker.MarkerIndex, 0, nullptr))
378     Объявляет — int LeaderLastMarkerIndex = LeaderSampleData.Animation->AuthoredSyncMarkers.Num() - 1;
379     Если (bLooping && StartMarkerTickRecord.NextMarker.MarkerIndex == LeaderLastMarkerIndex)
381       Объявляет — int32 PassedMarker = Context.MarkerTickContext.MarkersPassedThisTick.Add(FPassedMarker());
382       Записывает в Context.MarkerTickContext.MarkersPassedThisTick[PassedMarker].PassedMarkerName значение LeaderSampleData.Animation->AuthoredSyncMarkers[LeaderLastMarkerIndex].MarkerName
383       Записывает в Context.MarkerTickContext.MarkersPassedThisTick[PassedMarker].DeltaTimeWhenPassed значение LeaderSampleData.Time
386   Иначе
388     Вызывает Context.MarkerTickContext.SetMarkerSyncStartPosition(LeaderSample.Animation->GetMarkerSyncPositionFromMarkerIndicies(LeaderSampleData.MarkerTickRecord.PreviousMarker.MarkerIndex, LeaderSampleData.MarkerTickRecord.NextMarker.MarkerIndex, LeaderSampleData.Time, nullptr))
392   Вызывает Context.MarkerTickContext.SetMarkerSyncEndPosition(LeaderSample.Animation->GetMarkerSyncPositionFromMarkerIndicies(LeaderSampleData.MarkerTickRecord.PreviousMarker.MarkerIndex, LeaderSampleData.MarkerTickRecord.NextMarker.MarkerIndex, LeaderSampleData.Time, nullptr))
395   Если (bMatchSyncPhases)
397     Объявляет — FMarkerSyncData SyncData;
399     Записывает в SyncData.AuthoredSyncMarkers значение LeaderSample.Animation->AuthoredSyncMarkers
400     Вызывает SyncData.CollectMarkersInRange(0, LeaderSampleData.Time, Context.MarkerTickContext.MarkersPassedThisTick, LeaderSampleData.Time, nullptr)
404   Цикл — for (int32 SampleIndex = 0; SampleIndex < InOutSampleDataCache.Num(); ++SampleIndex)
406     Объявляет — FBlendSampleData& SampleDataItem = InOutSampleDataCache[SampleIndex];
407     Объявляет — const FBlendSample& Sample = SampleData[SampleDataItem.SampleDataIndex];
409     Если (HighestMarkerSyncWeightIndex != SampleIndex && (SampleDataItem.TotalWeight > ZERO_ANIMWEIGHT_THRESH))
411       Если (!Sample.Animation->AuthoredSyncMarkers.IsEmpty())
414         Записывает в SampleDataItem.PreviousTime значение 0.0f
415         Записывает в SampleDataItem.Time значение 0.0f
418         Вызывает SampleDataItem.MarkerTickRecord.Reset()
419         Вызывает Sample.Animation->GetMarkerIndicesForPosition(Context.MarkerTickContext.GetMarkerSyncStartPosition(), bLooping, SampleDataItem.MarkerTickRecord.PreviousMarker, SampleDataItem.MarkerTickRecord.NextMarker, SampleDataItem.Time, nullptr)
422         Если (bMatchSyncPhases)
424           Вызывает Sample.Animation->AdvanceMarkerPhaseAsFollower(Context.MarkerTickContext, 0.0f, bLooping, SampleDataItem.Time, SampleDataItem.MarkerTickRecord.PreviousMarker, SampleDataItem.MarkerTickRecord.NextMarker, nullptr)
427       Иначе
430         Вызывает SampleDataItem.MarkerTickRecord.Reset()
431         Записывает в SampleDataItem.PreviousTime значение InNormalizedCurrentTime * Sample.GetSamplePlayLength()
432         Записывает в SampleDataItem.Time значение InNormalizedCurrentTime * Sample.GetSamplePlayLength()
437 Иначе
440   Цикл — for (int32 SampleIndex = 0; SampleIndex < InOutSampleDataCache.Num(); ++SampleIndex)
442     Объявляет — FBlendSampleData& SampleDataItem = InOutSampleDataCache[SampleIndex];
444     Вызывает SampleDataItem.MarkerTickRecord.Reset()
445     Записывает в SampleDataItem.PreviousTime значение InNormalizedCurrentTime * SampleData[SampleDataItem.SampleDataIndex].GetSamplePlayLength()
446     Записывает в SampleDataItem.Time значение InNormalizedCurrentTime * SampleData[SampleDataItem.SampleDataIndex].GetSamplePlayLength()
```

<a id="sym-1315793"></a>

## UBlendSpace::ForEachImmutableSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 451 · function

```
void UBlendSpace::ForEachImmutableSample(const TFunctionRef<void (const FBlendSample &)> Func) const
```

AST · строки 451–457

```
453 Перебор — for (const FBlendSample & Sample : SampleData)
455   Вызывает Func(Sample)
```

<a id="sym-1315794"></a>

## UBlendSpace::ComputeAxisScaleFactor

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 459 · function

```
float UBlendSpace::ComputeAxisScaleFactor(const FVector & BlendSpacePosition,const FVector & FilteredBlendInput) const
```

AST · строки 459–515

```
461 Объявляет — const EBlendSpaceAxis AxisToScale = GetAxisToScale();
462 Если (AxisToScale == BSA_None)
464   Возвращает 1.0f
467 Объявляет — float FilterMultiplier = 1.f;
472 Если (!BlendSpacePosition.Equals(FilteredBlendInput))
475   Если (AxisToScale == BSA_X)
477     Если (FilteredBlendInput.X != 0.f)
479       Записывает в FilterMultiplier значение BlendSpacePosition.X / FilteredBlendInput.X
482   Иначе
482     Если (AxisToScale == BSA_Y)
484       Если (FilteredBlendInput.Y != 0.f)
486         Записывает в FilterMultiplier значение BlendSpacePosition.Y / FilteredBlendInput.Y
494 Объявляет — FVector ClampedInput = GetClampedBlendInput(FilteredBlendInput);
495 Если (!ClampedInput.Equals(FilteredBlendInput))
498   Если (AxisToScale == BSA_X && !BlendParameters[0].bWrapInput)
500     Если (ClampedInput.X != 0.f)
502       Обновляет FilterMultiplier операцией *= с FilteredBlendInput.X / ClampedInput.X
505   Иначе
505     Если (AxisToScale == BSA_Y)
507       Если (ClampedInput.Y != 0.f && !BlendParameters[1].bWrapInput)
509         Обновляет FilterMultiplier операцией *= с FilteredBlendInput.Y / ClampedInput.Y
514 Возвращает FilterMultiplier
```

<a id="sym-1315795"></a>

## UBlendSpace::TickAssetPlayer

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 517 · function

```
void UBlendSpace::TickAssetPlayer(FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue,FAnimAssetTickContext & Context) const
```

AST · строки 517–910

```
519 Вызывает check(Instance.BlendSpace.BlendSampleDataCache)
522 Объявляет — TArray<FBlendSampleData>& OldSampleDataList = FBlendSpaceScratchData::Get().OldSampleDataList;
523 Вызывает check(!OldSampleDataList.Num())
525 Объявляет — TArray<FBlendSampleData>& SampleDataList = *Instance.BlendSpace.BlendSampleDataCache;
527 Объявляет — const float DeltaTime = Context.GetDeltaTime();
529 Вызывает check(Instance.DeltaTimeRecord)
534 Объявляет — float ExtraNormalizedDeltaTime = Instance.DeltaTimeRecord->IsPreviousValid() ? FMath::Wrap(*(Instance.TimeAccumulator) - Instance.DeltaTimeRecord->GetPrevious(), -0.5f, 0.5f) : 0.0f;
542 Вызывает Instance.DeltaTimeRecord->Set(*(Instance.TimeAccumulator), Instance.PlayRateMultiplier * DeltaTime)
549 Объявляет — const FVector BlendSpacePosition(Instance.BlendSpace.BlendSpacePositionX, Instance.BlendSpace.BlendSpacePositionY, 0.f);
550 Объявляет — const FVector FilteredBlendInput = FilterInput(Instance.BlendSpace.BlendFilter, BlendSpacePosition, DeltaTime);
552 Если (UpdateBlendSamples_Internal(FilteredBlendInput, DeltaTime, OldSampleDataList, SampleDataList, Instance.BlendSpace.TriangulationIndex))
554   Объявляет — float NewAnimLength = 0.f;
555   Объявляет — float PreInterpAnimLength = 0.f;
557   Если (TargetWeightInterpolationSpeedPerSec > 0.f)
560     Записывает в PreInterpAnimLength значение GetAnimationLengthFromSampleData(*Instance.BlendSpace.BlendSampleDataCache)
561     Вызывает UE_LOGF(LogAnimation, Verbose, "BlendSpace(%ls) - FilteredBlendInput(%ls) : PreAnimLength(%0.5f) ", *GetName(), *FilteredBlendInput.ToString(), PreInterpAnimLength)
564   Объявляет — float FilterMultiplier = ComputeAxisScaleFactor(BlendSpacePosition, FilteredBlendInput);
565   Если (FilterMultiplier != 1.0f)
567     Обновляет Instance.DeltaTimeRecord->Delta операцией *= с FilterMultiplier
568     Вызывает UE_LOGF(LogAnimation, Verbose, "BlendSpace(%ls) - FilteredBlendInput(%ls) : FilteredBlendInput(%ls), FilterMultiplier(%0.2f)", *GetName(), *BlendSpacePosition.ToString(), *FilteredBlendInput.ToString(), FilterMultiplier)
573   Объявляет — bool bCanDoMarkerSync = (SampleIndexWithMarkers != INDEX_NONE) && (Context.IsSingleAnimationContext() || (Instance.bCanUseMarkerSync && Context.CanUseMarkerPosition()));
575   Если (bCanDoMarkerSync)
578     Перебор — for (const FBlendSampleData& PrevBlendSampleItem : OldSampleDataList)
580       Перебор — for (FBlendSampleData& CurrentBlendSampleItem : SampleDataList)
583         Если (PrevBlendSampleItem.Animation && PrevBlendSampleItem.Animation == CurrentBlendSampleItem.Animation)
585           Записывает в CurrentBlendSampleItem.Time значение PrevBlendSampleItem.Time
586           Записывает в CurrentBlendSampleItem.PreviousTime значение PrevBlendSampleItem.PreviousTime
587           Записывает в CurrentBlendSampleItem.MarkerTickRecord значение PrevBlendSampleItem.MarkerTickRecord
593   Записывает в NewAnimLength значение GetAnimationLengthFromSampleData(SampleDataList)
595   Если (PreInterpAnimLength > 0.f && NewAnimLength > 0.f)
597     Обновляет Instance.DeltaTimeRecord->Delta операцией *= с PreInterpAnimLength / NewAnimLength
600   Объявляет — float& NormalizedCurrentTime = *(Instance.TimeAccumulator);
601   Если (Context.ShouldResyncToSyncGroup() && !Instance.bIsEvaluator)
604     Записывает в NormalizedCurrentTime значение Context.GetAnimationPositionRatio()
607   Объявляет — float NormalizedPreviousTime = NormalizedCurrentTime;
623   Если (Context.IsLeader())
626     Вызывает UE_LOGF(LogAnimation, Verbose, "BlendSpace(%ls) - FilteredBlendInput(%ls) : AnimLength(%0.5f) ", *GetName(), *FilteredBlendInput.ToString(), NewAnimLength)
629     Вызывает Context.SetPreviousAnimationPositionRatio(NormalizedCurrentTime)
632     Объявляет — const int32 HighestMarkerSyncWeightIndex = bCanDoMarkerSync ? FBlendSpaceUtilities::GetHighestWeightMarkerSyncSample(SampleDataList, SampleData) : INDEX_NONE;
635     Если (HighestMarkerSyncWeightIndex == INDEX_NONE)
637       Записывает в bCanDoMarkerSync значение false
641     Если (bCanDoMarkerSync)
643       Если (bShouldMatchSyncPhases)
645         Объявляет — FBlendSampleData& LeaderSampleData = SampleDataList[HighestMarkerSyncWeightIndex];
646         Объявляет — const FBlendSample& LeaderSample = SampleData[LeaderSampleData.SampleDataIndex];
648         Если (LeaderSample.Animation)
651           Объявляет — float NewDelta = Instance.DeltaTimeRecord->Delta * LeaderSample.RateScale * LeaderSample.Animation->RateScale;
652           Вызывает Context.SetLeaderDelta(NewDelta)
655           Объявляет — const UMirrorDataTable* LeaderMirrorDataTable = GetEffectiveMirrorDataTableForSample(Instance, LeaderSample);
659           Объявляет — float CurrentTime = NormalizedCurrentTime * NewAnimLength;
660           Записывает в LeaderSampleData.PreviousTime значение CurrentTime
662           Вызывает FAnimationRuntime::AdvanceTime(Instance.bLooping, NewDelta, /*inout*/ CurrentTime, NewAnimLength)
664           Записывает в LeaderSampleData.Time значение CurrentTime
665           Записывает в NormalizedCurrentTime значение NewAnimLength ? (CurrentTime / NewAnimLength) : 0.0f
669           Вызывает LeaderSample.Animation->GetMarkerIndicesForTime(LeaderSampleData.PreviousTime, Instance.bLooping, Context.MarkerTickContext.GetValidMarkerNames(), LeaderSampleData.MarkerTickRecord.PreviousMarker, LeaderSampleData.MarkerTickRecord.NextMarker)
670           Объявляет — const FMarkerSyncAnimPosition StartSyncPosition = LeaderSample.Animation->GetMarkerSyncPositionFromMarkerIndicies(LeaderSampleData.MarkerTickRecord.PreviousMarker.MarkerIndex, LeaderSampleData.MarkerTickRecord.NextMarker.MarkerIndex, LeaderSampleData.PreviousTime, LeaderMirrorDataTable);
671           Вызывает Context.MarkerTickContext.SetMarkerSyncStartPosition(StartSyncPosition)
675           Вызывает ResetBlendSamples(SampleDataList, NormalizedCurrentTime, Instance.bLooping, true)
678           Вызывает LeaderSample.Animation->GetMarkerIndicesForTime(LeaderSampleData.Time, Instance.bLooping, Context.MarkerTickContext.GetValidMarkerNames(), LeaderSampleData.MarkerTickRecord.PreviousMarker, LeaderSampleData.MarkerTickRecord.NextMarker)
679           Записывает в *Instance.MarkerTickRecord значение LeaderSampleData.MarkerTickRecord
680           Объявляет — const FMarkerSyncAnimPosition EndSyncPosition = LeaderSample.Animation->GetMarkerSyncPositionFromMarkerIndicies(LeaderSampleData.MarkerTickRecord.PreviousMarker.MarkerIndex, LeaderSampleData.MarkerTickRecord.NextMarker.MarkerIndex, LeaderSampleData.Time, LeaderMirrorDataTable);
681           Вызывает Context.MarkerTickContext.SetMarkerSyncEndPosition(EndSyncPosition)
684           Вызывает Context.SetAnimationPositionRatio(NormalizedCurrentTime)
685           Вызывает Context.SetPreviousAnimationPositionRatio(NormalizedPreviousTime)
688           Объявляет — FMarkerSyncData SyncData;
689           Записывает в SyncData.AuthoredSyncMarkers значение LeaderSample.Animation->AuthoredSyncMarkers
690           Вызывает SyncData.CollectMarkersInRange(LeaderSampleData.PreviousTime, LeaderSampleData.Time, Context.MarkerTickContext.MarkersPassedThisTick, NewDelta, LeaderMirrorDataTable)
693       Иначе
695         Объявляет — FBlendSampleData& LeaderSampleData = SampleDataList[HighestMarkerSyncWeightIndex];
696         Объявляет — const FBlendSample& LeaderSample = SampleData[LeaderSampleData.SampleDataIndex];
698         Если (LeaderSample.Animation)
700           Объявляет — bool bResetMarkerDataOnFollowers = false;
701           Объявляет — const UMirrorDataTable* LeaderMirrorDataTable = GetEffectiveMirrorDataTableForSample(Instance, LeaderSample);
704           Если (!Instance.MarkerTickRecord->IsValid(Instance.bLooping))
706             Вызывает LeaderSampleData.MarkerTickRecord.Reset()
707             Записывает в LeaderSampleData.Time значение NormalizedCurrentTime * LeaderSample.GetSamplePlayLength()
708             Записывает в bResetMarkerDataOnFollowers значение true
711           Иначе
711             Если (!LeaderSampleData.MarkerTickRecord.IsValid(Instance.bLooping) && Context.MarkerTickContext.GetMarkerSyncStartPosition().IsValid())
714               Вызывает LeaderSample.Animation->GetMarkerIndicesForPosition(Context.MarkerTickContext.GetMarkerSyncStartPosition(), true, LeaderSampleData.MarkerTickRecord.PreviousMarker, LeaderSampleData.MarkerTickRecord.NextMarker, LeaderSampleData.Time, LeaderMirrorDataTable)
718           Объявляет — const float NewDeltaTime = Instance.DeltaTimeRecord->Delta * LeaderSample.RateScale * LeaderSample.Animation->RateScale;
719           Вызывает Context.SetLeaderDelta(NewDeltaTime)
721           Если (!FMath::IsNearlyZero(NewDeltaTime))
724             Вызывает LeaderSample.Animation->TickByMarkerAsLeader(LeaderSampleData.MarkerTickRecord, Context.MarkerTickContext, LeaderSampleData.Time, LeaderSampleData.PreviousTime, NewDeltaTime, Instance.bLooping, LeaderMirrorDataTable)
726             Вызывает check(!Instance.bLooping || Context.MarkerTickContext.IsMarkerSyncStartValid())
729             Вызывает TickFollowerSamples(SampleDataList, HighestMarkerSyncWeightIndex, Context, bResetMarkerDataOnFollowers, Instance.bLooping, Instance)
731           Иначе
731             Если (!Instance.MarkerTickRecord->IsValid(Instance.bLooping))
734               Вызывает LeaderSample.Animation->GetMarkerIndicesForTime(LeaderSampleData.Time, Instance.bLooping, Context.MarkerTickContext.GetValidMarkerNames(), LeaderSampleData.MarkerTickRecord.PreviousMarker, LeaderSampleData.MarkerTickRecord.NextMarker)
737               Объявляет — const FMarkerSyncAnimPosition SyncPosition = LeaderSample.Animation->GetMarkerSyncPositionFromMarkerIndicies(LeaderSampleData.MarkerTickRecord.PreviousMarker.MarkerIndex, LeaderSampleData.MarkerTickRecord.NextMarker.MarkerIndex, LeaderSampleData.Time, LeaderMirrorDataTable);
738               Вызывает Context.MarkerTickContext.SetMarkerSyncStartPosition(SyncPosition)
739               Вызывает Context.MarkerTickContext.SetMarkerSyncEndPosition(SyncPosition)
742               Вызывает TickFollowerSamples(SampleDataList, HighestMarkerSyncWeightIndex, Context, true, Instance.bLooping, Instance)
745           Записывает в NormalizedCurrentTime значение LeaderSampleData.Time / LeaderSample.GetSamplePlayLength()
746           Записывает в *Instance.MarkerTickRecord значение LeaderSampleData.MarkerTickRecord
750     Иначе
753       Объявляет — float CurrentTime = NormalizedCurrentTime * NewAnimLength;
754       Вызывает FAnimationRuntime::AdvanceTime(Instance.bLooping, Instance.DeltaTimeRecord->Delta, /*inout*/ CurrentTime, NewAnimLength)
755       Записывает в NormalizedCurrentTime значение NewAnimLength ? (CurrentTime / NewAnimLength) : 0.0f
756       Вызывает UE_LOGF(LogAnimMarkerSync, Log, "Leader (%ls) (bCanDoMarkerSync == false)  - PreviousTime (%0.2f), CurrentTime (%0.2f), MoveDelta (%0.2f) ", *GetName(), NormalizedPreviousTime, NormalizedCurrentTime, Instance.DeltaTimeRecord->Delta)
762     Вызывает Context.SetAnimationPositionRatio(NormalizedCurrentTime)
764   Иначе
767     Если (!Context.MarkerTickContext.IsMarkerSyncStartValid())
769       Записывает в bCanDoMarkerSync значение false
773     Если (bCanDoMarkerSync)
775       Объявляет — const int32 HighestWeightIndex = FBlendSpaceUtilities::GetHighestWeightSample(SampleDataList);
776       Объявляет — FBlendSampleData& SampleDataItem = SampleDataList[HighestWeightIndex];
777       Объявляет — const FBlendSample& Sample = SampleData[SampleDataItem.SampleDataIndex];
779       Если (Sample.Animation)
782         Если (Context.GetDeltaTime() != 0.f)
784           Если (!Instance.MarkerTickRecord->IsValid(Instance.bLooping))
786             Записывает в SampleDataItem.Time значение NormalizedCurrentTime * Sample.GetSamplePlayLength()
790           Вызывает TickFollowerSamples(SampleDataList, INDEX_NONE, Context, false, Instance.bLooping, Instance)
793         Записывает в *Instance.MarkerTickRecord значение SampleDataItem.MarkerTickRecord
794         Записывает в NormalizedCurrentTime значение SampleDataItem.Time / Sample.GetSamplePlayLength()
797     Иначе
800       Записывает в NormalizedPreviousTime значение Context.GetPreviousAnimationPositionRatio()
801       Записывает в NormalizedCurrentTime значение Context.GetAnimationPositionRatio()
803       Вызывает UE_LOGF(LogAnimMarkerSync, Log, "Follower (%ls) (bCanDoMarkerSync == false) - PreviousTime (%0.2f), CurrentTime (%0.2f), MoveDelta (%0.2f) ", *GetName(), NormalizedPreviousTime, NormalizedCurrentTime, Instance.DeltaTimeRecord->Delta)
811   Объявляет — FAnimNotifyContext NotifyContext(Instance);
812   Объявляет — float ClampedNormalizedPreviousTime = FMath::Clamp<float>(NormalizedPreviousTime, 0.f, 1.f);
813   Объявляет — float ClampedNormalizedCurrentTime = FMath::Clamp<float>(NormalizedCurrentTime, 0.f, 1.f);
815   Если (Instance.bIsEvaluator && !Instance.BlendSpace.bTeleportToTime)
818     Обновляет ClampedNormalizedPreviousTime операцией -= с ExtraNormalizedDeltaTime
820     Записывает в ClampedNormalizedPreviousTime значение FMath::Wrap<float>(ClampedNormalizedPreviousTime, 0.0f, 1.0f)
824     Записывает в ClampedNormalizedCurrentTime значение FMath::Clamp<float>(NormalizedPreviousTime, 0.f, 1.f)
827   Объявляет — const bool bHasDeltaTime = (NormalizedCurrentTime != NormalizedPreviousTime);
828   Объявляет — const bool bGenerateNotifies = NotifyTriggerMode != ENotifyTriggerMode::None;
831   Объявляет — const bool bTriggerNotifyHighestWeightedAnim = NotifyTriggerMode == ENotifyTriggerMode::HighestWeightedAnimation && SampleDataList.Num() > 0;
832   Объявляет — const int32 HighestWeightIndex = (bGenerateNotifies && bTriggerNotifyHighestWeightedAnim) ? FBlendSpaceUtilities::GetHighestWeightSample(SampleDataList) : INDEX_NONE;
834   Цикл — for (int32 I = 0; I < SampleDataList.Num(); ++I)
836     Объявляет — FBlendSampleData& SampleEntry = SampleDataList[I];
837     Объявляет — const int32 SampleDataIndex = SampleEntry.SampleDataIndex;
840     Если (SampleData.IsValidIndex(SampleDataIndex) && (SampleEntry.TotalWeight > ZERO_ANIMWEIGHT_THRESH))
842       Объявляет — const FBlendSample& Sample = SampleData[SampleDataIndex];
843       Если (Sample.Animation)
845         Объявляет — float PrevSampleDataTime;
846         Объявляет — float& CurrentSampleDataTime = SampleEntry.Time;
848         Объявляет — const float MultipliedSampleRateScale = Sample.Animation->RateScale * Sample.RateScale;
850         Если (!bCanDoMarkerSync || Sample.Animation->AuthoredSyncMarkers.Num() == 0)
852           Объявляет — const float SampleNormalizedPreviousTime = MultipliedSampleRateScale >= 0.f ? ClampedNormalizedPreviousTime : 1.f - ClampedNormalizedPreviousTime;
853           Объявляет — const float SampleNormalizedCurrentTime = MultipliedSampleRateScale >= 0.f ? ClampedNormalizedCurrentTime : 1.f - ClampedNormalizedCurrentTime;
854           Если (Sample.bUseSingleFrameForBlending)
856             Записывает в PrevSampleDataTime значение CurrentSampleDataTime = Sample.Animation->GetTimeAtFrame(Sample.FrameIndexToSample)
858           Иначе
860             Записывает в PrevSampleDataTime значение SampleNormalizedPreviousTime * Sample.GetSamplePlayLength()
861             Записывает в CurrentSampleDataTime значение SampleNormalizedCurrentTime * Sample.GetSamplePlayLength()
864         Иначе
866           Записывает в PrevSampleDataTime значение SampleEntry.PreviousTime
870         Объявляет — float DeltaTimePosition = CurrentSampleDataTime - PrevSampleDataTime;
871         Объявляет — const float SampleMoveDelta = Instance.DeltaTimeRecord->Delta * MultipliedSampleRateScale;
874         Если ((SampleMoveDelta * DeltaTimePosition) < 0.f)
876           Обновляет DeltaTimePosition операцией += с FMath::Sign<float>(SampleMoveDelta) * Sample.GetSamplePlayLength()
879         Если (bGenerateNotifies && (!bTriggerNotifyHighestWeightedAnim || (I == HighestWeightIndex)))
882           Вызывает Sample.Animation->GetAnimNotifies(PrevSampleDataTime, DeltaTimePosition, NotifyContext)
885         Если (bHasDeltaTime)
887           Если (Context.RootMotionMode == ERootMotionMode::RootMotionFromEverything && Sample.Animation->bEnableRootMotion)
889             Объявляет — const FAnimExtractContext ExtractionContext(static_cast<double>(PrevSampleDataTime), true, FDeltaTimeRecord(DeltaTimePosition), Instance.bLooping);
890             Вызывает Context.RootMotionMovementParams.AccumulateWithBlend(Sample.Animation->ExtractRootMotion(ExtractionContext), SampleEntry.GetClampedWeight())
895         Вызывает SampleEntry.DeltaTimeRecord.Set(PrevSampleDataTime, DeltaTimePosition)
897         Вызывает UE_LOGF(LogAnimation, Verbose, "%d. Blending animation(%ls) with %f weight at time %0.2f", I + 1, *Sample.Animation->GetName(), SampleEntry.GetClampedWeight(), CurrentSampleDataTime)
902   Если (bGenerateNotifies && NotifyContext.ActiveNotifies.Num() > 0)
904     Вызывает NotifyQueue.AddAnimNotifies(Context.ShouldGenerateNotifies(), NotifyContext.ActiveNotifies, Instance.EffectiveBlendWeight)
909 Вызывает OldSampleDataList.Reset()
```

<a id="sym-1315796"></a>

## UBlendSpace::IsValidAdditive

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 912 · function

```
bool UBlendSpace::IsValidAdditive() const
```

AST · строки 912–915

```
914 Возвращает ContainsMatchingSamples(AAT_LocalSpaceBase) || ContainsMatchingSamples(AAT_RotationOffsetMeshSpace)
```

<a id="sym-1315797"></a>

## UBlendSpace::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 918 · function

```
bool UBlendSpace::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive)
```

AST · строки 918–938

```
920 Вызывает Super::GetAllAnimationSequencesReferred(AnimationAssets, bRecursive)
922 Цикл — for (auto Iter = SampleData.CreateConstIterator(); Iter; ++Iter)
925   Объявляет — UAnimSequence* Sequence = (*Iter).Animation;
926   Если (Sequence)
928     Вызывает Sequence->HandleAnimReferenceCollection(AnimationAssets, bRecursive)
932 Если (PreviewBasePose)
934   Вызывает PreviewBasePose->HandleAnimReferenceCollection(AnimationAssets, bRecursive)
937 Возвращает (AnimationAssets.Num() > 0)
```

<a id="sym-1315798"></a>

## UBlendSpace::ReplaceReferredAnimations

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 940 · function

```
void UBlendSpace::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 940–977

```
942 Вызывает Super::ReplaceReferredAnimations(ReplacementMap)
944 Объявляет — TArray<FBlendSample> NewSamples;
945 Перебор — for (FBlendSample& Sample : SampleData)
948   Если (Sample.Animation)
950     Если (UAnimationAsset* const* ReplacementAsset = ReplacementMap.Find(Sample.Animation))
952       Если (UAnimSequence* ReplacementAnimSequence = Cast<UAnimSequence>(*ReplacementAsset))
954         Записывает в Sample.Animation значение ReplacementAnimSequence
955         Вызывает Sample.Animation->ReplaceReferredAnimations(ReplacementMap)
960   Вызывает NewSamples.Add(Sample)
964 Если (PreviewBasePose)
966   Если (UAnimationAsset* const* ReplacementAsset = ReplacementMap.Find(PreviewBasePose))
968     Если (UAnimSequence* ReplacementAnimSequence = Cast<UAnimSequence>(*ReplacementAsset))
970       Записывает в PreviewBasePose значение ReplacementAnimSequence
971       Вызывает PreviewBasePose->ReplaceReferredAnimations(ReplacementMap)
976 Записывает в SampleData значение NewSamples
```

<a id="sym-1315799"></a>

## UBlendSpace::GetMarkerUpdateCounter

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 979 · function

```
int32 UBlendSpace::GetMarkerUpdateCounter() const
```

AST · строки 979–982

```
981 Возвращает MarkerDataUpdateCounter
```

<a id="sym-1315800"></a>

## UBlendSpace::RuntimeValidateMarkerData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 984 · function

```
void UBlendSpace::RuntimeValidateMarkerData()
```

AST · строки 984–997

```
986 Вызывает check(IsInGameThread())
988 Перебор — for (FBlendSample& Sample : SampleData)
990   Если (Sample.Animation && Sample.CachedMarkerDataUpdateCounter != Sample.Animation->GetMarkerUpdateCounter())
993     Вызывает ValidateSampleData()
994     Завершает вызов без значения
```

<a id="sym-1315801"></a>

## UBlendSpace::GetAuthoredSyncMarkers

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1001 · function

```
TConstArrayView<FAnimSyncMarker> UBlendSpace::GetAuthoredSyncMarkers() const
```

AST · строки 1001–1013

```
1003 Если (SampleIndexWithMarkers != INDEX_NONE && SampleData.Num() > SampleIndexWithMarkers)
1005   Объявляет — const FBlendSample& BlendSample = SampleData[SampleIndexWithMarkers];
1006   Если (BlendSample.Animation != nullptr)
1008     Возвращает MakeConstArrayView(BlendSample.Animation->AuthoredSyncMarkers)
1012 Возвращает TConstArrayView<FAnimSyncMarker>()
```

<a id="sym-1315802"></a>

## FSortedPerBoneInterpolation::FSortedPerBoneInterpolation

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1018 · function

```
FSortedPerBoneInterpolation::FSortedPerBoneInterpolation(const FPerBoneInterpolation & Original,int32 Index)
```

AST · строки 1018–1022

```
1019 Инициализирует — : PerBoneBlend(Original) , OriginalIndex(Index)
1021 Пустое тело функции.
```

<a id="sym-1315803"></a>

## FSortedPerBoneInterpolationData::FSortedPerBoneInterpolationData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1032 · function

```
FSortedPerBoneInterpolationData::FSortedPerBoneInterpolationData(const FSkeletonRemapping & InSkeletonMapping)
```

AST · строки 1032–1035

```
1033 Инициализирует — : SkeletonMapping(InSkeletonMapping)
1034 Пустое тело функции.
```

<a id="sym-1315804"></a>

## UBlendSpace::GetPerBoneInterpolationData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1041 · function

```
TSharedPtr<IInterpolationIndexProvider::FPerBoneInterpolationData> UBlendSpace::GetPerBoneInterpolationData(const USkeleton * RuntimeSkeleton) const
```

AST · строки 1041–1064

```
1043 Объявляет — const USkeleton* SourceSkeleton = GetSkeleton();
1044 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry().Get().GetRemapping(SourceSkeleton, RuntimeSkeleton);
1046 Объявляет — FSortedPerBoneInterpolationData* Data = new FSortedPerBoneInterpolationData(SkeletonRemapping);
1047 Вызывает Data->Data.SetNumUninitialized(PerBoneBlendValues.Num())
1049 Цикл — for (int32 Iter = 0 ; Iter != PerBoneBlendValues.Num() ; ++Iter)
1051   Записывает в Data->Data[Iter] значение FSortedPerBoneInterpolation(PerBoneBlendValues[Iter], Iter)
1052   Если (!IsAsset())
1054     Объявляет — FBoneReference& Bone = Data->Data[Iter].PerBoneBlend.BoneReference;
1057     Вызывает Bone.Initialize(RuntimeSkeleton)
1061 Вызывает Data->Data.Sort([](const FSortedPerBoneInterpolation& A, const FSortedPerBoneInterpolation& B) { return A.PerBoneBlend.BoneReference.BoneIndex > B.PerBoneBlend.BoneReference.BoneIndex; })
1063 Возвращает MakeShareable<FSortedPerBoneInterpolationData>(Data)
```

<a id="sym-1315805"></a>

## UBlendSpace::GetPerBoneInterpolationData::__anond28789d80102

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1062 · function

```
UBlendSpace::GetPerBoneInterpolationData::__anond28789d80102(const FSortedPerBoneInterpolation& A, const FSortedPerBoneInterpolation& B)
```

Лямбда AST · строки 1062–1062

```
1061 Захват лямбды — []
1062 Возвращает A.PerBoneBlend.BoneReference.BoneIndex > B.PerBoneBlend.BoneReference.BoneIndex
```

<a id="sym-1315806"></a>

## UBlendSpace::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1066 · function

```
int32 UBlendSpace::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & RequiredBones,const IInterpolationIndexProvider::FPerBoneInterpolationData * InData) const
```

AST · строки 1066–1111

```
1071 Если (!ensure(InData))
1073   Возвращает INDEX_NONE
1076 Объявляет — const FSortedPerBoneInterpolationData* Data = static_cast<const FSortedPerBoneInterpolationData*>(InData);
1077 Объявляет — const TArray<FSortedPerBoneInterpolation>& SortedData = Data->Data;
1079 Объявляет — const USkeleton* SourceSkeleton = GetSkeleton();
1080 Объявляет — const FSkeletonRemapping& SkeletonRemapping = Data->SkeletonMapping;
1082 Цикл — for (int32 Iter = 0; Iter < SortedData.Num(); ++Iter)
1084   Объявляет — const FPerBoneInterpolation& PerBoneInterpolation = SortedData[Iter].PerBoneBlend;
1085   Объявляет — const int32 OriginalIndex = SortedData[Iter].OriginalIndex;
1086   Объявляет — const FBoneReference& SmoothedBone = PerBoneInterpolation.BoneReference;
1088   Объявляет — FSkeletonPoseBoneIndex SkelBoneIndex = SmoothedBone.GetSkeletonPoseIndex(RequiredBones);
1091   Если (SkeletonRemapping.IsValid())
1093     Объявляет — const int32 RemappedSkelBoneIndex = SkeletonRemapping.GetTargetSkeletonBoneIndex(SkelBoneIndex.GetInt());
1094     Записывает в SkelBoneIndex значение FSkeletonPoseBoneIndex(RemappedSkelBoneIndex)
1097   Объявляет — const FCompactPoseBoneIndex SmoothedBoneCompactPoseIndex = RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(SkelBoneIndex);
1098   Если (SmoothedBoneCompactPoseIndex == InCompactPoseBoneIndex)
1100     Возвращает OriginalIndex
1104   Если (SmoothedBoneCompactPoseIndex != INDEX_NONE && RequiredBones.BoneIsChildOf(InCompactPoseBoneIndex, SmoothedBoneCompactPoseIndex))
1107     Возвращает OriginalIndex
1110 Возвращает INDEX_NONE
```

<a id="sym-1315807"></a>

## UBlendSpace::GetPerBoneInterpolationIndex

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1118 · function

```
int32 UBlendSpace::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * InData) const
```

AST · строки 1118–1164

```
1123 Если (!ensure(InData) || !InSkeletonBoneIndex.IsValid())
1125   Возвращает INDEX_NONE
1128 Объявляет — const FSortedPerBoneInterpolationData* Data = static_cast<const FSortedPerBoneInterpolationData*>(InData);
1129 Объявляет — const TArray<FSortedPerBoneInterpolation>& SortedData = Data->Data;
1131 Объявляет — const USkeleton* SourceSkeleton = GetSkeleton();
1132 Объявляет — const FReferenceSkeleton& TargetReferenceSkeleton = TargetSkeleton->GetReferenceSkeleton();
1133 Объявляет — const FSkeletonRemapping& SkeletonRemapping = Data->SkeletonMapping;
1135 Перебор — for (const FSortedPerBoneInterpolation& SortedBoneData : SortedData)
1137   Объявляет — const FPerBoneInterpolation& PerBoneInterpolation = SortedBoneData.PerBoneBlend;
1138   Объявляет — const FBoneReference& SmoothedBone = PerBoneInterpolation.BoneReference;
1141   Объявляет — FSkeletonPoseBoneIndex SmoothedSkelBoneIndex = SmoothedBone.GetSkeletonPoseIndex(UE::Anim::Private::DummyContainer);
1144   Если (SkeletonRemapping.IsValid())
1146     Объявляет — const int32 RemappedSkelBoneIndex = SkeletonRemapping.GetTargetSkeletonBoneIndex(SmoothedSkelBoneIndex.GetInt());
1147     Записывает в SmoothedSkelBoneIndex значение FSkeletonPoseBoneIndex(RemappedSkelBoneIndex)
1150   Если (SmoothedSkelBoneIndex == InSkeletonBoneIndex)
1152     Возвращает SortedBoneData.OriginalIndex
1156   Если (SmoothedSkelBoneIndex.IsValid() && TargetReferenceSkeleton.BoneIsChildOf(InSkeletonBoneIndex.GetInt(), SmoothedSkelBoneIndex.GetInt()))
1159     Возвращает SortedBoneData.OriginalIndex
1163 Возвращает INDEX_NONE
```

<a id="sym-1315808"></a>

## UBlendSpace::IsValidAdditiveType

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1166 · function

```
bool UBlendSpace::IsValidAdditiveType(EAdditiveAnimationType AdditiveType) const
```

AST · строки 1166–1169

```
1168 Возвращает (AdditiveType == AAT_LocalSpaceBase || AdditiveType == AAT_RotationOffsetMeshSpace || AdditiveType == AAT_None)
```

<a id="sym-1315809"></a>

## UBlendSpace::ResetToRefPose

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1171 · function

```
void UBlendSpace::ResetToRefPose(FCompactPose & OutPose) const
```

AST · строки 1171–1181

```
1173 Если (IsValidAdditive())
1175   Вызывает OutPose.ResetToAdditiveIdentity()
1177 Иначе
1179   Вызывает OutPose.ResetToRefPose()
```

<a id="sym-1315810"></a>

## UBlendSpace::GetAnimationPose

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1185 · function

```
void UBlendSpace::GetAnimationPose(TArray<FBlendSampleData> & BlendSampleDataCache,FCompactPose & OutPose,FBlendedCurve & OutCurve) const
```

AST · строки 1185–1190

```
1187 Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
1188 Объявляет — FAnimationPoseData AnimationPoseData = { OutPose, OutCurve, TempAttributes };
1189 Вызывает GetAnimationPose(BlendSampleDataCache, DefaultBlendSpaceExtractionContext, AnimationPoseData)
```

<a id="sym-1315811"></a>

## UBlendSpace::GetAnimationPose

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1192 · function

```
void UBlendSpace::GetAnimationPose(TArray<FBlendSampleData> & BlendSampleDataCache,const FAnimExtractContext & ExtractionContext,FAnimationPoseData & OutAnimationPoseData) const
```

AST · строки 1192–1195

```
1194 Вызывает GetAnimationPose_Internal(BlendSampleDataCache, TArrayView<FPoseLink>(), nullptr, false, ExtractionContext, OutAnimationPoseData)
```

<a id="sym-1315812"></a>

## UBlendSpace::GetAnimationPose

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1197 · function

```
void UBlendSpace::GetAnimationPose(TArray<FBlendSampleData> & BlendSampleDataCache,TArrayView<FPoseLink> InPoseLinks,const FAnimExtractContext & ExtractionContext,FPoseContext & Output) const
```

AST · строки 1197–1201

```
1199 Объявляет — FAnimationPoseData AnimationPoseData(Output);
1200 Вызывает GetAnimationPose_Internal(BlendSampleDataCache, InPoseLinks, Output.AnimInstanceProxy, Output.ExpectsAdditivePose(), ExtractionContext, AnimationPoseData)
```

<a id="sym-1315813"></a>

## UBlendSpace::GetAnimationPose_Internal

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1203 · function

```
void UBlendSpace::GetAnimationPose_Internal(TArray<FBlendSampleData> & BlendSampleDataCache,TArrayView<FPoseLink> InPoseLinks,FAnimInstanceProxy * InProxy,bool bInExpectsAdditivePose,const FAnimExtractContext & ExtractionContext,FAnimationPoseData & OutAnimationPoseData) const
```

AST · строки 1203–1344

```
1205 Вызывает SCOPE_CYCLE_COUNTER(STAT_BlendSpace_GetAnimPose)
1206 Объявляет — FScopeCycleCounterUObject BlendSpaceScope(this);
1208 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
1209 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
1211 Если (BlendSampleDataCache.Num() == 0)
1213   Вызывает ResetToRefPose(OutPose)
1214   Завершает вызов без значения
1217 Объявляет — const bool bNested = InPoseLinks.Num() > 0;
1218 Объявляет — const int32 NumPoses = BlendSampleDataCache.Num();
1220 Объявляет — TArray<FCompactPose, TInlineAllocator<8>> ChildrenPoses;
1221 Вызывает ChildrenPoses.AddZeroed(NumPoses)
1223 Объявляет — TArray<FBlendedCurve, TInlineAllocator<8>> ChildrenCurves;
1224 Вызывает ChildrenCurves.AddZeroed(NumPoses)
1226 Объявляет — TArray<UE::Anim::FStackAttributeContainer, TInlineAllocator<8>> ChildrenAttributes;
1227 Вызывает ChildrenAttributes.AddZeroed(NumPoses)
1229 Объявляет — TArray<float, TInlineAllocator<8>> ChildrenWeights;
1230 Вызывает ChildrenWeights.AddZeroed(NumPoses)
1232 Цикл — for (int32 ChildrenIdx = 0; ChildrenIdx < ChildrenPoses.Num(); ++ChildrenIdx)
1234   Вызывает ChildrenPoses[ChildrenIdx].SetBoneContainer(&OutPose.GetBoneContainer())
1235   Вызывает ChildrenCurves[ChildrenIdx].InitFrom(OutCurve)
1238 Объявляет — FAnimExtractContext ChildExtractionContext = ExtractionContext;
1240 Цикл — for (int32 I = 0; I < NumPoses; ++I)
1242   Объявляет — FCompactPose& Pose = ChildrenPoses[I];
1244   Если (SampleData.IsValidIndex(BlendSampleDataCache[I].SampleDataIndex))
1246     Объявляет — const FBlendSample& Sample = SampleData[BlendSampleDataCache[I].SampleDataIndex];
1247     Записывает в ChildrenWeights[I] значение BlendSampleDataCache[I].GetClampedWeight()
1249     Если (bNested)
1251       Вызывает check(InPoseLinks.IsValidIndex(BlendSampleDataCache[I].SampleDataIndex))
1254       Объявляет — FPoseContext ChildPoseContext(InProxy, bInExpectsAdditivePose);
1255       Вызывает InPoseLinks[BlendSampleDataCache[I].SampleDataIndex].Evaluate(ChildPoseContext)
1258       Записывает в ChildrenPoses[I] значение MoveTemp(ChildPoseContext.Pose)
1259       Записывает в ChildrenCurves[I] значение MoveTemp(ChildPoseContext.Curve)
1260       Записывает в ChildrenAttributes[I] значение MoveTemp(ChildPoseContext.CustomAttributes)
1262       Если (Sample.bMirror && MirrorDataTable)
1265         Объявляет — TCustomBoneIndexArray<FCompactPoseBoneIndex, FCompactPoseBoneIndex> CompactPoseMirrorBones;
1266         Объявляет — TCustomBoneIndexArray<FQuat, FCompactPoseBoneIndex> ComponentSpaceRefRotations;
1267         Вызывает MirrorDataTable->FillCompactPoseAndComponentRefRotations(ChildrenPoses[I].GetBoneContainer(), CompactPoseMirrorBones, ComponentSpaceRefRotations)
1269         Вызывает FAnimationRuntime::MirrorPose(ChildrenPoses[I], MirrorDataTable->MirrorAxis, CompactPoseMirrorBones, ComponentSpaceRefRotations)
1270         Вызывает FAnimationRuntime::MirrorCurves(ChildrenCurves[I], *MirrorDataTable)
1271         Вызывает UE::Anim::Attributes::MirrorAttributes(ChildrenAttributes[I], *MirrorDataTable, CompactPoseMirrorBones)
1274     Иначе
1276       Если (Sample.Animation && Sample.Animation->GetSkeleton() != nullptr)
1278         Объявляет — const float Time = FMath::Clamp<float>(BlendSampleDataCache[I].Time, 0.f, Sample.Animation->GetPlayLength());
1280         Объявляет — FAnimationPoseData ChildAnimationPoseData = { Pose, ChildrenCurves[I], ChildrenAttributes[I] };
1282         Записывает в ChildExtractionContext.CurrentTime значение static_cast<double>(Time)
1283         Записывает в ChildExtractionContext.DeltaTimeRecord значение BlendSampleDataCache[I].DeltaTimeRecord
1284         Вызывает Sample.Animation->GetAnimationPose(ChildAnimationPoseData, ChildExtractionContext)
1286         Если (Sample.bMirror && MirrorDataTable)
1289           Объявляет — TCustomBoneIndexArray<FCompactPoseBoneIndex, FCompactPoseBoneIndex> CompactPoseMirrorBones;
1290           Объявляет — TCustomBoneIndexArray<FQuat, FCompactPoseBoneIndex> ComponentSpaceRefRotations;
1291           Вызывает MirrorDataTable->FillCompactPoseAndComponentRefRotations(ChildAnimationPoseData.GetPose().GetBoneContainer(), CompactPoseMirrorBones, ComponentSpaceRefRotations)
1293           Вызывает FAnimationRuntime::MirrorPose(ChildAnimationPoseData.GetPose(), MirrorDataTable->MirrorAxis, CompactPoseMirrorBones, ComponentSpaceRefRotations)
1294           Вызывает FAnimationRuntime::MirrorCurves(ChildAnimationPoseData.GetCurve(), *MirrorDataTable)
1295           Вызывает UE::Anim::Attributes::MirrorAttributes(ChildAnimationPoseData.GetAttributes(), *MirrorDataTable, CompactPoseMirrorBones)
1298       Иначе
1300         Вызывает ResetToRefPose(Pose)
1304   Иначе
1306     Вызывает ResetToRefPose(Pose)
1310 Объявляет — TArrayView<FCompactPose> ChildrenPosesView(ChildrenPoses);
1312 Если (PerBoneBlendValues.Num() > 0)
1314   Объявляет — bool bValidAdditive = IsValidAdditive();
1316   Если (bAllowMeshSpaceBlending && !bContainsRotationOffsetMeshSpaceSamples)
1323     Вызывает FAnimationRuntime::BlendPosesTogetherPerBoneInMeshSpace( ChildrenPosesView, ChildrenCurves, ChildrenAttributes, this, BlendSampleDataCache, OutAnimationPoseData)
1327   Иначе
1329     Вызывает FAnimationRuntime::BlendPosesTogetherPerBone( ChildrenPosesView, ChildrenCurves, ChildrenAttributes, this, BlendSampleDataCache, OutAnimationPoseData)
1334 Иначе
1338   Вызывает FAnimationRuntime::BlendPosesTogether( ChildrenPosesView, ChildrenCurves, ChildrenAttributes, ChildrenWeights, OutAnimationPoseData)
1343 Вызывает OutPose.NormalizeRotations()
```

<a id="sym-1315814"></a>

## UBlendSpace::GetBlendParameter

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1346 · function

```
const FBlendParameter & UBlendSpace::GetBlendParameter(const int32 Index) const
```

Границы Ctags · строки 1346–1350

```
1348 Вызывает checkf(Index >= 0 && Index < 3, TEXT("Invalid Blend Parameter Index"))
1349 Возвращает BlendParameters[Index]
```

<a id="sym-1315815"></a>

## UBlendSpace::GetBlendSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1352 · function

```
const struct FBlendSample & UBlendSpace::GetBlendSample(const int32 SampleIndex) const
```

Границы Ctags · строки 1352–1358

```
1354 Ветка препроцессора — #if WITH_EDITOR
1355   Вызывает checkf(IsValidBlendSampleIndex(SampleIndex), TEXT("Invalid blend sample index"))
1357 Возвращает SampleData[SampleIndex]
```

<a id="sym-1315816"></a>

## UBlendSpace::GetSamplesFromBlendInput

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1360 · function

```
bool UBlendSpace::GetSamplesFromBlendInput(const FVector & BlendInput,TArray<FBlendSampleData> & OutSampleDataList,int32 & InOutCachedTriangulationIndex,bool bCombineAnimations) const
```

AST · строки 1360–1492

```
1363 Если (!bInterpolateUsingGrid)
1365   Вызывает OutSampleDataList.Reset(3)
1367   Объявляет — TArray<FWeightedBlendSample> WeightedBlendSamples;
1368   Объявляет — FVector NormalizedBlendInput = GetNormalizedBlendInput(BlendInput);
1369   Вызывает BlendSpaceData.GetSamples(WeightedBlendSamples, DimensionIndices, NormalizedBlendInput, InOutCachedTriangulationIndex)
1371   Объявляет — float TotalWeight = 0.0f;
1372   Перебор — for (const FWeightedBlendSample& WeightedBlendSample : WeightedBlendSamples)
1374     Объявляет — float SampleWeight = WeightedBlendSample.SampleWeight;
1375     Если (SampleWeight > ZERO_ANIMWEIGHT_THRESH)
1377       Объявляет — int32 SampleIndex = WeightedBlendSample.SampleIndex;
1378       Объявляет — FBlendSampleData BlendSampleData;
1379       Записывает в BlendSampleData.SampleDataIndex значение SampleIndex
1380       Записывает в BlendSampleData.TotalWeight значение SampleWeight
1381       Записывает в BlendSampleData.Animation значение SampleData[SampleIndex].Animation
1382       Записывает в BlendSampleData.SamplePlayRate значение SampleData[SampleIndex].RateScale
1383       Вызывает OutSampleDataList.Push(BlendSampleData)
1384       Обновляет TotalWeight операцией += с SampleWeight
1388 Иначе
1390   Объявляет — TArray<FGridBlendSample, TInlineAllocator<4> >& RawGridSamples = FBlendSpaceScratchData::Get().RawGridSamples;
1391   Вызывает check(!RawGridSamples.Num())
1392   Вызывает GetRawSamplesFromBlendInput(BlendInput, RawGridSamples)
1394   Вызывает OutSampleDataList.Reset()
1395   Вызывает OutSampleDataList.Reserve(RawGridSamples.Num() * FEditorElement::MAX_VERTICES)
1398   Цикл — for (int32 SampleNum = 0; SampleNum < RawGridSamples.Num(); ++SampleNum)
1400     Объявляет — FGridBlendSample& GridSample = RawGridSamples[SampleNum];
1401     Объявляет — float GridWeight = GridSample.BlendWeight;
1402     Объявляет — FEditorElement& GridElement = GridSample.GridElement;
1404     Цикл — for (int32 Ind = 0; Ind < GridElement.MAX_VERTICES; ++Ind)
1406       Объявляет — const int32 SampleDataIndex = GridElement.Indices[Ind];
1407       Если (SampleData.IsValidIndex(SampleDataIndex))
1409         Объявляет — int32 Index = OutSampleDataList.AddUnique(SampleDataIndex);
1410         Объявляет — FBlendSampleData& NewSampleData = OutSampleDataList[Index];
1412         Вызывает NewSampleData.AddWeight(GridElement.Weights[Ind] * GridWeight)
1413         Записывает в NewSampleData.Animation значение SampleData[SampleDataIndex].Animation
1414         Записывает в NewSampleData.SamplePlayRate значение SampleData[SampleDataIndex].RateScale
1418   Вызывает RawGridSamples.Reset()
1421 Если (bCombineAnimations)
1425   Цикл — for (int32 Index1 = 0; Index1 < OutSampleDataList.Num(); ++Index1)
1428     Объявляет — FBlendSampleData* FirstSample = &OutSampleDataList[Index1];
1429     Цикл — for (int32 Index2 = Index1 + 1; Index2 < OutSampleDataList.Num(); ++Index2)
1431       Объявляет — FBlendSampleData* SecondSample = &OutSampleDataList[Index2];
1433       Объявляет — const bool bBothUseSingleFrameForBlending = SampleData[FirstSample->SampleDataIndex].bUseSingleFrameForBlending && SampleData[SecondSample->SampleDataIndex].bUseSingleFrameForBlending;
1434       Объявляет — const bool bFrameIndicesMatch = SampleData[FirstSample->SampleDataIndex].FrameIndexToSample == SampleData[SecondSample->SampleDataIndex].FrameIndexToSample;
1436       Если (FirstSample->SampleDataIndex == SecondSample->SampleDataIndex || // Shouldn't happen (FirstSample->Animation != nullptr && FirstSample->Animation == SecondSample->Animation && bBothUseSingleFrameForBlending && bFrameIndicesMatch))
1441         Объявляет — const float TotalWeight = FirstSample->GetClampedWeight() + SecondSample->GetClampedWeight();
1444         Если (!FMath::IsNearlyZero(TotalWeight))
1446           Если (FirstSample->GetClampedWeight() < SecondSample->GetClampedWeight())
1450             Вызывает OutSampleDataList.Swap(Index1, Index2)
1453           Объявляет — const float OriginalWeightedPlayRate = FirstSample->SamplePlayRate * (FirstSample->GetClampedWeight() / TotalWeight);
1454           Объявляет — const float SecondSampleWeightedPlayRate = SecondSample->SamplePlayRate * (SecondSample->GetClampedWeight() / TotalWeight);
1455           Записывает в FirstSample->SamplePlayRate значение OriginalWeightedPlayRate + SecondSampleWeightedPlayRate
1458           Вызывает FirstSample->AddWeight(SecondSample->GetClampedWeight())
1462         Вызывает OutSampleDataList.RemoveAtSwap(Index2, EAllowShrinking::No)
1463         Операция — --Index2
1469 Вызывает OutSampleDataList.Sort([](const FBlendSampleData& A, const FBlendSampleData& B) { return B.TotalWeight < A.TotalWeight; })
1472 Объявляет — int32 TotalSample = OutSampleDataList.Num();
1473 Объявляет — float TotalWeight = 0.f;
1474 Цикл — for (int32 I = 0; I < TotalSample; ++I)
1476   Если (OutSampleDataList[I].TotalWeight < ZERO_ANIMWEIGHT_THRESH)
1479     Вызывает OutSampleDataList.RemoveAt(I, TotalSample - I, EAllowShrinking::No)
1480     Выходит из ближайшего цикла или switch — break;
1483   Обновляет TotalWeight операцией += с OutSampleDataList[I].TotalWeight
1486 Цикл — for (int32 I = 0; I < OutSampleDataList.Num(); ++I)
1489   Обновляет OutSampleDataList[I].TotalWeight операцией /= с TotalWeight
1491 Возвращает (OutSampleDataList.Num() != 0)
```

<a id="sym-1315817"></a>

## UBlendSpace::GetSamplesFromBlendInput::__anond28789d80202

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1469 · function

```
UBlendSpace::GetSamplesFromBlendInput::__anond28789d80202(const FBlendSampleData& A, const FBlendSampleData& B)
```

Лямбда AST · строки 1469–1469

```
1469 Захват лямбды — []
1469 Возвращает B.TotalWeight < A.TotalWeight
```

<a id="sym-1315818"></a>

## UBlendSpace::InitializeFilter

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1494 · function

```
void UBlendSpace::InitializeFilter(FBlendFilter * Filter,int NumDimensions) const
```

AST · строки 1494–1510

```
1496 Если (Filter)
1498   Вызывает Filter->FilterPerAxis.SetNum(NumDimensions)
1499   Цикл — for (int32 FilterIndex = 0; FilterIndex != NumDimensions; ++FilterIndex)
1501     Вызывает Filter->FilterPerAxis[FilterIndex].Initialize(InterpolationParam[FilterIndex].InterpolationTime, InterpolationParam[FilterIndex].InterpolationType, InterpolationParam[FilterIndex].DampingRatio, BlendParameters[FilterIndex].Min, BlendParameters[FilterIndex].Max, InterpolationParam[FilterIndex].MaxSpeed, !BlendParameters[FilterIndex].bWrapInput)
```

<a id="sym-1315819"></a>

## UBlendSpace::UpdateFilterParams

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1512 · function

```
void UBlendSpace::UpdateFilterParams(FBlendFilter * Filter) const
```

AST · строки 1512–1525

```
1514 Если (Filter)
1516   Цикл — for (int32 FilterIndex = 0; FilterIndex != Filter->FilterPerAxis.Num(); ++FilterIndex)
1518     Вызывает Filter->FilterPerAxis[FilterIndex].SetParams(InterpolationParam[FilterIndex].DampingRatio, BlendParameters[FilterIndex].Min, BlendParameters[FilterIndex].Max, InterpolationParam[FilterIndex].MaxSpeed, !BlendParameters[FilterIndex].bWrapInput)
```

<a id="sym-1315820"></a>

## UBlendSpace::ValidateSampleData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1528 · function

```
void UBlendSpace::ValidateSampleData()
```

AST · строки 1528–1675

```
1531 Вызывает SnapSamplesToClosestGridPoint()
1533 Объявляет — bool bSampleDataChanged = false;
1534 Записывает в AnimLength значение 0.f
1536 Объявляет — bool bAllMarkerPatternsMatch = true;
1537 Объявляет — FSyncPattern BlendSpacePattern;
1539 Объявляет — int32 SampleWithMarkers = INDEX_NONE;
1541 Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
1543   Объявляет — FBlendSample& Sample = SampleData[SampleIndex];
1546   Цикл — for (int32 ComparisonSampleIndex = SampleIndex + 1; ComparisonSampleIndex < SampleData.Num(); ++ComparisonSampleIndex)
1548     Если (IsSameSamplePoint(Sample.SampleValue, SampleData[ComparisonSampleIndex].SampleValue))
1550       Вызывает SampleData.RemoveAt(ComparisonSampleIndex)
1551       Операция — --ComparisonSampleIndex
1553       Записывает в bSampleDataChanged значение true
1557   Если (IsAsset())
1559     Объявляет — const bool bAnimationExists = Sample.Animation != nullptr;
1560     Объявляет — const bool bSampleInBounds = bAnimationExists ? IsSampleWithinBounds(Sample.SampleValue) : true;
1561     Объявляет — const bool bSampleIsUnique = bAnimationExists ? !IsTooCloseToExistingSamplePoint(Sample.SampleValue, SampleIndex) : true;
1562     Объявляет — const bool bShouldForceConditionalPostLoad = bAnimationExists && FUObjectThreadContext::Get().IsRoutingPostLoad && !Sample.Animation->IsDataModelValid();
1563     Если (bShouldForceConditionalPostLoad)
1565       Вызывает Sample.Animation->ConditionalPostLoad()
1567     Объявляет — const bool bSingleFrameBlendingIndexInBounds = IsSingleFrameBlendingIndexInBounds(Sample);
1568     Записывает в Sample.bIsValid значение bAnimationExists && bSampleInBounds && bSampleIsUnique && bSingleFrameBlendingIndexInBounds
1570     Если (Sample.bIsValid)
1572       Если (Sample.GetSamplePlayLength() > AnimLength)
1575         Записывает в AnimLength значение Sample.GetSamplePlayLength()
1578       Записывает в Sample.CachedMarkerDataUpdateCounter значение Sample.Animation->GetMarkerUpdateCounter()
1580       Если (Sample.Animation->AuthoredSyncMarkers.Num() > 0)
1582         Объявляет — auto PopulateMarkerNameArray = [](TArray<FName>& Pattern, TArray<struct FAnimSyncMarker>& AuthoredSyncMarkers) { Pattern.Reserve(AuthoredSyncMarkers.Num()); for (FAnimSyncMarker& Marker : AuthoredSyncMarkers) { Pattern.Add(Marker.MarkerName); } };
1591         Если (SampleWithMarkers == INDEX_NONE && bAllowMarkerBasedSync)
1593           Записывает в SampleWithMarkers значение SampleIndex
1596         Если (BlendSpacePattern.MarkerNames.Num() == 0)
1598           Вызывает PopulateMarkerNameArray(BlendSpacePattern.MarkerNames, Sample.Animation->AuthoredSyncMarkers)
1600         Иначе
1602           Объявляет — TArray<FName> ThisPattern;
1603           Вызывает PopulateMarkerNameArray(ThisPattern, Sample.Animation->AuthoredSyncMarkers)
1604           Если (!BlendSpacePattern.DoesPatternMatch(ThisPattern))
1606             Записывает в bAllMarkerPatternsMatch значение false
1611     Иначе
1613       Если (IsRunningGame())
1615         Вызывает UE_LOGF(LogAnimation, Error, "[%ls : %d] - Missing Sample Animation", *GetFullName(), SampleIndex + 1)
1617       Иначе
1619         Объявляет — static FName NAME_LoadErrors("LoadErrors");
1620         Объявляет — static const FText HasSampleText = LOCTEXT("EmptyAnimationData_HasSampleShort", "has sample");
1621         Объявляет — FMessageLog LoadErrors(NAME_LoadErrors);
1623         Объявляет — TSharedRef<FTokenizedMessage> Message = LoadErrors.Error();
1624         Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("EmptyAnimationData_BlendSpace", "BlendSpace")))
1625         Вызывает Message->AddToken(FAssetNameToken::Create(GetPathName(), FText::FromString(GetName())))
1626         Если (!bAnimationExists)
1628           Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("EmptyAnimationData_HasSample", "has a sample with no/invalid animation. Recommend to remove sample point or set new animation.")))
1630         Иначе
1630           Если (!bSampleInBounds)
1632             Вызывает Message->AddToken(FTextToken::Create(HasSampleText))
1633             Вызывает Message->AddToken(FAssetNameToken::Create(Sample.Animation->GetPathName(), FText::FromString(Sample.Animation->GetName())))
1634             Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("EmptyAnimationData_SampleNotInBounds", "that is invalid due to being out of bounds. Recommend adjusting it.")))
1636           Иначе
1636             Если (!bSampleIsUnique)
1638               Вызывает Message->AddToken(FTextToken::Create(HasSampleText))
1639               Вызывает Message->AddToken(FAssetNameToken::Create(Sample.Animation->GetPathName(), FText::FromString(Sample.Animation->GetName())))
1640               Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("EmptyAnimationData_NotUnique", "that is not unique. Recommend adjusting it.")))
1642             Иначе
1642               Если (!bSingleFrameBlendingIndexInBounds)
1644                 Вызывает Message->AddToken(FTextToken::Create(HasSampleText))
1645                 Вызывает Message->AddToken(FAssetNameToken::Create(Sample.Animation->GetPathName(), FText::FromString(Sample.Animation->GetName())))
1646                 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("EmptyAnimationData_SingleFrameBlendingNotInBounds", "single frame blending index is out of bounds. Recommend adjusting it.")))
1648                 Вызывает UE_LOGF(LogAnimation, Warning, "[%ls : %d] - single frame blending index: [%d] is out of bounds", *GetFullName(), SampleIndex + 1, Sample.FrameIndexToSample)
1650               Иначе
1653                 Вызывает Message->AddToken(FAssetNameToken::Create(Sample.Animation->GetPathName(), FText::FromString(Sample.Animation->GetName())))
1654                 Вызывает Message->AddToken(FTextToken::Create(LOCTEXT("EmptyAnimationData_IsInvalid", "is invalid.")))
1656         Вызывает LoadErrors.Notify()
1660   Иначе
1662     Записывает в Sample.bIsValid значение ValidateSampleValue(Sample.SampleValue, SampleIndex)
1666 Записывает в bContainsRotationOffsetMeshSpaceSamples значение ContainsMatchingSamples(AAT_RotationOffsetMeshSpace)
1668 Записывает в SampleIndexWithMarkers значение bAllMarkerPatternsMatch ? SampleWithMarkers : INDEX_NONE
1670 Если (bSampleDataChanged)
1672   Вызывает GridSamples.Empty()
1673   Вызывает MarkPackageDirty()
```

<a id="sym-1315821"></a>

## UBlendSpace::ValidateSampleData::__anond28789d80302

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1583 · function

```
UBlendSpace::ValidateSampleData::__anond28789d80302(TArray<FName>& Pattern, TArray<struct FAnimSyncMarker>& AuthoredSyncMarkers)
```

Лямбда AST · строки 1583–1589

```
1582 Захват лямбды — []
1584 Вызывает Pattern.Reserve(AuthoredSyncMarkers.Num())
1585 Перебор — for (FAnimSyncMarker& Marker : AuthoredSyncMarkers)
1587   Вызывает Pattern.Add(Marker.MarkerName)
```

<a id="sym-1315822"></a>

## UBlendSpace::ExpandRangeForSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1677 · function

```
void UBlendSpace::ExpandRangeForSample(const FVector & SampleValue)
```

AST · строки 1677–1693

```
1679 Цикл — for (int32 Index = 0 ; Index != 3 ; ++Index)
1681   Объявляет — const float Delta = (BlendParameters[Index].Max - BlendParameters[Index].Min) / BlendParameters[Index].GridNum;
1682   Цикл с условием — while (SampleValue[Index] > BlendParameters[Index].Max)
1684     Обновляет BlendParameters[Index].Max операцией += с Delta
1685     Обновляет BlendParameters[Index].GridNum операцией += с 1
1687   Цикл с условием — while (SampleValue[Index] < BlendParameters[Index].Min)
1689     Обновляет BlendParameters[Index].Min операцией -= с Delta
1690     Обновляет BlendParameters[Index].GridNum операцией += с 1
```

<a id="sym-1315823"></a>

## UBlendSpace::AddSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1695 · function

```
int32 UBlendSpace::AddSample(const FVector & SampleValue)
```

AST · строки 1695–1712

```
1698 Вызывает check(!IsAsset())
1701 Вызывает ExpandRangeForSample(SampleValue)
1703 Объявляет — const bool bValidSampleData = ValidateSampleValue(SampleValue);
1705 Если (bValidSampleData)
1707   Вызывает SampleData.Add(FBlendSample(nullptr, SampleValue, true, bValidSampleData))
1708   Вызывает UpdatePreviewBasePose()
1711 Возвращает bValidSampleData ? SampleData.Num() - 1 : INDEX_NONE
```

<a id="sym-1315824"></a>

## UBlendSpace::AddSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1714 · function

```
int32 UBlendSpace::AddSample(UAnimSequence * AnimationSequence,const FVector & SampleValue)
```

AST · строки 1714–1728

```
1717 Вызывает ExpandRangeForSample(SampleValue)
1719 Объявляет — const bool bValidSampleData = ValidateSampleValue(SampleValue) && ValidateAnimationSequence(AnimationSequence);
1721 Если (bValidSampleData)
1723   Вызывает SampleData.Add(FBlendSample(AnimationSequence, SampleValue, true, bValidSampleData))
1724   Вызывает UpdatePreviewBasePose()
1727 Возвращает bValidSampleData ? SampleData.Num() - 1 : INDEX_NONE
```

<a id="sym-1315825"></a>

## UBlendSpace::EditSampleValue

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1730 · function

```
bool UBlendSpace::EditSampleValue(const int32 BlendSampleIndex,const FVector & NewValue)
```

AST · строки 1730–1745

```
1733 Вызывает ExpandRangeForSample(NewValue)
1735 Объявляет — const bool bValidValue = SampleData.IsValidIndex(BlendSampleIndex) && ValidateSampleValue(NewValue, BlendSampleIndex);
1737 Если (bValidValue)
1740   Записывает в SampleData[BlendSampleIndex].SampleValue значение NewValue
1741   Записывает в SampleData[BlendSampleIndex].bIsValid значение bValidValue
1744 Возвращает bValidValue
```

<a id="sym-1315826"></a>

## UBlendSpace::ReplaceSampleAnimation

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1747 · function

```
bool UBlendSpace::ReplaceSampleAnimation(const int32 BlendSampleIndex,UAnimSequence * AnimationSequence)
```

AST · строки 1747–1756

```
1749 Объявляет — const bool bValidValue = SampleData.IsValidIndex(BlendSampleIndex);
1750 Если (bValidValue)
1752   Записывает в SampleData[BlendSampleIndex].Animation значение AnimationSequence
1755 Возвращает bValidValue
```

<a id="sym-1315827"></a>

## UBlendSpace::DeleteSample

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1758 · function

```
bool UBlendSpace::DeleteSample(const int32 BlendSampleIndex)
```

AST · строки 1758–1769

```
1760 Объявляет — const bool bValidRemoval = SampleData.IsValidIndex(BlendSampleIndex);
1762 Если (bValidRemoval)
1764   Вызывает SampleData.RemoveAtSwap(BlendSampleIndex)
1765   Вызывает UpdatePreviewBasePose()
1768 Возвращает bValidRemoval
```

<a id="sym-1315828"></a>

## UBlendSpace::IsValidBlendSampleIndex

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1771 · function

```
bool UBlendSpace::IsValidBlendSampleIndex(const int32 SampleIndex) const
```

Возвращает результат SampleData.IsValidIndex с аргументами SampleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1771–1774

```
1773 Возвращает SampleData.IsValidIndex(SampleIndex)
```

<a id="sym-1315829"></a>

## UBlendSpace::IsSingleFrameBlendingIndexInBounds

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1776 · function

```
bool UBlendSpace::IsSingleFrameBlendingIndexInBounds(const FBlendSample & BlendSample)
```

AST · строки 1776–1794

```
1778 Если (BlendSample.bUseSingleFrameForBlending)
1780   Если (BlendSample.Animation && BlendSample.Animation->IsDataModelValid())
1782     Объявляет — const uint32 NumberOfFrames = static_cast<uint32>(BlendSample.Animation->GetDataModelInterface()->GetNumberOfFrames());
1783     Если (BlendSample.FrameIndexToSample >= 0 && BlendSample.FrameIndexToSample <= NumberOfFrames)
1785       Возвращает true
1790   Возвращает false
1793 Возвращает true
```

<a id="sym-1315830"></a>

## UBlendSpace::GetGridSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1796 · function

```
const TArray<FEditorElement> & UBlendSpace::GetGridSamples() const
```

Границы Ctags · строки 1796–1799

```
1798 Возвращает GridSamples
```

<a id="sym-1315831"></a>

## UBlendSpace::GetBlendSpaceData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1801 · function

```
const FBlendSpaceData & UBlendSpace::GetBlendSpaceData() const
```

Границы Ctags · строки 1801–1804

```
1803 Возвращает BlendSpaceData
```

<a id="sym-1315832"></a>

## UBlendSpace::FillupGridElements

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1806 · function

```
void UBlendSpace::FillupGridElements(const TArray<FEditorElement> & GridElements,const TArray<int32> & InDimensionIndices)
```

AST · строки 1806–1852

```
1808 Записывает в DimensionIndices значение InDimensionIndices
1810 Вызывает GridSamples.Empty(GridElements.Num())
1811 Вызывает GridSamples.AddUninitialized(GridElements.Num())
1813 Цикл — for (int32 ElementIndex = 0; ElementIndex < GridElements.Num(); ++ElementIndex)
1815   Объявляет — const FEditorElement& ViewGrid = GridElements[ElementIndex];
1816   Объявляет — FEditorElement NewGrid;
1817   Объявляет — float TotalWeight = 0.f;
1818   Цикл — for (int32 VertexIndex = 0; VertexIndex < FEditorElement::MAX_VERTICES; ++VertexIndex)
1820     Объявляет — const int32 SampleIndex = ViewGrid.Indices[VertexIndex];
1821     Если (SampleIndex != INDEX_NONE)
1823       Записывает в NewGrid.Indices[VertexIndex] значение SampleIndex
1825     Иначе
1827       Записывает в NewGrid.Indices[VertexIndex] значение INDEX_NONE
1830     Если (NewGrid.Indices[VertexIndex] == INDEX_NONE)
1832       Записывает в NewGrid.Weights[VertexIndex] значение 0.f
1834     Иначе
1836       Записывает в NewGrid.Weights[VertexIndex] значение ViewGrid.Weights[VertexIndex]
1837       Обновляет TotalWeight операцией += с ViewGrid.Weights[VertexIndex]
1842   Если (TotalWeight > 0.f)
1844     Цикл — for (int32 J = 0; J < FEditorElement::MAX_VERTICES; ++J)
1846       Обновляет NewGrid.Weights[J] операцией /= с TotalWeight
1850   Записывает в GridSamples[ElementIndex] значение NewGrid
```

<a id="sym-1315833"></a>

## UBlendSpace::EmptyGridElements

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1854 · function

```
void UBlendSpace::EmptyGridElements()
```

Передаёт управление GridSamples.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1854–1857

```
1856 Вызывает GridSamples.Empty()
```

<a id="sym-1315834"></a>

## UBlendSpace::ValidateAnimationSequence

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1859 · function

```
bool UBlendSpace::ValidateAnimationSequence(const UAnimSequence * AnimationSequence) const
```

AST · строки 1859–1866

```
1861 Объявляет — const bool bValidAnimationSequence = IsAnimationCompatible(AnimationSequence) && IsAnimationCompatibleWithSkeleton(AnimationSequence) && (GetNumberOfBlendSamples() == 0 || DoesAnimationMatchExistingSamples(AnimationSequence));
1865 Возвращает bValidAnimationSequence
```

<a id="sym-1315835"></a>

## UBlendSpace::DoesAnimationMatchExistingSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1868 · function

```
bool UBlendSpace::DoesAnimationMatchExistingSamples(const UAnimSequence * AnimationSequence) const
```

AST · строки 1868–1872

```
1870 Объявляет — const bool bMatchesExistingAnimations = ContainsMatchingSamples(AnimationSequence->AdditiveAnimType);
1871 Возвращает bMatchesExistingAnimations
```

<a id="sym-1315836"></a>

## UBlendSpace::ShouldAnimationBeAdditive

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1874 · function

```
bool UBlendSpace::ShouldAnimationBeAdditive() const
```

AST · строки 1874–1878

```
1876 Объявляет — const bool bShouldBeAdditive = !ContainsNonAdditiveSamples();
1877 Возвращает bShouldBeAdditive
```

<a id="sym-1315837"></a>

## UBlendSpace::IsAnimationCompatibleWithSkeleton

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1880 · function

```
bool UBlendSpace::IsAnimationCompatibleWithSkeleton(const UAnimSequence * AnimationSequence) const
```

AST · строки 1880–1889

```
1883 Объявляет — const USkeleton* MySkeleton = GetSkeleton();
1884 Объявляет — bool bIsAnimationCompatible = AnimationSequence && MySkeleton && AnimationSequence->GetSkeleton();
1885 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1886   Записывает в bIsAnimationCompatible значение bIsAnimationCompatible && MySkeleton->IsCompatibleForEditor(AnimationSequence->GetSkeleton())
1888 Возвращает bIsAnimationCompatible
```

<a id="sym-1315838"></a>

## UBlendSpace::IsAnimationCompatible

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1891 · function

```
bool UBlendSpace::IsAnimationCompatible(const UAnimSequence * AnimationSequence) const
```

AST · строки 1891–1896

```
1894 Объявляет — const bool bIsCompatible = IsValidAdditiveType(AnimationSequence->AdditiveAnimType);
1895 Возвращает bIsCompatible
```

<a id="sym-1315839"></a>

## UBlendSpace::ValidateSampleValue

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1898 · function

```
bool UBlendSpace::ValidateSampleValue(const FVector & SampleValue,int32 OriginalIndex) const
```

AST · строки 1898–1905

```
1900 Объявляет — bool bValid = true;
1901 Обновляет bValid операцией &= с IsSampleWithinBounds(SampleValue)
1902 Обновляет bValid операцией &= с !IsTooCloseToExistingSamplePoint(SampleValue, OriginalIndex)
1903 Обновляет bValid операцией &= с OriginalIndex == INDEX_NONE || IsSingleFrameBlendingIndexInBounds(SampleData[OriginalIndex])
1904 Возвращает bValid
```

<a id="sym-1315840"></a>

## UBlendSpace::IsSampleWithinBounds

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1907 · function

```
bool UBlendSpace::IsSampleWithinBounds(const FVector & SampleValue) const
```

AST · строки 1907–1913

```
1909 Возвращает !((SampleValue.X < BlendParameters[0].Min) || (SampleValue.X > BlendParameters[0].Max) || (SampleValue.Y < BlendParameters[1].Min) || (SampleValue.Y > BlendParameters[1].Max))
```

<a id="sym-1315841"></a>

## UBlendSpace::IsTooCloseToExistingSamplePoint

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1915 · function

```
bool UBlendSpace::IsTooCloseToExistingSamplePoint(const FVector & SampleValue,int32 OriginalIndex) const
```

AST · строки 1915–1931

```
1917 Объявляет — bool bMatchesSamplePoint = false;
1918 Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
1920   Если (SampleIndex != OriginalIndex)
1922     Если (IsSameSamplePoint(SampleValue, SampleData[SampleIndex].SampleValue))
1924       Записывает в bMatchesSamplePoint значение true
1925       Выходит из ближайшего цикла или switch — break;
1930 Возвращает bMatchesSamplePoint
```

<a id="sym-1315842"></a>

## SmoothingTimeFromSpeed

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1951 · function

```
float SmoothingTimeFromSpeed(float Speed)
```

AST · строки 1951–1954

```
1953 Возвращает Speed > FLT_EPSILON ? 1.0f / (UE_EULERS_NUMBER * Speed) : 0.0f
```

<a id="sym-1315843"></a>

## SpeedFromSmoothingTime

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1956 · function

```
float SpeedFromSmoothingTime(float SmoothingTime)
```

AST · строки 1956–1959

```
1958 Возвращает SmoothingTime > FLT_EPSILON ? 1 / (UE_EULERS_NUMBER * SmoothingTime) : 0.0f
```

<a id="sym-1315844"></a>

## UBlendSpace::InitializePerBoneBlend

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 1961 · function

```
void UBlendSpace::InitializePerBoneBlend()
```

AST · строки 1961–1998

```
1963 Если (PerBoneBlendMode == EBlendSpacePerBoneBlendMode::ManualPerBoneOverride)
1965   Записывает в PerBoneBlendValues значение ManualPerBoneOverrides
1967 Иначе
1969   Вызывает PerBoneBlendValues.Empty()
1971   Объявляет — const UBlendProfile* BlendProfile = PerBoneBlendProfile.BlendProfile.Get();
1972   Если (BlendProfile)
1974     Объявляет — const int32 NumBlendEntries = BlendProfile->GetNumBlendEntries();
1975     Цикл — for (int32 EntryIndex = 0; EntryIndex < NumBlendEntries; ++EntryIndex)
1977       Объявляет — const FBlendProfileBoneEntry& BoneEntry = BlendProfile->GetEntry(EntryIndex);
1979       Объявляет — FPerBoneInterpolation BoneInterpolation;
1980       Записывает в BoneInterpolation.BoneReference значение BoneEntry.BoneReference
1982       Объявляет — const float TargetWeightInterpolationTime = SmoothingTimeFromSpeed(TargetWeightInterpolationSpeedPerSec);
1983       Объявляет — const float BlendProfileInterpolationTime = SmoothingTimeFromSpeed(PerBoneBlendProfile.TargetWeightInterpolationSpeedPerSec);
1985       Объявляет — const float InterpolatedTime = FMath::Lerp(TargetWeightInterpolationTime, BlendProfileInterpolationTime, FMath::Clamp(BoneEntry.BlendScale, 0.0f, 1.0f));
1986       Записывает в BoneInterpolation.InterpolationSpeedPerSec значение SpeedFromSmoothingTime(InterpolatedTime)
1988       Вызывает PerBoneBlendValues.Add(BoneInterpolation)
1993 Объявляет — const USkeleton* MySkeleton = GetSkeleton();
1994 Перебор — for (FPerBoneInterpolation& BoneInterpolationData : PerBoneBlendValues)
1996   Вызывает BoneInterpolationData.Initialize(MySkeleton)
```

<a id="sym-1315845"></a>

## UBlendSpace::TickFollowerSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2000 · function

```
void UBlendSpace::TickFollowerSamples(TArray<FBlendSampleData> & SampleDataList,const int32 HighestWeightIndex,FAnimAssetTickContext & Context,bool bResetMarkerDataOnFollowers,bool bLooping,const UMirrorDataTable * InMirrorDataTable) const
```

AST · строки 2000–2007

```
2004 Объявляет — FAnimTickRecord TempTickRecord;
2005 Записывает в TempTickRecord.MirrorDataTable значение InMirrorDataTable
2006 Вызывает TickFollowerSamples(SampleDataList, HighestWeightIndex, Context, bResetMarkerDataOnFollowers, bLooping, TempTickRecord)
```

<a id="sym-1315846"></a>

## UBlendSpace::TickFollowerSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2009 · function

```
void UBlendSpace::TickFollowerSamples(TArray<FBlendSampleData> & SampleDataList,const int32 HighestWeightIndex,FAnimAssetTickContext & Context,bool bResetMarkerDataOnFollowers,bool bLooping,const FAnimTickRecord & BlendSpaceInstance) const
```

AST · строки 2009–2033

```
2012 Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleDataList.Num(); ++SampleIndex)
2014   Объявляет — FBlendSampleData& SampleDataItem = SampleDataList[SampleIndex];
2015   Объявляет — const FBlendSample& Sample = SampleData[SampleDataItem.SampleDataIndex];
2017   Если (HighestWeightIndex != SampleIndex && Sample.Animation != nullptr)
2019     Если (bResetMarkerDataOnFollowers)
2021       Вызывает SampleDataItem.MarkerTickRecord.Reset()
2025     Если (Sample.Animation->AuthoredSyncMarkers.Num() > 0)
2027       Вызывает Sample.Animation->TickByMarkerAsFollower( SampleDataItem.MarkerTickRecord, Context.MarkerTickContext, SampleDataItem.Time, SampleDataItem.PreviousTime, Context.GetLeaderDelta(), bLooping, GetEffectiveMirrorDataTableForSample(BlendSpaceInstance, Sample))
```

<a id="sym-1315847"></a>

## UBlendSpace::GetAnimationLengthFromSampleData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2035 · function

```
float UBlendSpace::GetAnimationLengthFromSampleData(const TArray<FBlendSampleData> & SampleDataList) const
```

AST · строки 2035–2095

```
2037 Если (bUseLegacySamplePointAnimationLengthCalculations)
2039   Объявляет — float BlendAnimLength = 0.f;
2040   Цикл — for (int32 I = 0; I < SampleDataList.Num(); ++I)
2042     Объявляет — const int32 SampleDataIndex = SampleDataList[I].SampleDataIndex;
2043     Если (SampleData.IsValidIndex(SampleDataIndex))
2045       Объявляет — const FBlendSample& Sample = SampleData[SampleDataIndex];
2046       Если (Sample.Animation)
2050         Объявляет — const float MultipliedSampleRateScale = Sample.Animation->RateScale * SampleDataList[I].SamplePlayRate;
2052         Обновляет BlendAnimLength операцией += с (Sample.GetSamplePlayLength() / ((MultipliedSampleRateScale) != 0.0f ? FMath::Abs(MultipliedSampleRateScale) : 1.0f)) * SampleDataList[I].GetClampedWeight()
2054         Вызывает UE_LOGF(LogAnimation, Verbose, "[%d] - Sample Animation(%ls) : Weight(%0.5f) ", I + 1, *Sample.Animation->GetName(), SampleDataList[I].GetClampedWeight())
2059   Возвращает BlendAnimLength
2061 Иначе
2063   Объявляет — float BlendedNormalizedSpeed = 0.0f;
2065   Цикл — for (int32 I = 0; I < SampleDataList.Num(); ++I)
2067     Объявляет — const int32 SampleDataIndex = SampleDataList[I].SampleDataIndex;
2068     Если (SampleData.IsValidIndex(SampleDataIndex))
2070       Объявляет — const FBlendSample& Sample = SampleData[SampleDataIndex];
2071       Если (Sample.Animation)
2073         Объявляет — const float SamplePlayRate = Sample.Animation->RateScale * SampleDataList[I].SamplePlayRate;
2074         Объявляет — const float SampleAnimLength = Sample.GetSamplePlayLength();
2075         Объявляет — const float SampleWeight = SampleDataList[I].GetClampedWeight();
2077         Объявляет — const float SampleNormalizedSpeed = (SampleAnimLength != 0.0f) ? (SamplePlayRate / SampleAnimLength) : 0.0f;
2078         Обновляет BlendedNormalizedSpeed операцией += с SampleNormalizedSpeed * SampleWeight
2080         Вызывает UE_LOGF(LogAnimation, Verbose, "[%d] - Sample Animation(%ls) : Weight(%0.5f) ", I + 1, *Sample.Animation->GetName(), SampleDataList[I].GetClampedWeight())
2085   Если (BlendedNormalizedSpeed == 0.0f)
2087     Возвращает 0.0f
2089   Иначе
2091     Объявляет — const float BlendedAnimLength = 1.0f / BlendedNormalizedSpeed;
2092     Возвращает BlendedAnimLength
```

<a id="sym-1315848"></a>

## UBlendSpace::GetClampedBlendInput

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2097 · function

```
FVector UBlendSpace::GetClampedBlendInput(const FVector & BlendInput) const
```

AST · строки 2097–2108

```
2099 Объявляет — FVector AdjustedInput = BlendInput;
2100 Цикл — for (int iAxis = 0; iAxis != 3; ++iAxis)
2102   Если (!BlendParameters[iAxis].bWrapInput)
2104     Записывает в AdjustedInput[iAxis] значение FMath::Clamp(AdjustedInput[iAxis], BlendParameters[iAxis].Min, BlendParameters[iAxis].Max)
2107 Возвращает AdjustedInput
```

<a id="sym-1315849"></a>

## UBlendSpace::GetClampedAndWrappedBlendInput

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2110 · function

```
FVector UBlendSpace::GetClampedAndWrappedBlendInput(const FVector & BlendInput) const
```

AST · строки 2110–2125

```
2112 Объявляет — FVector AdjustedInput = BlendInput;
2113 Цикл — for (int iAxis = 0; iAxis != 3; ++iAxis)
2115   Если (BlendParameters[iAxis].bWrapInput)
2117     Записывает в AdjustedInput[iAxis] значение FMath::Wrap<FVector::FReal>(AdjustedInput[iAxis], BlendParameters[iAxis].Min, BlendParameters[iAxis].Max)
2119   Иначе
2121     Записывает в AdjustedInput[iAxis] значение FMath::Clamp<FVector::FReal>(AdjustedInput[iAxis], BlendParameters[iAxis].Min, BlendParameters[iAxis].Max)
2124 Возвращает AdjustedInput
```

<a id="sym-1315850"></a>

## UBlendSpace::ConvertBlendInputToGridSpace

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2127 · function

```
FVector UBlendSpace::ConvertBlendInputToGridSpace(const FVector & BlendInput) const
```

AST · строки 2127–2136

```
2129 Объявляет — FVector AdjustedInput = GetClampedAndWrappedBlendInput(BlendInput);
2131 Объявляет — const FVector MinBlendInput = FVector(BlendParameters[0].Min, BlendParameters[1].Min, BlendParameters[2].Min);
2132 Объявляет — const FVector GridSize = FVector(BlendParameters[0].GetGridSize(), BlendParameters[1].GetGridSize(), BlendParameters[2].GetGridSize());
2134 Объявляет — FVector NormalizedBlendInput = (AdjustedInput - MinBlendInput) / GridSize;
2135 Возвращает NormalizedBlendInput
```

<a id="sym-1315851"></a>

## UBlendSpace::GetNormalizedBlendInput

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2138 · function

```
FVector UBlendSpace::GetNormalizedBlendInput(const FVector & BlendInput) const
```

AST · строки 2138–2147

```
2140 Объявляет — FVector AdjustedInput = GetClampedAndWrappedBlendInput(BlendInput);
2142 Объявляет — const FVector MinBlendInput = FVector(BlendParameters[0].Min, BlendParameters[1].Min, BlendParameters[2].Min);
2143 Объявляет — const FVector MaxBlendInput = FVector(BlendParameters[0].Max, BlendParameters[1].Max, BlendParameters[2].Max);
2145 Объявляет — FVector NormalizedBlendInput = (AdjustedInput - MinBlendInput) / (MaxBlendInput - MinBlendInput);
2146 Возвращает NormalizedBlendInput
```

<a id="sym-1315852"></a>

## UBlendSpace::GetGridSampleInternal

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2149 · function

```
const FEditorElement * UBlendSpace::GetGridSampleInternal(int32 Index) const
```

AST · строки 2149–2152

```
2151 Возвращает GridSamples.IsValidIndex(Index) ? &GridSamples[Index] : nullptr
```

<a id="sym-1315853"></a>

## SmoothWeight

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2154 · function

```
void SmoothWeight(float & Output,float & OutputRate,float Input,float InputRate,float Target,float DeltaTime,float Speed,bool bUseEaseInOut)
```

AST · строки 2154–2172

```
2156 Если (Speed <= 0.0f)
2158   Записывает в Output значение Target
2159   Завершает вызов без значения
2162 Если (bUseEaseInOut)
2164   Записывает в Output значение Input
2165   Записывает в OutputRate значение InputRate
2166   Вызывает FMath::CriticallyDampedSmoothing(Output, OutputRate, Target, 0.0f, DeltaTime, SmoothingTimeFromSpeed(Speed))
2168 Иначе
2170   Записывает в Output значение FMath::FInterpConstantTo(Input, Target, DeltaTime, Speed)
```

<a id="sym-1315854"></a>

## UBlendSpace::InterpolateWeightOfSampleData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2174 · function

```
bool UBlendSpace::InterpolateWeightOfSampleData(float DeltaTime,const TArray<FBlendSampleData> & OldSampleDataList,const TArray<FBlendSampleData> & NewSampleDataList,TArray<FBlendSampleData> & FinalSampleDataList) const
```

AST · строки 2174–2305

```
2176 Объявляет — float TotalFinalWeight = 0.f;
2177 Объявляет — float TotalFinalPerBoneWeight = 0.0f;
2180 Цикл — for (auto OldIt = OldSampleDataList.CreateConstIterator(); OldIt; ++OldIt)
2183   Объявляет — FBlendSampleData OldSample = *OldIt;
2184   Объявляет — bool bTargetSampleExists = false;
2186   Если (OldSample.PerBoneBlendData.Num() != PerBoneBlendValues.Num())
2188     Вызывает OldSample.PerBoneBlendData.Init(OldSample.TotalWeight, PerBoneBlendValues.Num())
2189     Вызывает OldSample.PerBoneWeightRate.Init(OldSample.WeightRate, PerBoneBlendValues.Num())
2192   Цикл — for (auto NewIt = NewSampleDataList.CreateConstIterator(); NewIt; ++NewIt)
2194     Объявляет — const FBlendSampleData& NewSample = *NewIt;
2196     Если (NewSample.SampleDataIndex == OldSample.SampleDataIndex)
2198       Объявляет — FBlendSampleData InterpData = NewSample;
2199       Вызывает SmoothWeight(InterpData.TotalWeight, InterpData.WeightRate, OldSample.TotalWeight, OldSample.WeightRate, NewSample.TotalWeight, DeltaTime, TargetWeightInterpolationSpeedPerSec, bTargetWeightInterpolationEaseInOut)
2200       Записывает в InterpData.PerBoneBlendData значение OldSample.PerBoneBlendData
2201       Записывает в InterpData.PerBoneWeightRate значение OldSample.PerBoneWeightRate
2204       Объявляет — float TotalPerBoneWeight = 0.0f;
2205       Цикл — for (int32 Iter = 0; Iter < InterpData.PerBoneBlendData.Num(); ++Iter)
2207         Вызывает SmoothWeight( InterpData.PerBoneBlendData[Iter], InterpData.PerBoneWeightRate[Iter], OldSample.PerBoneBlendData[Iter], OldSample.PerBoneWeightRate[Iter], NewSample.TotalWeight, DeltaTime, PerBoneBlendValues[Iter].InterpolationSpeedPerSec, bTargetWeightInterpolationEaseInOut)
2211         Обновляет TotalPerBoneWeight операцией += с InterpData.PerBoneBlendData[Iter]
2214       Если (InterpData.TotalWeight > ZERO_ANIMWEIGHT_THRESH || TotalPerBoneWeight > ZERO_ANIMWEIGHT_THRESH)
2216         Вызывает FinalSampleDataList.Add(InterpData)
2217         Обновляет TotalFinalWeight операцией += с InterpData.GetClampedWeight()
2218         Обновляет TotalFinalPerBoneWeight операцией += с TotalPerBoneWeight
2219         Записывает в bTargetSampleExists значение true
2220         Выходит из ближайшего цикла или switch — break;
2226   Если (bTargetSampleExists == false)
2228     Объявляет — FBlendSampleData InterpData = OldSample;
2229     Вызывает SmoothWeight(InterpData.TotalWeight, InterpData.WeightRate, OldSample.TotalWeight, OldSample.WeightRate, 0.0f, DeltaTime, TargetWeightInterpolationSpeedPerSec, bTargetWeightInterpolationEaseInOut)
2231     Объявляет — float TotalPerBoneWeight = 0.0f;
2232     Цикл — for (int32 Iter = 0; Iter < InterpData.PerBoneBlendData.Num(); ++Iter)
2234       Вызывает SmoothWeight( InterpData.PerBoneBlendData[Iter], InterpData.PerBoneWeightRate[Iter], OldSample.PerBoneBlendData[Iter], OldSample.PerBoneWeightRate[Iter], 0.0f, DeltaTime, PerBoneBlendValues[Iter].InterpolationSpeedPerSec, bTargetWeightInterpolationEaseInOut)
2238       Обновляет TotalPerBoneWeight операцией += с InterpData.PerBoneBlendData[Iter]
2242     Если (InterpData.TotalWeight > ZERO_ANIMWEIGHT_THRESH || TotalPerBoneWeight > ZERO_ANIMWEIGHT_THRESH)
2244       Вызывает FinalSampleDataList.Add(InterpData)
2245       Обновляет TotalFinalWeight операцией += с InterpData.GetClampedWeight()
2246       Обновляет TotalFinalPerBoneWeight операцией += с TotalPerBoneWeight
2252 Цикл — for (auto OldIt = NewSampleDataList.CreateConstIterator(); OldIt; ++OldIt)
2255   Объявляет — FBlendSampleData OldSample = *OldIt;
2256   Объявляет — bool bOldSampleExists = false;
2258   Если (OldSample.PerBoneBlendData.Num() != PerBoneBlendValues.Num())
2260     Вызывает OldSample.PerBoneBlendData.Init(OldSample.TotalWeight, PerBoneBlendValues.Num())
2261     Вызывает OldSample.PerBoneWeightRate.Init(OldSample.WeightRate, PerBoneBlendValues.Num())
2264   Цикл — for (auto NewIt = FinalSampleDataList.CreateConstIterator(); NewIt; ++NewIt)
2266     Объявляет — const FBlendSampleData& NewSample = *NewIt;
2267     Если (NewSample.SampleDataIndex == OldSample.SampleDataIndex)
2269       Записывает в bOldSampleExists значение true
2270       Выходит из ближайшего цикла или switch — break;
2275   Если (bOldSampleExists == false)
2277     Объявляет — FBlendSampleData InterpData = OldSample;
2278     Объявляет — float TargetWeight = InterpData.TotalWeight;
2279     Записывает в OldSample.TotalWeight значение 0.0f
2280     Записывает в OldSample.WeightRate значение 0.0f
2281     Вызывает SmoothWeight(InterpData.TotalWeight, InterpData.WeightRate, OldSample.TotalWeight, OldSample.WeightRate, TargetWeight, DeltaTime, TargetWeightInterpolationSpeedPerSec, bTargetWeightInterpolationEaseInOut)
2283     Объявляет — float TotalPerBoneWeight = 0.0f;
2284     Цикл — for (int32 Iter = 0; Iter < InterpData.PerBoneBlendData.Num(); ++Iter)
2286       Объявляет — float Target = OldSample.PerBoneBlendData[Iter];
2287       Записывает в OldSample.PerBoneBlendData[Iter] значение 0.0f
2288       Записывает в OldSample.PerBoneWeightRate[Iter] значение 0.0f
2289       Вызывает SmoothWeight( InterpData.PerBoneBlendData[Iter], InterpData.PerBoneWeightRate[Iter], OldSample.PerBoneBlendData[Iter], OldSample.PerBoneWeightRate[Iter], Target, DeltaTime, PerBoneBlendValues[Iter].InterpolationSpeedPerSec, bTargetWeightInterpolationEaseInOut)
2293       Обновляет TotalPerBoneWeight операцией += с InterpData.PerBoneBlendData[Iter]
2295     Если (InterpData.TotalWeight > ZERO_ANIMWEIGHT_THRESH || TotalPerBoneWeight > ZERO_ANIMWEIGHT_THRESH)
2297       Вызывает FinalSampleDataList.Add(InterpData)
2298       Обновляет TotalFinalWeight операцией += с InterpData.GetClampedWeight()
2299       Обновляет TotalFinalPerBoneWeight операцией += с TotalPerBoneWeight
2304 Возвращает TotalFinalWeight > ZERO_ANIMWEIGHT_THRESH || TotalFinalPerBoneWeight > ZERO_ANIMWEIGHT_THRESH
```

<a id="sym-1315855"></a>

## UBlendSpace::FilterInput

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2307 · function

```
FVector UBlendSpace::FilterInput(FBlendFilter * Filter,const FVector & BlendInput,float DeltaTime) const
```

AST · строки 2307–2344

```
2309 Объявляет — FVector FilteredBlendInput = BlendInput;
2310 Если (Filter)
2312   Ветка препроцессора — #if WITH_EDITOR
2313     Если (Filter->FilterPerAxis.IsEmpty())
2315       Вызывает InitializeFilter(Filter)
2317     Иначе
2319       Цикл — for (int32 AxisIndex = 0; AxisIndex < Filter->FilterPerAxis.Num(); ++AxisIndex)
2321         Если (Filter->FilterPerAxis[AxisIndex].NeedsUpdate(InterpolationParam[AxisIndex].InterpolationType, InterpolationParam[AxisIndex].InterpolationTime))
2324           Вызывает InitializeFilter(Filter)
2325           Выходит из ближайшего цикла или switch — break;
2330     Вызывает UpdateFilterParams(Filter)
2332   Цикл — for (int32 AxisIndex = 0; AxisIndex < Filter->FilterPerAxis.Num(); ++AxisIndex)
2334     Если (BlendParameters[AxisIndex].bWrapInput)
2336       Вызывает Filter->FilterPerAxis[AxisIndex].WrapToValue( BlendInput[AxisIndex], BlendParameters[AxisIndex].Max - BlendParameters[AxisIndex].Min)
2339     Записывает в FilteredBlendInput[AxisIndex] значение Filter->FilterPerAxis[AxisIndex].UpdateAndGetFilteredData( BlendInput[AxisIndex], DeltaTime)
2343 Возвращает FilteredBlendInput
```

<a id="sym-1315856"></a>

## UBlendSpace::ContainsMatchingSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2346 · function

```
bool UBlendSpace::ContainsMatchingSamples(EAdditiveAnimationType AdditiveType) const
```

AST · строки 2346–2361

```
2348 Объявляет — bool bMatching = true;
2349 Перебор — for (const FBlendSample& Sample : SampleData)
2351   Объявляет — const UAnimSequence* Animation = Sample.Animation;
2352   Обновляет bMatching операцией &= с (SampleData.Num() > 1 && Animation == nullptr) || (Animation && ((AdditiveType == AAT_None) ? true : Animation->IsValidAdditive()) && Animation->AdditiveAnimType == AdditiveType)
2354   Если (bMatching == false)
2356     Выходит из ближайшего цикла или switch — break;
2360 Возвращает bMatching && SampleData.Num() > 0
```

<a id="sym-1315857"></a>

## UBlendSpace::IsSameSamplePoint

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2363 · function

```
bool UBlendSpace::IsSameSamplePoint(const FVector & SamplePointA,const FVector & SamplePointB) const
```

AST · строки 2363–2382

```
2365 Ветка препроцессора — #if 1
2366   Возвращает FMath::IsNearlyEqual(SamplePointA.X, SamplePointB.X, (FVector::FReal)UE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(SamplePointA.Y, SamplePointB.Y, (FVector::FReal)UE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(SamplePointA.Z, SamplePointB.Z, (FVector::FReal)UE_KINDA_SMALL_NUMBER)
2369   Ветка препроцессора — #else
2370     Если (DimensionIndices.Num() == 0 || DimensionIndices.Num() > 3)
2372       Вызывает UE_LOGF(LogAnimation, Warning, "Unhandled dimensionality in samples: %d", DimensionIndices.Num())
2373       Возвращает false
2375     Цикл — for (int32 iDim = 0; iDim != DimensionIndices.Num(); ++iDim)
2377       Если (!FMath::IsNearlyEqual(SamplePointA[iDim], SamplePointB[iDim]))
2378         Возвращает false
2380     Возвращает true
```

<a id="sym-1315858"></a>

## UBlendSpace::ContainsNonAdditiveSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2386 · function

```
bool UBlendSpace::ContainsNonAdditiveSamples() const
```

Возвращает результат ContainsMatchingSamples с аргументами AAT_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2386–2389

```
2388 Возвращает ContainsMatchingSamples(AAT_None)
```

<a id="sym-1315859"></a>

## UBlendSpace::UpdatePreviewBasePose

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2391 · function

```
void UBlendSpace::UpdatePreviewBasePose()
```

AST · строки 2391–2408

```
2393 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2394   Записывает в PreviewBasePose значение nullptr
2396   Если (IsValidAdditive())
2398     Перебор — for (const FBlendSample& BlendSample : SampleData)
2400       Если (BlendSample.Animation && BlendSample.Animation->RefPoseSeq)
2402         Записывает в PreviewBasePose значение BlendSample.Animation->RefPoseSeq
2403         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315860"></a>

## UBlendSpace::UpdateBlendSpacesUsingAnimSequence

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2410 · function

```
void UBlendSpace::UpdateBlendSpacesUsingAnimSequence(UAnimSequenceBase * Sequence)
```

AST · строки 2410–2423

```
2412 Цикл — for (TObjectIterator<UBlendSpace> BlendSpaceIt; BlendSpaceIt; ++BlendSpaceIt)
2414   Объявляет — TArray<UAnimationAsset*> ReferredAssets;
2415   Вызывает BlendSpaceIt->GetAllAnimationSequencesReferred(ReferredAssets, false)
2417   Если (ReferredAssets.Contains(Sequence))
2419     Вызывает BlendSpaceIt->Modify()
2420     Вызывает BlendSpaceIt->ValidateSampleData()
```

<a id="sym-1315861"></a>

## UBlendSpace::GetUniqueMarkerNames

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2427 · function

```
TArray<FName> * UBlendSpace::GetUniqueMarkerNames()
```

AST · строки 2427–2439

```
2429 Если (SampleIndexWithMarkers != INDEX_NONE && SampleData.Num() > SampleIndexWithMarkers)
2431   Объявляет — FBlendSample& BlendSample = SampleData[SampleIndexWithMarkers];
2432   Если (BlendSample.Animation != nullptr)
2434     Возвращает BlendSample.Animation->GetUniqueMarkerNames()
2438 Возвращает nullptr
```

<a id="sym-1315862"></a>

## UBlendSpace::GetRawSamplesFromBlendInput

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2441 · function

```
void UBlendSpace::GetRawSamplesFromBlendInput(const FVector & BlendInput,TArray<FGridBlendSample,TInlineAllocator<4>> & OutBlendSamples) const
```

AST · строки 2441–2455

```
2443 Выбор ветви — switch (DimensionIndices.Num())
2445   Ветка 1
2446     Вызывает GetRawSamplesFromBlendInput1D(BlendInput, OutBlendSamples)
2447     Выходит из ближайшего цикла или switch — break;
2448   Ветка 2
2449     Вызывает GetRawSamplesFromBlendInput2D(BlendInput, OutBlendSamples)
2450     Выходит из ближайшего цикла или switch — break;
2451   Ветка default
2452     Вызывает UE_LOGF(LogAnimation, Warning, "Unhandled dimensionality in samples: %d", DimensionIndices.Num())
2453     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315863"></a>

## UBlendSpace::GetRawSamplesFromBlendInput1D

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2461 · function

```
void UBlendSpace::GetRawSamplesFromBlendInput1D(const FVector & BlendInput,TArray<FGridBlendSample,TInlineAllocator<4>> & OutBlendSamples) const
```

AST · строки 2461–2506

```
2463 Вызывает check(DimensionIndices.Num() == 1)
2464 Объявляет — int32 Index0 = DimensionIndices[0];
2466 Объявляет — FVector NormalizedBlendInput = ConvertBlendInputToGridSpace(BlendInput);
2468 Объявляет — float GridIndex = FMath::TruncToFloat(NormalizedBlendInput[Index0]);
2469 Объявляет — float Remainder = NormalizedBlendInput[Index0] - GridIndex;
2471 Объявляет — const FEditorElement* BeforeElement = GetGridSampleInternal(GridIndex);
2473 Если (BeforeElement)
2475   Объявляет — FGridBlendSample NewSample;
2476   Записывает в NewSample.GridElement значение *BeforeElement
2478   Записывает в NewSample.BlendWeight значение (1.f - Remainder)
2479   Вызывает OutBlendSamples.Add(NewSample)
2481 Иначе
2483   Объявляет — FGridBlendSample NewSample;
2484   Записывает в NewSample.GridElement значение FEditorElement()
2485   Записывает в NewSample.BlendWeight значение 0.f
2486   Вызывает OutBlendSamples.Add(NewSample)
2489 Объявляет — const FEditorElement* AfterElement = GetGridSampleInternal(GridIndex + 1);
2491 Если (AfterElement)
2493   Объявляет — FGridBlendSample NewSample;
2494   Записывает в NewSample.GridElement значение *AfterElement
2496   Записывает в NewSample.BlendWeight значение (Remainder)
2497   Вызывает OutBlendSamples.Add(NewSample)
2499 Иначе
2501   Объявляет — FGridBlendSample NewSample;
2502   Записывает в NewSample.GridElement значение FEditorElement()
2503   Записывает в NewSample.BlendWeight значение 0.f
2504   Вызывает OutBlendSamples.Add(NewSample)
```

<a id="sym-1315864"></a>

## UBlendSpace::GetEditorElement

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2513 · function

```
const FEditorElement * UBlendSpace::GetEditorElement(int32 XIndex,int32 YIndex) const
```

AST · строки 2513–2518

```
2516 Объявляет — int32 Index = YIndex * (BlendParameters[0].GridNum + 1) + XIndex;
2517 Возвращает GetGridSampleInternal(Index)
```

<a id="sym-1315865"></a>

## UBlendSpace::GetRawSamplesFromBlendInput2D

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2520 · function

```
void UBlendSpace::GetRawSamplesFromBlendInput2D(const FVector & BlendInput,TArray<FGridBlendSample,TInlineAllocator<4>> & OutBlendSamples) const
```

AST · строки 2520–2584

```
2522 Вызывает check(DimensionIndices.Num() == 2)
2524 Вызывает OutBlendSamples.Reset()
2525 Вызывает OutBlendSamples.AddUninitialized(4)
2527 Объявляет — FGridBlendSample& LeftBottom = OutBlendSamples[0];
2528 Объявляет — FGridBlendSample& RightBottom = OutBlendSamples[1];
2529 Объявляет — FGridBlendSample& LeftTop = OutBlendSamples[2];
2530 Объявляет — FGridBlendSample& RightTop = OutBlendSamples[3];
2532 Объявляет — const FVector NormalizedBlendInput = ConvertBlendInputToGridSpace(BlendInput);
2533 Объявляет — const FVector GridIndex(FMath::TruncToFloat(NormalizedBlendInput.X), FMath::TruncToFloat(NormalizedBlendInput.Y), 0.f);
2534 Объявляет — const FVector Remainder = NormalizedBlendInput - GridIndex;
2536 Объявляет — const FEditorElement* EleLT = GetEditorElement(GridIndex.X, GridIndex.Y + 1);
2537 Если (EleLT)
2539   Записывает в LeftTop.GridElement значение *EleLT
2541   Записывает в LeftTop.BlendWeight значение (1.f - Remainder.X) * Remainder.Y
2543 Иначе
2545   Записывает в LeftTop.GridElement значение FEditorElement()
2546   Записывает в LeftTop.BlendWeight значение 0.f
2549 Объявляет — const FEditorElement* EleRT = GetEditorElement(GridIndex.X + 1, GridIndex.Y + 1);
2550 Если (EleRT)
2552   Записывает в RightTop.GridElement значение *EleRT
2553   Записывает в RightTop.BlendWeight значение Remainder.X * Remainder.Y
2555 Иначе
2557   Записывает в RightTop.GridElement значение FEditorElement()
2558   Записывает в RightTop.BlendWeight значение 0.f
2561 Объявляет — const FEditorElement* EleLB = GetEditorElement(GridIndex.X, GridIndex.Y);
2562 Если (EleLB)
2564   Записывает в LeftBottom.GridElement значение *EleLB
2565   Записывает в LeftBottom.BlendWeight значение (1.f - Remainder.X) * (1.f - Remainder.Y)
2567 Иначе
2569   Записывает в LeftBottom.GridElement значение FEditorElement()
2570   Записывает в LeftBottom.BlendWeight значение 0.f
2573 Объявляет — const FEditorElement* EleRB = GetEditorElement(GridIndex.X + 1, GridIndex.Y);
2574 Если (EleRB)
2576   Записывает в RightBottom.GridElement значение *EleRB
2577   Записывает в RightBottom.BlendWeight значение Remainder.X * (1.f - Remainder.Y)
2579 Иначе
2581   Записывает в RightBottom.GridElement значение FEditorElement()
2582   Записывает в RightBottom.BlendWeight значение 0.f
```

<a id="sym-1315866"></a>

## UBlendSpace::GetGridPosition

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2590 · function

```
FVector UBlendSpace::GetGridPosition(int32 GridX,int32 GridY) const
```

AST · строки 2590–2602

```
2592 Объявляет — const FVector GridMin(BlendParameters[0].Min, BlendParameters[1].Min, 0.0f);
2593 Объявляет — const FVector GridMax(BlendParameters[0].Max, BlendParameters[1].Max, 0.0f);
2594 Объявляет — const FVector GridRange(GridMax.X - GridMin.X, GridMax.Y - GridMin.Y, 0.0f);
2595 Объявляет — const FIntPoint NumGridDivisions(BlendParameters[0].GridNum, BlendParameters[1].GridNum);
2597 Объявляет — const FVector GridPoint( GridMin.X + (GridX * GridRange.X / NumGridDivisions.X), GridMin.Y + (GridY * GridRange.Y / NumGridDivisions.Y), 0.0f);
2601 Возвращает GridPoint
```

<a id="sym-1315867"></a>

## UBlendSpace::GetGridPosition

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2605 · function

```
FVector UBlendSpace::GetGridPosition(int32 GridIndex) const
```

AST · строки 2605–2611

```
2608 Объявляет — int32 GridX = GridIndex % (BlendParameters[0].GridNum + 1);
2609 Объявляет — int32 GridY = (GridIndex - GridX) / (BlendParameters[0].GridNum + 1);
2610 Возвращает GetGridPosition(GridX, GridY)
```

<a id="sym-1315868"></a>

## UBlendSpace::SnapSamplesToClosestGridPoint

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2618 · function

```
void UBlendSpace::SnapSamplesToClosestGridPoint()
```

AST · строки 2618–2724

```
2620 Если (BlendParameters[0].bSnapToGrid && BlendParameters[1].bSnapToGrid)
2622   Объявляет — TArray<int32> ClosestSampleToGridPoint;
2624   Объявляет — const FVector GridMin(BlendParameters[0].Min, BlendParameters[1].Min, 0.0f);
2625   Объявляет — const FVector GridMax(BlendParameters[0].Max, BlendParameters[1].Max, 0.0f);
2626   Объявляет — const FVector GridRange(GridMax.X - GridMin.X, GridMax.Y - GridMin.Y, 0.0f);
2627   Объявляет — const FIntPoint NumGridDivisions(BlendParameters[0].GridNum, BlendParameters[1].GridNum);
2628   Объявляет — const FVector GridStep(GridRange.X / BlendParameters[0].GridNum, GridRange.Y / BlendParameters[1].GridNum, 0.0f);
2631   Объявляет — const float GridRatio = GridStep.Y / GridStep.X;
2633   Объявляет — int32 NumGridPoints = (NumGridDivisions.X + 1) * (NumGridDivisions.Y + 1);
2634   Вызывает ClosestSampleToGridPoint.Init(INDEX_NONE, NumGridPoints)
2637   Цикл — for (int32 GridIndex = 0; GridIndex < NumGridPoints; ++GridIndex)
2639     Объявляет — const FVector& GridPoint = GetGridPosition(GridIndex);
2640     Объявляет — float SmallestDistanceSq = FLT_MAX;
2641     Объявляет — int32 Index = INDEX_NONE;
2643     Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
2645       Объявляет — FBlendSample& BlendSample = SampleData[SampleIndex];
2646       Объявляет — FVector Delta = GridPoint - BlendSample.SampleValue;
2647       Обновляет Delta.X операцией *= с GridRatio
2648       Объявляет — const float DistanceSq = Delta.SizeSquared2D();
2649       Если (DistanceSq < SmallestDistanceSq)
2651         Записывает в Index значение SampleIndex
2652         Записывает в SmallestDistanceSq значение DistanceSq
2656     Записывает в ClosestSampleToGridPoint[GridIndex] значение Index
2660   Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
2662     Объявляет — FBlendSample& BlendSample = SampleData[SampleIndex];
2665     Объявляет — float SmallestDistanceSq = FLT_MAX;
2666     Объявляет — int32 Index = INDEX_NONE;
2667     Цикл — for (int32 GridIndex = 0; GridIndex < NumGridPoints; ++GridIndex)
2669       Объявляет — FVector Delta = GetGridPosition(GridIndex) - BlendSample.SampleValue;
2670       Обновляет Delta.X операцией *= с GridRatio
2671       Объявляет — const float DistanceSq = Delta.SizeSquared2D();
2672       Если (DistanceSq < SmallestDistanceSq)
2674         Записывает в Index значение GridIndex
2675         Записывает в SmallestDistanceSq значение DistanceSq
2680     Если (Index != INDEX_NONE && ClosestSampleToGridPoint[Index] == SampleIndex)
2682       Цикл — for (int32 AxisIndex = 0; AxisIndex != 2; ++AxisIndex)
2684         Записывает в BlendSample.SampleValue[AxisIndex] значение GetGridPosition(Index)[AxisIndex]
2689 Иначе
2689   Если (BlendParameters[0].bSnapToGrid || BlendParameters[1].bSnapToGrid)
2694     Объявляет — int32 AxisIndex = BlendParameters[0].bSnapToGrid ? 0 : 1;
2696     Объявляет — float GridMin = BlendParameters[AxisIndex].Min;
2697     Объявляет — float GridMax = BlendParameters[AxisIndex].Max;
2698     Объявляет — int32 GridNum = BlendParameters[AxisIndex].GridNum;
2699     Объявляет — float GridDelta = (GridMax - GridMin) / GridNum;
2701     Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
2703       Объявляет — FBlendSample& BlendSample = SampleData[SampleIndex];
2704       Объявляет — FVector NewSampleValue = BlendSample.SampleValue;
2705       Объявляет — float FGridPosition = (NewSampleValue[AxisIndex] - GridMin) / GridDelta;
2706       Объявляет — int32 IGridPosition = FMath::Clamp((int)(FGridPosition + 0.5f), 0, GridNum + 1);
2707       Записывает в NewSampleValue[AxisIndex] значение GridMin + IGridPosition * GridDelta
2709       Объявляет — bool bFoundOverlap = false;
2710       Цикл — for (int32 SampleIndex1 = 0; SampleIndex1 != SampleData.Num(); ++SampleIndex1)
2712         Если (IsSameSamplePoint(NewSampleValue, SampleData[SampleIndex1].SampleValue))
2714           Записывает в bFoundOverlap значение true
2715           Выходит из ближайшего цикла или switch — break;
2718       Если (!bFoundOverlap)
2720         Записывает в BlendSample.SampleValue значение NewSampleValue
```

<a id="sym-1315869"></a>

## UBlendSpace::ClearBlendSpaceData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2726 · function

```
void UBlendSpace::ClearBlendSpaceData()
```

Передаёт управление BlendSpaceData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2726–2729

```
2728 Вызывает BlendSpaceData.Empty()
```

<a id="sym-1315870"></a>

## UBlendSpace::SetBlendSpaceData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2731 · function

```
void UBlendSpace::SetBlendSpaceData(const TArray<FBlendSpaceTriangle> & Triangles)
```

AST · строки 2731–2735

```
2733 Вызывает ClearBlendSpaceData()
2734 Записывает в BlendSpaceData.Triangles значение Triangles
```

<a id="sym-1315871"></a>

## UBlendSpace::SetBlendSpaceData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2737 · function

```
void UBlendSpace::SetBlendSpaceData(const TArray<FBlendSpaceSegment> & Segments)
```

AST · строки 2737–2741

```
2739 Вызывает ClearBlendSpaceData()
2740 Записывает в BlendSpaceData.Segments значение Segments
```

<a id="sym-1315872"></a>

## UBlendSpace::ResampleData

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2743 · function

```
void UBlendSpace::ResampleData()
```

AST · строки 2743–2791

```
2745 Вызывает ClearBlendSpaceData()
2747 Вызывает ValidateSampleData()
2749 Объявляет — FBox AABB(ForceInit);
2750 Перебор — for (const FBlendSample& Sample : SampleData)
2753   Если (Sample.bIsValid)
2755     Обновляет AABB операцией += с Sample.SampleValue
2759 Вызывает DimensionIndices.Reset(3)
2760 Если (AABB.GetExtent().X > 0.0f)
2762   Вызывает DimensionIndices.Push(0)
2764 Если (AABB.GetExtent().Y > 0.0f)
2766   Вызывает DimensionIndices.Push(1)
2768 Если (AABB.GetExtent().Z > 0.0f)
2770   Вызывает DimensionIndices.Push(2)
2774 Если (DimensionIndices.Num() == 0)
2776   Вызывает DimensionIndices.Push(0)
2779 Если (DimensionIndices.Num() == 1)
2781   Вызывает ResampleData1D()
2783 Иначе
2783   Если (DimensionIndices.Num() == 2)
2785     Вызывает ResampleData2D()
2787   Иначе
2789     Вызывает UE_LOGF(LogAnimation, Warning, "Found %d dimensions from the samples", DimensionIndices.Num())
```

<a id="sym-1315873"></a>

## UBlendSpace::ResampleData1D

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2794 · function

```
void UBlendSpace::ResampleData1D()
```

AST · строки 2794–2832

```
2796 Вызывает check(DimensionIndices.Num() == 1)
2797 Объявляет — FLineElementGenerator LineElementGenerator;
2799 Объявляет — int32 Index0 = DimensionIndices[0];
2801 Объявляет — const FBlendParameter& BlendParameter = GetBlendParameter(Index0);
2802 Вызывает LineElementGenerator.Init(BlendParameter)
2804 Вызывает UE_LOGF(LogAnimation, Log, "Resampling data in 1D - %d samples", SampleData.Num())
2806 Если (SampleData.Num())
2808   Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
2810     Объявляет — const FBlendSample& Sample = SampleData[SampleIndex];
2812     Если (Sample.bIsValid)
2814       Вызывает LineElementGenerator.SamplePointList.Add(FLineVertex(Sample.SampleValue[Index0], SampleIndex))
2818   Вызывает LineElementGenerator.Process()
2820   Если (bInterpolateUsingGrid)
2822     Вызывает LineElementGenerator.CalculateEditorElements()
2823     Вызывает FillupGridElements(LineElementGenerator.EditorElements, DimensionIndices)
2824     Вызывает ClearBlendSpaceData()
2826   Иначе
2828     Вызывает SetBlendSpaceData(LineElementGenerator.CalculateSegments())
2829     Вызывает EmptyGridElements()
```

<a id="sym-1315874"></a>

## UBlendSpace::ResampleData2D

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2835 · function

```
void UBlendSpace::ResampleData2D()
```

AST · строки 2835–2900

```
2837 Вызывает check(DimensionIndices.Num() == 2)
2843 Объявляет — int32 Index0 = DimensionIndices[0];
2844 Объявляет — int32 Index1 = DimensionIndices[1];
2847 Объявляет — FDelaunayTriangleGenerator DelaunayTriangleGenerator;
2851 Объявляет — const FBlendParameter& BlendParamX = GetBlendParameter(Index0);
2852 Объявляет — const FBlendParameter& BlendParamY = GetBlendParameter(Index1);
2853 Объявляет — FBlendSpaceGrid BlendSpaceGrid;
2854 Вызывает BlendSpaceGrid.SetGridInfo(BlendParamX, BlendParamY)
2855 Вызывает DelaunayTriangleGenerator.SetGridBox(BlendParamX, BlendParamY)
2857 Вызывает EmptyGridElements()
2859 Вызывает UE_LOGF(LogAnimation, Log, "Resampling data in 2D - %d samples", GetNumberOfBlendSamples())
2860 Если (GetNumberOfBlendSamples())
2862   Объявляет — bool bAllSamplesValid = true;
2863   Цикл — for (int32 SampleIndex = 0; SampleIndex < GetNumberOfBlendSamples(); ++SampleIndex)
2865     Объявляет — const FBlendSample& Sample = GetBlendSample(SampleIndex);
2868     Если (Sample.bIsValid)
2870       Вызывает DelaunayTriangleGenerator.AddSamplePoint(FVector2D(Sample.SampleValue[Index0], Sample.SampleValue[Index1]), SampleIndex)
2875   Вызывает DelaunayTriangleGenerator.Triangulate(PreferredTriangulationDirection)
2877   Если (bInterpolateUsingGrid)
2880     Объявляет — const TArray<FVertex>& Points = DelaunayTriangleGenerator.GetSamplePointList();
2881     Объявляет — const TArray<FTriangle*>& Triangles = DelaunayTriangleGenerator.GetTriangleList();
2882     Вызывает BlendSpaceGrid.GenerateGridElements(Points, Triangles)
2885     Если (Triangles.Num() > 0)
2887       Объявляет — const TArray<FEditorElement>& GridElements = BlendSpaceGrid.GetElements();
2888       Вызывает FillupGridElements(GridElements, DimensionIndices)
2891     Вызывает ClearBlendSpaceData()
2893   Иначе
2895     Вызывает SetBlendSpaceData(DelaunayTriangleGenerator.CalculateTriangles())
2896     Вызывает EmptyGridElements()
```

<a id="sym-1315875"></a>

## FBlendSpaceData::GetSamples1D

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2904 · function

```
void FBlendSpaceData::GetSamples1D(TArray<FWeightedBlendSample> & OutWeightedSamples,const TArray<int32> & InDimensionIndices,const FVector & InNormalizedSamplePosition,int32 & InOutSegmentIndex) const
```

AST · строки 2904–2980

```
2910 Вызывает check(InDimensionIndices.Num() == 1)
2911 Вызывает OutWeightedSamples.Reset(2)
2913 Если (!Segments.Num())
2915   Завершает вызов без значения
2917 Иначе
2917   Если (Segments.Num() == 1 && Segments[0].SampleIndices[0] == Segments[0].SampleIndices[1])
2919     Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Segments[0].SampleIndices[0], 1.0f))
2920     Завершает вызов без значения
2923 Объявляет — int32 Index0 = InDimensionIndices[0];
2924 Объявляет — float P = InNormalizedSamplePosition[Index0];
2926 Ветка препроцессора — #ifdef DEBUG_LOG_BLENDSPACE_TRIANGULATION
2927   Объявляет — static int32 Count = 0;
2928   Вызывает UE_LOGF(LogAnimation, Warning, "%d Starting segment search with cached index %d", Count++, InOutSegmentIndex)
2931 Если (InOutSegmentIndex < 0 || InOutSegmentIndex >= Segments.Num())
2933   Записывает в InOutSegmentIndex значение Segments.Num() / 2
2936 Цикл — for (int32 Attempt = 0; Attempt != Segments.Num(); ++Attempt)
2938   Ветка препроцессора — #ifdef DEBUG_LOG_BLENDSPACE_TRIANGULATION
2939     Вызывает UE_LOGF(LogAnimation, Warning, "Segment index: %d", InOutSegmentIndex)
2941   Объявляет — const FBlendSpaceSegment& Segment = Segments[InOutSegmentIndex];
2942   Если (P < Segment.Vertices[0])
2945     Если (InOutSegmentIndex > 0)
2947       Операция — --InOutSegmentIndex
2949     Иначе
2951       Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Segment.SampleIndices[0], 1.0f))
2952       Завершает вызов без значения
2955   Иначе
2955     Если (P > Segment.Vertices[1])
2958       Если (InOutSegmentIndex < Segments.Num() - 1)
2960         Операция — ++InOutSegmentIndex
2962       Иначе
2964         Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Segment.SampleIndices[1], 1.0f))
2965         Завершает вызов без значения
2968     Иначе
2971       Объявляет — float P0 = Segment.Vertices[0];
2972       Объявляет — float P1 = Segment.Vertices[1];
2973       Объявляет — float Frac = FMath::Clamp((P - P0) / (P1 - P0), 0.0f, 1.0f);
2974       Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Segment.SampleIndices[0], 1.0f - Frac))
2975       Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Segment.SampleIndices[1], Frac))
2976       Завершает вызов без значения
2979 Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find BlendSpace segment")
```

<a id="sym-1315876"></a>

## FBlendSpaceData::GetSamples2D

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 2982 · function

```
void FBlendSpaceData::GetSamples2D(TArray<FWeightedBlendSample> & OutWeightedSamples,const TArray<int32> & InDimensionIndices,const FVector & InNormalizedSamplePosition,int32 & InOutTriangleIndex) const
```

AST · строки 2982–3160

```
2988 Если (Triangles.Num() == 0)
2990   Завершает вызов без значения
2993 Вызывает check(InDimensionIndices.Num() == 2)
2994 Вызывает OutWeightedSamples.Reset(3)
3000 Объявляет — int32 Index0 = InDimensionIndices[0];
3001 Объявляет — int32 Index1 = InDimensionIndices[1];
3002 Объявляет — FVector2D P(InNormalizedSamplePosition[Index0], InNormalizedSamplePosition[Index1]);
3005 Если (Triangles.Num() == 1)
3007   Объявляет — const FBlendSpaceTriangle& Triangle = Triangles[0];
3008   Если (Triangle.SampleIndices[0] == Triangle.SampleIndices[1])
3011     Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle.SampleIndices[0], 1.0f))
3012     Завершает вызов без значения
3014   Иначе
3014     Если (Triangle.SampleIndices[1] == Triangle.SampleIndices[2])
3017       Объявляет — FVector2D Delta = Triangle.Vertices[1] - Triangle.Vertices[0];
3018       Объявляет — float T = ((P - Triangle.Vertices[0]) | Delta) / Delta.SizeSquared();
3019       Если (T < 0)
3021         Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle.SampleIndices[0], 1.0f))
3023       Иначе
3023         Если (T > 1.0f)
3025           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle.SampleIndices[1], 1.0f))
3027         Иначе
3029           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle.SampleIndices[0], 1.0f - T))
3030           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle.SampleIndices[1], T))
3032       Завершает вызов без значения
3036 Ветка препроцессора — #ifdef DEBUG_LOG_BLENDSPACE_TRIANGULATION
3037   Объявляет — static int32 Count = 0;
3038   Вызывает UE_LOGF(LogAnimation, Warning, "%d Starting triangulation search with cached index %d", Count++, InOutTriangleIndex)
3044 Если (InOutTriangleIndex < 0 || InOutTriangleIndex >= Triangles.Num())
3046   Записывает в InOutTriangleIndex значение Triangles.Num() / 2
3050 Цикл — for (int32 Attempt = 0 ; Attempt != Triangles.Num() ; ++Attempt)
3052   Ветка препроцессора — #ifdef DEBUG_LOG_BLENDSPACE_TRIANGULATION
3053     Вызывает UE_LOGF(LogAnimation, Warning, "Triangle index: %d", InOutTriangleIndex)
3055   Объявляет — const FBlendSpaceTriangle* Triangle = &Triangles[InOutTriangleIndex];
3057   Объявляет — float LargestDistance = UE_KINDA_SMALL_NUMBER;
3058   Объявляет — int32 LargestEdgeIndex = INDEX_NONE;
3059   Цикл — for (int32 VertexIndex = 0; VertexIndex != FBlendSpaceTriangle::NUM_VERTICES; ++VertexIndex)
3061     Объявляет — FVector2D Corner = Triangle->Vertices[VertexIndex];
3062     Объявляет — FVector2D EdgeNormal = Triangle->EdgeInfo[VertexIndex].Normal;
3063     Объявляет — float Distance = (P - Corner) | EdgeNormal;
3064     Если (Distance > LargestDistance)
3066       Записывает в LargestDistance значение Distance
3067       Записывает в LargestEdgeIndex значение VertexIndex
3070   Если (LargestEdgeIndex < 0)
3073     Объявляет — FVector Weights = FMath::GetBaryCentric2D(P, Triangle->Vertices[0], Triangle->Vertices[1], Triangle->Vertices[2]);
3074     Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[0], Weights[0]))
3075     Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[1], Weights[1]))
3076     Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[2], Weights[2]))
3077     Завершает вызов без значения
3079   Если (Triangle->EdgeInfo[LargestEdgeIndex].NeighbourTriangleIndex < 0)
3086     Объявляет — int32 OrigDir = -1;
3087     Объявляет — int32 StartIndex = LargestEdgeIndex;
3088     Объявляет — int32 EndIndex = (StartIndex + 1) % FBlendSpaceTriangle::NUM_VERTICES;
3091     Объявляет — int PrevTriangleIndex = InOutTriangleIndex;
3092     Цикл — for (int32 PerimeterAttempt = 0; PerimeterAttempt != Triangles.Num(); ++PerimeterAttempt)
3094       Ветка препроцессора — #ifdef DEBUG_LOG_BLENDSPACE_TRIANGULATION
3095         Вызывает UE_LOGF(LogAnimation, Warning, "Perimeter Triangle index: %d", InOutTriangleIndex)
3097       Объявляет — const FBlendSpaceTriangleEdgeInfo& EdgeInfo = Triangle->EdgeInfo[StartIndex];
3098       Объявляет — FVector2D Start = Triangle->Vertices[StartIndex];
3099       Объявляет — FVector2D End = Triangle->Vertices[EndIndex];
3100       Объявляет — FVector2D StartToEnd = End - Start;
3101       Объявляет — FVector2D StartToPoint = P - Start;
3103       Объявляет — float T = (StartToEnd | StartToPoint) / (StartToEnd | StartToEnd);
3106       Если (T >= 0.0f && T <= 1.0f)
3108         Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[StartIndex], 1.0f - T))
3109         Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[EndIndex], T))
3110         Завершает вызов без значения
3114       Если (OrigDir == -1)
3116         Записывает в OrigDir значение T > 1.0f ? 1 : 0
3118       Объявляет — int32 Dir = T > 1.0f ? 1 : 0;
3119       Если (OrigDir != Dir)
3121         Если (Dir == 0)
3122           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[StartIndex], 1.0f - T))
3123         Иначе
3124           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[EndIndex], T))
3129         Записывает в InOutTriangleIndex значение PrevTriangleIndex
3130         Завершает вызов без значения
3134       Записывает в PrevTriangleIndex значение InOutTriangleIndex
3135       Записывает в InOutTriangleIndex значение EdgeInfo.AdjacentPerimeterTriangleIndices[Dir]
3136       Если (InOutTriangleIndex < 0)
3140         Если (Dir == 0)
3141           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[StartIndex], 1.0f - T))
3142         Иначе
3143           Вызывает OutWeightedSamples.Push(FWeightedBlendSample(Triangle->SampleIndices[EndIndex], T))
3144         Записывает в InOutTriangleIndex значение PrevTriangleIndex
3145         Завершает вызов без значения
3147       Записывает в Triangle значение &Triangles[InOutTriangleIndex]
3148       Записывает в StartIndex значение EdgeInfo.AdjacentPerimeterVertexIndices[Dir]
3149       Записывает в EndIndex значение (StartIndex + 1) % FBlendSpaceTriangle::NUM_VERTICES
3152   Иначе
3155     Объявляет — const FBlendSpaceTriangleEdgeInfo& EdgeInfo = Triangle->EdgeInfo[LargestEdgeIndex];
3156     Записывает в InOutTriangleIndex значение EdgeInfo.NeighbourTriangleIndex
3159 Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find BlendSpace triangle")
```

<a id="sym-1315877"></a>

## FBlendSample::GetSamplePlayLength

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 3162 · function

```
float FBlendSample::GetSamplePlayLength() const
```

AST · строки 3162–3175

```
3164 Если (Animation)
3166   Если (bUseSingleFrameForBlending)
3168     Возвращает Animation->GetSamplingFrameRate().AsInterval()
3171   Возвращает Animation->GetPlayLength()
3174 Возвращает 0.f
```

<a id="sym-1315878"></a>

## FBlendSpaceData::GetSamples

Source/Runtime/Engine/Private/Animation/BlendSpace.cpp, строка 3177 · function

```
void FBlendSpaceData::GetSamples(TArray<FWeightedBlendSample> & OutWeightedSamples,const TArray<int32> & InDimensionIndices,const FVector & InNormalizedSamplePosition,int32 & InOutTriangulationIndex) const
```

AST · строки 3177–3194

```
3183 Выбор ветви — switch (InDimensionIndices.Num())
3185   Ветка 1
3186     Возвращает GetSamples1D(OutWeightedSamples, InDimensionIndices, InNormalizedSamplePosition, InOutTriangulationIndex)
3187   Ветка 2
3188     Возвращает GetSamples2D(OutWeightedSamples, InDimensionIndices, InNormalizedSamplePosition, InOutTriangulationIndex)
3189   Ветка default
3190     Вызывает UE_LOGF(LogAnimation, Warning, "Unhandled number of dimensions in BlendSpace: %d", InDimensionIndices.Num())
3191     Вызывает OutWeightedSamples.Reset()
3192     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1315879"></a>

## UBlendSpace1D::UBlendSpace1D

Source/Runtime/Engine/Private/Animation/BlendSpace1D.cpp, строка 11 · function

```
UBlendSpace1D::UBlendSpace1D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в DimensionIndices значение { 0 }
```

<a id="sym-1315880"></a>

## UBlendSpace1D::GetAxisToScale

Source/Runtime/Engine/Private/Animation/BlendSpace1D.cpp, строка 17 · function

```
EBlendSpaceAxis UBlendSpace1D::GetAxisToScale() const
```

Выбирает возвращаемое выражение по условию bScaleAnimation. При истинном условии вычисляется BSA_X, при ложном — BSA_None.

AST · строки 17–20

```
19 Возвращает bScaleAnimation ? BSA_X : BSA_None
```

<a id="sym-1315881"></a>

## UBlendSpace1D::SnapSamplesToClosestGridPoint

Source/Runtime/Engine/Private/Animation/BlendSpace1D.cpp, строка 24 · function

```
void UBlendSpace1D::SnapSamplesToClosestGridPoint()
```

AST · строки 24–84

```
26 Если (!BlendParameters[0].bSnapToGrid)
27   Завершает вызов без значения
29 Объявляет — TArray<int32> ClosestSampleToGridPoint;
31 Объявляет — const float GridMin = BlendParameters[0].Min;
32 Объявляет — const float GridMax = BlendParameters[0].Max;
33 Объявляет — const float GridRange = GridMax - GridMin;
34 Объявляет — const int32 NumGridPoints = BlendParameters[0].GridNum + 1;
35 Объявляет — const float GridStep = GridRange / BlendParameters[0].GridNum;
37 Вызывает ClosestSampleToGridPoint.Init(INDEX_NONE, NumGridPoints)
40 Цикл — for (int32 PointIndex = 0; PointIndex < NumGridPoints; ++PointIndex)
42   Объявляет — const float GridPoint = GetGridPosition(PointIndex)[0];
43   Объявляет — float SmallestDistance = FLT_MAX;
44   Объявляет — int32 Index = INDEX_NONE;
46   Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
48     Объявляет — FBlendSample& BlendSample = SampleData[SampleIndex];
49     Объявляет — const float Distance = FMath::Abs(GridPoint - BlendSample.SampleValue[0]);
50     Если (Distance < SmallestDistance)
52       Записывает в Index значение SampleIndex
53       Записывает в SmallestDistance значение Distance
57   Записывает в ClosestSampleToGridPoint[PointIndex] значение Index
61 Цикл — for (int32 SampleIndex = 0; SampleIndex < SampleData.Num(); ++SampleIndex)
63   Объявляет — FBlendSample& BlendSample = SampleData[SampleIndex];
66   Объявляет — float SmallestDistance = FLT_MAX;
67   Объявляет — int32 Index = INDEX_NONE;
68   Цикл — for (int32 PointIndex = 0; PointIndex < NumGridPoints; ++PointIndex)
70     Объявляет — const float Distance = FMath::Abs(GetGridPosition(PointIndex)[0] - BlendSample.SampleValue[0]);
71     Если (Distance < SmallestDistance)
73       Записывает в Index значение PointIndex
74       Записывает в SmallestDistance значение Distance
79   Если (Index != INDEX_NONE && ClosestSampleToGridPoint[Index] == SampleIndex)
81     Записывает в BlendSample.SampleValue[0] значение GetGridPosition(Index)[0]
```

<a id="sym-1315882"></a>

## FLineElement::PopulateElement

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.cpp, строка 8 · function

```
bool FLineElement::PopulateElement(const float ElementPosition,FEditorElement & InOutElement) const
```

AST · строки 8–45

```
11 Если (ElementPosition < Start.Position)
14   Если (!bIsFirst)
16     Возвращает false
19   Записывает в InOutElement.Indices[0] значение Start.Index
20   Записывает в InOutElement.Weights[0] значение 1.0f
21   Возвращает true
24 Иначе
24   Если (ElementPosition > End.Position)
27     Если (!bIsLast)
29       Возвращает false
31     Записывает в InOutElement.Indices[0] значение End.Index
32     Записывает в InOutElement.Weights[0] значение 1.0f
33     Возвращает true
35   Иначе
38     Записывает в InOutElement.Indices[0] значение End.Index
39     Записывает в InOutElement.Weights[0] значение (ElementPosition - Start.Position) / Range
41     Записывает в InOutElement.Indices[1] значение Start.Index
42     Записывает в InOutElement.Weights[1] значение (1.0f - InOutElement.Weights[0])
43     Возвращает true
```

<a id="sym-1315883"></a>

## FLineElementGenerator::Init

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.cpp, строка 47 · function

```
void FLineElementGenerator::Init(const FBlendParameter & BlendParameter)
```

AST · строки 47–54

```
49 Вызывает SamplePointList.Reset()
50 Записывает в MinGridValue значение BlendParameter.Min
51 Записывает в MaxGridValue значение BlendParameter.Max
52 Записывает в NumGridPoints значение BlendParameter.GridNum + 1
53 Записывает в NumGridDivisions значение BlendParameter.GridNum
```

<a id="sym-1315884"></a>

## FLineElementGenerator::Process

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.cpp, строка 56 · function

```
void FLineElementGenerator::Process()
```

AST · строки 56–63

```
58 Если (SamplePointList.Num() > 1)
61   Вызывает SamplePointList.Sort([](const FLineVertex& A, const FLineVertex& B) { return A.Position < B.Position; })
```

<a id="sym-1315885"></a>

## FLineElementGenerator::Process::__anon9adf2a200102

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.cpp, строка 61 · function

```
FLineElementGenerator::Process::__anon9adf2a200102(const FLineVertex& A, const FLineVertex& B)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает A.Position < B.Position
```

<a id="sym-1315886"></a>

## FLineElementGenerator::CalculateSegments

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.cpp, строка 65 · function

```
TArray<FBlendSpaceSegment> FLineElementGenerator::CalculateSegments() const
```

AST · строки 65–98

```
67 Объявляет — TArray<FBlendSpaceSegment> Segments;
68 Вызывает Segments.Reserve(SamplePointList.Num() > 1 ? SamplePointList.Num() - 1 : 0)
71 Если (SamplePointList.Num() == 0)
73   Возвращает Segments
75 Иначе
75   Если (SamplePointList.Num() == 1)
77     Объявляет — FBlendSpaceSegment NewSegment;
78     Записывает в NewSegment.Vertices[0] значение 0.0f
79     Записывает в NewSegment.Vertices[1] значение 1.0f
80     Записывает в NewSegment.SampleIndices[0] значение NewSegment.SampleIndices[1] = SamplePointList[0].Index
81     Вызывает Segments.Add(NewSegment)
83   Иначе
86     Цикл — for (int32 PointIndex = 0; PointIndex < SamplePointList.Num() - 1; ++PointIndex)
88       Объявляет — const int32 EndPointIndex = PointIndex + 1;
89       Объявляет — FBlendSpaceSegment NewSegment;
90       Записывает в NewSegment.Vertices[0] значение (SamplePointList[PointIndex].Position - MinGridValue) / (MaxGridValue - MinGridValue)
91       Записывает в NewSegment.Vertices[1] значение (SamplePointList[EndPointIndex].Position - MinGridValue) / (MaxGridValue - MinGridValue)
92       Записывает в NewSegment.SampleIndices[0] значение SamplePointList[PointIndex].Index
93       Записывает в NewSegment.SampleIndices[1] значение SamplePointList[EndPointIndex].Index
94       Вызывает Segments.Add(NewSegment)
97 Возвращает Segments
```

<a id="sym-1315887"></a>

## FLineElementGenerator::CalculateEditorElements

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.cpp, строка 101 · function

```
void FLineElementGenerator::CalculateEditorElements()
```

AST · строки 101–160

```
104 Вызывает LineElements.Empty(SamplePointList.Num() > 1 ? SamplePointList.Num() - 1 : 0)
107 Если (SamplePointList.Num() > 1)
110   Цикл — for (int32 PointIndex = 0; PointIndex < SamplePointList.Num() - 1; ++PointIndex)
112     Объявляет — const int32 EndPointIndex = PointIndex + 1;
113     Вызывает LineElements.Add(FLineElement(SamplePointList[PointIndex], SamplePointList[EndPointIndex]))
117   Записывает в LineElements[0].bIsFirst значение true
118   Записывает в LineElements.Last().bIsLast значение true
122 Объявляет — const float GridRange = MaxGridValue - MinGridValue;
123 Объявляет — const float GridStep = GridRange / NumGridDivisions;
126 Вызывает EditorElements.Empty(NumGridPoints)
127 Вызывает EditorElements.AddDefaulted(NumGridPoints)
129 Если (LineElements.Num() == 0)
132   Перебор — for (FEditorElement& Element : EditorElements)
134     Записывает в Element.Indices[0] значение 0
135     Записывает в Element.Weights[0] значение 1.0f
138 Иначе
140   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumGridPoints; ++ElementIndex)
142     Объявляет — FEditorElement& Element = EditorElements[ElementIndex];
143     Объявляет — const float ElementGridPosition = (GridStep * ElementIndex) + MinGridValue;
146     Объявляет — bool bPopulatedElement = false;
147     Перебор — for (const FLineElement& LineElement : LineElements)
149       Обновляет bPopulatedElement операцией |= с LineElement.PopulateElement(ElementGridPosition, Element)
150       Если (bPopulatedElement)
152         Выходит из ближайшего цикла или switch — break;
157     Вызывает check(bPopulatedElement)
```

<a id="sym-1315888"></a>

## FLineVertex::FLineVertex

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 11 · function

```
FLineVertex::FLineVertex(const float InPosition,const int32 InIndex)
```

AST · строки 11–11

```
11 Инициализирует — : Position(InPosition), Index(InIndex)
11 Пустое тело функции.
```

<a id="sym-1315889"></a>

## FLineElement::FLineElement

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 17 · function

```
FLineElement::FLineElement(const FLineVertex & InStart,const FLineVertex & InEnd)
```

AST · строки 17–20

```
17 Инициализирует — : Start(InStart), End(InEnd), bIsFirst(false), bIsLast(false)
19 Записывает в Range значение End.Position - Start.Position
```

<a id="sym-1315890"></a>

## FLineElement::PopulateElement

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 22 · prototype

```
bool FLineElement::PopulateElement(const float ElementPosition,struct FEditorElement & InOutElement) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315882)

<a id="sym-1315891"></a>

## FLineElement::IsBlendInputOnLine

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 23 · function

```
bool FLineElement::IsBlendInputOnLine(const FVector & BlendInput) const
```

AST · строки 23–26

```
25 Возвращает (BlendInput.X >= Start.Position) && (BlendInput.X <= End.Position)
```

<a id="sym-1315892"></a>

## FLineElementGenerator::Init

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 40 · prototype

```
void FLineElementGenerator::Init(const struct FBlendParameter & BlendParameter)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315883)

<a id="sym-1315893"></a>

## FLineElementGenerator::Process

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 42 · prototype

```
void FLineElementGenerator::Process()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315884)

<a id="sym-1315894"></a>

## FLineElementGenerator::CalculateEditorElements

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 45 · prototype

```
void FLineElementGenerator::CalculateEditorElements()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315887)

Комментарий исходника

```
Populates EditorElements based on the Sample points previously supplied to AddSamplePoint
```

<a id="sym-1315895"></a>

## FLineElementGenerator::CalculateSegments

Source/Runtime/Engine/Private/Animation/BlendSpace1DHelpers.h, строка 50 · prototype

```
TArray<struct FBlendSpaceSegment> FLineElementGenerator::CalculateSegments() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315886)

Комментарий исходника

```
Converts from our internal representation to the runtime segments
```

<a id="sym-1315896"></a>

## FIndexAndDistance::FIndexAndDistance

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 14 · function

```
FIndexAndDistance::FIndexAndDistance(int32 InIndex,double InDistance)
```

AST · строки 14–15

```
15 Инициализирует — : Index(InIndex), Distance(InDistance)
15 Пустое тело функции.
```

<a id="sym-1315897"></a>

## FDelaunayTriangleGenerator::SetGridBox

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 18 · function

```
void FDelaunayTriangleGenerator::SetGridBox(const FBlendParameter & BlendParamX,const FBlendParameter & BlendParamY)
```

AST · строки 18–29

```
20 Объявляет — FVector2D Min(BlendParamX.Min, BlendParamY.Min);
21 Объявляет — FVector2D Max(BlendParamX.Max, BlendParamY.Max);
22 Объявляет — FVector2D Mid = (Min + Max) * 0.5f;
23 Объявляет — FVector2D Range = Max - Min;
24 Записывает в Range.X значение FMath::Max(Range.X, UE_DELTA)
25 Записывает в Range.Y значение FMath::Max(Range.Y, UE_DELTA)
27 Записывает в GridMin значение Mid - Range * 0.5f
28 Записывает в RecipGridSize значение FVector2D(1.0, 1.0) / Range
```

<a id="sym-1315898"></a>

## FDelaunayTriangleGenerator::EmptyTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 31 · function

```
void FDelaunayTriangleGenerator::EmptyTriangles()
```

AST · строки 31–39

```
33 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleList.Num(); ++TriangleIndex)
35   Операция — delete TriangleList[TriangleIndex]
38 Вызывает TriangleList.Empty()
```

<a id="sym-1315899"></a>

## FDelaunayTriangleGenerator::EmptySamplePoints

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 40 · function

```
void FDelaunayTriangleGenerator::EmptySamplePoints()
```

Передаёт управление SamplePointList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SamplePointList.Empty()
```

<a id="sym-1315900"></a>

## FDelaunayTriangleGenerator::Reset

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 45 · function

```
void FDelaunayTriangleGenerator::Reset()
```

AST · строки 45–49

```
47 Вызывает EmptyTriangles()
48 Вызывает EmptySamplePoints()
```

<a id="sym-1315901"></a>

## FDelaunayTriangleGenerator::AddSamplePoint

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 51 · function

```
void FDelaunayTriangleGenerator::AddSamplePoint(const FVector2D & NewPoint,const int32 SampleIndex)
```

AST · строки 51–55

```
53 Вызывает checkf(!SamplePointList.Contains(NewPoint), TEXT("Found duplicate points in blendspace"))
54 Вызывает SamplePointList.Add(FVertex(NewPoint, SampleIndex))
```

<a id="sym-1315902"></a>

## FDelaunayTriangleGenerator::Triangulate

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 57 · function

```
void FDelaunayTriangleGenerator::Triangulate(EPreferredTriangulationDirection PreferredTriangulationDirection)
```

AST · строки 57–106

```
59 Если (SamplePointList.Num() == 0)
61   Завершает вызов без значения
63 Иначе
63   Если (SamplePointList.Num() == 1)
66     Объявляет — FTriangle Triangle(&SamplePointList[0]);
67     Вызывает AddTriangle(Triangle)
69   Иначе
69     Если (SamplePointList.Num() == 2)
72       Объявляет — FTriangle Triangle(&SamplePointList[0], &SamplePointList[1]);
73       Вызывает AddTriangle(Triangle)
75     Иначе
77       Вызывает SortSamples()
80       Цикл — for (int32 I = 2; I<SamplePointList.Num(); ++I)
82         Вызывает GenerateTriangles(SamplePointList, I + 1)
86       Если (TriangleList.Num() == 0)
88         Если (AllCoincident(SamplePointList))
91           Объявляет — FTriangle Triangle(&SamplePointList[0]);
92           Вызывает AddTriangle(Triangle)
94         Иначе
97           Цикл — for (int32 PointIndex = 0; PointIndex < SamplePointList.Num() - 1; ++PointIndex)
99             Объявляет — FTriangle Triangle(&SamplePointList[PointIndex], &SamplePointList[PointIndex + 1]);
100             Вызывает AddTriangle(Triangle)
105 Вызывает AdjustEdgeDirections(PreferredTriangulationDirection)
```

<a id="sym-1315903"></a>

## GetCandidateEdgeIndex

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 108 · function

```
int32 GetCandidateEdgeIndex(const FTriangle * Triangle)
```

AST · строки 108–139

```
110 Объявляет — bool bFoundVert = false;
111 Объявляет — bool bFoundHor = false;
112 Объявляет — bool bFoundSlope = false;
113 Объявляет — int32 SlopeIndex = 0;
114 Цикл — for (int32 VertexIndex = 0; VertexIndex != 3; ++VertexIndex)
116   Объявляет — int32 VertexIndexNext = (VertexIndex + 1) % 3;
117   Если (Triangle->Vertices[VertexIndex]->Position.X == Triangle->Vertices[VertexIndexNext]->Position.X)
119     Записывает в bFoundVert значение true
121   Иначе
121     Если (Triangle->Vertices[VertexIndex]->Position.Y == Triangle->Vertices[VertexIndexNext]->Position.Y)
123       Записывает в bFoundHor значение true
125     Иначе
127       Записывает в bFoundSlope значение true
128       Записывает в SlopeIndex значение VertexIndex
131 Если (bFoundVert && bFoundHor && bFoundSlope)
133   Возвращает SlopeIndex
135 Иначе
137   Возвращает -1
```

<a id="sym-1315904"></a>

## FDelaunayTriangleGenerator::AdjustEdgeDirections

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 141 · function

```
void FDelaunayTriangleGenerator::AdjustEdgeDirections(EPreferredTriangulationDirection PreferredTriangulationDirection)
```

AST · строки 141–197

```
143 Если (PreferredTriangulationDirection == EPreferredTriangulationDirection::None)
145   Завершает вызов без значения
148 Цикл — for (int32 TriangleIndex0 = 0; TriangleIndex0 != TriangleList.Num(); ++TriangleIndex0)
150   Объявляет — FTriangle* Triangle0 = TriangleList[TriangleIndex0];
153   Объявляет — int32 EdgeIndex0 = GetCandidateEdgeIndex(Triangle0);
154   Если (EdgeIndex0 >= 0)
156     Объявляет — int32 EdgeIndexNext0 = (EdgeIndex0 + 1) % 3;
158     Объявляет — FVector2D EdgeDir = Triangle0->Vertices[EdgeIndexNext0]->Position - Triangle0->Vertices[EdgeIndex0]->Position;
159     Объявляет — FVector2D EdgePos = (Triangle0->Vertices[EdgeIndexNext0]->Position + Triangle0->Vertices[EdgeIndex0]->Position) * 0.5f;
162     Объявляет — bool bUpSlope = EdgeDir.X * EdgeDir.Y > 0.0f;
164     Объявляет — bool bDesiredUpSlope = PreferredTriangulationDirection == EPreferredTriangulationDirection::Tangential ? EdgePos.X * EdgePos.Y < 0.0f : EdgePos.X * EdgePos.Y >= 0.0f;
166     Если (bUpSlope == bDesiredUpSlope)
168       Переходит к следующей итерации — continue;
172     Объявляет — int32 SampleIndexStart = Triangle0->Vertices[EdgeIndex0]->SampleIndex;
173     Объявляет — int32 SampleIndexEnd = Triangle0->Vertices[(EdgeIndex0 + 1) % 3]->SampleIndex;
174     Объявляет — int32 EdgeIndex1;
175     Объявляет — int32 TriangleIndex1 = FindTriangleIndexWithEdge(SampleIndexEnd, SampleIndexStart, &EdgeIndex1);
176     Если (TriangleIndex1 < 0)
178       Переходит к следующей итерации — continue;
180     Вызывает check(EdgeIndex1 >= 0)
181     Объявляет — FTriangle* Triangle1 = TriangleList[TriangleIndex1];
182     Если (GetCandidateEdgeIndex(Triangle1) == EdgeIndex1)
186       Объявляет — int32 EdgeIndexPrev1 = (EdgeIndex1 + 2) % 3;
187       Объявляет — int32 EdgeIndexNext1 = (EdgeIndex1 + 1) % 3;
188       Объявляет — int32 EdgeIndexPrev0 = (EdgeIndex0 + 2) % 3;
190       Записывает в Triangle0->Vertices[EdgeIndexNext0] значение Triangle1->Vertices[EdgeIndexPrev1]
191       Записывает в Triangle1->Vertices[EdgeIndexNext1] значение Triangle0->Vertices[EdgeIndexPrev0]
192       Вызывает Triangle0->UpdateCenter()
193       Вызывает Triangle1->UpdateCenter()
```

<a id="sym-1315905"></a>

## FDelaunayTriangleGenerator::SortSamples

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 199 · function

```
void FDelaunayTriangleGenerator::SortSamples()
```

AST с фрагментами · строки 199–217

```
203 Операция — struct FComparePoints { FORCEINLINE bool operator()( const FVertex& A, const FVertex& B ) const { // the sorting happens from -> +X, -> +Y, -> for now ignore Z ->+Z if( A.Position.Y == B.Position.Y ) // same, then compare Y { return A.Position.X < B.Position.X; } return A.Position.Y < B.Position.Y; } }
216 Вызывает SamplePointList.Sort( FComparePoints() )
```

<a id="sym-1315906"></a>

## FDelaunayTriangleGenerator::SortSamples::FComparePoints::operator ()

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 205 · function

```
bool FDelaunayTriangleGenerator::SortSamples::FComparePoints::operator ()(const FVertex & A,const FVertex & B) const
```

AST · строки 205–213

```
208 Если ( A.Position.Y == B.Position.Y )
210   Возвращает A.Position.X < B.Position.X
212 Возвращает A.Position.Y < B.Position.Y
```

<a id="sym-1315907"></a>

## FDelaunayTriangleGenerator::GetCircumcircleState

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 224 · function

```
FDelaunayTriangleGenerator::ECircumCircleState FDelaunayTriangleGenerator::GetCircumcircleState(const FTriangle * T,const FVertex & TestPoint)
```

AST · строки 224–274

```
226 Объявляет — const int32 NumPointsPerTriangle = 3;
229 Объявляет — FVector2D NormalizedPositions[NumPointsPerTriangle];
232 Записывает в NormalizedPositions[0] значение (T->Vertices[0]->Position - GridMin) * RecipGridSize
233 Записывает в NormalizedPositions[1] значение (T->Vertices[1]->Position - GridMin) * RecipGridSize
234 Записывает в NormalizedPositions[2] значение (T->Vertices[2]->Position - GridMin) * RecipGridSize
236 Объявляет — const FVector2D NormalizedTestPoint = ( TestPoint.Position - GridMin ) * RecipGridSize;
240 Объявляет — const double M00 = NormalizedPositions[0].X - NormalizedTestPoint.X;
241 Объявляет — const double M01 = NormalizedPositions[0].Y - NormalizedTestPoint.Y;
242 Объявляет — const double M02 = NormalizedPositions[0].X * NormalizedPositions[0].X - NormalizedTestPoint.X * NormalizedTestPoint.X + NormalizedPositions[0].Y*NormalizedPositions[0].Y - NormalizedTestPoint.Y * NormalizedTestPoint.Y;
245 Объявляет — const double M10 = NormalizedPositions[1].X - NormalizedTestPoint.X;
246 Объявляет — const double M11 = NormalizedPositions[1].Y - NormalizedTestPoint.Y;
247 Объявляет — const double M12 = NormalizedPositions[1].X * NormalizedPositions[1].X - NormalizedTestPoint.X * NormalizedTestPoint.X + NormalizedPositions[1].Y * NormalizedPositions[1].Y - NormalizedTestPoint.Y * NormalizedTestPoint.Y;
250 Объявляет — const double M20 = NormalizedPositions[2].X - NormalizedTestPoint.X;
251 Объявляет — const double M21 = NormalizedPositions[2].Y - NormalizedTestPoint.Y;
252 Объявляет — const double M22 = NormalizedPositions[2].X * NormalizedPositions[2].X - NormalizedTestPoint.X * NormalizedTestPoint.X + NormalizedPositions[2].Y * NormalizedPositions[2].Y - NormalizedTestPoint.Y * NormalizedTestPoint.Y;
255 Объявляет — const double Det = M00*M11*M22+M01*M12*M20+M02*M10*M21 - (M02*M11*M20+M01*M10*M22+M00*M12*M21);
258 Если (Det < 0.0)
260   Возвращает ECCS_Outside
262 Иначе
265   Если (FMath::IsNearlyZero(Det, UE_DOUBLE_SMALL_NUMBER))
267     Возвращает ECCS_On
269   Иначе
271     Возвращает ECCS_Inside
```

<a id="sym-1315908"></a>

## FDelaunayTriangleGenerator::FindTriangleIndexWithEdge

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 276 · function

```
int32 FDelaunayTriangleGenerator::FindTriangleIndexWithEdge(int32 SampleIndex0,int32 SampleIndex1,int32 * VertexIndex) const
```

AST · строки 276–309

```
278 Цикл — for (int32 TriangleIndex = 0; TriangleIndex != TriangleList.Num(); ++TriangleIndex)
280   Объявляет — const FTriangle* Triangle = TriangleList[TriangleIndex];
281   Если (Triangle->Vertices[0]->SampleIndex == SampleIndex0 && Triangle->Vertices[1]->SampleIndex == SampleIndex1)
283     Если (VertexIndex)
285       Записывает в *VertexIndex значение 0
287     Возвращает TriangleIndex
289   Если (Triangle->Vertices[1]->SampleIndex == SampleIndex0 && Triangle->Vertices[2]->SampleIndex == SampleIndex1)
291     Если (VertexIndex)
293       Записывает в *VertexIndex значение 1
295     Возвращает TriangleIndex
297   Если (Triangle->Vertices[2]->SampleIndex == SampleIndex0 && Triangle->Vertices[0]->SampleIndex == SampleIndex1)
299     Если (VertexIndex)
301       Записывает в *VertexIndex значение 2
303     Возвращает TriangleIndex
308 Возвращает INDEX_NONE
```

<a id="sym-1315909"></a>

## FDelaunayTriangleGenerator::CalculateTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 311 · function

```
TArray<struct FBlendSpaceTriangle> FDelaunayTriangleGenerator::CalculateTriangles() const
```

AST · строки 311–400

```
313 Объявляет — TArray<struct FBlendSpaceTriangle> Triangles;
314 Вызывает Triangles.Reserve(TriangleList.Num())
315 Цикл — for (int32 TriangleIndex = 0; TriangleIndex != TriangleList.Num(); ++TriangleIndex)
317   Объявляет — const FTriangle* Triangle = TriangleList[TriangleIndex];
319   Объявляет — FBlendSpaceTriangle NewTriangle;
321   Объявляет — FVector2D Vertices[3];
322   Записывает в Vertices[0] значение (Triangle->Vertices[0]->Position - GridMin) * RecipGridSize
323   Записывает в Vertices[1] значение (Triangle->Vertices[1]->Position - GridMin) * RecipGridSize
324   Записывает в Vertices[2] значение (Triangle->Vertices[2]->Position - GridMin) * RecipGridSize
326   Записывает в NewTriangle.Vertices[0] значение Vertices[0]
327   Записывает в NewTriangle.Vertices[1] значение Vertices[1]
328   Записывает в NewTriangle.Vertices[2] значение Vertices[2]
329   Записывает в NewTriangle.SampleIndices[0] значение Triangle->Vertices[0]->SampleIndex
330   Записывает в NewTriangle.SampleIndices[1] значение Triangle->Vertices[1]->SampleIndex
331   Записывает в NewTriangle.SampleIndices[2] значение Triangle->Vertices[2]->SampleIndex
333   Цикл — for (int32 Index = 0; Index != FBlendSpaceTriangle::NUM_VERTICES; ++Index)
335     Объявляет — FBlendSpaceTriangleEdgeInfo& EdgeInfo = NewTriangle.EdgeInfo[Index];
336     Объявляет — int32 IndexNext = (Index + 1) % FBlendSpaceTriangle::NUM_VERTICES;
338     Записывает в EdgeInfo.NeighbourTriangleIndex значение FindTriangleIndexWithEdge( Triangle->Vertices[IndexNext]->SampleIndex, Triangle->Vertices[Index]->SampleIndex)
340     Объявляет — FVector2D EdgeDir = Vertices[IndexNext] - Vertices[Index];
344     Записывает в EdgeInfo.Normal значение FVector2D(EdgeDir.Y, -EdgeDir.X).GetSafeNormal()
347     Записывает в EdgeInfo.AdjacentPerimeterTriangleIndices[0] значение INDEX_NONE
348     Записывает в EdgeInfo.AdjacentPerimeterTriangleIndices[1] значение INDEX_NONE
349     Записывает в EdgeInfo.AdjacentPerimeterVertexIndices[0] значение INDEX_NONE
350     Записывает в EdgeInfo.AdjacentPerimeterVertexIndices[1] значение INDEX_NONE
352   Вызывает Triangles.Add(NewTriangle)
355 Цикл — for (int32 TriangleIndex = 0; TriangleIndex != Triangles.Num(); ++TriangleIndex)
357   Объявляет — FBlendSpaceTriangle& Triangle = Triangles[TriangleIndex];
358   Цикл — for (int32 Index = 0; Index != FBlendSpaceTriangle::NUM_VERTICES; ++Index)
360     Объявляет — FBlendSpaceTriangleEdgeInfo& EdgeInfo = Triangle.EdgeInfo[Index];
361     Если (EdgeInfo.NeighbourTriangleIndex == INDEX_NONE)
363       Объявляет — int32 IndexNext = (Index + 1) % FBlendSpaceTriangle::NUM_VERTICES;
365       Объявляет — int32 SampleIndex = Triangle.SampleIndices[Index];
366       Объявляет — int32 SampleIndexNext = Triangle.SampleIndices[IndexNext];
370       Цикл — for (int32 OtherTriangleIndex = 0; OtherTriangleIndex != Triangles.Num(); ++OtherTriangleIndex)
372         Если (OtherTriangleIndex == TriangleIndex)
373           Переходит к следующей итерации — continue;
375         Объявляет — const FBlendSpaceTriangle& OtherTriangle = Triangles[OtherTriangleIndex];
377         Цикл — for (int32 VertexIndex = 0; VertexIndex != FBlendSpaceTriangle::NUM_VERTICES; ++VertexIndex)
379           Объявляет — int32 VertexIndexPrev = (VertexIndex + FBlendSpaceTriangle::NUM_VERTICES - 1) % FBlendSpaceTriangle::NUM_VERTICES;
380           Если (OtherTriangle.SampleIndices[VertexIndex] == SampleIndex && OtherTriangle.EdgeInfo[VertexIndexPrev].NeighbourTriangleIndex == INDEX_NONE)
384             Записывает в EdgeInfo.AdjacentPerimeterTriangleIndices[0] значение OtherTriangleIndex
385             Записывает в EdgeInfo.AdjacentPerimeterVertexIndices[0] значение VertexIndexPrev
387           Если (OtherTriangle.SampleIndices[VertexIndex] == SampleIndexNext && OtherTriangle.EdgeInfo[VertexIndex].NeighbourTriangleIndex == INDEX_NONE)
391             Записывает в EdgeInfo.AdjacentPerimeterTriangleIndices[1] значение OtherTriangleIndex
392             Записывает в EdgeInfo.AdjacentPerimeterVertexIndices[1] значение VertexIndex
399 Возвращает Triangles
```

<a id="sym-1315910"></a>

## FDelaunayTriangleGenerator::IsCollinear

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 402 · function

```
bool FDelaunayTriangleGenerator::IsCollinear(const FVertex * A,const FVertex * B,const FVertex * C)
```

AST · строки 402–408

```
404 Объявляет — const FVector2D Diff1 = B->Position - A->Position;
405 Объявляет — const FVector2D Diff2 = C->Position - A->Position;
406 Объявляет — double Cross = Diff1 ^ Diff2;
407 Возвращает (Cross == 0.f)
```

<a id="sym-1315911"></a>

## FDelaunayTriangleGenerator::AllCoincident

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 410 · function

```
bool FDelaunayTriangleGenerator::AllCoincident(const TArray<FVertex> & InPoints)
```

AST · строки 410–428

```
412 Если (InPoints.Num() > 0)
414   Объявляет — const FVertex& FirstPoint = InPoints[0];
415   Цикл — for (int32 PointIndex = 0; PointIndex < InPoints.Num(); ++PointIndex)
417     Объявляет — const FVertex& Point = InPoints[PointIndex];
418     Если (Point.Position != FirstPoint.Position)
420       Возвращает false
424   Возвращает true
427 Возвращает false
```

<a id="sym-1315912"></a>

## FDelaunayTriangleGenerator::FlipTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 430 · function

```
bool FDelaunayTriangleGenerator::FlipTriangles(const int32 TriangleIndexOne,const int32 TriangleIndexTwo)
```

AST · строки 430–476

```
432 Объявляет — const FTriangle* A = TriangleList[TriangleIndexOne];
433 Объявляет — const FTriangle* B = TriangleList[TriangleIndexTwo];
436 Объявляет — FVertex* TestPt = A->FindNonSharingPoint(B);
439 Если (GetCircumcircleState(A, *TestPt) != ECCS_Inside)
441   Возвращает false
444 Объявляет — FTriangle NewTriangles[2];
445 Объявляет — int32 TrianglesMade = 0;
447 Цикл — for (int32 VertexIndexOne = 0; VertexIndexOne < 2; ++VertexIndexOne)
449   Цикл — for (int32 VertexIndexTwo = VertexIndexOne + 1; VertexIndexTwo < 3; ++VertexIndexTwo)
452     Если (IsEligibleForTriangulation(A->Vertices[VertexIndexOne], A->Vertices[VertexIndexTwo], TestPt))
455       Объявляет — const FTriangle NewTriangle(A->Vertices[VertexIndexOne], A->Vertices[VertexIndexTwo], TestPt);
456       Объявляет — const int32 VertexIndexThree = 3 - (VertexIndexTwo + VertexIndexOne);
457       Если (GetCircumcircleState(&NewTriangle, *A->Vertices[VertexIndexThree]) == ECCS_Outside)
460         Вызывает checkf(TrianglesMade < 2, TEXT("Incorrect number of triangles created"))
461         Записывает в NewTriangles[TrianglesMade] значение NewTriangle
462         Операция — ++TrianglesMade
469 Если (TrianglesMade == 2)
471   Вызывает AddTriangle(NewTriangles[0], false)
472   Вызывает AddTriangle(NewTriangles[1], false)
475 Возвращает TrianglesMade == 2
```

<a id="sym-1315913"></a>

## FDelaunayTriangleGenerator::AddTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 478 · function

```
void FDelaunayTriangleGenerator::AddTriangle(FTriangle & newTriangle,bool bCheckHalfEdge)
```

AST · строки 478–495

```
481 Цикл — for (int32 I=0;I<TriangleList.Num(); ++I)
483   Если (newTriangle == *TriangleList[I])
485     Завершает вызов без значения
488   Если (bCheckHalfEdge && newTriangle.HasSameHalfEdge(TriangleList[I]))
490     Завершает вызов без значения
494 Вызывает TriangleList.Add(new FTriangle(newTriangle))
```

<a id="sym-1315914"></a>

## FDelaunayTriangleGenerator::GenerateTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 497 · function

```
int32 FDelaunayTriangleGenerator::GenerateTriangles(TArray<FVertex> & PointList,const int32 TotalNum)
```

AST · строки 497–582

```
499 Если (TotalNum == BLENDSPACE_MINSAMPLE)
501   Если (IsEligibleForTriangulation(&PointList[0], &PointList[1], &PointList[2]))
503     Объявляет — FTriangle Triangle(&PointList[0], &PointList[1], &PointList[2]);
504     Вызывает AddTriangle(Triangle)
507 Иначе
507   Если (TriangleList.Num() == 0)
509     Объявляет — FVertex * TestPoint = &PointList[TotalNum-1];
512     Цикл — for (int32 I=0; I<TotalNum-2; ++I)
514       Если (IsEligibleForTriangulation(&PointList[I], &PointList[I+1], TestPoint))
516         Объявляет — FTriangle NewTriangle (&PointList[I], &PointList[I+1], TestPoint);
517         Вызывает AddTriangle(NewTriangle)
521   Иначе
524     Объявляет — FVertex * TestPoint = &PointList[TotalNum-1];
525     Объявляет — int32 TriangleNum = TriangleList.Num();
527     Цикл — for (int32 I=0; I<TriangleList.Num(); ++I)
529       Объявляет — FTriangle * Triangle = TriangleList[I];
530       Если (IsEligibleForTriangulation(Triangle->Vertices[0], Triangle->Vertices[1], TestPoint))
532         Объявляет — FTriangle NewTriangle (Triangle->Vertices[0], Triangle->Vertices[1], TestPoint);
533         Вызывает AddTriangle(NewTriangle)
536       Если (IsEligibleForTriangulation(Triangle->Vertices[0], Triangle->Vertices[2], TestPoint))
538         Объявляет — FTriangle NewTriangle (Triangle->Vertices[0], Triangle->Vertices[2], TestPoint);
539         Вызывает AddTriangle(NewTriangle)
542       Если (IsEligibleForTriangulation(Triangle->Vertices[1], Triangle->Vertices[2], TestPoint))
544         Объявляет — FTriangle NewTriangle (Triangle->Vertices[1], Triangle->Vertices[2], TestPoint);
545         Вызывает AddTriangle(NewTriangle)
551     Цикл — for (int32 I=0; I<TriangleList.Num(); ++I)
553       Объявляет — FTriangle * A = TriangleList[I];
554       Цикл — for (int32 J=I+1; J<TriangleList.Num(); ++J)
556         Объявляет — FTriangle * B = TriangleList[J];
559         Если (A->DoesShareSameEdge(B))
562           Если (FlipTriangles(I, J))
565             Операция — delete TriangleList[I]
566             Операция — delete TriangleList[J]
569             Вызывает TriangleList.RemoveAt(J)
570             Вызывает TriangleList.RemoveAt(I)
573             Записывает в I значение -1
574             Выходит из ближайшего цикла или switch — break;
581 Возвращает TriangleList.Num()
```

<a id="sym-1315915"></a>

## GetBaryCentric2D

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 584 · function

```
FVector GetBaryCentric2D(const FVector2D & Point,const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 584–590

```
586 Объявляет — double a = ((B.Y - C.Y) * (Point.X - C.X) + (C.X - B.X) * (Point.Y - C.Y)) / ((B.Y - C.Y) * (A.X - C.X) + (C.X - B.X) * (A.Y - C.Y));
587 Объявляет — double b = ((C.Y - A.Y) * (Point.X - C.X) + (A.X - C.X) * (Point.Y - C.Y)) / ((B.Y - C.Y) * (A.X - C.X) + (C.X - B.X) * (A.Y - C.Y));
589 Возвращает FVector(a, b, 1.0 - a - b)
```

<a id="sym-1315916"></a>

## FBlendSpaceGrid::FindTriangleThisPointBelongsTo

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 593 · function

```
bool FBlendSpaceGrid::FindTriangleThisPointBelongsTo(const FVector2D & TestPoint,FVector & OutBarycentricCoords,FTriangle * & OutTriangle,const TArray<FTriangle * > & TriangleList) const
```

AST · строки 593–628

```
596 Объявляет — TArray<FIndexAndDistance> SortedTriangles;
597 Вызывает SortedTriangles.AddUninitialized(TriangleList.Num())
598 Цикл — for (int32 TriangleIndex=0; TriangleIndex<TriangleList.Num(); ++TriangleIndex)
600   Записывает в SortedTriangles[TriangleIndex].Index значение TriangleIndex
601   Записывает в SortedTriangles[TriangleIndex].Distance значение TriangleList[TriangleIndex]->GetDistance(TestPoint)
603 Вызывает SortedTriangles.Sort([](const FIndexAndDistance &A, const FIndexAndDistance &B) { return A.Distance < B.Distance; })
606 Перебор — for (const FIndexAndDistance& SortedTriangle : SortedTriangles)
608   Объявляет — FTriangle* Triangle = TriangleList[SortedTriangle.Index];
610   Объявляет — FVector Coords = GetBaryCentric2D(TestPoint, Triangle->Vertices[0]->Position, Triangle->Vertices[1]->Position, Triangle->Vertices[2]->Position);
613   Если (FMath::Abs(Coords.Z) < UE_KINDA_SMALL_NUMBER)
615     Записывает в Coords.Z значение 0.f
619   Если ( 0.f <= Coords.X && Coords.X <= 1.0 && 0.f <= Coords.Y && Coords.Y <= 1.0 && 0.f <= Coords.Z && Coords.Z <= 1.0 )
621     Записывает в OutBarycentricCoords значение Coords
622     Записывает в OutTriangle значение Triangle
623     Возвращает true
627 Возвращает false
```

<a id="sym-1315917"></a>

## FBlendSpaceGrid::FindTriangleThisPointBelongsTo::__anon998ecceb0102

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 603 · function

```
FBlendSpaceGrid::FindTriangleThisPointBelongsTo::__anon998ecceb0102(const FIndexAndDistance &A, const FIndexAndDistance &B)
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — []
603 Возвращает A.Distance < B.Distance
```

<a id="sym-1315918"></a>

## ClosestPointOnSegment2D

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 630 · function

```
FVector2D ClosestPointOnSegment2D(const FVector2D & Point,const FVector2D & StartPoint,const FVector2D & EndPoint,double & T)
```

AST · строки 630–654

```
632 Объявляет — const FVector2D Segment = EndPoint - StartPoint;
633 Объявляет — const FVector2D VectToPoint = Point - StartPoint;
636 Объявляет — const double Dot1 = VectToPoint | Segment;
637 Если (Dot1 <= 0)
639   Записывает в T значение 0.0
640   Возвращает StartPoint
644 Объявляет — const double Dot2 = Segment | Segment;
645 Если (Dot2 <= Dot1)
647   Записывает в T значение 1.0
648   Возвращает EndPoint
652 Записывает в T значение Dot1 / Dot2
653 Возвращает StartPoint + Segment * T
```

<a id="sym-1315919"></a>

## FBlendSpaceGrid::GenerateGridElements

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 657 · function

```
void FBlendSpaceGrid::GenerateGridElements(const TArray<FVertex> & SamplePoints,const TArray<FTriangle * > & TriangleList)
```

AST · строки 657–738

```
659 Вызывает check (NumGridDivisions.X > 0 && NumGridDivisions.Y > 0 )
660 Вызывает check (GridMax.ComponentwiseAllGreaterThan(GridMin))
662 Объявляет — const int32 TotalNumGridPoints = NumGridPointsForAxis.X * NumGridPointsForAxis.Y;
664 Вызывает GridPoints.Empty(TotalNumGridPoints)
666 Если (SamplePoints.Num() == 0 || TriangleList.Num() == 0)
668   Завершает вызов без значения
671 Вызывает GridPoints.AddDefaulted(TotalNumGridPoints)
673 Объявляет — FVector2D GridPointPosition;
674 Цикл — for (int32 GridPositionX = 0; GridPositionX < NumGridPointsForAxis.X; ++GridPositionX)
676   Цикл — for (int32 GridPositionY = 0; GridPositionY < NumGridPointsForAxis.Y; ++GridPositionY)
678     Объявляет — FTriangle * SelectedTriangle = NULL;
679     Объявляет — FEditorElement& GridPoint = GetElement(GridPositionX, GridPositionY);
681     Записывает в GridPointPosition значение GetPosFromIndex(GridPositionX, GridPositionY)
683     Объявляет — FVector Weights;
684     Если ( FindTriangleThisPointBelongsTo(GridPointPosition, Weights, SelectedTriangle, TriangleList) )
687       Записывает в GridPoint.Weights[0] значение Weights.X
688       Записывает в GridPoint.Weights[1] значение Weights.Y
689       Записывает в GridPoint.Weights[2] значение Weights.Z
690       Записывает в GridPoint.Indices[0] значение SelectedTriangle->Vertices[0]->SampleIndex
691       Записывает в GridPoint.Indices[1] значение SelectedTriangle->Vertices[1]->SampleIndex
692       Записывает в GridPoint.Indices[2] значение SelectedTriangle->Vertices[2]->SampleIndex
693       Вызывает check(GridPoint.Indices[0] != INDEX_NONE)
694       Вызывает check(GridPoint.Indices[1] != INDEX_NONE)
695       Вызывает check(GridPoint.Indices[2] != INDEX_NONE)
697     Иначе
700       Объявляет — int32 ClosestTriangleIndex = 0;
701       Объявляет — int32 ClosestEdgeIndex = 0;
702       Объявляет — double ClosestDistance = UE_DOUBLE_BIG_NUMBER;
703       Объявляет — double ClosestT = 0.0;
706       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleList.Num(); ++TriangleIndex)
708         Объявляет — const FTriangle* Triangle = TriangleList[TriangleIndex];
709         Цикл — for (int32 EdgeIndex = 0 ; EdgeIndex != 3 ; ++EdgeIndex)
711           Объявляет — double T;
712           Объявляет — const FVector2D ClosestPoint = ClosestPointOnSegment2D( GridPointPosition, Triangle->Edges[EdgeIndex].Vertices[0]->Position, Triangle->Edges[EdgeIndex].Vertices[1]->Position, T);
717           Объявляет — const double Distance = (ClosestPoint - GridPointPosition).SizeSquared();
719           Если (Distance < ClosestDistance)
721             Записывает в ClosestTriangleIndex значение TriangleIndex
722             Записывает в ClosestEdgeIndex значение EdgeIndex
723             Записывает в ClosestDistance значение Distance
724             Записывает в ClosestT значение T
729       Объявляет — const FTriangle* Triangle = TriangleList[ClosestTriangleIndex];
731       Записывает в GridPoint.Weights[0] значение 1.0 - ClosestT
732       Записывает в GridPoint.Indices[0] значение Triangle->Edges[ClosestEdgeIndex].Vertices[0]->SampleIndex
733       Записывает в GridPoint.Weights[1] значение ClosestT
734       Записывает в GridPoint.Indices[1] значение Triangle->Edges[ClosestEdgeIndex].Vertices[1]->SampleIndex
```

<a id="sym-1315920"></a>

## FBlendSpaceGrid::GetPosFromIndex

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 743 · function

```
const FVector2D FBlendSpaceGrid::GetPosFromIndex(const int32 GridX,const int32 GridY) const
```

AST · строки 743–755

```
750 Объявляет — FVector2D CoordDim = GridMax - GridMin;
751 Объявляет — FVector2D EachGridSize = CoordDim / NumGridDivisions;
754 Возвращает FVector2D(GridX*EachGridSize.X+GridMin.X, GridY*EachGridSize.Y+GridMin.Y)
```

<a id="sym-1315921"></a>

## FBlendSpaceGrid::GetElement

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 757 · function

```
const FEditorElement & FBlendSpaceGrid::GetElement(const int32 GridX,const int32 GridY) const
```

Границы Ctags · строки 757–764

```
759 Вызывает check (NumGridPointsForAxis.X >= GridX)
760 Вызывает check (NumGridPointsForAxis.Y >= GridY)
762 Вызывает check (GridPoints.Num() > 0 )
763 Возвращает GridPoints[GridY * NumGridPointsForAxis.X + GridX]
```

<a id="sym-1315922"></a>

## FBlendSpaceGrid::GetElement

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.cpp, строка 766 · function

```
FEditorElement & FBlendSpaceGrid::GetElement(const int32 GridX,const int32 GridY)
```

Границы Ctags · строки 766–776

```
768 Объявляет — FEditorElement& Test = const_cast<FEditorElement &>(std::as_const(*this).GetElement(GridX, GridY));
770 Вызывает check (NumGridPointsForAxis.X >= GridX)
771 Вызывает check (NumGridPointsForAxis.Y >= GridY)
773 Вызывает check (GridPoints.Num() > 0 )
774 Объявляет — FEditorElement& Test2 = GridPoints[GridY * NumGridPointsForAxis.X + GridX];
775 Возвращает Test2
```

<a id="sym-1315923"></a>

## FVertex::FVertex

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 30 · function

```
FVertex::FVertex(FVector2D InPosition,int32 InSampleIndex)
```

AST · строки 30–30

```
30 Инициализирует — : Position(InPosition), SampleIndex(InSampleIndex)
30 Пустое тело функции.
```

<a id="sym-1315924"></a>

## FVertex::operator ==

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 32 · function

```
bool FVertex::operator ==(const FVector2D & Other) const
```

AST · строки 32–36

```
35 Возвращает (Other == Position)
```

<a id="sym-1315925"></a>

## FVertex::operator ==

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 38 · function

```
bool FVertex::operator ==(const FVertex & Other) const
```

AST · строки 38–42

```
41 Возвращает (Other.Position == Position)
```

<a id="sym-1315926"></a>

## FVertex::AddTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 44 · function

```
void FVertex::AddTriangle(FTriangle * NewTriangle)
```

Передаёт управление Triangles.AddUnique с аргументами NewTriangle. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Triangles.AddUnique(NewTriangle)
```

<a id="sym-1315927"></a>

## FVertex::RemoveTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 49 · function

```
void FVertex::RemoveTriangle(FTriangle * TriangleToRemove)
```

Передаёт управление Triangles.Remove с аргументами TriangleToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Triangles.Remove(TriangleToRemove)
```

<a id="sym-1315928"></a>

## FVertex::GetDistance

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 54 · function

```
double FVertex::GetDistance(const FVertex & Other)
```

AST · строки 54–57

```
56 Возвращает (Other.Position-Position).Size()
```

<a id="sym-1315929"></a>

## FHalfEdge::FHalfEdge

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 65 · function

```
FHalfEdge::FHalfEdge()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1315930"></a>

## FHalfEdge::FHalfEdge

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 66 · function

```
FHalfEdge::FHalfEdge(FVertex * A,FVertex * B)
```

AST · строки 66–70

```
68 Записывает в Vertices[0] значение A
69 Записывает в Vertices[1] значение B
```

<a id="sym-1315931"></a>

## FHalfEdge::DoesShare

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 72 · function

```
bool FHalfEdge::DoesShare(const FHalfEdge & A) const
```

AST · строки 72–75

```
74 Возвращает (Vertices[0] == A.Vertices[1] && Vertices[1] == A.Vertices[0])
```

<a id="sym-1315932"></a>

## FHalfEdge::operator ==

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 77 · function

```
bool FHalfEdge::operator ==(const FHalfEdge & Other) const
```

AST · строки 77–81

```
80 Возвращает FMemory::Memcmp(Other.Vertices, Vertices, sizeof(Vertices)) == 0
```

<a id="sym-1315933"></a>

## FTriangle::UpdateCenter

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 96 · function

```
void FTriangle::UpdateCenter()
```

AST · строки 96–99

```
98 Записывает в Center значение (Vertices[0]->Position + Vertices[1]->Position + Vertices[2]->Position) / 3.0
```

<a id="sym-1315934"></a>

## FTriangle::operator ==

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 101 · function

```
bool FTriangle::operator ==(const FTriangle & Other) const
```

AST · строки 101–105

```
104 Возвращает FMemory::Memcmp(Other.Vertices, Vertices, sizeof(Vertices)) == 0
```

<a id="sym-1315935"></a>

## FTriangle::FTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 107 · function

```
FTriangle::FTriangle(FTriangle & Copy)
```

AST · строки 107–116

```
109 Вызывает FMemory::Memcpy(Vertices, Copy.Vertices)
110 Вызывает FMemory::Memcpy(Edges, Copy.Edges)
111 Вызывает UpdateCenter()
113 Вызывает Vertices[0]->AddTriangle(this)
114 Вызывает Vertices[1]->AddTriangle(this)
115 Вызывает Vertices[2]->AddTriangle(this)
```

<a id="sym-1315936"></a>

## FTriangle::FTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 118 · function

```
FTriangle::FTriangle(FVertex * A,FVertex * B,FVertex * C)
```

AST · строки 118–135

```
120 Записывает в Vertices[0] значение A
121 Записывает в Vertices[1] значение B
122 Записывает в Vertices[2] значение C
123 Вызывает UpdateCenter()
125 Вызывает Vertices[0]->AddTriangle(this)
126 Вызывает Vertices[1]->AddTriangle(this)
127 Вызывает Vertices[2]->AddTriangle(this)
129 Вызывает MakeCCW()
132 Записывает в Edges[0] значение FHalfEdge(Vertices[0], Vertices[1])
133 Записывает в Edges[1] значение FHalfEdge(Vertices[1], Vertices[2])
134 Записывает в Edges[2] значение FHalfEdge(Vertices[2], Vertices[0])
```

<a id="sym-1315937"></a>

## FTriangle::FTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 137 · function

```
FTriangle::FTriangle(FVertex * A)
```

AST · строки 137–152

```
139 Записывает в Vertices[0] значение A
140 Записывает в Vertices[1] значение A
141 Записывает в Vertices[2] значение A
142 Вызывает UpdateCenter()
144 Вызывает Vertices[0]->AddTriangle(this)
145 Вызывает Vertices[1]->AddTriangle(this)
146 Вызывает Vertices[2]->AddTriangle(this)
149 Записывает в Edges[0] значение FHalfEdge(Vertices[0], Vertices[1])
150 Записывает в Edges[1] значение FHalfEdge(Vertices[1], Vertices[2])
151 Записывает в Edges[2] значение FHalfEdge(Vertices[2], Vertices[0])
```

<a id="sym-1315938"></a>

## FTriangle::FTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 154 · function

```
FTriangle::FTriangle(FVertex * A,FVertex * B)
```

AST · строки 154–169

```
156 Записывает в Vertices[0] значение A
157 Записывает в Vertices[1] значение B
158 Записывает в Vertices[2] значение B
159 Вызывает UpdateCenter()
161 Вызывает Vertices[0]->AddTriangle(this)
162 Вызывает Vertices[1]->AddTriangle(this)
163 Вызывает Vertices[2]->AddTriangle(this)
166 Записывает в Edges[0] значение FHalfEdge(Vertices[0], Vertices[1])
167 Записывает в Edges[1] значение FHalfEdge(Vertices[1], Vertices[2])
168 Записывает в Edges[2] значение FHalfEdge(Vertices[2], Vertices[0])
```

<a id="sym-1315939"></a>

## FTriangle::FTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 171 · function

```
FTriangle::FTriangle()
```

AST · строки 171–176

```
173 Записывает в Vertices[0] значение nullptr
174 Записывает в Vertices[1] значение nullptr
175 Записывает в Vertices[2] значение nullptr
```

<a id="sym-1315940"></a>

## FTriangle::~FTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 178 · function

```
FTriangle::~FTriangle()
```

AST · строки 178–187

```
180 Цикл — for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
182   Если (Vertices[VertexIndex])
184     Вызывает Vertices[VertexIndex]->RemoveTriangle(this)
```

<a id="sym-1315941"></a>

## FTriangle::Contains

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 189 · function

```
bool FTriangle::Contains(const FVertex & Other) const
```

AST · строки 189–192

```
191 Возвращает (Other == *Vertices[0] || Other == *Vertices[1] || Other == *Vertices[2])
```

<a id="sym-1315942"></a>

## FTriangle::GetDistance

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 194 · function

```
double FTriangle::GetDistance(const FVertex & Other) const
```

AST · строки 194–197

```
196 Возвращает (Other.Position-Center).Size()
```

<a id="sym-1315943"></a>

## FTriangle::GetDistance

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 199 · function

```
double FTriangle::GetDistance(const FVector2D & Other) const
```

AST · строки 199–202

```
201 Возвращает (Other-Center).Size()
```

<a id="sym-1315944"></a>

## FTriangle::HasSameHalfEdge

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 204 · function

```
bool FTriangle::HasSameHalfEdge(const FTriangle * Other) const
```

AST · строки 204–218

```
206 Цикл — for (int32 I=0; I<3; ++I)
208   Цикл — for (int32 J=0; J<3; ++J)
210     Если (Other->Edges[I] == Edges[J])
212       Возвращает true
217 Возвращает false
```

<a id="sym-1315945"></a>

## FTriangle::DoesShareSameEdge

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 220 · function

```
bool FTriangle::DoesShareSameEdge(const FTriangle * Other) const
```

AST · строки 220–234

```
222 Цикл — for (int32 I=0; I<3; ++I)
224   Цикл — for (int32 J=0; J<3; ++J)
226     Если (Other->Edges[I].DoesShare(Edges[J]))
228       Возвращает true
233 Возвращает false
```

<a id="sym-1315946"></a>

## FTriangle::FindNonSharingPoint

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 238 · function

```
FVertex * FTriangle::FindNonSharingPoint(const FTriangle * Other) const
```

AST · строки 238–256

```
240 Если (!Contains(*Other->Vertices[0]))
242   Возвращает Other->Vertices[0]
245 Если (!Contains(*Other->Vertices[1]))
247   Возвращает Other->Vertices[1]
250 Если (!Contains(*Other->Vertices[2]))
252   Возвращает Other->Vertices[2]
255 Возвращает NULL
```

<a id="sym-1315947"></a>

## FTriangle::MakeCCW

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 259 · function

```
void FTriangle::MakeCCW()
```

AST · строки 259–278

```
263 Объявляет — FVector2D Diff1 = Vertices[1]->Position-Vertices[0]->Position;
264 Объявляет — FVector2D Diff2 = Vertices[2]->Position-Vertices[0]->Position;
266 Объявляет — double Result = Diff1.X*Diff2.Y - Diff1.Y*Diff2.X;
268 Вызывает check (Result != 0.f)
271 Если (Result < 0.f)
274   Объявляет — FVertex * TempPt = Vertices[2];
275   Записывает в Vertices[2] значение Vertices[1]
276   Записывает в Vertices[1] значение TempPt
```

<a id="sym-1315948"></a>

## FDelaunayTriangleGenerator::Reset

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 297 · prototype

```
void FDelaunayTriangleGenerator::Reset()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315900)

Комментарий исходника

```
Reset all data
```

<a id="sym-1315949"></a>

## FDelaunayTriangleGenerator::EmptyTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 298 · prototype

```
void FDelaunayTriangleGenerator::EmptyTriangles()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315898)

<a id="sym-1315950"></a>

## FDelaunayTriangleGenerator::EmptySamplePoints

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 299 · prototype

```
void FDelaunayTriangleGenerator::EmptySamplePoints()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315899)

<a id="sym-1315951"></a>

## FDelaunayTriangleGenerator::Triangulate

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 304 · prototype

```
void FDelaunayTriangleGenerator::Triangulate(EPreferredTriangulationDirection PreferredTriangulationDirection)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315902)

Комментарий исходника

```
Generate triangles from SamplePointList
```

<a id="sym-1315952"></a>

## FDelaunayTriangleGenerator::CalculateTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 309 · prototype

```
TArray<struct FBlendSpaceTriangle> FDelaunayTriangleGenerator::CalculateTriangles() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315909)

Комментарий исходника

```
Converts from our internal representation to the runtime triangles
```

<a id="sym-1315953"></a>

## FDelaunayTriangleGenerator::AddSamplePoint

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 315 · prototype

```
void FDelaunayTriangleGenerator::AddSamplePoint(const FVector2D & NewPoint,const int32 SampleIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315901)

Комментарий исходника

```
Add new sample point to SamplePointList and its corresponding sample index in the blendspace
It won't be added if already exists
```

<a id="sym-1315954"></a>

## FDelaunayTriangleGenerator::Step

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 321 · prototype

```
void FDelaunayTriangleGenerator::Step(int32 StartIndex)
```

Комментарий исходника

```
This is for debug purpose to step only one to triangulate
StartIndex should increase manually
```

<a id="sym-1315955"></a>

## FDelaunayTriangleGenerator::~FDelaunayTriangleGenerator

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 323 · function

```
FDelaunayTriangleGenerator::~FDelaunayTriangleGenerator()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает Reset()
```

<a id="sym-1315956"></a>

## FDelaunayTriangleGenerator::GetTriangleList

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 331 · function

```
const TArray<FTriangle * > & FDelaunayTriangleGenerator::GetTriangleList() const
```

Границы Ctags · строки 331–331

```
331 Возвращает TriangleList
```

<a id="sym-1315957"></a>

## FDelaunayTriangleGenerator::GetSamplePointList

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 336 · function

```
const TArray<FVertex> & FDelaunayTriangleGenerator::GetSamplePointList() const
```

Границы Ctags · строки 336–336

```
336 Возвращает SamplePointList
```

<a id="sym-1315958"></a>

## FDelaunayTriangleGenerator::SetGridBox

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 339 · prototype

```
void FDelaunayTriangleGenerator::SetGridBox(const FBlendParameter & BlendParamX,const FBlendParameter & BlendParamY)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315897)

Комментарий исходника

```
Set the grid box, so we can normalize the sample points
```

<a id="sym-1315959"></a>

## FDelaunayTriangleGenerator::SortSamples

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 348 · prototype

```
void FDelaunayTriangleGenerator::SortSamples()
```

[Разбор связанной реализации](symbols-1316.md#sym-1315905)

Комментарий исходника

```
Sort SamplePointList in the order of 1) -X->+X 2) -Y->+Y 3) -Z->+Z
Sort Point of the input point in the order of
1) -> +x. 2) -> +y, 3) -> +z
by that, it will sort from -X to +X, if same is found, next will be Y, and if same, next will be Z
```

<a id="sym-1315960"></a>

## FDelaunayTriangleGenerator::AdjustEdgeDirections

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 353 · prototype

```
void FDelaunayTriangleGenerator::AdjustEdgeDirections(EPreferredTriangulationDirection PreferredTriangulationDirection)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315904)

Комментарий исходника

```
Tries to make the split of ambiguous triangles that are aligned with the grid such that they are symmetric.
```

<a id="sym-1315961"></a>

## FDelaunayTriangleGenerator::FindTriangleIndexWithEdge

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 359 · prototype

```
int32 FDelaunayTriangleGenerator::FindTriangleIndexWithEdge(int32 SampleIndex0,int32 SampleIndex1,int32 * VertexIndex=nullptr) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315908)

Комментарий исходника

```
Finds the triangle index that contains an edge referencing the samples in that order.
Optionally returns the index of the vertex in the found triangle that is the start of the edge.
```

<a id="sym-1315962"></a>

## FDelaunayTriangleGenerator::GetCircumcircleState

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 366 · prototype

```
ECircumCircleState FDelaunayTriangleGenerator::GetCircumcircleState(const FTriangle * T,const FVertex & TestPoint)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315907)

Комментарий исходника

```
The key function in Delaunay Triangulation
return true if the TestPoint is WITHIN the triangle circumcircle
http://en.wikipedia.org/wiki/Delaunay_triangulation
```

<a id="sym-1315963"></a>

## FDelaunayTriangleGenerator::IsEligibleForTriangulation

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 371 · function

```
bool FDelaunayTriangleGenerator::IsEligibleForTriangulation(const FVertex * A,const FVertex * B,const FVertex * C)
```

AST · строки 371–374

```
373 Возвращает (IsCollinear(A, B, C)==false)
```

<a id="sym-1315964"></a>

## FDelaunayTriangleGenerator::IsCollinear

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 380 · prototype

```
bool FDelaunayTriangleGenerator::IsCollinear(const FVertex * A,const FVertex * B,const FVertex * C)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315910)

Комментарий исходника

```
return true if 3 points are collinear
by that if those 3 points create straight line
```

<a id="sym-1315965"></a>

## FDelaunayTriangleGenerator::AllCoincident

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 386 · prototype

```
bool FDelaunayTriangleGenerator::AllCoincident(const TArray<FVertex> & InPoints)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315911)

Комментарий исходника

```
return true if all points are coincident
(i.e. if all points are the same)
```

<a id="sym-1315966"></a>

## FDelaunayTriangleGenerator::FlipTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 391 · prototype

```
bool FDelaunayTriangleGenerator::FlipTriangles(const int32 TriangleIndexOne,const int32 TriangleIndexTwo)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315912)

Комментарий исходника

```
Flip TriangleList(I) with TriangleList(J).
```

<a id="sym-1315967"></a>

## FDelaunayTriangleGenerator::AddTriangle

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 396 · prototype

```
void FDelaunayTriangleGenerator::AddTriangle(FTriangle & newTriangle,bool bCheckHalfEdge=true)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315913)

Комментарий исходника

```
Add new Triangle
```

<a id="sym-1315968"></a>

## FDelaunayTriangleGenerator::GenerateTriangles

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 402 · prototype

```
int32 FDelaunayTriangleGenerator::GenerateTriangles(TArray<FVertex> & PointList,const int32 TotalNum)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315914)

Комментарий исходника

```
Used as incremental step to triangulate all points
Create triangles TotalNum of PointList
```

<a id="sym-1315969"></a>

## FBlendSpaceGrid::FindTriangleThisPointBelongsTo

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 445 · prototype

```
bool FBlendSpaceGrid::FindTriangleThisPointBelongsTo(const FVector2D & TestPoint,FVector & OutBarycentricCoords,FTriangle * & OutTriangle,const TArray<FTriangle * > & TriangleList) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315916)

Комментарий исходника

```
Find Triangle this TestPoint is within

@param	TestPoint				Point to test
@param	OutBaryCentricCoords	Output BaryCentricCoords2D of the point in the triangle // for now it's only 2D
@param	OutTriangle				The triangle that this point is within or lie
@param	TriangleList			TriangleList to test

@return	true if successfully found the triangle this point is within
```

<a id="sym-1315970"></a>

## FBlendSpaceGrid::GenerateGridElements

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 453 · prototype

```
void FBlendSpaceGrid::GenerateGridElements(const TArray<FVertex> & SamplePoints,const TArray<FTriangle * > & TriangleList)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315919)

Комментарий исходника

```
Fill up Grid GridPoints using TriangleList input - Grid information should have been set by SetGridInfo

@param	SamplePoints		: Sample Point List
@param	TriangleList		: List of triangles
```

<a id="sym-1315971"></a>

## FBlendSpaceGrid::FBlendSpaceGrid

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 458 · function

```
FBlendSpaceGrid::FBlendSpaceGrid()
```

AST · строки 458–463

```
459 Инициализирует — : GridMin(0, 0) , GridMax(100, 100) , NumGridPointsForAxis(5, 5)
462 Пустое тело функции.
```

<a id="sym-1315972"></a>

## FBlendSpaceGrid::Reset

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 465 · function

```
void FBlendSpaceGrid::Reset()
```

Передаёт управление GridPoints.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 465–468

```
467 Вызывает GridPoints.Empty()
```

<a id="sym-1315973"></a>

## FBlendSpaceGrid::SetGridInfo

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 470 · function

```
void FBlendSpaceGrid::SetGridInfo(const FBlendParameter & BlendParamX,const FBlendParameter & BlendParamY)
```

AST · строки 470–483

```
472 Записывает в NumGridPointsForAxis.X значение BlendParamX.GridNum + 1
473 Записывает в NumGridPointsForAxis.Y значение BlendParamY.GridNum + 1
475 Записывает в NumGridDivisions.X значение BlendParamX.GridNum
476 Записывает в NumGridDivisions.Y значение BlendParamY.GridNum
478 Записывает в GridMin.X значение BlendParamX.Min
479 Записывает в GridMax.X значение BlendParamX.Max
481 Записывает в GridMin.Y значение BlendParamY.Min
482 Записывает в GridMax.Y значение BlendParamY.Max
```

<a id="sym-1315974"></a>

## FBlendSpaceGrid::GetElement

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 485 · prototype

```
const FEditorElement & FBlendSpaceGrid::GetElement(const int32 GridX,const int32 GridY) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315921)

<a id="sym-1315975"></a>

## FBlendSpaceGrid::GetElements

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 486 · function

```
const TArray<FEditorElement> & FBlendSpaceGrid::GetElements() const
```

Границы Ctags · строки 486–486

```
486 Возвращает GridPoints
```

<a id="sym-1315976"></a>

## FBlendSpaceGrid::GetPosFromIndex

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 491 · prototype

```
const FVector2D FBlendSpaceGrid::GetPosFromIndex(const int32 GridX,const int32 GridY) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315920)

Комментарий исходника

```
Convert grid index (GridX, GridY) to triangle coords and returns FVector2D
```

<a id="sym-1315977"></a>

## FBlendSpaceGrid::GetElement

Source/Runtime/Engine/Private/Animation/BlendSpaceHelpers.h, строка 494 · prototype

```
FEditorElement & FBlendSpaceGrid::GetElement(const int32 GridX,const int32 GridY)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315922)

<a id="sym-1315978"></a>

## FSyncPattern::IndexOf

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.cpp, строка 7 · function

```
int32 FSyncPattern::IndexOf(FName Name,int32 StartIndex) const
```

AST · строки 7–17

```
9 Цикл — for (int Ind = StartIndex; Ind < MarkerNames.Num(); ++Ind)
11   Если (MarkerNames[Ind] == Name)
13     Возвращает Ind
16 Возвращает INDEX_NONE
```

<a id="sym-1315979"></a>

## FSyncPattern::DoOneMatch

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.cpp, строка 19 · function

```
bool FSyncPattern::DoOneMatch(const TArray<FName> & TestMarkerNames,int32 StartIndex)
```

AST · строки 19–34

```
21 Объявляет — int32 MyMarkerIndex = StartIndex;
22 Объявляет — int32 TestMarkerIndex = 0;
24 Тело цикла — do
26   Если (MarkerNames[MyMarkerIndex] != TestMarkerNames[TestMarkerIndex])
28     Возвращает false
30   Записывает в MyMarkerIndex значение (MyMarkerIndex + 1) % MarkerNames.Num()
31   Записывает в TestMarkerIndex значение (TestMarkerIndex + 1) % TestMarkerNames.Num()
24 Условие продолжения — (MyMarkerIndex != StartIndex || TestMarkerIndex != 0)
33 Возвращает true
```

<a id="sym-1315980"></a>

## FSyncPattern::DoesPatternMatch

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.cpp, строка 36 · function

```
bool FSyncPattern::DoesPatternMatch(const TArray<FName> & TestMarkerNames)
```

AST · строки 36–52

```
38 Вызывает check(TestMarkerNames.Num() > 0 && MarkerNames.Num() > 0)
40 Объявляет — FName StartMarker = TestMarkerNames[0];
42 Объявляет — int32 StartIndex = IndexOf(StartMarker);
43 Цикл с условием — while (StartIndex != INDEX_NONE)
45   Если (DoOneMatch(TestMarkerNames, StartIndex))
47     Возвращает true
49   Записывает в StartIndex значение IndexOf(StartMarker, StartIndex + 1)
51 Возвращает false
```

<a id="sym-1315981"></a>

## FBlendSpaceUtilities::GetHighestWeightSample

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.cpp, строка 54 · function

```
int32 FBlendSpaceUtilities::GetHighestWeightSample(const TArray<struct FBlendSampleData> & SampleDataList)
```

AST · строки 54–67

```
56 Объявляет — int32 HighestWeightIndex = 0;
57 Объявляет — float HighestWeight = SampleDataList[HighestWeightIndex].GetClampedWeight();
58 Цикл — for (int32 I = 1; I < SampleDataList.Num(); I++)
60   Если (SampleDataList[I].GetClampedWeight() > HighestWeight)
62     Записывает в HighestWeightIndex значение I
63     Записывает в HighestWeight значение SampleDataList[I].GetClampedWeight()
66 Возвращает HighestWeightIndex
```

<a id="sym-1315982"></a>

## FBlendSpaceUtilities::GetHighestWeightMarkerSyncSample

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.cpp, строка 69 · function

```
int32 FBlendSpaceUtilities::GetHighestWeightMarkerSyncSample(const TArray<struct FBlendSampleData> & SampleDataList,const TArray<struct FBlendSample> & BlendSamples)
```

AST · строки 69–86

```
71 Объявляет — int32 HighestWeightIndex = INDEX_NONE;
72 Объявляет — float HighestWeight = FLT_MIN;
74 Цикл — for (int32 I = 0; I < SampleDataList.Num(); I++)
76   Объявляет — const FBlendSampleData& SampleData = SampleDataList[I];
77   Если (SampleData.GetClampedWeight() > HighestWeight && (BlendSamples[SampleData.SampleDataIndex].Animation != nullptr && BlendSamples[SampleData.SampleDataIndex].Animation->AuthoredSyncMarkers.Num() > 0))
81     Записывает в HighestWeightIndex значение I
82     Записывает в HighestWeight значение SampleData.GetClampedWeight()
85 Возвращает HighestWeightIndex
```

<a id="sym-1315983"></a>

## FSyncPattern::IndexOf

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.h, строка 14 · prototype

```
int32 FSyncPattern::IndexOf(const FName Name,const int32 StartIndex=0) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315978)

Комментарий исходника

```
Returns the index of the supplied name in the array of marker names
Search starts at StartIndex
```

<a id="sym-1315984"></a>

## FSyncPattern::DoOneMatch

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.h, строка 17 · prototype

```
bool FSyncPattern::DoOneMatch(const TArray<FName> & TestMarkerNames,const int32 StartIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315979)

Комментарий исходника

```
Tests the supplied pattern against ours, starting at the supplied start index
```

<a id="sym-1315985"></a>

## FSyncPattern::DoesPatternMatch

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.h, строка 21 · prototype

```
bool FSyncPattern::DoesPatternMatch(const TArray<FName> & TestMarkerNames)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315980)

Комментарий исходника

```
Testes the supplied pattern against ourselves. Is not a straight forward array match
(for example a,b,c,a would match b,c,a,a)
```

<a id="sym-1315986"></a>

## FBlendSpaceUtilities::GetHighestWeightSample

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.h, строка 27 · prototype

```
int32 FBlendSpaceUtilities::GetHighestWeightSample(const TArray<struct FBlendSampleData> & SampleDataList)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315981)

<a id="sym-1315987"></a>

## FBlendSpaceUtilities::GetHighestWeightMarkerSyncSample

Source/Runtime/Engine/Private/Animation/BlendSpaceUtilities.h, строка 28 · prototype

```
int32 FBlendSpaceUtilities::GetHighestWeightMarkerSyncSample(const TArray<struct FBlendSampleData> & SampleDataList,const TArray<struct FBlendSample> & BlendSamples)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315982)

<a id="sym-1315988"></a>

## UBoneMaskFilter::UBoneMaskFilter

Source/Runtime/Engine/Private/Animation/BoneMaskFilter.cpp, строка 15 · function

```
UBoneMaskFilter::UBoneMaskFilter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1315989"></a>

## FCompactPose::NormalizeRotations

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 30 · function

```
void FCompactPose::NormalizeRotations()
```

AST с фрагментами · строки 30–53

```
32 Если (bAnim_BonePose_ISPC_Enabled)
34   Ветка препроцессора — #if INTEL_ISPC
35     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( this->Bones.GetData(), this->Bones.Num() * sizeof(FTransform))
40     Вызывает ispc::NormalizeRotations( reinterpret_cast<ispc::FTransform*>(this->Bones.GetData()), this->Bones.Num())
43     Фрагмент с неоднозначным синтаксисом — }
43     Операция — ;
46 Иначе
48   Перебор — for (FTransform& Bone : this->Bones)
50     Вызывает Bone.NormalizeRotation()
```

<a id="sym-1315990"></a>

## FCompactPose::ResetToAdditiveIdentity

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 56 · function

```
void FCompactPose::ResetToAdditiveIdentity()
```

AST с фрагментами · строки 56–79

```
58 Если (bAnim_BonePose_ISPC_Enabled)
60   Ветка препроцессора — #if INTEL_ISPC
61     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( this->Bones.GetData(), this->Bones.Num() * sizeof(FTransform))
66     Вызывает ispc::ResetToAdditiveIdentity( reinterpret_cast<ispc::FTransform*>(this->Bones.GetData()), this->Bones.Num())
69     Фрагмент с неоднозначным синтаксисом — }
69     Операция — ;
72 Иначе
74   Перебор — for (FTransform& Bone : this->Bones)
76     Вызывает Bone.SetIdentityZeroScale()
```

<a id="sym-1315991"></a>

## FCompactHeapPose::NormalizeRotations

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 82 · function

```
void FCompactHeapPose::NormalizeRotations()
```

AST с фрагментами · строки 82–105

```
84 Если (bAnim_BonePose_ISPC_Enabled)
86   Ветка препроцессора — #if INTEL_ISPC
87     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( this->Bones.GetData(), this->Bones.Num() * sizeof(FTransform))
92     Вызывает ispc::NormalizeRotations( reinterpret_cast<ispc::FTransform*>(this->Bones.GetData()), this->Bones.Num())
95     Фрагмент с неоднозначным синтаксисом — }
95     Операция — ;
98 Иначе
100   Перебор — for (FTransform& Bone : this->Bones)
102     Вызывает Bone.NormalizeRotation()
```

<a id="sym-1315992"></a>

## FCompactHeapPose::ResetToAdditiveIdentity

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 108 · function

```
void FCompactHeapPose::ResetToAdditiveIdentity()
```

AST с фрагментами · строки 108–131

```
110 Если (bAnim_BonePose_ISPC_Enabled)
112   Ветка препроцессора — #if INTEL_ISPC
113     Операция — UE_AUTORTFM_OPEN_NO_VALIDATION // Open writes are recorded { AutoRTFM::RecordOpenWrite( this->Bones.GetData(), this->Bones.Num() * sizeof(FTransform))
118     Вызывает ispc::ResetToAdditiveIdentity( reinterpret_cast<ispc::FTransform*>(this->Bones.GetData()), this->Bones.Num())
121     Фрагмент с неоднозначным синтаксисом — }
121     Операция — ;
124 Иначе
126   Перебор — for (FTransform& Bone : this->Bones)
128     Вызывает Bone.SetIdentityZeroScale()
```

<a id="sym-1315993"></a>

## FMeshPose::ResetToRefPose

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 133 · function

```
void FMeshPose::ResetToRefPose()
```

Передаёт управление FAnimationRuntime::FillWithRefPose с аргументами Bones, *BoneContainer. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает FAnimationRuntime::FillWithRefPose(Bones, *BoneContainer)
```

<a id="sym-1315994"></a>

## FMeshPose::ResetToIdentity

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 138 · function

```
void FMeshPose::ResetToIdentity()
```

Передаёт управление FAnimationRuntime::InitializeTransform с аргументами *BoneContainer, Bones. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает FAnimationRuntime::InitializeTransform(*BoneContainer, Bones)
```

<a id="sym-1315995"></a>

## FMeshPose::ContainsNaN

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 144 · function

```
bool FMeshPose::ContainsNaN() const
```

AST · строки 144–157

```
146 Объявляет — const TArray<FBoneIndexType> & RequiredBoneIndices = BoneContainer->GetBoneIndicesArray();
147 Цикл — for (int32 Iter = 0; Iter < RequiredBoneIndices.Num(); ++Iter)
149   Объявляет — const int32 BoneIndex = RequiredBoneIndices[Iter];
150   Если (Bones[BoneIndex].ContainsNaN())
152     Возвращает true
156 Возвращает false
```

<a id="sym-1315996"></a>

## FMeshPose::IsNormalized

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 159 · function

```
bool FMeshPose::IsNormalized() const
```

AST · строки 159–173

```
161 Объявляет — const TArray<FBoneIndexType> & RequiredBoneIndices = BoneContainer->GetBoneIndicesArray();
162 Цикл — for (int32 Iter = 0; Iter < RequiredBoneIndices.Num(); ++Iter)
164   Объявляет — int32 BoneIndex = RequiredBoneIndices[Iter];
165   Объявляет — const FTransform& Trans = Bones[BoneIndex];
166   Если (!Bones[BoneIndex].IsRotationNormalized())
168     Возвращает false
172 Возвращает true
```

<a id="sym-1315997"></a>

## ExtractTransformForKey

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 175 · function

```
FTransform ExtractTransformForKey(int32 Key,const FRawAnimSequenceTrack & TrackToExtract)
```

AST · строки 175–191

```
177 Объявляет — static const FVector DefaultScale3D = FVector(1.f);
178 Объявляет — const bool bHasScaleKey = TrackToExtract.ScaleKeys.Num() > 0;
180 Объявляет — const int32 PosKeyIndex = FMath::Min(Key, TrackToExtract.PosKeys.Num() - 1);
181 Объявляет — const int32 RotKeyIndex = FMath::Min(Key, TrackToExtract.RotKeys.Num() - 1);
182 Если (bHasScaleKey)
184   Объявляет — const int32 ScaleKeyIndex = FMath::Min(Key, TrackToExtract.ScaleKeys.Num() - 1);
185   Возвращает FTransform(FQuat(TrackToExtract.RotKeys[RotKeyIndex]), FVector(TrackToExtract.PosKeys[PosKeyIndex]), FVector(TrackToExtract.ScaleKeys[ScaleKeyIndex]))
187 Иначе
189   Возвращает FTransform(FQuat(TrackToExtract.RotKeys[RotKeyIndex]), FVector(TrackToExtract.PosKeys[PosKeyIndex]), FVector(DefaultScale3D))
```

<a id="sym-1315998"></a>

## BuildPoseFromRawDataInternal

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 194 · function

```
void BuildPoseFromRawDataInternal(const TArray<FRawAnimSequenceTrack> & InAnimationData,const TArray<struct FTrackToSkeletonMap> & TrackToSkeletonMapTable,FCompactPose & InOutPose,int32 KeyIndex1,int32 KeyIndex2,float Alpha,float TimePerKey,const TMap<int32,const FTransformCurve * > * AdditiveBoneTransformCurves)
```

AST · строки 194–314

```
196 Объявляет — const int32 NumTracks = InAnimationData.Num();
197 Объявляет — const FBoneContainer& RequiredBones = InOutPose.GetBoneContainer();
199 Объявляет — TArray<UE::Anim::Retargeting::FRetargetTracking>& RetargetTracking = UE::Anim::FBuildRawPoseScratchArea::Get().RetargetTracking;
200 Вызывает RetargetTracking.Reset(NumTracks)
202 Объявляет — TArray<FVirtualBoneCompactPoseData>& VBCompactPoseData = UE::Anim::FBuildRawPoseScratchArea::Get().VirtualBoneCompactPoseData;
203 Записывает в VBCompactPoseData значение RequiredBones.GetVirtualBoneCompactPoseData()
205 Объявляет — FCompactPose Key2Pose;
206 Если (bInterpolateT)
208   Вызывает Key2Pose.CopyBonesFrom(InOutPose)
211 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; TrackIndex++)
213   Объявляет — const int32 SkeletonBoneIndex = TrackToSkeletonMapTable[TrackIndex].BoneTreeIndex;
215   Если ((SkeletonBoneIndex != INDEX_NONE) && (SkeletonBoneIndex < MAX_BONES))
217     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonIndex(SkeletonBoneIndex);
218     Если (PoseBoneIndex != INDEX_NONE)
220       Цикл — for (int32 Idx = 0; Idx < VBCompactPoseData.Num(); ++Idx)
222         Объявляет — FVirtualBoneCompactPoseData& VB = VBCompactPoseData[Idx];
223         Если (PoseBoneIndex == VB.VBIndex)
226           Вызывает VBCompactPoseData.RemoveAtSwap(Idx, EAllowShrinking::No)
227           Выходит из ближайшего цикла или switch — break;
232       Объявляет — const FRawAnimSequenceTrack& TrackToExtract = InAnimationData[TrackIndex];
234       Объявляет — const FTransformCurve* const * AdditiveBoneTransformCurve = AdditiveBoneTransformCurves ? AdditiveBoneTransformCurves->Find(SkeletonBoneIndex) : nullptr;
237       Если (TrackToExtract.PosKeys.Num() == 0 || TrackToExtract.RotKeys.Num() == 0)
239         Вызывает InOutPose[PoseBoneIndex].SetIdentity()
241         Если (bInterpolateT)
243           Вызывает Key2Pose[PoseBoneIndex].SetIdentity()
246       Иначе
248         Записывает в InOutPose[PoseBoneIndex] значение ExtractTransformForKey(KeyIndex1, TrackToExtract)
250         Если (bInterpolateT)
252           Записывает в Key2Pose[PoseBoneIndex] значение ExtractTransformForKey(KeyIndex2, TrackToExtract)
256         Если (AdditiveBoneTransformCurve)
258           Объявляет — const FTransform PoseOneAdditive = (*AdditiveBoneTransformCurve)->Evaluate(KeyIndex1 * TimePerKey, 1.f);
259           Объявляет — const FTransform PoseOneLocalTransform = InOutPose[PoseBoneIndex];
260           Вызывает InOutPose[PoseBoneIndex].SetRotation(PoseOneLocalTransform.GetRotation() * PoseOneAdditive.GetRotation())
261           Вызывает InOutPose[PoseBoneIndex].SetTranslation(PoseOneLocalTransform.TransformPosition(PoseOneAdditive.GetTranslation()))
262           Вызывает InOutPose[PoseBoneIndex].SetScale3D(PoseOneLocalTransform.GetScale3D() * PoseOneAdditive.GetScale3D())
264           Если (bInterpolateT)
266             Объявляет — const FTransform PoseTwoAdditive = (*AdditiveBoneTransformCurve)->Evaluate(KeyIndex2 * TimePerKey, 1.f);
267             Объявляет — const FTransform PoseTwoLocalTransform = Key2Pose[PoseBoneIndex];
268             Вызывает Key2Pose[PoseBoneIndex].SetRotation(PoseTwoLocalTransform.GetRotation() * PoseTwoAdditive.GetRotation())
269             Вызывает Key2Pose[PoseBoneIndex].SetTranslation(PoseTwoLocalTransform.TransformPosition(PoseTwoAdditive.GetTranslation()))
270             Вызывает Key2Pose[PoseBoneIndex].SetScale3D(PoseTwoLocalTransform.GetScale3D() * PoseTwoAdditive.GetScale3D())
275       Вызывает RetargetTracking.Add(UE::Anim::Retargeting::FRetargetTracking(PoseBoneIndex, SkeletonBoneIndex))
281 Если (VBCompactPoseData.Num() > 0)
283   Объявляет — FCSPose<FCompactPose> CSPose1;
284   Вызывает CSPose1.InitPose(InOutPose)
286   Объявляет — FCSPose<FCompactPose> CSPose2;
287   Если (bInterpolateT)
289     Вызывает CSPose2.InitPose(Key2Pose)
292   Перебор — for (FVirtualBoneCompactPoseData& VB : VBCompactPoseData)
294     Объявляет — FTransform Source = CSPose1.GetComponentSpaceTransform(VB.SourceIndex);
295     Объявляет — FTransform Target = CSPose1.GetComponentSpaceTransform(VB.TargetIndex);
296     Записывает в InOutPose[VB.VBIndex] значение Target.GetRelativeTransform(Source)
298     Если (bInterpolateT)
300       Объявляет — FTransform Source2 = CSPose2.GetComponentSpaceTransform(VB.SourceIndex);
301       Объявляет — FTransform Target2 = CSPose2.GetComponentSpaceTransform(VB.TargetIndex);
302       Записывает в Key2Pose[VB.VBIndex] значение Target2.GetRelativeTransform(Source2)
307 Если (bInterpolateT)
309   Перебор — for (FCompactPoseBoneIndex BoneIndex : InOutPose.ForEachBoneIndex())
311     Вызывает InOutPose[BoneIndex].Blend(InOutPose[BoneIndex], Key2Pose[BoneIndex], Alpha)
```

<a id="sym-1315999"></a>

## BuildPoseFromRawData

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 316 · function

```
void BuildPoseFromRawData(const TArray<FRawAnimSequenceTrack> & InAnimationData,const TArray<struct FTrackToSkeletonMap> & TrackToSkeletonMapTable,FCompactPose & InOutPose,float InTime,EAnimInterpolationType Interpolation,int32 NumFrames,float SequenceLength,FName RetargetSource,const TMap<int32,const FTransformCurve * > * AdditiveBoneTransformCurves)
```

AST с фрагментами · строки 316–336

```
328 Объявляет — USkeleton* MySkeleton = InOutPose.GetBoneContainer().GetSkeletonAsset();
329 Если (MySkeleton)
331   Объявляет — const TArray<FTransform>& RetargetTransforms = MySkeleton->GetRefLocalPoses(RetargetSource);
332   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BuildPoseFromRawData(InAnimationData, TrackToSkeletonMapTable, InOutPose, InTime, Interpolation, NumFrames, SequenceLength, RetargetSource, RetargetTransforms, AdditiveBoneTransformCurves);
334   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1316000"></a>

## BuildPoseFromRawData

Source/Runtime/Engine/Private/Animation/BonePose.cpp, строка 338 · function

```
void BuildPoseFromRawData(const TArray<FRawAnimSequenceTrack> & InAnimationData,const TArray<struct FTrackToSkeletonMap> & TrackToSkeletonMapTable,FCompactPose & InOutPose,float InTime,EAnimInterpolationType Interpolation,int32 NumFrames,float SequenceLength,FName SourceName,const TArray<FTransform> & RetargetTransforms,const TMap<int32,const FTransformCurve * > * AdditiveBoneTransformCurves)
```

AST с фрагментами · строки 338–399

```
351 Объявляет — int32 KeyIndex1, KeyIndex2;
352 Объявляет — float Alpha;
353 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimationRuntime::GetKeyIndicesFromTime(KeyIndex1, KeyIndex2, Alpha, InTime, NumFrames, SequenceLength);
355 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Interpolation == EAnimInterpolationType::Step)
359 Записывает в Alpha значение 0.f
362 Объявляет — bool bInterpolate = true;
364 Если (Alpha < UE_KINDA_SMALL_NUMBER)
366   Записывает в Alpha значение 0.f
367   Записывает в bInterpolate значение false
369 Иначе
369   Если (Alpha > 1.f - UE_KINDA_SMALL_NUMBER)
371     Записывает в bInterpolate значение false
372     Записывает в KeyIndex1 значение KeyIndex2
375 Объявляет — const float TimePerFrame = SequenceLength / (float)FMath::Max(NumFrames - 1, 1);
377 Если (bInterpolate)
379   Вызывает BuildPoseFromRawDataInternal<true>(InAnimationData, TrackToSkeletonMapTable, InOutPose, KeyIndex1, KeyIndex2, Alpha, TimePerFrame, AdditiveBoneTransformCurves)
381 Иначе
383   Вызывает BuildPoseFromRawDataInternal<false>(InAnimationData, TrackToSkeletonMapTable, InOutPose, KeyIndex1, KeyIndex2, Alpha, TimePerFrame, AdditiveBoneTransformCurves)
386 Объявляет — const FBoneContainer& RequiredBones = InOutPose.GetBoneContainer();
387 Объявляет — const bool bDisableRetargeting = RequiredBones.GetDisableRetargeting();
389 Если (!bDisableRetargeting)
391   Объявляет — const TArray<UE::Anim::Retargeting::FRetargetTracking>& RetargetTracking = UE::Anim::FBuildRawPoseScratchArea::Get().RetargetTracking;
393   Объявляет — const USkeleton* Skeleton = RequiredBones.GetSkeletonAsset();
394   Перебор — for (const UE::Anim::Retargeting::FRetargetTracking& RT : RetargetTracking)
396     Вызывает FAnimationRuntime::RetargetBoneTransform(Skeleton, SourceName, RetargetTransforms, InOutPose[RT.PoseBoneIndex], RT.SkeletonBoneIndex, RT.PoseBoneIndex, RequiredBones, false)
```

