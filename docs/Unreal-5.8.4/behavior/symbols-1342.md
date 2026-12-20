# Записи 1341001–1342000

[По модулям](README.md) · [Предыдущий том](symbols-1341.md) · [Следующий том](symbols-1343.md)

<a id="sym-1341001"></a>

## FMaterialPSOPrecacheCollectionTask::DoTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 116 · prototype

```
void FMaterialPSOPrecacheCollectionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341036)

<a id="sym-1341002"></a>

## FMaterialPSOPrecacheCollectionTask::CollectPrecacheDataAndStartCompiles

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 117 · prototype

```
FPSOPrecacheRequestResultArray FMaterialPSOPrecacheCollectionTask::CollectPrecacheDataAndStartCompiles(const FMaterialPSOPrecacheParams & PrecacheParams,uint32 LifecycleID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341035)

<a id="sym-1341003"></a>

## FMaterialPSOPrecacheCollectionTask::~FMaterialPSOPrecacheCollectionTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 119 · function

```
FMaterialPSOPrecacheCollectionTask::~FMaterialPSOPrecacheCollectionTask()
```

AST · строки 119–122

```
120 Пустое тело функции.
```

<a id="sym-1341004"></a>

## FMaterialPSOPrecacheCollectionTask::GetSubsequentsMode

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 131 · function

```
ESubsequentsMode::Type FMaterialPSOPrecacheCollectionTask::GetSubsequentsMode()
```

AST · строки 131–131

```
131 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1341005"></a>

## FMaterialPSOPrecacheCollectionTask::GetDesiredThread

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 132 · function

```
ENamedThreads::Type FMaterialPSOPrecacheCollectionTask::GetDesiredThread()
```

AST · строки 132–132

```
132 Возвращает ENamedThreads::AnyBackgroundThreadNormalTask
```

<a id="sym-1341006"></a>

## FMaterialPSOPrecacheCollectionTask::GetStatId

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 133 · function

```
TStatId FMaterialPSOPrecacheCollectionTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает TStatId()
```

<a id="sym-1341007"></a>

## FShaderMapPreloadTask::FShaderMapPreloadTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 140 · function

```
FShaderMapPreloadTask::FShaderMapPreloadTask(TStrongObjectPtr<UMaterialInterface> * InMaterialInterface,FMaterialShaderMap * InMaterialShaderMap,FGraphEventRef InShaderPreloadEvents)
```

AST · строки 140–148

```
144 Инициализирует — : MaterialInterface(InMaterialInterface) , MaterialShaderMap(InMaterialShaderMap) , ShaderPreloadEvents(InShaderPreloadEvents)
147 Пустое тело функции.
```

<a id="sym-1341008"></a>

## FShaderMapPreloadTask::DoTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 150 · prototype

```
void FShaderMapPreloadTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341037)

<a id="sym-1341009"></a>

## FShaderMapPreloadTask::GetSubsequentsMode

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 152 · function

```
ESubsequentsMode::Type FShaderMapPreloadTask::GetSubsequentsMode()
```

AST · строки 152–152

```
152 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1341010"></a>

## FShaderMapPreloadTask::GetDesiredThread

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 153 · function

```
ENamedThreads::Type FShaderMapPreloadTask::GetDesiredThread()
```

AST · строки 153–153

```
153 Возвращает ENamedThreads::AnyBackgroundThreadNormalTask
```

<a id="sym-1341011"></a>

## FShaderMapPreloadTask::GetStatId

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 154 · function

```
TStatId FShaderMapPreloadTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает TStatId()
```

<a id="sym-1341012"></a>

## FShaderPreloadCollectionTask::FShaderPreloadCollectionTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 165 · function

```
FShaderPreloadCollectionTask::FShaderPreloadCollectionTask(TStrongObjectPtr<UMaterialInterface> * InMaterialInterface,const FMaterialPSOPrecacheParams & InPrecacheParams,FGraphEventRef InShaderPreloadEvents)
```

AST · строки 165–173

```
169 Инициализирует — : MaterialInterface(InMaterialInterface) , PrecacheParams(InPrecacheParams) , ShaderPreloadEvents(InShaderPreloadEvents)
172 Пустое тело функции.
```

<a id="sym-1341013"></a>

## FShaderPreloadCollectionTask::DoTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 175 · prototype

```
void FShaderPreloadCollectionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341038)

<a id="sym-1341014"></a>

## FShaderPreloadCollectionTask::GetSubsequentsMode

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 177 · function

```
ESubsequentsMode::Type FShaderPreloadCollectionTask::GetSubsequentsMode()
```

AST · строки 177–177

```
177 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1341015"></a>

## FShaderPreloadCollectionTask::GetDesiredThread

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 178 · function

```
ENamedThreads::Type FShaderPreloadCollectionTask::GetDesiredThread()
```

AST · строки 178–178

```
178 Возвращает ENamedThreads::AnyBackgroundThreadNormalTask
```

<a id="sym-1341016"></a>

## FShaderPreloadCollectionTask::GetStatId

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 179 · function

```
TStatId FShaderPreloadCollectionTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает TStatId()
```

<a id="sym-1341017"></a>

## FMaterialPSORequestManager::PrecachePSOs

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 197 · function

```
FMaterialPSOPrecacheRequestID FMaterialPSORequestManager::PrecachePSOs(const FMaterialPSOPrecacheParams & Params,EPSOPrecachePriority Priority,FGraphEventArray & OutGraphEvents)
```

AST · строки 197–325

```
199 Вызывает LLM_SCOPE(ELLMTag::PSO)
200 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
201 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
202 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
203 Объявляет — FMaterialPSOPrecacheRequestID RequestID = INDEX_NONE;
206 Вызывает check(Priority == EPSOPrecachePriority::Medium || Priority == EPSOPrecachePriority::High)
208 Если (GetPSOPrecacheMode() == EPSOPrecacheMode::PreloadShader)
210   Вызывает PreloadShaders(Params, OutGraphEvents)
212 Иначе
216   Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
217   Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
218   Если (FindResult != nullptr && FindResult->State == EState::Completed)
220     Возвращает RequestID
227   Объявляет — bool bUseBackgroundTask = GPSOUseBackgroundThreadForCollection && FApp::ShouldUseThreadingForPerformance() && !GIsEditor;
229   Объявляет — FGraphEventRef CollectionGraphEvent;
233   Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
235   Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
236   Если (FindResult != nullptr)
239     Объявляет — bool bBoostPriority = (Priority == EPSOPrecachePriority::High && FindResult->Priority != Priority);
240     Вызывает CheckCompilingPSOs(*FindResult, bBoostPriority)
241     Если (FindResult->State != EState::Completed)
246       Если (FindResult->CollectionGraphEvent)
248         Вызывает OutGraphEvents.Add(FindResult->CollectionGraphEvent)
250       Иначе
252         Перебор — for (FPSOPrecacheRequestResult& Result : FindResult->ActivePSOPrecacheRequests)
254           Вызывает OutGraphEvents.Add(Result.AsyncCompileEvent)
257       Записывает в RequestID значение FindResult->RequestID
260     Возвращает RequestID
262   Иначе
265     Записывает в RequestID значение MaterialPSORequests.Add(Params)
268     Объявляет — FPrecacheData PrecacheData;
269     Записывает в PrecacheData.State значение EState::Collecting
270     Записывает в PrecacheData.RequestID значение RequestID
271     Записывает в PrecacheData.Priority значение Priority
272     Если (bUseBackgroundTask)
274       Записывает в CollectionGraphEvent значение FGraphEvent::CreateGraphEvent()
275       Записывает в PrecacheData.CollectionGraphEvent значение CollectionGraphEvent
278       Объявляет — uint32 RequestLifecycleID = LifecycleID;
279       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [this, Params, RequestLifecycleID, RequestID] { MarkCompilationComplete(Params, RequestLifecycleID, RequestID); }, TStatId{}, CollectionGraphEvent )
287     Вызывает MaterialPSORequestData.Add(Params, PrecacheData)
291   Если (bUseBackgroundTask)
294     Объявляет — TStrongObjectPtr<UMaterialInterface> MaterialInterface(Params.Material->GetMaterialInterface());
296     Объявляет — FGraphEventArray Prereqs;
298     Вызывает TGraphTask<FMaterialPSOPrecacheCollectionTask>::CreateTask(&Prereqs).ConstructAndDispatchWhenReady(MaterialInterface, Params, CollectionGraphEvent, LifecycleID)
301     Вызывает OutGraphEvents.Add(CollectionGraphEvent)
303   Иначе
309     Объявляет — FPSOPrecacheRequestResultArray PrecacheResults = FMaterialPSOPrecacheCollectionTask::CollectPrecacheDataAndStartCompiles(Params, LifecycleID);
312     Перебор — for (FPSOPrecacheRequestResult& Result : PrecacheResults)
314       Вызывает check(Result.IsValid())
317       Если (Result.AsyncCompileEvent)
319         Вызывает OutGraphEvents.Add(Result.AsyncCompileEvent)
324 Возвращает RequestID
```

<a id="sym-1341018"></a>

## FMaterialPSORequestManager::PrecachePSOs::__anonaaa0f7b40102

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 281 · function

```
FMaterialPSORequestManager::PrecachePSOs::__anonaaa0f7b40102
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this, Params, RequestLifecycleID, RequestID]
282 Вызывает MarkCompilationComplete(Params, RequestLifecycleID, RequestID)
```

<a id="sym-1341019"></a>

## FMaterialPSORequestManager::PreloadShaders

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 327 · function

```
void FMaterialPSORequestManager::PreloadShaders(const FMaterialPSOPrecacheParams & Params,FGraphEventArray & OutGraphEvents)
```

AST · строки 327–347

```
329 Вызывает LLM_SCOPE(ELLMTag::PSO)
331 Если (!IsPSOShaderPreloadingEnabled())
333   Завершает вызов без значения
337 Объявляет — TStrongObjectPtr<UMaterialInterface>* MaterialInterface = new TStrongObjectPtr<UMaterialInterface>(Params.Material->GetMaterialInterface());
338 Объявляет — FMaterialShaderMap* MaterialShaderMap = Params.Material->GetGameThreadShaderMap();
340 Объявляет — FGraphEventRef ShadersPreloadedEvent = FGraphEvent::CreateGraphEvent();
341 Вызывает TGraphTask<FShaderPreloadCollectionTask>::CreateTask().ConstructAndDispatchWhenReady(MaterialInterface, Params, ShadersPreloadedEvent)
343 Объявляет — FGraphEventArray Prereqs = { ShadersPreloadedEvent };
344 Вызывает TGraphTask<FMaterialInterfaceReleaseTask>::CreateTask(&Prereqs).ConstructAndDispatchWhenReady(MaterialInterface)
346 Вызывает OutGraphEvents.Add(ShadersPreloadedEvent)
```

<a id="sym-1341020"></a>

## FMaterialPSORequestManager::PreloadShaderMap

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 349 · function

```
void FMaterialPSORequestManager::PreloadShaderMap(const FMaterial * Material,FGraphEventArray & OutGraphEvents)
```

AST · строки 349–368

```
351 Вызывает LLM_SCOPE(ELLMTag::PSO)
353 Если (!IsPSOShaderPreloadingEnabled())
355   Завершает вызов без значения
359 Объявляет — TStrongObjectPtr<UMaterialInterface>* MaterialInterface = new TStrongObjectPtr<UMaterialInterface>(Material->GetMaterialInterface());
360 Объявляет — FMaterialShaderMap* MaterialShaderMap = Material->GetGameThreadShaderMap();
362 Объявляет — FGraphEventRef ShadersPreloadedEvent = FGraphEvent::CreateGraphEvent();
363 Вызывает TGraphTask<FShaderMapPreloadTask>::CreateTask().ConstructAndDispatchWhenReady(MaterialInterface, MaterialShaderMap, ShadersPreloadedEvent)
364 Объявляет — FGraphEventArray Prereqs = { ShadersPreloadedEvent };
365 Вызывает TGraphTask<FMaterialInterfaceReleaseTask>::CreateTask(&Prereqs).ConstructAndDispatchWhenReady(MaterialInterface)
367 Вызывает OutGraphEvents.Add(ShadersPreloadedEvent)
```

<a id="sym-1341021"></a>

## FMaterialPSORequestManager::MarkCollectionComplete

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 370 · function

```
void FMaterialPSORequestManager::MarkCollectionComplete(const FMaterialPSOPrecacheParams & Params,const FPSOPrecacheDataArray & PrecacheData,const FPSOPrecacheRequestResultArray & PrecacheRequestResults,uint32 RequestLifecycleID)
```

AST · строки 370–419

```
372 Вызывает LLM_SCOPE(ELLMTag::PSO)
373 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
374 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
375 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
376 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
379 Если (RequestLifecycleID != LifecycleID)
381   Завершает вызов без значения
384 Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
385 Вызывает check(FindResult->State == EState::Collecting)
386 Вызывает check(FindResult->ActivePSOPrecacheRequests.IsEmpty())
387 Перебор — for (const FPSOPrecacheRequestResult& RequestResult : PrecacheRequestResults)
389   Если (RequestResult.AsyncCompileEvent)
391     Вызывает FindResult->ActivePSOPrecacheRequests.Add(RequestResult)
393   Иначе
395     Вызывает FindResult->CachedPSOPrecacheRequests.Add(RequestResult.RequestID)
398 Ветка препроцессора — #if PSO_PRECACHING_TRACKING
399   Записывает в FindResult->PSOPrecachaData значение PrecacheData
400   Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
401     Вызывает AddTrackedMaterialData(Params, PrecacheData)
406 Записывает в FindResult->State значение FindResult->ActivePSOPrecacheRequests.IsEmpty() ? EState::Completed : EState::Compiling
409 Если (FindResult->State == EState::Completed)
411   Записывает в FindResult->CollectionGraphEvent значение nullptr
415 Если (FindResult->Priority >= EPSOPrecachePriority::High)
417   Вызывает CheckCompilingPSOs(*FindResult, true /*bBoostPriority*/)
```

<a id="sym-1341022"></a>

## FMaterialPSORequestManager::ReleaseMaterialPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 421 · function

```
void FMaterialPSORequestManager::ReleaseMaterialPrecacheData(FMaterialPSOPrecacheRequestID MaterialPSORequestID)
```

AST · строки 421–465

```
423 Вызывает LLM_SCOPE(ELLMTag::PSO)
424 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
425 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
426 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
427 Вызывает check(MaterialPSORequestID != INDEX_NONE)
429 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
430 Если ((int32)MaterialPSORequestID >= MaterialPSORequests.Num())
432   Завершает вызов без значения
435 Объявляет — const FMaterialPSOPrecacheParams& Params = MaterialPSORequests[MaterialPSORequestID];
437 Если (GPSOPrecacheKeepInMemoryForActiveMaterials)
439   Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
440   Вызывает check(FindResult && FindResult->State != EState::Collecting)
441   Если (FindResult)
443     Если (FindResult->State == EState::Compiling)
445       Вызывает check(!FindResult->ActivePSOPrecacheRequests.IsEmpty())
448       Перебор — for (const FPSOPrecacheRequestResult& RequestResult : FindResult->ActivePSOPrecacheRequests)
450         Вызывает PipelineStateCache::ReleasePrecachedPSO(RequestResult.RequestID)
455     Перебор — for (const FPSOPrecacheRequestID& RequestID : FindResult->CachedPSOPrecacheRequests)
457       Вызывает PipelineStateCache::ReleasePrecachedPSO(RequestID)
463 Вызывает verify(MaterialPSORequestData.Remove(Params) == 1)
464 Записывает в MaterialPSORequests[MaterialPSORequestID] значение FMaterialPSOPrecacheParams()
```

<a id="sym-1341023"></a>

## FMaterialPSORequestManager::GetPrecacheCompletePrereq

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 467 · function

```
FGraphEventArray FMaterialPSORequestManager::GetPrecacheCompletePrereq(FMaterialPSOPrecacheRequestID MaterialPSORequestID)
```

AST · строки 467–494

```
469 Объявляет — FGraphEventArray FoundEvents;
470 Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
472 Если (MaterialPSORequests.IsValidIndex(MaterialPSORequestID))
474   Объявляет — const FMaterialPSOPrecacheParams& Params = MaterialPSORequests[MaterialPSORequestID];
475   Если (FPrecacheData* FindResult = MaterialPSORequestData.Find(Params))
477     Если (FindResult->State != EState::Completed)
479       Если (!FindResult->CollectionGraphEvent.IsValid())
481         Цикл — for (int32 Index = 0; Index < FindResult->ActivePSOPrecacheRequests.Num(); ++Index)
483           Вызывает FoundEvents.Add(FindResult->ActivePSOPrecacheRequests[Index].AsyncCompileEvent)
486       Иначе
488         Вызывает FoundEvents.Add(FindResult->CollectionGraphEvent)
493 Возвращает FoundEvents
```

<a id="sym-1341024"></a>

## FMaterialPSORequestManager::BoostPriority

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 497 · function

```
void FMaterialPSORequestManager::BoostPriority(EPSOPrecachePriority NewPri,FMaterialPSOPrecacheRequestID MaterialPSORequestID)
```

AST · строки 497–530

```
499 Вызывает LLM_SCOPE(ELLMTag::PSO)
500 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
501 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
502 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
503 Вызывает check(MaterialPSORequestID != INDEX_NONE)
506 Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
508 Если (MaterialPSORequestID >= (uint32)MaterialPSORequests.Num())
510   Завершает вызов без значения
513 Объявляет — const FMaterialPSOPrecacheParams& Params = MaterialPSORequests[MaterialPSORequestID];
514 Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
517 Если (FindResult == nullptr || NewPri <= FindResult->Priority || FindResult->State == EState::Completed)
519   Завершает вызов без значения
523 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
524 Объявляет — const FMaterialPSOPrecacheParams& Params = MaterialPSORequests[MaterialPSORequestID];
525 Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
526 Вызывает check(FindResult)
527 Записывает в FindResult->Priority значение NewPri
529 Вызывает CheckCompilingPSOs(*FindResult, true /*bBoostPriority*/)
```

<a id="sym-1341025"></a>

## FMaterialPSORequestManager::ClearMaterialPSORequests

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 532 · function

```
void FMaterialPSORequestManager::ClearMaterialPSORequests()
```

AST · строки 532–578

```
534 Вызывает LLM_SCOPE(ELLMTag::PSO)
535 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
536 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
537 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
538 Вызывает check(IsInGameThread())
540 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
543 Операция — LifecycleID++
545 Объявляет — TSet<FMaterial*> Materials;
546 Перебор — for (auto Iter : MaterialPSORequestData)
549   Объявляет — FMaterialPSOPrecacheParams& Params = Iter.Key;
550   Если (Params.Material)
552     Вызывает Materials.Add(Params.Material)
555   Если (GPSOPrecacheKeepInMemoryForActiveMaterials)
558     Объявляет — FPrecacheData& PrecachData = Iter.Value;
559     Перебор — for (const FPSOPrecacheRequestResult& RequestResult : PrecachData.ActivePSOPrecacheRequests)
561       Вызывает PipelineStateCache::ReleasePrecachedPSO(RequestResult.RequestID)
563     Перебор — for (const FPSOPrecacheRequestID& RequestID : PrecachData.CachedPSOPrecacheRequests)
565       Вызывает PipelineStateCache::ReleasePrecachedPSO(RequestID)
570 Перебор — for (FMaterial* Material : Materials)
572   Вызывает Material->ClearPrecachedPSORequestIDs()
576 Вызывает MaterialPSORequests.Empty(MaterialPSORequests.Num())
577 Вызывает MaterialPSORequestData.Empty(MaterialPSORequestData.Num())
```

<a id="sym-1341026"></a>

## FMaterialPSORequestManager::GetLifecycleID

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 580 · function

```
uint32 FMaterialPSORequestManager::GetLifecycleID() const
```

AST · строки 580–580

```
580 Возвращает LifecycleID
```

<a id="sym-1341027"></a>

## FMaterialPSORequestManager::GetMaterialPSOPrecacheParams

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 584 · function

```
FMaterialPSOPrecacheParams FMaterialPSORequestManager::GetMaterialPSOPrecacheParams(FMaterialPSOPrecacheRequestID MaterialPSORequestID)
```

AST · строки 584–590

```
586 Вызывает check(MaterialPSORequestID != INDEX_NONE)
588 Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
589 Возвращает MaterialPSORequests[MaterialPSORequestID]
```

<a id="sym-1341028"></a>

## FMaterialPSORequestManager::GetMaterialPSOPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 592 · function

```
FPSOPrecacheDataArray FMaterialPSORequestManager::GetMaterialPSOPrecacheData(FMaterialPSOPrecacheRequestID MaterialPSORequestID)
```

AST · строки 592–608

```
594 Вызывает check(MaterialPSORequestID != INDEX_NONE)
596 Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
597 Объявляет — const FMaterialPSOPrecacheParams& Params = MaterialPSORequests[MaterialPSORequestID];
598 Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
599 Вызывает check(FindResult)
602 Если (FindResult->State == EState::Collecting)
604   Объявляет — int i = 0;
607 Возвращает FindResult->PSOPrecachaData
```

<a id="sym-1341029"></a>

## FMaterialPSORequestManager::GetCompileTime

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 610 · function

```
uint64 FMaterialPSORequestManager::GetCompileTime(const TCHAR * InPassName,const TCHAR * InVertexFactoryName)
```

AST · строки 610–632

```
612 Объявляет — uint64 TotalCompileTime = 0;
613 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
614   Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
616   Объявляет — EShadingPath ShadingPath = GetFeatureLevelShadingPath(GMaxRHIFeatureLevel);
617   Перебор — for (auto Iter : TrackingMaterialPSORequestData)
619     Объявляет — uint64 PSOPrecacheHash = Iter.Key;
620     Объявляет — const FTrackingMaterialPSOPrecacheParams& PrecacheParams = Iter.Value;
621     Объявляет — const TCHAR* PassName = FPSOCollectorCreateManager::GetName(ShadingPath, PrecacheParams.PSOCollectorIndex);
622     Объявляет — const TCHAR* VertexFactoryName = PrecacheParams.VertexFactoryData.VertexFactoryType ? PrecacheParams.VertexFactoryData.VertexFactoryType->GetName() : TEXT("None");
624     Если ((InPassName == nullptr || FCString::Stricmp(InPassName, PassName) == 0) && (InVertexFactoryName == nullptr || FCString::Stricmp(InVertexFactoryName, VertexFactoryName) == 0))
626       Объявляет — uint64 PSOCompilationTime = PipelineStateCache::GetPrecachePSOCompilationTime(PrecacheParams.bGraphics, PSOPrecacheHash);
627       Обновляет TotalCompileTime операцией += с PSOCompilationTime
631 Возвращает TotalCompileTime
```

<a id="sym-1341030"></a>

## FMaterialPSORequestManager::DumpPSOPrecacheMaterialStats

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 634 · function

```
void FMaterialPSORequestManager::DumpPSOPrecacheMaterialStats()
```

AST · строки 634–770

```
636 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
637   Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
639   Объявляет — EShadingPath ShadingPath = GetFeatureLevelShadingPath(GMaxRHIFeatureLevel);
641   Операция — struct FEntry { FString MaterialName; FString VertexFactoryName; FString PassName; uint32 CustomDefaultDeclarationPSOPrecacheHash; FPSOPrecacheParams PrecachePSOParams; bool bUsed; bool bGraphics; bool bRequired; uint64 PSOPrecacheHash; float PSOCompilationTime; }
655   Объявляет — TArray<FPSOPrecacheParams> AllPSOPrecacheParams;
656   Объявляет — TArray<FRHIVertexDeclaration*> AllCustomVertexDeclerations;
657   Объявляет — TArray<FEntry> Entries;
658   Перебор — for (auto Iter : TrackingMaterialPSORequestData)
660     Объявляет — uint64 PSOPrecacheHash = Iter.Key;
661     Объявляет — const FTrackingMaterialPSOPrecacheParams& PrecacheParams = Iter.Value;
663     Объявляет — bool bUsed = PSOCollectorStats::GetFullPSOPrecacheStatsCollector().IsUsed(PSOPrecacheHash);
664     Объявляет — const TCHAR* PassName = FPSOCollectorCreateManager::GetName(ShadingPath, PrecacheParams.PSOCollectorIndex);
665     Объявляет — uint64 PSOCompilationTime = PipelineStateCache::GetPrecachePSOCompilationTime(PrecacheParams.bGraphics, PSOPrecacheHash);
667     Объявляет — FEntry& NewEntry = Entries.AddDefaulted_GetRef();
668     Записывает в NewEntry.MaterialName значение PrecacheParams.MaterialName
669     Записывает в NewEntry.VertexFactoryName значение PrecacheParams.VertexFactoryData.VertexFactoryType ? PrecacheParams.VertexFactoryData.VertexFactoryType->GetName() : TEXT("None")
670     Записывает в NewEntry.PassName значение PassName != nullptr ? PassName : TEXT("None")
671     Записывает в NewEntry.CustomDefaultDeclarationPSOPrecacheHash значение PrecacheParams.VertexFactoryData.CustomDefaultVertexDeclaration != nullptr ? PrecacheParams.VertexFactoryData.CustomDefaultVertexDeclaration->GetPrecachePSOHash() : 0
672     Записывает в NewEntry.PrecachePSOParams значение PrecacheParams.PrecachePSOParams
673     Записывает в NewEntry.bUsed значение bUsed
674     Записывает в NewEntry.bGraphics значение PrecacheParams.bGraphics
675     Записывает в NewEntry.bRequired значение PrecacheParams.bRequired
676     Записывает в NewEntry.PSOPrecacheHash значение PSOPrecacheHash
677     Записывает в NewEntry.PSOCompilationTime значение FPlatformTime::ToMilliseconds64(PSOCompilationTime)
679     Вызывает AllPSOPrecacheParams.AddUnique(PrecacheParams.PrecachePSOParams)
680     Вызывает AllCustomVertexDeclerations.AddUnique(PrecacheParams.VertexFactoryData.CustomDefaultVertexDeclaration)
683   Вызывает Algo::Sort(Entries, [](FEntry& LHS, FEntry& RHS) { if (LHS.MaterialName != RHS.MaterialName) { return LHS.MaterialName < RHS.MaterialName; } if (LHS.VertexFactoryName != RHS.VertexFactoryName) { return LHS.VertexFactoryName < RHS.VertexFactoryName; } if (LHS.PassName != RHS.PassName) { return LHS.PassName < RHS.PassName; } return LHS.PrecachePSOParams.Data < RHS.PrecachePSOParams.Data; })
704   Объявляет — const FString Filename = FString::Printf(TEXT("%sPSOPrecacheMaterialStats-%s.csv"), *FPaths::ProfilingDir(), *FDateTime::Now().ToString());
705   Объявляет — FArchive* CSVFile = IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead);
706   Если (CSVFile != nullptr)
708     Объявляет — FString Header(TEXT("Material,VertexFactory,MeshPass,PrecachePSOParams,Used,Type,Required,PSOCompilationTime,CustomVertexDeclarationHash,PSOPrecacheHash\n"));
709     Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Header), Header.Len())
710     Перебор — for (FEntry Entry : Entries)
712       Объявляет — FString Row = FString::Printf(TEXT("%s,%s,%s,%lld,%s,%s,%s,%.2f,%x,%llx\n"), *Entry.MaterialName, *Entry.VertexFactoryName, *Entry.PassName, Entry.PrecachePSOParams.Data, Entry.bUsed ? TEXT("Used") : TEXT("NotUsed"), Entry.bGraphics ? TEXT("Graphics") : TEXT("Compute"), Entry.bRequired ? TEXT("Yes") : TEXT("No"), Entry.PSOCompilationTime, Entry.CustomDefaultDeclarationPSOPrecacheHash, Entry.PSOPrecacheHash);
723       Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len())
726   Операция — delete CSVFile
727   Записывает в CSVFile значение nullptr
731   Объявляет — const FString Filename = FString::Printf(TEXT("%sPSOPrecacheCustomVertexDeclarations-%s.log"), *FPaths::ProfilingDir(), *FDateTime::Now().ToString());
732   Объявляет — FArchive* CSVFile = IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead);
733   Если (CSVFile != nullptr)
735     Перебор — for (FRHIVertexDeclaration* VertexDeclaration : AllCustomVertexDeclerations)
737       Если (VertexDeclaration == nullptr)
739         Переходит к следующей итерации — continue;
742       Объявляет — TStringBuilder<0> StringBuilder;
743       Вызывает StringBuilder.Appendf(TEXT("VertexDeclaration: %x\n"), VertexDeclaration->GetPrecachePSOHash())
745       Объявляет — FVertexDeclarationElementList Elements;
746       Если (VertexDeclaration->GetInitializer(Elements))
748         Перебор — for (FVertexElement& VertexElememt : Elements)
750           Вызывает StringBuilder.Appendf(TEXT("\tStreamIndex: %2d - Offset: %4d - Type: %2d - AttributeIndex: %2d - Stride: %4d - UseInstanceIndex: %d\n"), VertexElememt.StreamIndex, VertexElememt.Offset, VertexElememt.Type.GetValue(), VertexElememt.AttributeIndex, VertexElememt.Stride, VertexElememt.bUseInstanceIndex)
759       Вызывает StringBuilder.Append(TEXT("\n\n"))
761       Объявляет — FString Row = StringBuilder.ToString();
762       Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len())
766   Операция — delete CSVFile
767   Записывает в CSVFile значение nullptr
```

<a id="sym-1341031"></a>

## FMaterialPSORequestManager::DumpPSOPrecacheMaterialStats::__anonaaa0f7b40202

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 684 · function

```
FMaterialPSORequestManager::DumpPSOPrecacheMaterialStats::__anonaaa0f7b40202(FEntry& LHS, FEntry& RHS)
```

Лямбда AST · строки 684–701

```
683 Захват лямбды — []
685 Если (LHS.MaterialName != RHS.MaterialName)
687   Возвращает LHS.MaterialName < RHS.MaterialName
690 Если (LHS.VertexFactoryName != RHS.VertexFactoryName)
692   Возвращает LHS.VertexFactoryName < RHS.VertexFactoryName
695 Если (LHS.PassName != RHS.PassName)
697   Возвращает LHS.PassName < RHS.PassName
700 Возвращает LHS.PrecachePSOParams.Data < RHS.PrecachePSOParams.Data
```

<a id="sym-1341032"></a>

## FMaterialPSORequestManager::CheckCompilingPSOs

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 798 · function

```
bool FMaterialPSORequestManager::CheckCompilingPSOs(FPrecacheData & PrecacheData,bool bBoostPriority)
```

AST · строки 798–829

```
800 Вызывает check(PrecacheData.State != EState::Unknown)
803 Если (PrecacheData.State == EState::Compiling)
805   Цикл — for (int32 Index = 0; Index < PrecacheData.ActivePSOPrecacheRequests.Num(); ++Index)
807     Объявляет — FPSOPrecacheRequestResult& RequestResult = PrecacheData.ActivePSOPrecacheRequests[Index];
808     Если (!PipelineStateCache::IsPrecaching(RequestResult.RequestID))
810       Вызывает PrecacheData.CachedPSOPrecacheRequests.Add(RequestResult.RequestID)
811       Вызывает PrecacheData.ActivePSOPrecacheRequests.RemoveAtSwap(Index)
812       Операция — Index--
814     Иначе
814       Если (bBoostPriority)
816         Вызывает PipelineStateCache::BoostPrecachePriority(PrecacheData.Priority, RequestResult.RequestID)
820   Если (PrecacheData.ActivePSOPrecacheRequests.IsEmpty())
822     Записывает в PrecacheData.State значение EState::Completed
823     Записывает в PrecacheData.CollectionGraphEvent значение nullptr
828 Возвращает (PrecacheData.State != EState::Completed)
```

<a id="sym-1341033"></a>

## FMaterialPSORequestManager::MarkCompilationComplete

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 831 · function

```
void FMaterialPSORequestManager::MarkCompilationComplete(const FMaterialPSOPrecacheParams & Params,uint32 RequestLifecycleID,FMaterialPSOPrecacheRequestID RequestID)
```

AST · строки 831–843

```
833 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
834 Объявляет — FPrecacheData* FindResult = MaterialPSORequestData.Find(Params);
835 Если (FindResult && RequestLifecycleID == LifecycleID && RequestID == FindResult->RequestID)
837   Вызывает check(!FindResult->CollectionGraphEvent|| FindResult->CollectionGraphEvent->IsCompleted())
838   Вызывает verifyf(!CheckCompilingPSOs(*FindResult, false /*bBoostPriority*/), TEXT("CheckCompilingPSOs should not be active: EState=%d, ActivePSOPrecacheRequests.Num()=%d"), (int32)FindResult->State, FindResult->ActivePSOPrecacheRequests.Num())
```

<a id="sym-1341034"></a>

## FMaterialPSORequestManager::AddTrackedMaterialData

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 852 · function

```
void FMaterialPSORequestManager::AddTrackedMaterialData(const FMaterialPSOPrecacheParams & InParams,const FPSOPrecacheDataArray & PrecacheDataArray)
```

AST · строки 852–880

```
854 Перебор — for (const FPSOPrecacheData& PrecacheData : PrecacheDataArray)
857   Объявляет — uint64 PSOPrecacheHash = 0;
858   Если (PrecacheData.Type == FPSOPrecacheData::EType::Graphics)
860     Записывает в PSOPrecacheHash значение PSOCollectorStats::GetPSOPrecacheHash(PrecacheData.GraphicsPSOInitializer)
862   Иначе
864     Записывает в PSOPrecacheHash значение PSOCollectorStats::GetPSOPrecacheHash(PrecacheData.ComputeInitializer)
867   Если (!TrackingMaterialPSORequestData.Contains(PSOPrecacheHash))
869     Объявляет — FTrackingMaterialPSOPrecacheParams TrackingParams;
870     Записывает в TrackingParams.MaterialName значение InParams.Material->GetAssetName()
871     Записывает в TrackingParams.VertexFactoryData значение InParams.VertexFactoryData
872     Записывает в TrackingParams.PrecachePSOParams значение InParams.PrecachePSOParams
873     Записывает в TrackingParams.PSOCollectorIndex значение PrecacheData.PSOCollectorIndex
874     Записывает в TrackingParams.bGraphics значение PrecacheData.Type == FPSOPrecacheData::EType::Graphics
875     Записывает в TrackingParams.bRequired значение PrecacheData.bRequired
877     Вызывает TrackingMaterialPSORequestData.Add(PSOPrecacheHash, TrackingParams)
```

<a id="sym-1341035"></a>

## FMaterialPSOPrecacheCollectionTask::CollectPrecacheDataAndStartCompiles

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 898 · function

```
FPSOPrecacheRequestResultArray FMaterialPSOPrecacheCollectionTask::CollectPrecacheDataAndStartCompiles(const FMaterialPSOPrecacheParams & PrecacheParams,uint32 LifecycleID)
```

AST · строки 898–921

```
901 Объявляет — FPSOPrecacheDataArray PSOPrecacheData;
902 Если (PrecacheParams.Material->GetGameThreadShaderMap())
904   Записывает в PSOPrecacheData значение PrecacheParams.Material->GetGameThreadShaderMap()->CollectPSOPrecacheData(PrecacheParams)
908 Перебор — for (FPSOPrecacheData& PrecacheData : PSOPrecacheData)
911   Записывает в PrecacheData.InMemoryMode значение GPSOPrecacheKeepInMemoryForActiveMaterials ? PrecacheData.InMemoryMode : EPSOPrecacheInMemoryMode::Uncached
915 Объявляет — FPSOPrecacheRequestResultArray PrecacheResults = RequestPrecachePSOs(EPSOPrecacheType::MeshPass, PSOPrecacheData);
918 Вызывает GMaterialPSORequestManager.MarkCollectionComplete(PrecacheParams, PSOPrecacheData, PrecacheResults, LifecycleID)
920 Возвращает MoveTemp(PrecacheResults)
```

<a id="sym-1341036"></a>

## FMaterialPSOPrecacheCollectionTask::DoTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 923 · function

```
void FMaterialPSOPrecacheCollectionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 923–961

```
925 Вызывает LLM_SCOPE(ELLMTag::PSO)
926 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
927 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
928 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
929 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialPSOPrecacheCollectionTask)
931 Ветка препроцессора — #if WITH_ODSC
932   Объявляет — FODSCSuspendForceRecompileScope ODSCSuspendForceRecompileScope;
936 Если (RequestLifecycleID != GMaterialPSORequestManager.GetLifecycleID())
938   Вызывает CollectionGraphEvent->Unlock()
939   Вызывает MaterialInterface.Reset()
940   Завершает вызов без значения
943 Объявляет — FTaskTagScope ParallelGTScope(ETaskTag::EParallelGameThread);
945 Объявляет — FPSOPrecacheRequestResultArray PrecacheResults = CollectPrecacheDataAndStartCompiles(PrecacheParams, RequestLifecycleID);
948 Вызывает MaterialInterface.Reset()
951 Если (PrecacheResults.Num() > 0)
953   Перебор — for (FPSOPrecacheRequestResult& Result : PrecacheResults)
955     Вызывает check(Result.IsValid())
956     Вызывает CollectionGraphEvent->AddPrerequisites(Result.AsyncCompileEvent)
960 Вызывает CollectionGraphEvent->Unlock()
```

<a id="sym-1341037"></a>

## FShaderMapPreloadTask::DoTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 963 · function

```
void FShaderMapPreloadTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 963–981

```
965 Вызывает LLM_SCOPE(ELLMTag::PSO)
966 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
967 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
968 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
969 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderMapPreloadTask)
971 Объявляет — FTaskTagScope ParallelGTScope(ETaskTag::EParallelGameThread);
973 Если (MaterialShaderMap)
975   Объявляет — FGraphEventArray OutCompletionEvents;
976   Вызывает MaterialShaderMap->GetResource()->PreloadShaderMap(OutCompletionEvents)
977   Вызывает ShaderPreloadEvents->AddPrerequisites(OutCompletionEvents)
980 Вызывает ShaderPreloadEvents->Unlock()
```

<a id="sym-1341038"></a>

## FShaderPreloadCollectionTask::DoTask

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 983 · function

```
void FShaderPreloadCollectionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 983–1028

```
985 Вызывает LLM_SCOPE(ELLMTag::PSO)
986 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
987 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
988 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
989 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderPreloadCollectionTask)
991 Объявляет — FTaskTagScope ParallelGTScope(ETaskTag::EParallelGameThread);
993 Объявляет — TArray<TShaderRef<FShader>> UniqueShaderRequests;
994 Объявляет — TMap<int32, TArray<int32>> UniqueShaderLibraryMap;
996 Объявляет — FPSOPrecacheDataArray PSOPrecacheDataArray;
997 Если (PrecacheParams.Material->GetGameThreadShaderMap())
999   Записывает в PSOPrecacheDataArray значение PrecacheParams.Material->GetGameThreadShaderMap()->CollectPSOPrecacheData(PrecacheParams)
1002 Перебор — for (const FPSOPrecacheData& PrecacheData : PSOPrecacheDataArray)
1005   Перебор — for (const TShaderRef<FShader>& Shader : PrecacheData.ShaderPreloadData.Shaders)
1007     Объявляет — TArray<int32>& ShaderLibraryIndexes = UniqueShaderLibraryMap.FindOrAdd(Shader.GetResource()->GetLibraryId());
1008     Объявляет — const int32 ShaderGroupIndex = Shader.GetResource()->GetLibraryShaderIndex(Shader->GetResourceIndex());
1010     Если (ShaderLibraryIndexes.Find(ShaderGroupIndex) == INDEX_NONE)
1012       Вызывает ShaderLibraryIndexes.Add(ShaderGroupIndex)
1013       Вызывает UniqueShaderRequests.Add(Shader)
1018 Перебор — for (TShaderRef<FShader>& Shader : UniqueShaderRequests)
1022   Объявляет — FGraphEventArray OutCompletionEvents;
1023   Вызывает Shader.GetResource()->PreloadShader(Shader->GetResourceIndex(), OutCompletionEvents)
1024   Вызывает ShaderPreloadEvents->AddPrerequisites(OutCompletionEvents)
1027 Вызывает ShaderPreloadEvents->Unlock()
```

<a id="sym-1341039"></a>

## PrecacheMaterialPSOs

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1030 · function

```
void PrecacheMaterialPSOs(const FMaterialInterfacePSOPrecacheParamsList & PSOPrecacheParamsList,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSOPrecacheRequestIDs,FGraphEventArray & OutGraphEvents)
```

AST · строки 1030–1039

```
1032 Перебор — for (const FMaterialInterfacePSOPrecacheParams& MaterialPSOPrecacheParams : PSOPrecacheParamsList)
1034   Если (MaterialPSOPrecacheParams.MaterialInterface)
1036     Вызывает OutGraphEvents.Append(MaterialPSOPrecacheParams.MaterialInterface->PrecachePSOs(MaterialPSOPrecacheParams.VertexFactoryDataList, MaterialPSOPrecacheParams.PSOPrecacheParams, MaterialPSOPrecacheParams.Priority, OutMaterialPSOPrecacheRequestIDs))
```

<a id="sym-1341040"></a>

## PreloadMaterialShaderMap

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1041 · function

```
void PreloadMaterialShaderMap(const FMaterial * Material,FGraphEventArray & OutGraphEvents)
```

Возвращает результат GMaterialPSORequestManager.PreloadShaderMap с аргументами Material, OutGraphEvents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает GMaterialPSORequestManager.PreloadShaderMap(Material, OutGraphEvents)
```

<a id="sym-1341041"></a>

## PrecacheMaterialPSOs

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1046 · function

```
FMaterialPSOPrecacheRequestID PrecacheMaterialPSOs(const FMaterialPSOPrecacheParams & MaterialPSOPrecacheParams,EPSOPrecachePriority Priority,FGraphEventArray & GraphEvents)
```

Возвращает результат GMaterialPSORequestManager.PrecachePSOs с аргументами MaterialPSOPrecacheParams, Priority, GraphEvents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает GMaterialPSORequestManager.PrecachePSOs(MaterialPSOPrecacheParams, Priority, GraphEvents)
```

<a id="sym-1341042"></a>

## ReleasePSOPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1051 · function

```
void ReleasePSOPrecacheData(const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

AST · строки 1051–1057

```
1053 Перебор — for (FMaterialPSOPrecacheRequestID RequestID : MaterialPSORequestIDs)
1055   Вызывает GMaterialPSORequestManager.ReleaseMaterialPrecacheData(RequestID)
```

<a id="sym-1341043"></a>

## GetPrecacheRequestsCompletePrereqs

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1059 · function

```
FGraphEventArray GetPrecacheRequestsCompletePrereqs(const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

AST · строки 1059–1069

```
1061 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetPrecacheRequestsCompletePrereqs)
1063 Объявляет — FGraphEventArray Prereqs;
1064 Перебор — for (FMaterialPSOPrecacheRequestID RequestID : MaterialPSORequestIDs)
1066   Вызывает Prereqs.Append(GMaterialPSORequestManager.GetPrecacheCompletePrereq(RequestID))
1068 Возвращает Prereqs
```

<a id="sym-1341044"></a>

## FMaterialPSOPrecacheStats::GetStats

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1078 · function

```
FMaterialPSOPrecacheStats & FMaterialPSOPrecacheStats::GetStats()
```

Границы Ctags · строки 1078–1082

```
1080 Объявляет — static FMaterialPSOPrecacheStats PersistentStats;
1081 Возвращает PersistentStats
```

<a id="sym-1341045"></a>

## FMaterialPSOPrecacheStats::AreEnabled

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1084 · function

```
bool FMaterialPSOPrecacheStats::AreEnabled()
```

AST · строки 1084–1087

```
1086 Возвращает FCsvProfiler::Get() && FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(PSOPrecacheCompiling))
```

<a id="sym-1341046"></a>

## BoostPSOPriorityOnDraw

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1091 · function

```
void BoostPSOPriorityOnDraw(const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

AST · строки 1091–1117

```
1093 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BoostPSOPriorityOnDraw)
1095 Объявляет — constexpr EPSOPrecachePriority NewPri = EPSOPrecachePriority::Highest;
1098 Объявляет — FGraphEventArray AllRequests = GetPrecacheRequestsCompletePrereqs(MaterialPSORequestIDs);
1099 Если (!AllRequests.IsEmpty())
1101   Ветка препроцессора — #if CSV_PROFILER_STATS
1102     Если (FMaterialPSOPrecacheStats::AreEnabled())
1104       Вызывает FMaterialPSOPrecacheStats::GetStats().ProxiesWaitingForMaterialPSOs->Add(1)
1106       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [] { FMaterialPSOPrecacheStats::GetStats().ProxiesWaitingForMaterialPSOs->Add(-1); }, TStatId{}, &AllRequests )
1115   Вызывает BoostPSOPriority(NewPri, MaterialPSORequestIDs)
```

<a id="sym-1341047"></a>

## BoostPSOPriorityOnDraw::__anonaaa0f7b40302

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1108 · function

```
BoostPSOPriorityOnDraw::__anonaaa0f7b40302
```

Лямбда AST · строки 1108–1110

```
1107 Захват лямбды — []
1109 Вызывает FMaterialPSOPrecacheStats::GetStats().ProxiesWaitingForMaterialPSOs->Add(-1)
```

<a id="sym-1341048"></a>

## BoostPSOPriority

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1119 · function

```
void BoostPSOPriority(EPSOPrecachePriority NewPri,const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

AST · строки 1119–1127

```
1121 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BoostPSOPriority)
1123 Перебор — for (FMaterialPSOPrecacheRequestID RequestID : MaterialPSORequestIDs)
1125   Вызывает GMaterialPSORequestManager.BoostPriority(NewPri, RequestID)
```

<a id="sym-1341049"></a>

## ClearMaterialPSORequests

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1129 · function

```
void ClearMaterialPSORequests()
```

AST · строки 1129–1134

```
1131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClearMaterialPSORequests)
1133 Возвращает GMaterialPSORequestManager.ClearMaterialPSORequests()
```

<a id="sym-1341050"></a>

## KeepPrecachedPSOsInMemoryForActiveMaterials

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1136 · function

```
bool KeepPrecachedPSOsInMemoryForActiveMaterials()
```

Результат определяет оператор > для левого операнда GPSOPrecacheKeepInMemoryForActiveMaterials и правого операнда 0.

AST · строки 1136–1139

```
1138 Возвращает GPSOPrecacheKeepInMemoryForActiveMaterials > 0
```

<a id="sym-1341051"></a>

## GetMaterialPSOPrecacheParams

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1143 · function

```
FMaterialPSOPrecacheParams GetMaterialPSOPrecacheParams(FMaterialPSOPrecacheRequestID RequestID)
```

Возвращает результат GMaterialPSORequestManager.GetMaterialPSOPrecacheParams с аргументами RequestID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1146

```
1145 Возвращает GMaterialPSORequestManager.GetMaterialPSOPrecacheParams(RequestID)
```

<a id="sym-1341052"></a>

## GetMaterialPSOPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1148 · function

```
FPSOPrecacheDataArray GetMaterialPSOPrecacheData(FMaterialPSOPrecacheRequestID RequestID)
```

Возвращает результат GMaterialPSORequestManager.GetMaterialPSOPrecacheData с аргументами RequestID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1148–1151

```
1150 Возвращает GMaterialPSORequestManager.GetMaterialPSOPrecacheData(RequestID)
```

<a id="sym-1341053"></a>

## DumpPSOPrecacheMaterialStats

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1153 · function

```
void DumpPSOPrecacheMaterialStats()
```

Передаёт управление GMaterialPSORequestManager.DumpPSOPrecacheMaterialStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1153–1156

```
1155 Вызывает GMaterialPSORequestManager.DumpPSOPrecacheMaterialStats()
```

<a id="sym-1341054"></a>

## GetPSOPrecacheMaterialCompileTime

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1158 · function

```
uint64 GetPSOPrecacheMaterialCompileTime(const TCHAR * InPassName,const TCHAR * InVertexFactoryName)
```

Возвращает результат GMaterialPSORequestManager.GetCompileTime с аргументами InPassName, InVertexFactoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1158–1161

```
1160 Возвращает GMaterialPSORequestManager.GetCompileTime(InPassName, InVertexFactoryName)
```

<a id="sym-1341055"></a>

## __anonaaa0f7b40402

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1167 · function

```
__anonaaa0f7b40402(const TArray<FString>& Args)
```

Лямбда AST · строки 1167–1169

```
1166 Захват лямбды — []
1168 Вызывает DumpPSOPrecacheMaterialStats()
```

<a id="sym-1341056"></a>

## GetMaterialPSOPrecacheParams

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1173 · function

```
FMaterialPSOPrecacheParams GetMaterialPSOPrecacheParams(FMaterialPSOPrecacheRequestID RequestID)
```

Возвращает результат FMaterialPSOPrecacheParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1176

```
1175 Возвращает FMaterialPSOPrecacheParams()
```

<a id="sym-1341057"></a>

## GetMaterialPSOPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1178 · function

```
FPSOPrecacheDataArray GetMaterialPSOPrecacheData(FMaterialPSOPrecacheRequestID RequestID)
```

Возвращает результат FPSOPrecacheDataArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1181

```
1180 Возвращает FPSOPrecacheDataArray()
```

<a id="sym-1341058"></a>

## DumpPSOPrecacheMaterialStats

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1183 · function

```
void DumpPSOPrecacheMaterialStats()
```

AST · строки 1183–1186

```
1184 Пустое тело функции.
```

<a id="sym-1341059"></a>

## GetPSOPrecacheMaterialCompileTime

Source/Runtime/Engine/Private/PSOPrecacheMaterial.cpp, строка 1188 · function

```
uint64 GetPSOPrecacheMaterialCompileTime(const TCHAR * InPassName,const TCHAR * InVertexFactoryName)
```

AST · строки 1188–1191

```
1190 Возвращает 0
```

<a id="sym-1341060"></a>

## ApplyPSOPrecacheSettingsCVarOverrides

Source/Runtime/Engine/Private/PSOPrecacheSettings.cpp, строка 208 · function

```
void ApplyPSOPrecacheSettingsCVarOverrides(FPSOPrecacheSettings & PSOPrecacheSettings)
```

AST · строки 208–250

```
210 Операция — #define SET_CVAR_VALUE(Value, MemberName) \ if (Value >= 0) \ { \ PSOPrecacheSettings.MemberName = Value; \ }
215 Операция — #define SET_CVAR_VALUE_BOOL(Value, MemberName) \ if (Value >= 0) \ { \ PSOPrecacheSettings.MemberName = Value > 0; \ }
222 Если (GPSOPrecacheLightMapPolicyMode >= 0)
224   Записывает в PSOPrecacheSettings.bBasePassApplyLightMapPolicies значение GPSOPrecacheLightMapPolicyMode == 0
227 Вызывает SET_CVAR_VALUE(GPSOPrecacheGlobalShaders, GlobalShaderMode)
228 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheKeepGlobalGraphicPSOsInMemory, bKeepGlobalGraphicPSOsInMemory)
229 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheKeepGlobalComputePSOsInMemory, bKeepGlobalComputePSOsInMemory)
230 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheTranslucencyAllPass, bTranslucencyAll)
231 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheTranslucencyStandardBeforeDOF, bTranslucencyStandardBeforeDOF)
232 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheAlphaColorChannel, bBasePassColorWithAlphaChannel)
233 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheTranslucencyUnderWater, bTranslucencyUnderWater)
234 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecachePostProcessingMaterial, bPostProcessingMaterial)
235 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheTranslucencyLightingVolumeMaterial, bTranslucencyLightingVolume)
236 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheDitheredLODFadingOutMaskPass, bDitheredLODFadingOutMask)
237 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheProjectedShadows, bDepthProjectedShadowsState)
238 Вызывает SET_CVAR_VALUE(GPSOPrecacheCustomDepth, CustomDepthMode)
239 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheDeferredDecalMaterials, bDeferredDecals)
240 Вызывает SET_CVAR_VALUE(GPSOPrecacheParticlePrecachingTime, ParticlePrecachingTime)
241 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheWaterInfoDepthPass, bWaterInfoDepth)
242 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheLandscapeGrassWeightPass, bLandscapeGrassWeight)
243 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheSlateMaterials, bSlateMaterials)
244 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheSkipSlateMaterialDrawOnPSOTooLate, bSkipSlateMaterialDrawOnPSOTooLate)
245 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheKeepSlatePSOsInMemoryForActiveMaterials, bKeepSlatePSOsInMemoryForActiveMaterials)
246 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheNaniteProgrammableRasterRequired, bNaniteProgrammableRasterRequired)
247 Вызывает SET_CVAR_VALUE_BOOL(GPSOPrecacheNaniteLumenCardRequired, bNaniteLumenCardRequired)
249 Операция — #undef SET_CVAR_VALUE
```

<a id="sym-1341061"></a>

## UPSOPrecacheSettingsManager::GetSettings

Source/Runtime/Engine/Private/PSOPrecacheSettings.cpp, строка 252 · function

```
const FPSOPrecacheSettings & UPSOPrecacheSettingsManager::GetSettings()
```

Границы Ctags · строки 252–277

```
254 Объявляет — static FPSOPrecacheSettings PSOPrecacheSettings = []() { // Use default value is no specific setting can be found FPSOPrecacheSettings Settings; const UPSOPrecacheSettingsManager& Manager = *GetDefault<UPSOPrecacheSettingsManager>(); // Try and find settings for current shader platform and lowest matching CPU thread count FString ShaderPlatformName = LexToString(GMaxRHIShaderPlatform, true); int32 NumThreads = FPlatformMisc::NumberOfCoresIncludingHyperthreads(); for (const FPSOPrecacheSettings& IterSettings : Manager.Settings) { if (IterSettings.ShaderPlatform == ShaderPlatformName && NumThreads <= IterSettings.MaxCPUThreadCount && IterSettings.MaxCPUThreadCount <= Settings.MaxCPUThreadCount) { Settings = IterSettings; } } ApplyPSOPrecacheSettingsCVarOverrides(Settings); return Settings; }();
276 Возвращает PSOPrecacheSettings
```

<a id="sym-1341062"></a>

## UPSOPrecacheSettingsManager::GetSettings::__anonfa22ef360102

Source/Runtime/Engine/Private/PSOPrecacheSettings.cpp, строка 255 · function

```
UPSOPrecacheSettingsManager::GetSettings::__anonfa22ef360102()
```

Лямбда AST · строки 255–275

```
254 Захват лямбды — []
257 Объявляет — FPSOPrecacheSettings Settings;
259 Объявляет — const UPSOPrecacheSettingsManager& Manager = *GetDefault<UPSOPrecacheSettingsManager>();
262 Объявляет — FString ShaderPlatformName = LexToString(GMaxRHIShaderPlatform, true);
263 Объявляет — int32 NumThreads = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
264 Перебор — for (const FPSOPrecacheSettings& IterSettings : Manager.Settings)
266   Если (IterSettings.ShaderPlatform == ShaderPlatformName && NumThreads <= IterSettings.MaxCPUThreadCount && IterSettings.MaxCPUThreadCount <= Settings.MaxCPUThreadCount)
268     Записывает в Settings значение IterSettings
272 Вызывает ApplyPSOPrecacheSettingsCVarOverrides(Settings)
274 Возвращает Settings
```

<a id="sym-1341063"></a>

## UPSOPrecacheSettingsManager::SetupFallbackMaterial

Source/Runtime/Engine/Private/PSOPrecacheSettings.cpp, строка 281 · function

```
void UPSOPrecacheSettingsManager::SetupFallbackMaterial()
```

AST · строки 281–305

```
283 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
284   Если (!PipelineStateCache::IsPSOPrecachingEnabled())
286     Завершает вызов без значения
289   Объявляет — UMaterial* Material = UMaterial::GetDefaultMaterial(MD_Surface);
291   Объявляет — const URendererSettings* RendererSettings = GetDefault<URendererSettings>();
292   Вызывает check(RendererSettings)
293   Если (RendererSettings->PSOPrecacheFallbackMaterial.IsValid())
295     Если (UMaterial* SettingsMaterial = Cast<UMaterial>(RendererSettings->PSOPrecacheFallbackMaterial.TryLoad()))
297       Записывает в Material значение SettingsMaterial
301   Вызывает UMaterialInterface::PrecacheFallbackMaterialPSOs(Material)
303   Записывает в FallbackMaterial значение TStrongObjectPtr(Material)
```

<a id="sym-1341064"></a>

## UPSOPrecacheSettingsManager::GetFallbackMaterial

Source/Runtime/Engine/Private/PSOPrecacheSettings.cpp, строка 307 · function

```
UMaterial * UPSOPrecacheSettingsManager::GetFallbackMaterial()
```

Возвращает результат FallbackMaterial.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает FallbackMaterial.Get()
```

<a id="sym-1341065"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 18 · prototype

```
CSV_DEFINE_CATEGORY(PSOPrecache,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```
CSV category for PSOPrecache
```

<a id="sym-1341066"></a>

## ConditionalBreakOnPSOPrecacheMaterial

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 91 · function

```
void ConditionalBreakOnPSOPrecacheMaterial(const FMaterial & Material,int32 PSOCollectorIndex)
```

AST · строки 91–102

```
93 Если (!GPSOPrecachingBreakOnMaterialName.IsEmpty())
95   Объявляет — int PSOCollectorIndexToDebug = FPSOCollectorCreateManager::GetIndex(GetFeatureLevelShadingPath(GMaxRHIFeatureLevel), *GPSOPrecachingBreakOnPassName);
96   Объявляет — FString MaterialName = Material.GetAssetName();
97   Если (MaterialName == GPSOPrecachingBreakOnMaterialName && PSOCollectorIndex == PSOCollectorIndexToDebug)
99     Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1341067"></a>

## ConditionalBreakOnPSOPrecacheShader

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 104 · function

```
void ConditionalBreakOnPSOPrecacheShader(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer)
```

AST · строки 104–124

```
106 Если (!GPSOPrecachingBreakOnShaderHash.IsEmpty())
108   Объявляет — FShaderHash ShaderHash;
109   Вызывает ShaderHash.FromString(GPSOPrecachingBreakOnShaderHash)
110   Объявляет — const auto MatchShaderHash = [&](FRHIShader* RHIShader) { return RHIShader ? RHIShader->GetHash() == ShaderHash : false; };
115   Если (MatchShaderHash(GraphicsPSOInitializer.BoundShaderState.GetVertexShader()) || MatchShaderHash(GraphicsPSOInitializer.BoundShaderState.GetPixelShader()) || MatchShaderHash(GraphicsPSOInitializer.BoundShaderState.GetGeometryShader()) || MatchShaderHash(GraphicsPSOInitializer.BoundShaderState.GetMeshShader()) || MatchShaderHash(GraphicsPSOInitializer.BoundShaderState.GetAmplificationShader()))
121     Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1341068"></a>

## ConditionalBreakOnPSOPrecacheShader::__anond79648f00102

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 111 · function

```
ConditionalBreakOnPSOPrecacheShader::__anond79648f00102(FRHIShader* RHIShader)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&]
112 Возвращает RHIShader ? RHIShader->GetHash() == ShaderHash : false
```

<a id="sym-1341069"></a>

## ConditionalBreakOnPSOPrecacheShader

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 126 · function

```
void ConditionalBreakOnPSOPrecacheShader(const FComputePipelineStateInitializer & ComputeInitializer)
```

AST · строки 126–137

```
128 Если (!GPSOPrecachingBreakOnShaderHash.IsEmpty() && ComputeInitializer.ComputeShader)
130   Объявляет — FShaderHash ShaderHash;
131   Вызывает ShaderHash.FromString(GPSOPrecachingBreakOnShaderHash)
132   Если (ComputeInitializer.ComputeShader->GetHash() == ShaderHash)
134     Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1341070"></a>

## ConditionalBreakOnLogPSOMissInfoShader

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 139 · function

```
void ConditionalBreakOnLogPSOMissInfoShader(FRHIShader * RHIShader)
```

AST · строки 139–155

```
141 Если (!GPSOPrecachingBreakValidationLogOnShaderHash.IsEmpty())
143   Объявляет — FShaderHash ShaderHash;
144   Вызывает ShaderHash.FromString(GPSOPrecachingBreakValidationLogOnShaderHash)
145   Объявляет — const auto MatchShaderHash = [&](FRHIShader* RHIShader) { return RHIShader ? RHIShader->GetHash() == ShaderHash : false; };
150   Если (MatchShaderHash(RHIShader))
152     Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1341071"></a>

## ConditionalBreakOnLogPSOMissInfoShader::__anond79648f00202

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 146 · function

```
ConditionalBreakOnLogPSOMissInfoShader::__anond79648f00202(FRHIShader* RHIShader)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [&]
147 Возвращает RHIShader ? RHIShader->GetHash() == ShaderHash : false
```

<a id="sym-1341072"></a>

## PSOCollectorStats::GetPrecachingValidationMode

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 157 · function

```
PSOCollectorStats::EPSOPrecacheValidationMode PSOCollectorStats::GetPrecachingValidationMode()
```

AST · строки 157–170

```
159 Выбор ветви — switch (GPSOPrecachingValidationMode)
161   Ветка 1
162     Возвращает EPSOPrecacheValidationMode::Lightweight
163   Ветка 2
164     Возвращает EPSOPrecacheValidationMode::Full
165   Ветка 0
167   Ветка default
168     Возвращает EPSOPrecacheValidationMode::Disabled
```

<a id="sym-1341073"></a>

## PSOCollectorStats::IsPrecachingValidationEnabled

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 172 · function

```
bool PSOCollectorStats::IsPrecachingValidationEnabled()
```

AST · строки 172–175

```
174 Возвращает (GetPSOPrecacheMode() == EPSOPrecacheMode::PSO) && PipelineStateCache::IsPSOPrecachingEnabled() && GetPrecachingValidationMode() != EPSOPrecacheValidationMode::Disabled
```

<a id="sym-1341074"></a>

## PSOCollectorStats::IsFullPrecachingValidationEnabled

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 177 · function

```
bool PSOCollectorStats::IsFullPrecachingValidationEnabled()
```

AST · строки 177–180

```
179 Возвращает (GetPSOPrecacheMode() == EPSOPrecacheMode::PSO) && PipelineStateCache::IsPSOPrecachingEnabled() && GetPrecachingValidationMode() == EPSOPrecacheValidationMode::Full
```

<a id="sym-1341075"></a>

## PSOCollectorStats::FPrecacheUsageData::Empty

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 182 · function

```
void PSOCollectorStats::FPrecacheUsageData::Empty()
```

Границы Ctags с фрагментами · строки 182–201

```
184 Если (!StatFName.IsNone())
186   Вызывает SET_DWORD_STAT_FName(StatFName, 0)
189 Вызывает FPlatformAtomics::InterlockedExchange(&Count, 0)
191 Если (IsFullPrecachingValidationEnabled())
193   Объявляет — FScopeLock Lock(&StatsLock);
195   Вызывает FMemory::Memzero(PerMeshPassCount, FPSOCollectorCreateManager::MaxPSOCollectorCount * sizeof(uint32))
196   Записывает в UntrackedMeshPassCount значение 0
197   Вызывает PerVertexFactoryCount.Empty()
198   Вызывает FMemory::Memzero(PerGlobalTypeCount, FGlobalPSOCollectorManager::MaxPSOCollectorCount * sizeof(uint32))
199   Записывает в UntrackedGlobalTypeCount значение 0
```

<a id="sym-1341076"></a>

## PSOCollectorStats::FPrecacheUsageData::UpdateStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 203 · function

```
void PSOCollectorStats::FPrecacheUsageData::UpdateStats(EPSOPrecacheType PrecacheType,int32 PSOCollectorIndex,const FVertexFactoryType * VFType)
```

Границы Ctags · строки 203–245

```
205 Если (!StatFName.IsNone())
207   Вызывает INC_DWORD_STAT_FName(StatFName)
210 Вызывает FPlatformAtomics::InterlockedIncrement(&Count)
212 Если (ShouldRecordFullStats(PrecacheType, PSOCollectorIndex, VFType))
214   Объявляет — FScopeLock Lock(&StatsLock);
216   Если (PrecacheType == EPSOPrecacheType::MeshPass)
218     Если (PSOCollectorIndex != INDEX_NONE && PSOCollectorIndex < FPSOCollectorCreateManager::MaxPSOCollectorCount)
220       Операция — PerMeshPassCount[PSOCollectorIndex]++
222     Иначе
224       Операция — UntrackedMeshPassCount++
227     Если (VFType != nullptr)
229       Объявляет — uint32* Value = PerVertexFactoryCount.FindOrAdd(VFType, 0);
230       Операция — (*Value)++
233   Иначе
235     Если (PSOCollectorIndex != INDEX_NONE && PSOCollectorIndex < FGlobalPSOCollectorManager::MaxPSOCollectorCount)
237       Операция — PerGlobalTypeCount[PSOCollectorIndex]++
239     Иначе
241       Операция — UntrackedGlobalTypeCount++
```

<a id="sym-1341077"></a>

## PSOCollectorStats::FPrecacheUsageData::GetTotalMeshPassCount

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 247 · function

```
uint64 PSOCollectorStats::FPrecacheUsageData::GetTotalMeshPassCount()
```

Границы Ctags · строки 247–256

```
249 Объявляет — FScopeLock Lock(&StatsLock);
250 Объявляет — uint64 TotalCount = UntrackedMeshPassCount;
251 Цикл — for (int CollectorIndex = 0; CollectorIndex < FPSOCollectorCreateManager::MaxPSOCollectorCount; ++CollectorIndex)
253   Обновляет TotalCount операцией += с PerMeshPassCount[CollectorIndex]
255 Возвращает TotalCount
```

<a id="sym-1341078"></a>

## PSOCollectorStats::FPrecacheUsageData::GetTotalGlobalCount

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 258 · function

```
uint64 PSOCollectorStats::FPrecacheUsageData::GetTotalGlobalCount()
```

Границы Ctags · строки 258–267

```
260 Объявляет — FScopeLock Lock(&StatsLock);
261 Объявляет — uint64 TotalCount = UntrackedGlobalTypeCount;
262 Цикл — for (int CollectorIndex = 0; CollectorIndex < FGlobalPSOCollectorManager::MaxPSOCollectorCount; ++CollectorIndex)
264   Обновляет TotalCount операцией += с PerGlobalTypeCount[CollectorIndex]
266 Возвращает TotalCount
```

<a id="sym-1341079"></a>

## PSOCollectorStats::FPrecacheStatsCollector::IsStateTracked

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 269 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::IsStateTracked(EPSOPrecacheType PrecacheType,int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType)
```

Границы Ctags · строки 269–292

```
271 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
274   Возвращает true
275   Ветка препроцессора — #else
276     Объявляет — bool bTracked = PSOCollectorIndex != INDEX_NONE;
277     Если (PrecacheType == EPSOPrecacheType::MeshPass)
279       Если (PSOCollectorIndex != INDEX_NONE && PSOCollectorIndex < FPSOCollectorCreateManager::MaxPSOCollectorCount)
281         Объявляет — const EShadingPath ShadingPath = GetFeatureLevelShadingPath(GMaxRHIFeatureLevel);
282         Объявляет — bool bCollectPSOs = FPSOCollectorCreateManager::GetCreateFunction(ShadingPath, PSOCollectorIndex) != nullptr;
283         Записывает в bTracked значение bCollectPSOs && (VertexFactoryType == nullptr || VertexFactoryType->SupportsPSOPrecaching())
286     Иначе
288       Записывает в bTracked значение bTracked && PSOCollectorIndex < FGlobalPSOCollectorManager::MaxPSOCollectorCount
290     Возвращает bTracked
```

<a id="sym-1341080"></a>

## PSOCollectorStats::FPrecacheStatsCollector::UpdatePrecacheStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 294 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::UpdatePrecacheStats(EPSOPrecacheType PrecacheType,uint64 PrecacheHash,int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType,bool bTracked,EPSOPrecacheResult & InOutPrecacheResult)
```

Границы Ctags · строки 294–343

```
296 Объявляет — EPSOPrecacheResult OutResult = EPSOPrecacheResult::Unknown;
299 Объявляет — bool bUpdateStats = false;
300 Объявляет — bool bWasPrecached = false;
302 Объявляет — FScopeLock Lock(&StateMapLock);
303 Объявляет — FShaderStateUsage* Value = HashedStateMap.FindOrAdd(PrecacheHash, FShaderStateUsage());
304 Если (!Value->bUsed)
306   Записывает в Value->bUsed значение true
308   Записывает в bUpdateStats значение true
309   Записывает в bWasPrecached значение Value->bPrecached
314 Записывает в bUpdateStats значение bUpdateStats && Stats.PrecacheData.Count > 0
315 Если (bUpdateStats)
317   Вызывает Stats.UsageData.UpdateStats(PrecacheType, PSOCollectorIndex, VertexFactoryType)
319   Если (!bTracked)
321     Вызывает Stats.UntrackedData.UpdateStats(PrecacheType, PSOCollectorIndex, VertexFactoryType)
322     Записывает в OutResult значение EPSOPrecacheResult::Untracked
324   Иначе
324     Если (!bWasPrecached)
326       Вызывает Stats.MissData.UpdateStats(PrecacheType, PSOCollectorIndex, VertexFactoryType)
327       Записывает в OutResult значение EPSOPrecacheResult::Missed
329     Иначе
329       Если (InOutPrecacheResult == EPSOPrecacheResult::Active)
331         Вызывает Stats.TooLateData.UpdateStats(PrecacheType, PSOCollectorIndex, VertexFactoryType)
332         Записывает в OutResult значение EPSOPrecacheResult::TooLate
334       Иначе
336         Вызывает Stats.HitData.UpdateStats(PrecacheType, PSOCollectorIndex, VertexFactoryType)
337         Записывает в OutResult значение EPSOPrecacheResult::Complete
341 Записывает в InOutPrecacheResult значение OutResult
342 Возвращает bUpdateStats
```

<a id="sym-1341081"></a>

## PSOCollectorStats::FPrecacheStatsCollector::IsPrecached

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 345 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::IsPrecached(uint64 PrecacheStateHash)
```

Границы Ctags · строки 345–350

```
347 Объявляет — FScopeLock Lock(&StateMapLock);
348 Объявляет — FShaderStateUsage* Value = HashedStateMap.Find(PrecacheStateHash);
349 Возвращает (Value && Value->bPrecached)
```

<a id="sym-1341082"></a>

## PSOCollectorStats::FPrecacheStatsCollector::IsUsed

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 352 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::IsUsed(uint64 PrecacheStateHash)
```

Границы Ctags · строки 352–357

```
354 Объявляет — FScopeLock Lock(&StateMapLock);
355 Объявляет — FShaderStateUsage* Value = HashedStateMap.Find(PrecacheStateHash);
356 Возвращает (Value && Value->bUsed)
```

<a id="sym-1341083"></a>

## PSOCollectorStats::FPrecacheStatsCollector::GetPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 361 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::GetPrecacheData(uint64 PrecacheStateHash,FString & OutMaterialName,int32 & OutPSOCollectorIndex,const FVertexFactoryType * & OutVertexFactoryType)
```

Границы Ctags · строки 361–374

```
363 Объявляет — FScopeLock Lock(&StateMapLock);
364 Объявляет — FShaderStateUsage* Value = HashedStateMap.Find(PrecacheStateHash);
365 Если (Value && Value->bPrecached)
367   Записывает в OutMaterialName значение Value->MaterialName
368   Записывает в OutPSOCollectorIndex значение Value->PSOCollectorIndex
369   Записывает в OutVertexFactoryType значение Value->VertexFactoryType
370   Возвращает true
373 Возвращает false
```

<a id="sym-1341084"></a>

## FullPSOPrecacheStatsCollector

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 378 · prototype

```
PSOCollectorStats::FPrecacheStatsCollector FullPSOPrecacheStatsCollector(GET_STATFNAME (STAT_FullPSOPrecacheUntrackedCount),GET_STATFNAME (STAT_FullPSOPrecacheMissCount),GET_STATFNAME (STAT_FullPSOPrecacheHitCount),GET_STATFNAME (STAT_FullPSOPrecacheUsedCount),GET_STATFNAME (STAT_FullPSOPrecacheTooLateCount))
```

Реализация для этой записи пока не установлена.

<a id="sym-1341085"></a>

## ShadersOnlyPSOPrecacheStatsCollector

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 381 · prototype

```
PSOCollectorStats::FPrecacheStatsCollector ShadersOnlyPSOPrecacheStatsCollector(GET_STATFNAME (STAT_ShadersOnlyPSOPrecacheUntrackedCount),GET_STATFNAME (STAT_ShadersOnlyPSOPrecacheMissCount),GET_STATFNAME (STAT_ShadersOnlyPSOPrecacheHitCount),GET_STATFNAME (STAT_ShadersOnlyPSOPrecacheUsedCount))
```

Реализация для этой записи пока не установлена.

<a id="sym-1341086"></a>

## MinimalPSOPrecacheStatsCollector

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 384 · prototype

```
PSOCollectorStats::FPrecacheStatsCollector MinimalPSOPrecacheStatsCollector(GET_STATFNAME (STAT_MinimalPSOPrecacheUntrackedCount),GET_STATFNAME (STAT_MinimalPSOPrecacheMissCount),GET_STATFNAME (STAT_MinimalPSOPrecacheHitCount),GET_STATFNAME (STAT_MinimalPSOPrecacheUsedCount))
```

Реализация для этой записи пока не установлена.

<a id="sym-1341087"></a>

## PSOCollectorStats::GetShadersOnlyPSOPrecacheStatsCollector

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 387 · function

```
PSOCollectorStats::FPrecacheStatsCollector & PSOCollectorStats::GetShadersOnlyPSOPrecacheStatsCollector()
```

Границы Ctags · строки 387–390

```
389 Возвращает ShadersOnlyPSOPrecacheStatsCollector
```

<a id="sym-1341088"></a>

## PSOCollectorStats::GetMinimalPSOPrecacheStatsCollector

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 392 · function

```
PSOCollectorStats::FPrecacheStatsCollector & PSOCollectorStats::GetMinimalPSOPrecacheStatsCollector()
```

Границы Ctags · строки 392–395

```
394 Возвращает MinimalPSOPrecacheStatsCollector
```

<a id="sym-1341089"></a>

## PSOCollectorStats::GetFullPSOPrecacheStatsCollector

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 397 · function

```
PSOCollectorStats::FPrecacheStatsCollector & PSOCollectorStats::GetFullPSOPrecacheStatsCollector()
```

Границы Ctags · строки 397–400

```
399 Возвращает FullPSOPrecacheStatsCollector
```

<a id="sym-1341090"></a>

## FGlobalPSOPrecacheStats::CSVStatsEnabled

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 414 · function

```
bool FGlobalPSOPrecacheStats::CSVStatsEnabled()
```

AST · строки 414–417

```
416 Возвращает FCsvProfiler::Get() && FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(PSOPrecacheCompiling))
```

<a id="sym-1341091"></a>

## FGlobalPSOPrecacheStats::AddGlobalPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 432 · function

```
void FGlobalPSOPrecacheStats::AddGlobalPrecacheData(const FPSOPrecacheData & PrecacheData)
```

AST · строки 432–446

```
434 Объявляет — uint64 PSOPrecacheHash = 0;
435 Если (PrecacheData.Type == FPSOPrecacheData::EType::Graphics)
437   Записывает в PSOPrecacheHash значение PSOCollectorStats::GetPSOPrecacheHash(PrecacheData.GraphicsPSOInitializer)
439 Иначе
441   Записывает в PSOPrecacheHash значение PSOCollectorStats::GetPSOPrecacheHash(PrecacheData.ComputeInitializer)
444 Объявляет — FScopeLock ScopeLock(&GlobalPrecacheDataPerCollectorCS);
445 Вызывает GlobalPrecacheDataPerCollector.FindOrAdd(PrecacheData.PSOCollectorIndex).Add({PSOPrecacheHash, PrecacheData.Type})
```

<a id="sym-1341092"></a>

## FGlobalPSOPrecacheStats::GetGlobalCompileTime

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 448 · function

```
uint64 FGlobalPSOPrecacheStats::GetGlobalCompileTime(const TCHAR * InGlobalPSOCollectorName)
```

AST · строки 448–482

```
450 Объявляет — FScopeLock ScopeLock(&GlobalPrecacheDataPerCollectorCS);
452 Объявляет — auto GetTotalCompileTime = [](const TArray<FGlobalPrecacheData>& GlobalPrecacheDatas) { uint64 TotalCompileTime = 0; for (const FGlobalPrecacheData& GlobalPrecacheData : GlobalPrecacheDatas) { uint64 PSOCompilationTime = PipelineStateCache::GetPrecachePSOCompilationTime(GlobalPrecacheData.Type == FPSOPrecacheData::EType::Graphics, GlobalPrecacheData.PSOPrecacheHash); TotalCompileTime += PSOCompilationTime; } return TotalCompileTime; };
463 Объявляет — uint64 TotalCompileTime = 0;
464 Если (InGlobalPSOCollectorName)
466   Объявляет — const int32 PSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(InGlobalPSOCollectorName);
467   Вызывает check(PSOCollectorIndex >= 0)
468   Объявляет — TArray<FGlobalPrecacheData>* FindRes = GlobalPrecacheDataPerCollector.Find(PSOCollectorIndex);
469   Если (FindRes)
471     Записывает в TotalCompileTime значение GetTotalCompileTime(*FindRes)
474 Иначе
476   Перебор — for (auto Iter : GlobalPrecacheDataPerCollector)
478     Обновляет TotalCompileTime операцией += с GetTotalCompileTime(Iter.Value)
481 Возвращает TotalCompileTime
```

<a id="sym-1341093"></a>

## FGlobalPSOPrecacheStats::GetGlobalCompileTime::__anond79648f00302

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 453 · function

```
FGlobalPSOPrecacheStats::GetGlobalCompileTime::__anond79648f00302(const TArray<FGlobalPrecacheData>& GlobalPrecacheDatas)
```

Лямбда AST · строки 453–461

```
452 Захват лямбды — []
454 Объявляет — uint64 TotalCompileTime = 0;
455 Перебор — for (const FGlobalPrecacheData& GlobalPrecacheData : GlobalPrecacheDatas)
457   Объявляет — uint64 PSOCompilationTime = PipelineStateCache::GetPrecachePSOCompilationTime(GlobalPrecacheData.Type == FPSOPrecacheData::EType::Graphics, GlobalPrecacheData.PSOPrecacheHash);
458   Обновляет TotalCompileTime операцией += с PSOCompilationTime
460 Возвращает TotalCompileTime
```

<a id="sym-1341094"></a>

## FGlobalPSOPrecacheStats::GetStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 484 · function

```
FGlobalPSOPrecacheStats & FGlobalPSOPrecacheStats::GetStats()
```

Границы Ctags · строки 484–488

```
486 Объявляет — static FGlobalPSOPrecacheStats PersistentStats;
487 Возвращает PersistentStats
```

<a id="sym-1341095"></a>

## PSOCollectorStats::GetPSOPrecacheHash

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 491 · function

```
uint64 PSOCollectorStats::GetPSOPrecacheHash(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer)
```

AST · строки 491–499

```
493 Если (GraphicsPSOInitializer.StatePrecachePSOHash == 0)
495   Вызывает ensureMsgf(false, TEXT("StatePrecachePSOHash should not be zero"))
496   Возвращает 0
498 Возвращает RHIComputePrecachePSOHash(GraphicsPSOInitializer)
```

<a id="sym-1341096"></a>

## PSOCollectorStats::GetPSOPrecacheHash

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 501 · function

```
uint64 PSOCollectorStats::GetPSOPrecacheHash(const FComputePipelineStateInitializer & ComputeInitializer)
```

AST · строки 501–504

```
503 Возвращает ComputeInitializer.ComputeShader ? GetTypeHash(ComputeInitializer.ComputeShader->GetHash()) : 0
```

<a id="sym-1341097"></a>

## PSOCollectorStats::GetShadersOnlyInitializer

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 506 · function

```
FGraphicsPipelineStateInitializer PSOCollectorStats::GetShadersOnlyInitializer(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 506–515

```
508 Объявляет — FGraphicsPipelineStateInitializer ShadersOnlyInitializer;
509 Записывает в ShadersOnlyInitializer.PrimitiveType значение PT_TriangleList
510 Записывает в ShadersOnlyInitializer.BoundShaderState значение Initializer.BoundShaderState
511 Записывает в ShadersOnlyInitializer.BoundShaderState.VertexDeclarationRHI значение nullptr
512 Записывает в ShadersOnlyInitializer.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(ShadersOnlyInitializer)
514 Возвращает ShadersOnlyInitializer
```

<a id="sym-1341098"></a>

## PSOCollectorStats::CheckFullPipelineStateInCache

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 517 · function

```
void PSOCollectorStats::CheckFullPipelineStateInCache(const FGraphicsPipelineStateInitializer & Initializer,EPSOPrecacheResult PSOPrecacheResult,const FMaterialRenderProxy * MaterialRenderProxy,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 PSOCollectorIndex)
```

AST · строки 517–527

```
525 Объявляет — const FMaterial* Material = MaterialRenderProxy ? MaterialRenderProxy->GetMaterialNoFallback(GMaxRHIFeatureLevel) : nullptr;
526 Вызывает CheckFullPipelineStateInCache(Initializer, PSOPrecacheResult, Material, VFType, PrimitiveSceneProxy, PSOCollectorIndex)
```

<a id="sym-1341099"></a>

## PSOCollectorStats::CheckFullPipelineStateInCache

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 529 · function

```
void PSOCollectorStats::CheckFullPipelineStateInCache(const FGraphicsPipelineStateInitializer & Initializer,EPSOPrecacheResult PSOPrecacheResult,const FMaterial * Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 PSOCollectorIndex)
```

AST · строки 529–567

```
537 Объявляет — bool bCheckMinimalPSOPrecached = true;
538 Объявляет — uint64 PrecacheStateHash = 0;
539 Если (Initializer.StatePrecachePSOHash == 0)
541   Объявляет — FGraphicsPipelineStateInitializer LocalInitializer = Initializer;
542   Записывает в LocalInitializer.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(LocalInitializer)
543   Записывает в PSOPrecacheResult значение PipelineStateCache::CheckPipelineStateInCache(LocalInitializer)
544   Записывает в PrecacheStateHash значение PSOCollectorStats::GetPSOPrecacheHash(LocalInitializer)
545   Записывает в bCheckMinimalPSOPrecached значение false
547 Иначе
549   Записывает в PrecacheStateHash значение PSOCollectorStats::GetPSOPrecacheHash(Initializer)
552 Объявляет — bool bStatUpdated = PSOCollectorStats::GetFullPSOPrecacheStatsCollector().CheckStateInCacheByHash(EPSOPrecacheType::MeshPass, PrecacheStateHash, PSOCollectorIndex, VFType, PSOPrecacheResult);
553 Если (IsFullPrecachingValidationEnabled() && bStatUpdated && (PSOPrecacheResult == EPSOPrecacheResult::Missed || PSOPrecacheResult == EPSOPrecacheResult::TooLate))
556   Объявляет — bool bMinimalPSOPrecached = bCheckMinimalPSOPrecached ? PSOCollectorStats::GetMinimalPSOPrecacheStatsCollector().IsPrecached(Initializer.StatePrecachePSOHash) : true;
557   Если (bMinimalPSOPrecached)
559     Вызывает LogPSOMissInfo(Initializer, EPSOPrecacheMissType::FullPSO, PSOPrecacheResult, Material, VFType, PrimitiveSceneProxy, EPSOPrecacheType::MeshPass, PSOCollectorIndex, 0)
563 Если (bStatUpdated)
565   Вызывает UpdateCSVStats(PSOPrecacheResult)
```

<a id="sym-1341100"></a>

## PSOCollectorStats::CheckComputePipelineStateInCache

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 569 · function

```
void PSOCollectorStats::CheckComputePipelineStateInCache(const FComputePipelineStateInitializer & ComputeInitializer,EPSOPrecacheResult PSOPrecacheResult,const FMaterialRenderProxy * MaterialRenderProxy,int32 PSOCollectorIndex)
```

AST · строки 569–586

```
575 Объявляет — bool bStatsUpdated = PSOCollectorStats::GetFullPSOPrecacheStatsCollector().CheckStateInCache(EPSOPrecacheType::MeshPass, ComputeInitializer, PSOCollectorStats::GetPSOPrecacheHash, PSOCollectorIndex, nullptr, PSOPrecacheResult);
576 Если (IsFullPrecachingValidationEnabled() && bStatsUpdated && (PSOPrecacheResult == EPSOPrecacheResult::Missed || PSOPrecacheResult == EPSOPrecacheResult::TooLate))
578   Объявляет — const FMaterial* Material = MaterialRenderProxy ? MaterialRenderProxy->GetMaterialNoFallback(GMaxRHIFeatureLevel) : nullptr;
579   Вызывает LogPSOMissInfo(*ComputeInitializer.ComputeShader, PSOPrecacheResult, Material, EPSOPrecacheType::MeshPass, PSOCollectorIndex)
582 Если (bStatsUpdated)
584   Вызывает UpdateCSVStats(PSOPrecacheResult)
```

<a id="sym-1341101"></a>

## PSOCollectorStats::CheckGlobalComputePipelineStateInCache

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 588 · function

```
void PSOCollectorStats::CheckGlobalComputePipelineStateInCache(const FComputePipelineStateInitializer & ComputeInitializer)
```

AST · строки 588–603

```
590 Объявляет — static const int32 GlobalComputePSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(TEXT("GlobalComputePSOCollector"));
591 Объявляет — EPSOPrecacheResult PSOPrecacheResult = PipelineStateCache::CheckPipelineStateInCache(ComputeInitializer.ComputeShader);
593 Объявляет — bool bStatsUpdated = PSOCollectorStats::GetFullPSOPrecacheStatsCollector().CheckStateInCache(EPSOPrecacheType::Global, ComputeInitializer, PSOCollectorStats::GetPSOPrecacheHash, GlobalComputePSOCollectorIndex, nullptr, PSOPrecacheResult);
594 Если (IsFullPrecachingValidationEnabled() && bStatsUpdated && PSOPrecacheResult == EPSOPrecacheResult::Missed)
596   Вызывает LogPSOMissInfo(*ComputeInitializer.ComputeShader, PSOPrecacheResult, nullptr, EPSOPrecacheType::Global, GlobalComputePSOCollectorIndex)
599 Если (bStatsUpdated)
601   Вызывает UpdateCSVStats(PSOPrecacheResult)
```

<a id="sym-1341102"></a>

## PSOCollectorStats::CheckGlobalGraphicsPipelineStateInCache

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 605 · function

```
void PSOCollectorStats::CheckGlobalGraphicsPipelineStateInCache(const FGraphicsPipelineStateInitializer & Initializer,int32 GlobalPSOCollectorIndex)
```

AST · строки 605–626

```
609 Вызывает check(Initializer.StatePrecachePSOHash == 0)
611 Объявляет — FGraphicsPipelineStateInitializer LocalInitializer = Initializer;
612 Записывает в LocalInitializer.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(LocalInitializer)
613 Объявляет — EPSOPrecacheResult PSOPrecacheResult = PipelineStateCache::CheckPipelineStateInCache(LocalInitializer);
614 Объявляет — uint64 PrecacheStateHash = PSOCollectorStats::GetPSOPrecacheHash(LocalInitializer);
616 Объявляет — bool bStatUpdated = PSOCollectorStats::GetFullPSOPrecacheStatsCollector().CheckStateInCacheByHash(EPSOPrecacheType::Global, PrecacheStateHash, GlobalPSOCollectorIndex, nullptr, PSOPrecacheResult);
617 Если (IsFullPrecachingValidationEnabled() && bStatUpdated && (PSOPrecacheResult == EPSOPrecacheResult::Missed || PSOPrecacheResult == EPSOPrecacheResult::TooLate))
619   Вызывает LogPSOMissInfo(Initializer, EPSOPrecacheMissType::FullPSO, PSOPrecacheResult, nullptr, nullptr, nullptr, EPSOPrecacheType::Global, GlobalPSOCollectorIndex, 0)
622 Если (bStatUpdated)
624   Вызывает UpdateCSVStats(PSOPrecacheResult)
```

<a id="sym-1341103"></a>

## PSOCollectorStats::UpdateCSVStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 628 · function

```
void PSOCollectorStats::UpdateCSVStats(EPSOPrecacheResult PSOPrecacheResult)
```

AST · строки 628–658

```
630 Выбор ветви — switch (PSOPrecacheResult)
632   Ветка EPSOPrecacheResult::Complete
634     Вызывает CSV_CUSTOM_STAT(PSOPrecache, Hit, 1, ECsvCustomStatOp::Accumulate)
635     Выходит из ближайшего цикла или switch — break;
637   Ветка EPSOPrecacheResult::Missed
639     Вызывает CSV_CUSTOM_STAT(PSOPrecache, Miss, 1, ECsvCustomStatOp::Accumulate)
640     Выходит из ближайшего цикла или switch — break;
642   Ветка EPSOPrecacheResult::Active
643   Ветка EPSOPrecacheResult::TooLate
645     Вызывает CSV_CUSTOM_STAT(PSOPrecache, TooLate, 1, ECsvCustomStatOp::Accumulate)
646     Выходит из ближайшего цикла или switch — break;
648   Ветка EPSOPrecacheResult::Untracked
650     Вызывает CSV_CUSTOM_STAT(PSOPrecache, Untracked, 1, ECsvCustomStatOp::Accumulate)
651     Выходит из ближайшего цикла или switch — break;
653   Ветка default
655     Вызывает check(false)
```

<a id="sym-1341104"></a>

## PSOCollectorStats::UpdateGlobalStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 660 · function

```
void PSOCollectorStats::UpdateGlobalStats(EPSOPrecacheType PSOPrecacheType,const FPSOPrecacheData & PrecacheData)
```

AST · строки 660–707

```
662 Объявляет — FGlobalPSOPrecacheStats& GlobalPSOPrecacheStats = FGlobalPSOPrecacheStats::GetStats();
665 Если (PSOPrecacheType == EPSOPrecacheType::Global)
667   Вызывает GlobalPSOPrecacheStats.AddGlobalPrecacheData(PrecacheData)
670 Ветка препроцессора — #if CSV_PROFILER_STATS
671   Если (PrecacheData.Type == FPSOPrecacheData::EType::Compute)
673     Вызывает CSV_CUSTOM_STAT(PSOPrecache, PrecachedCompute, 1, ECsvCustomStatOp::Accumulate)
675   Иначе
677     Вызывает CSV_CUSTOM_STAT(PSOPrecache, PrecachedGraphics, 1, ECsvCustomStatOp::Accumulate)
681   Если (FGlobalPSOPrecacheStats::CSVStatsEnabled())
683     Если (PrecacheData.Type == FPSOPrecacheData::EType::Compute)
685       Если (PSOPrecacheType == EPSOPrecacheType::Global)
687         Вызывает GlobalPSOPrecacheStats.TotalGlobalComputePSOPrecacheRequests->Add(1)
689       Иначе
691         Вызывает GlobalPSOPrecacheStats.TotalMeshPassComputePSOPrecacheRequests->Add(1)
694     Иначе
696       Если (PSOPrecacheType == EPSOPrecacheType::Global)
698         Вызывает GlobalPSOPrecacheStats.TotalGlobalGraphicPSOPrecacheRequests->Add(1)
700       Иначе
702         Вызывает GlobalPSOPrecacheStats.TotalMeshPassGraphicPSOPrecacheRequests->Add(1)
```

<a id="sym-1341105"></a>

## GetPSOMissTypeName

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 714 · function

```
const TCHAR * GetPSOMissTypeName(EPSOPrecacheMissType Type)
```

AST · строки 714–724

```
716 Объявляет — const TCHAR* ResultString = nullptr;
717 Выбор ветви — switch (Type)
719   Ветка EPSOPrecacheMissType::ShadersOnly
719     Записывает в ResultString значение TEXT("ShadersOnly")
719     Выходит из ближайшего цикла или switch — break;
720   Ветка EPSOPrecacheMissType::MinimalPSOState
720     Записывает в ResultString значение TEXT("MinimalPSOState")
720     Выходит из ближайшего цикла или switch — break;
721   Ветка EPSOPrecacheMissType::FullPSO
721     Записывает в ResultString значение TEXT("FullPSO")
721     Выходит из ближайшего цикла или switch — break;
723 Возвращает ResultString
```

<a id="sym-1341106"></a>

## AppendCSVProfilerInfo

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 726 · function

```
void AppendCSVProfilerInfo(PSOMissStringBuilder & StringBuilder)
```

AST · строки 726–734

```
728 Ветка препроцессора — #if CSV_PROFILER_STATS
729   Если (FCsvProfiler::Get() && FCsvProfiler::Get()->IsCapturing_Renderthread())
731     Вызывает StringBuilder.Appendf(TEXT("\nFrame:\t\t\t\t\t%d"), FCsvProfiler::Get()->GetCaptureFrameNumberRT())
```

<a id="sym-1341107"></a>

## LogGeneralPSOMissInfo

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 736 · function

```
void LogGeneralPSOMissInfo(const FGraphicsPipelineStateInitializer & Initializer,const FMaterial * Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,EPSOPrecacheType PSOPrecacheType,int32 PSOCollectorIndex,EPSOPrecacheMissType MissType,EPSOPrecacheResult PrecacheResult,PSOMissStringBuilder & StringBuilder)
```

AST · строки 736–781

```
747 Вызывает StringBuilder.Appendf(TEXT("\n\nPSO PRECACHING MISS:"))
748 Вызывает AppendCSVProfilerInfo(StringBuilder)
749 Вызывает StringBuilder.Appendf(TEXT("\n\tType:\t\t\t\t\t%s"), GetPSOMissTypeName(MissType))
750 Вызывает StringBuilder.Appendf(TEXT("\n\tPSOPrecachingState:\t\t%s"), LexToString(PrecacheResult))
751 Вызывает StringBuilder.Appendf(TEXT("\n\tMaterial:\t\t\t\t%s"), Material ? *Material->GetAssetName() : TEXT("Unknown"))
752 Вызывает StringBuilder.Appendf(TEXT("\n\tVertexFactoryType:\t\t%s"), VFType ? VFType->GetName() : TEXT("None"))
753 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
754   Вызывает StringBuilder.Appendf(TEXT("\n\tMDCStatsCategory:\t\t%s"), PrimitiveSceneProxy ? *PrimitiveSceneProxy->GetMeshDrawCommandStatsCategory().ToString() : TEXT("Unknown"))
756 Если (PSOPrecacheType == EPSOPrecacheType::MeshPass)
758   Вызывает StringBuilder.Appendf(TEXT("\n\tMeshPassName:\t\t\t%s"), FPSOCollectorCreateManager::GetName(GetFeatureLevelShadingPath(GMaxRHIFeatureLevel), PSOCollectorIndex))
760 Иначе
762   Вызывает StringBuilder.Appendf(TEXT("\n\tGlobalTypeName:\t\t\t%s"), FGlobalPSOCollectorManager::GetName(PSOCollectorIndex))
764 Вызывает StringBuilder.Appendf(TEXT("\n\tShader Hashes:"))
765 Объявляет — const auto LogShaderInfo = [&](const TCHAR* ShaderTypeName, FRHIShader* RHIShader) { if (RHIShader) { StringBuilder.Appendf(TEXT("\n\t\t%s:\t\t%s"), ShaderTypeName, *(RHIShader->GetHash().ToString())); ConditionalBreakOnLogPSOMissInfoShader(RHIShader); } };
776 Вызывает LogShaderInfo(TEXT("VertexShader"), Initializer.BoundShaderState.GetVertexShader())
777 Вызывает LogShaderInfo(TEXT("PixelShader"), Initializer.BoundShaderState.GetPixelShader())
778 Вызывает LogShaderInfo(TEXT("GeometryShader"), Initializer.BoundShaderState.GetGeometryShader())
779 Вызывает LogShaderInfo(TEXT("MeshShader"), Initializer.BoundShaderState.GetMeshShader())
780 Вызывает LogShaderInfo(TEXT("AmplificationShader"), Initializer.BoundShaderState.GetAmplificationShader())
```

<a id="sym-1341108"></a>

## LogGeneralPSOMissInfo::__anond79648f00402

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 766 · function

```
LogGeneralPSOMissInfo::__anond79648f00402(const TCHAR* ShaderTypeName, FRHIShader* RHIShader)
```

Лямбда AST · строки 766–773

```
765 Захват лямбды — [&]
767 Если (RHIShader)
769   Вызывает StringBuilder.Appendf(TEXT("\n\t\t%s:\t\t%s"), ShaderTypeName, *(RHIShader->GetHash().ToString()))
771   Вызывает ConditionalBreakOnLogPSOMissInfoShader(RHIShader)
```

<a id="sym-1341109"></a>

## LogMaterialPSOPrecacheRequestData

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 785 · function

```
void LogMaterialPSOPrecacheRequestData(const FMaterial & Material,const FVertexFactoryType * VFType,PSOMissStringBuilder & StringBuilder)
```

AST · строки 785–807

```
787 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs = Material.GetMaterialPSOPrecacheRequestIDs();
788 Если (MaterialPSOPrecacheRequestIDs.Num() > 0)
790   Перебор — for (FMaterialPSOPrecacheRequestID RequestID : MaterialPSOPrecacheRequestIDs)
792     Объявляет — FMaterialPSOPrecacheParams MaterialPSOPrecacheParams = GetMaterialPSOPrecacheParams(RequestID);
793     Вызывает check(MaterialPSOPrecacheParams.Material == &Material)
794     Объявляет — const TCHAR* CachedVFTypeName = MaterialPSOPrecacheParams.VertexFactoryData.VertexFactoryType ? MaterialPSOPrecacheParams.VertexFactoryData.VertexFactoryType->GetName() : TEXT("None");
795     Вызывает StringBuilder.Appendf(TEXT("\n\t\tPrecached with:\t\t%s (PSOPrecacheParamData: %d)"), CachedVFTypeName, MaterialPSOPrecacheParams.PrecachePSOParams.Data)
796     Если (MaterialPSOPrecacheParams.VertexFactoryData.VertexFactoryType == VFType)
803 Иначе
805   Вызывает StringBuilder.Appendf(TEXT("\n\t\tMaterial not precached yet"))
```

<a id="sym-1341110"></a>

## CompareStateAndLogChanges

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 810 · function

```
void CompareStateAndLogChanges(const TCHAR * StateName,uint32 LHSState,uint32 RHSState,PSOMissStringBuilder & StringBuilder)
```

AST · строки 810–818

```
812 Если (LHSState != RHSState)
814   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t* %s different:"), StateName)
815   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tPrecached:\t%d"), LHSState)
816   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tRequested:\t%d"), RHSState)
```

<a id="sym-1341111"></a>

## CompareStateAndLogFloatChanges

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 821 · function

```
void CompareStateAndLogFloatChanges(const TCHAR * StateName,float LHSState,float RHSState,PSOMissStringBuilder & StringBuilder)
```

AST · строки 821–829

```
823 Если (LHSState != RHSState)
825   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t* %s different:"), StateName)
826   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tPrecached:\t%f"), LHSState)
827   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tRequested:\t%f"), RHSState)
```

<a id="sym-1341112"></a>

## LogVertexElement

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 831 · function

```
void LogVertexElement(const FVertexElement & VertexElement,PSOMissStringBuilder & StringBuilder)
```

AST · строки 831–839

```
833 Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tStreamIndex:\t\t%d"), VertexElement.StreamIndex)
834 Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tOffset:\t\t\t\t%d"), VertexElement.Offset)
835 Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tType:\t\t\t\t%d"), VertexElement.Type.GetIntValue())
836 Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tAttributeIndex:\t\t%d"), VertexElement.AttributeIndex)
837 Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tStride:\t\t\t\t%d"), VertexElement.Stride)
838 Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t\t\tbUseInstanceIndex:\t%d"), VertexElement.bUseInstanceIndex)
```

<a id="sym-1341113"></a>

## CompareVertexDeclarationAndLogChanges

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 841 · function

```
void CompareVertexDeclarationAndLogChanges(FRHIVertexDeclaration * PrecachedDeclaration,FRHIVertexDeclaration * RequestedDeclaration,PSOMissStringBuilder & StringBuilder)
```

AST · строки 841–886

```
843 Если (PrecachedDeclaration == nullptr)
845   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t- Missing vertex declaration on precached PSO"))
847 Иначе
847   Если (RequestedDeclaration == nullptr)
849     Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t- Missing vertex declaration on requested PSO"))
851   Иначе
851     Если (PrecachedDeclaration->GetPrecachePSOHash() != RequestedDeclaration->GetPrecachePSOHash())
853       Объявляет — FVertexDeclarationElementList PrecachedDeclarationInitializer, RequestedDeclarationInitializer;
854       Вызывает PrecachedDeclaration->GetInitializer(PrecachedDeclarationInitializer)
855       Вызывает RequestedDeclaration->GetInitializer(RequestedDeclarationInitializer)
857       Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t- VertexDeclaration different:"))
858       Объявляет — TCHAR VertexElementIndexBuffer[64] = { 0 };
859       Цикл — for (int32 VertexElementIndex = 0; VertexElementIndex < MaxVertexElementCount; ++VertexElementIndex)
861         Вызывает FCString::Sprintf(VertexElementIndexBuffer, TEXT("VertexElement %d"), VertexElementIndex)
862         Если (VertexElementIndex < RequestedDeclarationInitializer.Num() && VertexElementIndex < PrecachedDeclarationInitializer.Num() && PrecachedDeclarationInitializer[VertexElementIndex] != RequestedDeclarationInitializer[VertexElementIndex])
865           Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t  - %s different:"), VertexElementIndexBuffer)
867           Вызывает CompareStateAndLogChanges(TEXT("StreamIndex"), uint32(PrecachedDeclarationInitializer[VertexElementIndex].StreamIndex), uint32(RequestedDeclarationInitializer[VertexElementIndex].StreamIndex), StringBuilder)
868           Вызывает CompareStateAndLogChanges(TEXT("Offset"), uint32(PrecachedDeclarationInitializer[VertexElementIndex].Offset), uint32(RequestedDeclarationInitializer[VertexElementIndex].Offset), StringBuilder)
869           Вызывает CompareStateAndLogChanges(TEXT("Type"), uint32(PrecachedDeclarationInitializer[VertexElementIndex].Type.GetValue()), uint32(RequestedDeclarationInitializer[VertexElementIndex].Type.GetValue()), StringBuilder)
870           Вызывает CompareStateAndLogChanges(TEXT("AttributeIndex"), uint32(PrecachedDeclarationInitializer[VertexElementIndex].AttributeIndex), uint32(RequestedDeclarationInitializer[VertexElementIndex].AttributeIndex), StringBuilder)
871           Вызывает CompareStateAndLogChanges(TEXT("Stride"), uint32(PrecachedDeclarationInitializer[VertexElementIndex].Stride), uint32(RequestedDeclarationInitializer[VertexElementIndex].Stride), StringBuilder)
872           Вызывает CompareStateAndLogChanges(TEXT("bUseInstanceIndex"), uint32(PrecachedDeclarationInitializer[VertexElementIndex].bUseInstanceIndex), uint32(RequestedDeclarationInitializer[VertexElementIndex].bUseInstanceIndex), StringBuilder)
874         Иначе
874           Если (VertexElementIndex < RequestedDeclarationInitializer.Num() && VertexElementIndex >= PrecachedDeclarationInitializer.Num())
876             Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t  - %s requested but not precached:"), VertexElementIndexBuffer)
877             Вызывает LogVertexElement(RequestedDeclarationInitializer[VertexElementIndex], StringBuilder)
879           Иначе
879             Если (VertexElementIndex < PrecachedDeclarationInitializer.Num() && VertexElementIndex >= RequestedDeclarationInitializer.Num())
881               Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t  - %s precached but not requested:"), VertexElementIndexBuffer)
882               Вызывает LogVertexElement(PrecachedDeclarationInitializer[VertexElementIndex], StringBuilder)
```

<a id="sym-1341114"></a>

## CompareRHIBlendStateAndLogChanges

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 888 · function

```
void CompareRHIBlendStateAndLogChanges(FRHIBlendState * LHSState,FRHIBlendState * RHSState,PSOMissStringBuilder & StringBuilder)
```

AST · строки 888–932

```
890 Если (!MatchRHIState<FRHIBlendState, FBlendStateInitializerRHI>(LHSState, RHSState))
892   Объявляет — FBlendStateInitializerRHI LHSStateInitializer, RHSStateInitializer;
893   Если (LHSState)
895     Вызывает LHSState->GetInitializer(LHSStateInitializer)
897   Если (RHSState)
899     Вызывает RHSState->GetInitializer(RHSStateInitializer)
902   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t- BlendState different:"))
903   Вызывает CompareStateAndLogChanges(TEXT("UseIndependentRenderTargetBlendStates"), LHSStateInitializer.bUseIndependentRenderTargetBlendStates, RHSStateInitializer.bUseIndependentRenderTargetBlendStates, StringBuilder)
904   Вызывает CompareStateAndLogChanges(TEXT("UseAlphaToCoverage"), LHSStateInitializer.bUseAlphaToCoverage, RHSStateInitializer.bUseAlphaToCoverage, StringBuilder)
906   Объявляет — TCHAR ColorBlendOpBuffer[64] = { 0 };
907   Объявляет — TCHAR ColorSrcBlendBuffer[64] = { 0 };
908   Объявляет — TCHAR ColorDestBlendBuffer[64] = { 0 };
909   Объявляет — TCHAR AlphaBlendOpBuffer[64] = { 0 };
910   Объявляет — TCHAR AlphaSrcBlendBuffer[64] = { 0 };
911   Объявляет — TCHAR AlphaDestBlendBuffer[64] = { 0 };
912   Объявляет — TCHAR ColorWriteMaskBuffer[64] = { 0 };
913   Цикл — for (int32 RTIndex = 0; RTIndex < MaxSimultaneousRenderTargets; ++RTIndex)
915     Вызывает FCString::Sprintf(ColorBlendOpBuffer, TEXT("ColorBlendOp %d"), RTIndex)
916     Вызывает FCString::Sprintf(ColorSrcBlendBuffer, TEXT("ColorSrcBlend %d"), RTIndex)
917     Вызывает FCString::Sprintf(ColorDestBlendBuffer, TEXT("ColorDestBlend %d"), RTIndex)
918     Вызывает FCString::Sprintf(AlphaBlendOpBuffer, TEXT("AlphaBlendOp %d"), RTIndex)
919     Вызывает FCString::Sprintf(AlphaSrcBlendBuffer, TEXT("AlphaSrcBlend %d"), RTIndex)
920     Вызывает FCString::Sprintf(AlphaDestBlendBuffer, TEXT("AlphaDestBlend %d"), RTIndex)
921     Вызывает FCString::Sprintf(ColorWriteMaskBuffer, TEXT("ColorWriteMask %d"), RTIndex)
923     Вызывает CompareStateAndLogChanges(ColorBlendOpBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].ColorBlendOp.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].ColorBlendOp.GetValue()), StringBuilder)
924     Вызывает CompareStateAndLogChanges(ColorSrcBlendBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].ColorSrcBlend.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].ColorSrcBlend.GetValue()), StringBuilder)
925     Вызывает CompareStateAndLogChanges(ColorDestBlendBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].ColorDestBlend.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].ColorDestBlend.GetValue()), StringBuilder)
926     Вызывает CompareStateAndLogChanges(AlphaBlendOpBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].AlphaBlendOp.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].AlphaBlendOp.GetValue()), StringBuilder)
927     Вызывает CompareStateAndLogChanges(AlphaSrcBlendBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].AlphaSrcBlend.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].AlphaSrcBlend.GetValue()), StringBuilder)
928     Вызывает CompareStateAndLogChanges(AlphaDestBlendBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].AlphaDestBlend.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].AlphaDestBlend.GetValue()), StringBuilder)
929     Вызывает CompareStateAndLogChanges(ColorWriteMaskBuffer, uint32(LHSStateInitializer.RenderTargets[RTIndex].ColorWriteMask.GetValue()), uint32(RHSStateInitializer.RenderTargets[RTIndex].ColorWriteMask.GetValue()), StringBuilder)
```

<a id="sym-1341115"></a>

## CompareRHIDepthStencilStateAndLogChanges

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 934 · function

```
void CompareRHIDepthStencilStateAndLogChanges(FRHIDepthStencilState * LHSState,FRHIDepthStencilState * RHSState,PSOMissStringBuilder & StringBuilder)
```

AST · строки 934–964

```
936 Если (!MatchRHIState<FRHIDepthStencilState, FDepthStencilStateInitializerRHI>(LHSState, RHSState))
938   Объявляет — FDepthStencilStateInitializerRHI LHSStateInitializer, RHSStateInitializer;
939   Если (LHSState)
941     Вызывает LHSState->GetInitializer(LHSStateInitializer)
943   Если (RHSState)
945     Вызывает RHSState->GetInitializer(RHSStateInitializer)
948   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t- DepthStencilState different:"))
949   Вызывает CompareStateAndLogChanges(TEXT("bEnableDepthWrite"), LHSStateInitializer.bEnableDepthWrite, RHSStateInitializer.bEnableDepthWrite, StringBuilder)
950   Вызывает CompareStateAndLogChanges(TEXT("DepthTest"), LHSStateInitializer.DepthTest, RHSStateInitializer.DepthTest, StringBuilder)
951   Вызывает CompareStateAndLogChanges(TEXT("bEnableFrontFaceStencil"), LHSStateInitializer.bEnableFrontFaceStencil, RHSStateInitializer.bEnableFrontFaceStencil, StringBuilder)
952   Вызывает CompareStateAndLogChanges(TEXT("FrontFaceStencilTest"), LHSStateInitializer.FrontFaceStencilTest, RHSStateInitializer.FrontFaceStencilTest, StringBuilder)
953   Вызывает CompareStateAndLogChanges(TEXT("FrontFaceStencilFailStencilOp"), LHSStateInitializer.FrontFaceStencilFailStencilOp, RHSStateInitializer.FrontFaceStencilFailStencilOp, StringBuilder)
954   Вызывает CompareStateAndLogChanges(TEXT("FrontFaceDepthFailStencilOp"), LHSStateInitializer.FrontFaceDepthFailStencilOp, RHSStateInitializer.FrontFaceDepthFailStencilOp, StringBuilder)
955   Вызывает CompareStateAndLogChanges(TEXT("FrontFacePassStencilOp"), LHSStateInitializer.FrontFacePassStencilOp, RHSStateInitializer.FrontFacePassStencilOp, StringBuilder)
956   Вызывает CompareStateAndLogChanges(TEXT("bEnableBackFaceStencil"), LHSStateInitializer.bEnableBackFaceStencil, RHSStateInitializer.bEnableBackFaceStencil, StringBuilder)
957   Вызывает CompareStateAndLogChanges(TEXT("BackFaceStencilTest"), LHSStateInitializer.BackFaceStencilTest, RHSStateInitializer.BackFaceStencilTest, StringBuilder)
958   Вызывает CompareStateAndLogChanges(TEXT("BackFaceStencilFailStencilOp"), LHSStateInitializer.BackFaceStencilFailStencilOp, RHSStateInitializer.BackFaceStencilFailStencilOp, StringBuilder)
959   Вызывает CompareStateAndLogChanges(TEXT("BackFaceDepthFailStencilOp"), LHSStateInitializer.BackFaceDepthFailStencilOp, RHSStateInitializer.BackFaceDepthFailStencilOp, StringBuilder)
960   Вызывает CompareStateAndLogChanges(TEXT("BackFacePassStencilOp"), LHSStateInitializer.BackFacePassStencilOp, RHSStateInitializer.BackFacePassStencilOp, StringBuilder)
961   Вызывает CompareStateAndLogChanges(TEXT("StencilReadMask"), LHSStateInitializer.StencilReadMask, RHSStateInitializer.StencilReadMask, StringBuilder)
962   Вызывает CompareStateAndLogChanges(TEXT("StencilWriteMask"), LHSStateInitializer.StencilWriteMask, RHSStateInitializer.StencilWriteMask, StringBuilder)
```

<a id="sym-1341116"></a>

## CompareRHIRasterizerStateAndLogChanges

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 966 · function

```
void CompareRHIRasterizerStateAndLogChanges(FRHIRasterizerState * LHSState,FRHIRasterizerState * RHSState,PSOMissStringBuilder & StringBuilder)
```

AST · строки 966–988

```
968 Если (!MatchRHIState<FRHIRasterizerState, FRasterizerStateInitializerRHI>(LHSState, RHSState))
970   Объявляет — FRasterizerStateInitializerRHI LHSStateInitializer, RHSStateInitializer;
971   Если (LHSState)
973     Вызывает LHSState->GetInitializer(LHSStateInitializer)
975   Если (RHSState)
977     Вызывает RHSState->GetInitializer(RHSStateInitializer)
980   Вызывает StringBuilder.Appendf(TEXT("\n\t\t\t- RasterizerState different:"))
981   Вызывает CompareStateAndLogChanges(TEXT("FillMode"), LHSStateInitializer.FillMode, RHSStateInitializer.FillMode, StringBuilder)
982   Вызывает CompareStateAndLogChanges(TEXT("CullMode"), LHSStateInitializer.CullMode, RHSStateInitializer.CullMode, StringBuilder)
983   Вызывает CompareStateAndLogFloatChanges(TEXT("DepthBias"), LHSStateInitializer.DepthBias, RHSStateInitializer.DepthBias, StringBuilder)
984   Вызывает CompareStateAndLogFloatChanges(TEXT("SlopeScaleDepthBias"), LHSStateInitializer.SlopeScaleDepthBias, RHSStateInitializer.SlopeScaleDepthBias, StringBuilder)
985   Вызывает CompareStateAndLogChanges(TEXT("DepthClipMode"), uint32(LHSStateInitializer.DepthClipMode), uint32(RHSStateInitializer.DepthClipMode), StringBuilder)
986   Вызывает CompareStateAndLogChanges(TEXT("bAllowMSAA"), LHSStateInitializer.bAllowMSAA, RHSStateInitializer.bAllowMSAA, StringBuilder)
```

<a id="sym-1341117"></a>

## IsUsingDefaultMaterial

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 990 · function

```
bool IsUsingDefaultMaterial(const FMaterial & Material,const FVertexFactoryType * VFType,int32 PSOCollectorIndex)
```

AST · строки 990–1010

```
995 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs = Material.GetMaterialPSOPrecacheRequestIDs();
996 Перебор — for (FMaterialPSOPrecacheRequestID RequestID : MaterialPSOPrecacheRequestIDs)
999   Объявляет — FPSOPrecacheDataArray PSOPrecacheDataArray = GetMaterialPSOPrecacheData(RequestID);
1000   Перебор — for (FPSOPrecacheData& PSOPrecacheData : PSOPrecacheDataArray)
1002     Если (PSOPrecacheData.PSOCollectorIndex == PSOCollectorIndex && PSOPrecacheData.VertexFactoryType == VFType && PSOPrecacheData.bDefaultMaterial != 0)
1004       Возвращает true
1009 Возвращает false
```

<a id="sym-1341118"></a>

## GetEffectiveMaterial

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1012 · function

```
const FMaterial * GetEffectiveMaterial(const FMaterial * Material,const FVertexFactoryType * VFType,int32 PSOCollectorIndex,PSOMissStringBuilder & StringBuilder)
```

AST · строки 1012–1032

```
1018 Объявляет — const FMaterial* EffectiveMaterial = Material;
1019 Если (Material)
1022   Объявляет — bool bUsingDefaultMaterial = IsUsingDefaultMaterial(*Material, VFType, PSOCollectorIndex);
1023   Если (bUsingDefaultMaterial)
1025     Объявляет — EMaterialQualityLevel::Type ActiveQualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
1026     Записывает в EffectiveMaterial значение UMaterial::GetDefaultMaterial(Material->GetMaterialDomain())->GetMaterialResource(Material->GetShaderPlatform(), ActiveQualityLevel)
1028     Вызывает StringBuilder.Appendf(TEXT("\n\tUsing Default Material"))
1031 Возвращает EffectiveMaterial
```

<a id="sym-1341119"></a>

## FindShaderMatchingPrecacheData

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1034 · function

```
FPSOPrecacheDataArray FindShaderMatchingPrecacheData(const FGraphicsPipelineStateInitializer & Initializer,const FMaterial * Material)
```

AST · строки 1034–1080

```
1038 Объявляет — const auto MatchShader = [&](FRHIShader* LHS, FRHIShader* RHS) { if (LHS) { return RHS && LHS->GetHash() == RHS->GetHash(); } return RHS == nullptr; };
1047 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs = Material->GetMaterialPSOPrecacheRequestIDs();
1049 Объявляет — FPSOPrecacheDataArray MatchingPSOPrecacheData;
1050 Объявляет — TArray<uint64> TrackedMinimalPSOData;
1051 Перебор — for (FMaterialPSOPrecacheRequestID RequestID : MaterialPSOPrecacheRequestIDs)
1054   Объявляет — FPSOPrecacheDataArray PSOPrecacheDataArray = GetMaterialPSOPrecacheData(RequestID);
1055   Перебор — for (FPSOPrecacheData& PSOPrecacheData : PSOPrecacheDataArray)
1057     Если (PSOPrecacheData.Type == FPSOPrecacheData::EType::Graphics)
1060       Если (TrackedMinimalPSOData.Contains(PSOPrecacheData.GraphicsPSOInitializer.StatePrecachePSOHash))
1062         Переходит к следующей итерации — continue;
1065       Объявляет — bool bMatchShader = MatchShader(Initializer.BoundShaderState.GetVertexShader(), PSOPrecacheData.GraphicsPSOInitializer.BoundShaderState.GetVertexShader());
1066       Записывает в bMatchShader значение bMatchShader && MatchShader(Initializer.BoundShaderState.GetPixelShader(), PSOPrecacheData.GraphicsPSOInitializer.BoundShaderState.GetPixelShader())
1067       Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1068         Записывает в bMatchShader значение bMatchShader && MatchShader(Initializer.BoundShaderState.GetGeometryShader(), PSOPrecacheData.GraphicsPSOInitializer.BoundShaderState.GetGeometryShader())
1070       Если (bMatchShader)
1072         Вызывает MatchingPSOPrecacheData.Add(PSOPrecacheData)
1073         Вызывает TrackedMinimalPSOData.Add(PSOPrecacheData.GraphicsPSOInitializer.StatePrecachePSOHash)
1079 Возвращает MatchingPSOPrecacheData
```

<a id="sym-1341120"></a>

## FindShaderMatchingPrecacheData::__anond79648f00502

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1039 · function

```
FindShaderMatchingPrecacheData::__anond79648f00502(FRHIShader* LHS, FRHIShader* RHS)
```

Лямбда AST · строки 1039–1045

```
1038 Захват лямбды — [&]
1040 Если (LHS)
1042   Возвращает RHS && LHS->GetHash() == RHS->GetHash()
1044 Возвращает RHS == nullptr
```

<a id="sym-1341121"></a>

## LogMinimalPSOStateMissInfo

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1082 · function

```
void LogMinimalPSOStateMissInfo(const FGraphicsPipelineStateInitializer & Initializer,const FMaterial & Material,const FVertexFactoryType * VFType,int32 PSOCollectorIndex,uint64 ShadersOnlyPSOInitializerHash,PSOMissStringBuilder & StringBuilder)
```

AST · строки 1082–1138

```
1090 Объявляет — FString PrecachedMaterialName;
1091 Объявляет — int32 PrecachedPSOCollectorIndex;
1092 Объявляет — const FVertexFactoryType* PrecachedVertexFactoryType;
1095 Объявляет — bool bShaderOnlyPrecached = PSOCollectorStats::GetShadersOnlyPSOPrecacheStatsCollector().GetPrecacheData(ShadersOnlyPSOInitializerHash, PrecachedMaterialName, PrecachedPSOCollectorIndex, PrecachedVertexFactoryType);
1096 Вызывает check(bShaderOnlyPrecached)
1099 Объявляет — const FMaterial* EffectiveMaterial = GetEffectiveMaterial(&Material, VFType, PSOCollectorIndex, StringBuilder);
1101 Вызывает StringBuilder.Appendf(TEXT("\n\n\tShadersOnly precache information:"))
1102 Вызывает StringBuilder.Appendf(TEXT("\n\tMaterial:\t\t\t\t%s"), *PrecachedMaterialName)
1103 Вызывает StringBuilder.Appendf(TEXT("\n\tVertexFactoryType:\t\t%s"), PrecachedVertexFactoryType ? PrecachedVertexFactoryType->GetName() : TEXT("None"))
1104 Вызывает StringBuilder.Appendf(TEXT("\n\tPassName:\t\t\t\t%s"), FPSOCollectorCreateManager::GetName(GetFeatureLevelShadingPath(GMaxRHIFeatureLevel), PrecachedPSOCollectorIndex))
1106 Вызывает StringBuilder.Appendf(TEXT("\n\n\tMissed Info:"))
1109 Объявляет — FPSOPrecacheDataArray MatchingPSOPrecacheData = FindShaderMatchingPrecacheData(Initializer, EffectiveMaterial);
1110 Если (MatchingPSOPrecacheData.Num() > 0)
1112   Перебор — for (FPSOPrecacheData& PSOPrecacheData : MatchingPSOPrecacheData)
1114     Вызывает StringBuilder.Appendf(TEXT("\n\t\t- Found PSO With same shaders & different state:"))
1115     Вызывает StringBuilder.Appendf(TEXT("\n\t\t\tVertexFactoryType:\t\t%s"), PSOPrecacheData.VertexFactoryType ? PSOPrecacheData.VertexFactoryType->GetName() : TEXT("None"))
1116     Вызывает StringBuilder.Appendf(TEXT("\n\t\t\tPassName:\t\t\t\t%s"), FPSOCollectorCreateManager::GetName(GetFeatureLevelShadingPath(GMaxRHIFeatureLevel), PSOPrecacheData.PSOCollectorIndex))
1117     Вызывает StringBuilder.Appendf(TEXT("\n\t\t  Differences:"))
1119     Вызывает CompareVertexDeclarationAndLogChanges(PSOPrecacheData.GraphicsPSOInitializer.BoundShaderState.VertexDeclarationRHI, Initializer.BoundShaderState.VertexDeclarationRHI, StringBuilder)
1121     Вызывает CompareRHIBlendStateAndLogChanges(PSOPrecacheData.GraphicsPSOInitializer.BlendState, Initializer.BlendState, StringBuilder)
1122     Вызывает CompareRHIDepthStencilStateAndLogChanges(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilState, Initializer.DepthStencilState, StringBuilder)
1123     Вызывает CompareRHIRasterizerStateAndLogChanges(PSOPrecacheData.GraphicsPSOInitializer.RasterizerState, Initializer.RasterizerState, StringBuilder)
1125     Вызывает CompareStateAndLogChanges(TEXT("DepthBounds"), uint32(PSOPrecacheData.GraphicsPSOInitializer.bDepthBounds), uint32(Initializer.bDepthBounds), StringBuilder)
1126     Вызывает CompareStateAndLogChanges(TEXT("DrawShadingRate"), uint32(PSOPrecacheData.GraphicsPSOInitializer.ShadingRate), uint32(Initializer.ShadingRate), StringBuilder)
1127     Вызывает CompareStateAndLogChanges(TEXT("PrimitiveType"), uint32(PSOPrecacheData.GraphicsPSOInitializer.PrimitiveType), uint32(Initializer.PrimitiveType), StringBuilder)
1133 Иначе
1135   Вызывает StringBuilder.Appendf(TEXT("\n\t\tFound no PSOs with same shaders for this material."))
1136   Вызывает LogMaterialPSOPrecacheRequestData(Material, VFType, StringBuilder)
```

<a id="sym-1341122"></a>

## LogFullPSOStateMissInfo

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1140 · function

```
void LogFullPSOStateMissInfo(const FGraphicsPipelineStateInitializer & Initializer,const FMaterial * Material,const FVertexFactoryType * VFType,int32 PSOCollectorIndex,PSOMissStringBuilder & StringBuilder)
```

AST · строки 1140–1200

```
1147 Объявляет — const FMaterial* EffectiveMaterial = GetEffectiveMaterial(Material, VFType, PSOCollectorIndex, StringBuilder);
1148 Если (EffectiveMaterial)
1150   Вызывает StringBuilder.Appendf(TEXT("\n\n\tMissed Info:"))
1153   Объявляет — FPSOPrecacheDataArray MatchingPSOPrecacheData = FindShaderMatchingPrecacheData(Initializer, EffectiveMaterial);
1154   Если (MatchingPSOPrecacheData.Num() > 0)
1156     Перебор — for (FPSOPrecacheData& PSOPrecacheData : MatchingPSOPrecacheData)
1158       Если (PSOPrecacheData.GraphicsPSOInitializer.StatePrecachePSOHash == Initializer.StatePrecachePSOHash)
1160         Вызывает StringBuilder.Appendf(TEXT("\n\t\tFound PSO With same state PSO hash & different render target data:"))
1161         Вызывает StringBuilder.Appendf(TEXT("\n\t\tDifferences:"))
1163         Вызывает CompareStateAndLogChanges(TEXT("RenderTargetsEnabled"), uint32(PSOPrecacheData.GraphicsPSOInitializer.RenderTargetsEnabled), uint32(Initializer.RenderTargetsEnabled), StringBuilder)
1164         Объявляет — TCHAR RTFormatBuffer[64] = { 0 };
1165         Объявляет — TCHAR RTFlagsBuffer[64] = { 0 };
1166         Цикл — for (int32 RTIndex = 0; RTIndex < MaxSimultaneousRenderTargets; ++RTIndex)
1168           Вызывает FCString::Sprintf(RTFormatBuffer, TEXT("RenderTargetFormat %d"), RTIndex)
1169           Вызывает FCString::Sprintf(RTFlagsBuffer, TEXT("RenderTargetFlags %d"), RTIndex)
1170           Вызывает CompareStateAndLogChanges(RTFormatBuffer, uint32(PSOPrecacheData.GraphicsPSOInitializer.RenderTargetFormats[RTIndex]), uint32(Initializer.RenderTargetFormats[RTIndex]), StringBuilder)
1171           Вызывает CompareStateAndLogChanges(RTFlagsBuffer, uint32(PSOPrecacheData.GraphicsPSOInitializer.RenderTargetFlags[RTIndex]), uint32(Initializer.RenderTargetFlags[RTIndex]), StringBuilder)
1173         Вызывает CompareStateAndLogChanges(TEXT("DepthStencilTargetFormat"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilTargetFormat), uint32(Initializer.DepthStencilTargetFormat), StringBuilder)
1174         Вызывает CompareStateAndLogChanges(TEXT("DepthStencilTargetFlag"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilTargetFlag), uint32(Initializer.DepthStencilTargetFlag), StringBuilder)
1175         Вызывает CompareStateAndLogChanges(TEXT("DepthTargetLoadAction"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthTargetLoadAction), uint32(Initializer.DepthTargetLoadAction), StringBuilder)
1176         Вызывает CompareStateAndLogChanges(TEXT("DepthTargetStoreAction"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthTargetStoreAction), uint32(Initializer.DepthTargetStoreAction), StringBuilder)
1177         Вызывает CompareStateAndLogChanges(TEXT("StencilTargetLoadAction"), uint32(PSOPrecacheData.GraphicsPSOInitializer.StencilTargetLoadAction), uint32(Initializer.StencilTargetLoadAction), StringBuilder)
1178         Вызывает CompareStateAndLogChanges(TEXT("StencilTargetStoreAction"), uint32(PSOPrecacheData.GraphicsPSOInitializer.StencilTargetStoreAction), uint32(Initializer.StencilTargetStoreAction), StringBuilder)
1179         Если (PSOPrecacheData.GraphicsPSOInitializer.DepthStencilAccess != Initializer.DepthStencilAccess)
1181           Вызывает CompareStateAndLogChanges(TEXT("DepthWrite"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilAccess.IsDepthWrite()), uint32(Initializer.DepthStencilAccess.IsDepthWrite()), StringBuilder)
1182           Вызывает CompareStateAndLogChanges(TEXT("DepthRead"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilAccess.IsDepthRead()), uint32(Initializer.DepthStencilAccess.IsDepthRead()), StringBuilder)
1183           Вызывает CompareStateAndLogChanges(TEXT("StencilWrite"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilAccess.IsStencilWrite()), uint32(Initializer.DepthStencilAccess.IsStencilWrite()), StringBuilder)
1184           Вызывает CompareStateAndLogChanges(TEXT("StencilRead"), uint32(PSOPrecacheData.GraphicsPSOInitializer.DepthStencilAccess.IsStencilRead()), uint32(Initializer.DepthStencilAccess.IsStencilRead()), StringBuilder)
1186         Вызывает CompareStateAndLogChanges(TEXT("NumSamples"), uint32(PSOPrecacheData.GraphicsPSOInitializer.NumSamples), uint32(Initializer.NumSamples), StringBuilder)
1187         Вызывает CompareStateAndLogChanges(TEXT("SubpassHint"), uint32(PSOPrecacheData.GraphicsPSOInitializer.SubpassHint), uint32(Initializer.SubpassHint), StringBuilder)
1188         Вызывает CompareStateAndLogChanges(TEXT("SubpassIndex"), uint32(PSOPrecacheData.GraphicsPSOInitializer.SubpassIndex), uint32(Initializer.SubpassIndex), StringBuilder)
1189         Вызывает CompareStateAndLogChanges(TEXT("MultiViewCount"), uint32(PSOPrecacheData.GraphicsPSOInitializer.MultiViewCount), uint32(Initializer.MultiViewCount), StringBuilder)
1190         Вызывает CompareStateAndLogChanges(TEXT("HasFragmentDensityAttachment"), uint32(PSOPrecacheData.GraphicsPSOInitializer.bHasFragmentDensityAttachment), uint32(Initializer.bHasFragmentDensityAttachment), StringBuilder)
1191         Вызывает CompareStateAndLogChanges(TEXT("ConservativeRasterization"), uint32(PSOPrecacheData.GraphicsPSOInitializer.ConservativeRasterization), uint32(Initializer.ConservativeRasterization), StringBuilder)
1196 Иначе
1198   Вызывает StringBuilder.Appendf(TEXT("\n\n\tNo material found so no extra information on miss"))
```

<a id="sym-1341123"></a>

## LogPSOMissInfo

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1204 · function

```
void LogPSOMissInfo(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer,EPSOPrecacheMissType MissType,EPSOPrecacheResult Result,const FMaterial * Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,EPSOPrecacheType PSOPrecacheType,int32 PSOCollectorIndex,uint64 ShadersOnlyPSOInitializerHash)
```

AST · строки 1204–1270

```
1215 Объявляет — PSOMissStringBuilder StringBuilder;
1216 Вызывает LogGeneralPSOMissInfo(GraphicsPSOInitializer, Material, VFType, PrimitiveSceneProxy, PSOPrecacheType, PSOCollectorIndex, MissType, Result, StringBuilder)
1218 Ветка препроцессора — #if PSO_PRECACHING_TRACKING
1219   Если (Result == EPSOPrecacheResult::Untracked)
1221     Вызывает check(MissType == EPSOPrecacheMissType::ShadersOnly)
1222     Операция — StringBuilder << TEXT("\n\n\tUntracked Info:")
1223     Если (!VFType->SupportsPSOPrecaching())
1225       Операция — StringBuilder << TEXT("\n\t\t- VertexFactory doesn't support PSO precaching.")
1227     Если (!PSOCollectorStats::FPrecacheStatsCollector::IsStateTracked(PSOPrecacheType, PSOCollectorIndex, nullptr))
1229       Операция — StringBuilder << TEXT("\n\t\t- MeshPassProcessor doesn't support PSO precaching.")
1232   Иначе
1232     Если (Result == EPSOPrecacheResult::Missed)
1234       Выбор ветви — switch (MissType)
1236         Ветка EPSOPrecacheMissType::ShadersOnly
1238           Вызывает check(Material)
1239           Операция — StringBuilder << TEXT("\n\n\tMissed Info:")
1240           Вызывает LogMaterialPSOPrecacheRequestData(*Material, VFType, StringBuilder)
1241           Выходит из ближайшего цикла или switch — break;
1243         Ветка EPSOPrecacheMissType::MinimalPSOState
1245           Вызывает check(Material)
1246           Вызывает LogMinimalPSOStateMissInfo(GraphicsPSOInitializer, *Material, VFType, PSOCollectorIndex, ShadersOnlyPSOInitializerHash, StringBuilder)
1247           Выходит из ближайшего цикла или switch — break;
1249         Ветка EPSOPrecacheMissType::FullPSO
1251           Вызывает LogFullPSOStateMissInfo(GraphicsPSOInitializer, Material, VFType, PSOCollectorIndex, StringBuilder)
1252           Выходит из ближайшего цикла или switch — break;
1256     Иначе
1256       Если (Result == EPSOPrecacheResult::TooLate)
1258         Вызывает check(MissType == EPSOPrecacheMissType::FullPSO)
1262       Иначе
1265         Вызывает check(false)
1269 Вызывает UE_LOGF(LogEngine, Log, "%ls\n", StringBuilder.ToString())
```

<a id="sym-1341124"></a>

## LogPSOMissInfo

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1272 · function

```
void LogPSOMissInfo(const FRHIComputeShader & ComputeShader,EPSOPrecacheResult PrecacheResult,const FMaterial * Material,EPSOPrecacheType PSOPrecacheType,int32 PSOCollectorIndex)
```

AST · строки 1272–1303

```
1279 Объявляет — PSOMissStringBuilder StringBuilder;
1280 Вызывает StringBuilder.Appendf(TEXT("\n\nPSO PRECACHING MISS:"))
1281 Вызывает AppendCSVProfilerInfo(StringBuilder)
1282 Вызывает StringBuilder.Appendf(TEXT("\n\tType:\t\t\t\t\t%s"), TEXT("Compute"))
1283 Вызывает StringBuilder.Appendf(TEXT("\n\tPSOPrecachingState:\t\t%s"), LexToString(PrecacheResult))
1284 Если (PSOPrecacheType == EPSOPrecacheType::MeshPass)
1286   Вызывает StringBuilder.Appendf(TEXT("\n\tMaterial:\t\t\t\t%s"), Material ? *Material->GetAssetName() : TEXT("Unknown"))
1287   Вызывает StringBuilder.Appendf(TEXT("\n\tPassName:\t\t\t\t%s"), FPSOCollectorCreateManager::GetName(GetFeatureLevelShadingPath(GMaxRHIFeatureLevel), PSOCollectorIndex))
1289 Вызывает StringBuilder.Appendf(TEXT("\n\tCompute Shader Hash:\t%s"), *(ComputeShader.GetHash().ToString()))
1302 Вызывает UE_LOGF(LogEngine, Log, "%ls\n", StringBuilder.ToString())
```

<a id="sym-1341125"></a>

## PSOCollectorStats::FPerTypeStats::FPerTypeStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1327 · function

```
PSOCollectorStats::FPerTypeStats::FPerTypeStats()
```

AST · строки 1327–1330

```
1329 Вызывает FMemory::Memzero(TrackedStats, (int32)EStatsType::Num * (int32)ETrackingType::Num * sizeof(int32))
```

<a id="sym-1341126"></a>

## PSOCollectorStats::FPerTypeStats::GetStat

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1332 · function

```
int32 PSOCollectorStats::FPerTypeStats::GetStat(EStatsType StatsType,ETrackingType TrackingType) const
```

AST · строки 1332–1335

```
1334 Возвращает TrackedStats[(int32)StatsType][(int32)TrackingType]
```

<a id="sym-1341127"></a>

## PSOCollectorStats::FPerTypeStats::SetStat

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1337 · function

```
void PSOCollectorStats::FPerTypeStats::SetStat(EStatsType StatsType,ETrackingType TrackingType,int32 Value)
```

AST · строки 1337–1340

```
1339 Записывает в TrackedStats[(int32)StatsType][(int32)TrackingType] значение Value
```

<a id="sym-1341128"></a>

## PSOCollectorStats::FPerTypeStats::AddStatsPerTrackingType

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1343 · function

```
void PSOCollectorStats::FPerTypeStats::AddStatsPerTrackingType(EStatsType StatsType,PSOCollectorStats::FPrecacheStats & Stats,CountGetterCallback Callback)
```

AST · строки 1343–1350

```
1345 Вызывает SetStat(StatsType, ETrackingType::Missed, Callback(Stats.MissData))
1346 Вызывает SetStat(StatsType, ETrackingType::Precached, Callback(Stats.PrecacheData))
1347 Вызывает SetStat(StatsType, ETrackingType::Used, Callback(Stats.UsageData))
1348 Вызывает SetStat(StatsType, ETrackingType::TooLate, Callback(Stats.TooLateData))
1349 Вызывает SetStat(StatsType, ETrackingType::Untracked, Callback(Stats.UntrackedData))
```

<a id="sym-1341129"></a>

## PSOCollectorStats::FPerTypeStats::AddStatsPerType

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1353 · function

```
void PSOCollectorStats::FPerTypeStats::AddStatsPerType(CountGetterCallback Callback)
```

AST · строки 1353–1358

```
1355 Вызывает AddStatsPerTrackingType(EStatsType::Full, FullPSOPrecacheStatsCollector.GetStats(), Callback)
1356 Вызывает AddStatsPerTrackingType(EStatsType::Minimal, MinimalPSOPrecacheStatsCollector.GetStats(), Callback)
1357 Вызывает AddStatsPerTrackingType(EStatsType::ShaderOnly, ShadersOnlyPSOPrecacheStatsCollector.GetStats(), Callback)
```

<a id="sym-1341130"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1366 · function

```
void PSOCollectorStats::DumpPSOPrecacheValidationStats()
```

AST · строки 1366–1562

```
1368 Объявляет — const FString Filename = FString::Printf(TEXT("%sPSOPrecacheStats-%s.csv"), *FPaths::ProfilingDir(), *FDateTime::Now().ToString());
1369 Объявляет — FArchive* CSVFile = IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead);
1370 Если (CSVFile == nullptr)
1372   Завершает вызов без значения
1375 Объявляет — auto AddStatsToCSVFile = [CSVFile](const TCHAR* TypeName, bool bSort, TArray<FPerTypeStats>& TypeStats) { if (bSort) { Algo::Sort(TypeStats, [](FPerTypeStats& LHS, FPerTypeStats& RHS) { return LHS.GetStat(EStatsType::Full, ETrackingType::Precached) > RHS.GetStat(EStatsType::Full, ETrackingType::Precached); }); } FString Header = FString::Printf(TEXT("%s,Total Time (sec),Average Time (msec),Full Precached,Full Used,Full Usage,Full Missed,Full TooLate,Full Untracked,ShaderOnly Precached,ShaderOnly Used,ShaderOnly Usage,ShaderOnly Missed,Minimal Precached,Minimal Used,Minimal Usage,Minimal Missed\n"), TypeName); CSVFile->Serialize(TCHAR_TO_ANSI(*Header), Header.Len()); for (auto Stats : TypeStats) { auto AddStats = [CSVFile, Stats](EStatsType StatsType) { int32 Precached = Stats.GetStat(StatsType, ETrackingType::Precached); int32 Used = Stats.GetStat(StatsType, ETrackingType::Used); float Usage = Precached > 0 ? float(Used) / Precached : 0.0f; int32 Missed = Stats.GetStat(StatsType, ETrackingType::Missed); FString Row = FString::Printf(TEXT(",%d,%d,%0.2f,%d"), Precached, Used, Usage, Missed); CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len()); }; int32 FullPrecached = Stats.GetStat(EStatsType::Full, ETrackingType::Precached); int32 FullUsed = Stats.GetStat(EStatsType::Full, ETrackingType::Used); int32 FullMissed = Stats.GetStat(EStatsType::Full, ETrackingType::Missed); if (FullPrecached != 0 || FullUsed != 0 || FullMissed != 0) { FString NameEntry = FString::Printf(TEXT("%s"), *Stats.Name); CSVFile->Serialize(TCHAR_TO_ANSI(*NameEntry), NameEntry.Len()); float TotalTimeInSeconds = FPlatformTime::ToSeconds64(Stats.TotalCompileTime); float AverageTimeInMsec = FullPrecached > 0.0f ? TotalTimeInSeconds / FullPrecached * 1000.0f : 0.0f; FString CompileTimeData = FString::Printf(TEXT(",%3.2f,%3.2f"), TotalTimeInSeconds, AverageTimeInMsec); CSVFile->Serialize(TCHAR_TO_ANSI(*CompileTimeData), CompileTimeData.Len()); AddStats(EStatsType::Full); FString Row = FString::Printf(TEXT(",%d,%d"), Stats.GetStat(EStatsType::Full, ETrackingType::TooLate), Stats.GetStat(EStatsType::Full, ETrackingType::Untracked)); CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len()); AddStats(EStatsType::ShaderOnly); AddStats(EStatsType::Minimal); FString NewLine(TEXT("\n")); CSVFile->Serialize(TCHAR_TO_ANSI(*NewLine), NewLine.Len()); } } const TCHAR* Footer = TEXT("\n\n\n"); CSVFile->Serialize(TCHAR_TO_ANSI(Footer), FPlatformString::Strlen(Footer)); };
1432 Объявляет — const PSOCollectorStats::FPrecacheStats& FullPSOPrecacheStats = FullPSOPrecacheStatsCollector.GetStats();
1433 Объявляет — const PSOCollectorStats::FPrecacheStats& ShaderOnlyPSOPrecacheStats = ShadersOnlyPSOPrecacheStatsCollector.GetStats();
1434 Объявляет — const PSOCollectorStats::FPrecacheStats& MinimalPSOPrecacheStats = MinimalPSOPrecacheStatsCollector.GetStats();
1436 Объявляет — FGlobalPSOPrecacheStats& GlobalPSOPrecacheStats = FGlobalPSOPrecacheStats::GetStats();
1440 Объявляет — TArray<FPerTypeStats> TotalStats;
1442 Объявляет — auto TotalGetter = [](FPrecacheUsageData& UsageData) { return UsageData.GetTotalCount(); };
1444 Объявляет — FPerTypeStats TotalPerTypeStats;
1445 Записывает в TotalPerTypeStats.Name значение TEXT("Total")
1446 Записывает в TotalPerTypeStats.TotalCompileTime значение GetPSOPrecacheMaterialCompileTime(nullptr, nullptr) + GlobalPSOPrecacheStats.GetGlobalCompileTime(nullptr)
1447 Вызывает TotalPerTypeStats.AddStatsPerType(TotalGetter)
1448 Вызывает TotalStats.Add(TotalPerTypeStats)
1450 Объявляет — auto TotalGlobalGetter = [](FPrecacheUsageData& UsageData) { return UsageData.GetTotalGlobalCount(); };
1452 Объявляет — FPerTypeStats GlobalStats;
1453 Записывает в GlobalStats.Name значение TEXT("Global")
1454 Записывает в GlobalStats.TotalCompileTime значение GlobalPSOPrecacheStats.GetGlobalCompileTime(nullptr)
1455 Вызывает GlobalStats.AddStatsPerType(TotalGlobalGetter)
1456 Вызывает TotalStats.Add(GlobalStats)
1458 Объявляет — auto TotalMeshPassGetter = [](FPrecacheUsageData& UsageData) { return UsageData.GetTotalMeshPassCount(); };
1460 Объявляет — FPerTypeStats MeshPassStats;
1461 Записывает в MeshPassStats.Name значение TEXT("MeshPass")
1462 Записывает в MeshPassStats.TotalCompileTime значение GetPSOPrecacheMaterialCompileTime(nullptr, nullptr)
1463 Вызывает MeshPassStats.AddStatsPerType(TotalMeshPassGetter)
1464 Вызывает TotalStats.Add(MeshPassStats)
1466 Вызывает AddStatsToCSVFile(TEXT("Totals"), false, TotalStats)
1471 Объявляет — TArray<FPerTypeStats> GlobalTypeStats;
1473 Цикл — for (int32 PSOCollectorIndex = 0; PSOCollectorIndex < FGlobalPSOCollectorManager::GetPSOCollectorCount(); ++PSOCollectorIndex)
1475   Объявляет — FPerTypeStats PerTypeStats;
1476   Записывает в PerTypeStats.Name значение FGlobalPSOCollectorManager::GetName(PSOCollectorIndex)
1477   Записывает в PerTypeStats.TotalCompileTime значение GlobalPSOPrecacheStats.GetGlobalCompileTime(*PerTypeStats.Name)
1479   Вызывает PerTypeStats.SetStat(EStatsType::Full, ETrackingType::Missed, FullPSOPrecacheStats.MissData.PerGlobalTypeCount[PSOCollectorIndex])
1480   Вызывает PerTypeStats.SetStat(EStatsType::Full, ETrackingType::Precached, FullPSOPrecacheStats.PrecacheData.PerGlobalTypeCount[PSOCollectorIndex])
1481   Вызывает PerTypeStats.SetStat(EStatsType::Full, ETrackingType::Used, FullPSOPrecacheStats.UsageData.PerGlobalTypeCount[PSOCollectorIndex])
1482   Вызывает PerTypeStats.SetStat(EStatsType::Full, ETrackingType::TooLate, FullPSOPrecacheStats.TooLateData.PerGlobalTypeCount[PSOCollectorIndex])
1483   Вызывает PerTypeStats.SetStat(EStatsType::Full, ETrackingType::Untracked, FullPSOPrecacheStats.UntrackedData.PerGlobalTypeCount[PSOCollectorIndex])
1484   Вызывает GlobalTypeStats.Add(PerTypeStats)
1487 Вызывает AddStatsToCSVFile(TEXT("GlobalType"), true, GlobalTypeStats)
1492 Объявляет — TArray<FPerTypeStats> PerMeshPassStats;
1494 Объявляет — EShadingPath ShadingPath = GetFeatureLevelShadingPath(GMaxRHIFeatureLevel);
1495 Цикл — for (int32 PSOCollectorIndex = 0; PSOCollectorIndex < FPSOCollectorCreateManager::GetPSOCollectorCount(ShadingPath); ++PSOCollectorIndex)
1497   Объявляет — FPerTypeStats MeshPassStats;
1498   Записывает в MeshPassStats.Name значение FPSOCollectorCreateManager::GetName(ShadingPath, PSOCollectorIndex)
1499   Записывает в MeshPassStats.TotalCompileTime значение GetPSOPrecacheMaterialCompileTime(*MeshPassStats.Name, nullptr)
1501   Вызывает MeshPassStats.SetStat(EStatsType::Full, ETrackingType::Missed, FullPSOPrecacheStats.MissData.PerMeshPassCount[PSOCollectorIndex])
1502   Вызывает MeshPassStats.SetStat(EStatsType::Full, ETrackingType::Precached, FullPSOPrecacheStats.PrecacheData.PerMeshPassCount[PSOCollectorIndex])
1503   Вызывает MeshPassStats.SetStat(EStatsType::Full, ETrackingType::Used, FullPSOPrecacheStats.UsageData.PerMeshPassCount[PSOCollectorIndex])
1504   Вызывает MeshPassStats.SetStat(EStatsType::Full, ETrackingType::TooLate, FullPSOPrecacheStats.TooLateData.PerMeshPassCount[PSOCollectorIndex])
1505   Вызывает MeshPassStats.SetStat(EStatsType::Full, ETrackingType::Untracked, FullPSOPrecacheStats.UntrackedData.PerMeshPassCount[PSOCollectorIndex])
1507   Вызывает MeshPassStats.SetStat(EStatsType::ShaderOnly, ETrackingType::Missed, ShaderOnlyPSOPrecacheStats.MissData.PerMeshPassCount[PSOCollectorIndex])
1508   Вызывает MeshPassStats.SetStat(EStatsType::ShaderOnly, ETrackingType::Precached, ShaderOnlyPSOPrecacheStats.PrecacheData.PerMeshPassCount[PSOCollectorIndex])
1509   Вызывает MeshPassStats.SetStat(EStatsType::ShaderOnly, ETrackingType::Used, ShaderOnlyPSOPrecacheStats.UsageData.PerMeshPassCount[PSOCollectorIndex])
1511   Вызывает MeshPassStats.SetStat(EStatsType::Minimal, ETrackingType::Missed, MinimalPSOPrecacheStats.MissData.PerMeshPassCount[PSOCollectorIndex])
1512   Вызывает MeshPassStats.SetStat(EStatsType::Minimal, ETrackingType::Precached, MinimalPSOPrecacheStats.PrecacheData.PerMeshPassCount[PSOCollectorIndex])
1513   Вызывает MeshPassStats.SetStat(EStatsType::Minimal, ETrackingType::Used, MinimalPSOPrecacheStats.UsageData.PerMeshPassCount[PSOCollectorIndex])
1515   Вызывает PerMeshPassStats.Add(MeshPassStats)
1518 Вызывает AddStatsToCSVFile(TEXT("PassName"), true, PerMeshPassStats)
1523 Объявляет — TMap<FString, FPerTypeStats> VertexFactoryStatMap;
1524 Объявляет — auto AddVertexFactoryStats = [&VertexFactoryStatMap](EStatsType StatsType, ETrackingType TrackingType, PSOCollectorStats::VertexFactoryCountTableType PerVertexFactoryCounts) { for (auto Iter : PerVertexFactoryCounts) { FString VertexFactoryTypeName = Iter.Key->GetName(); FPerTypeStats& Stats = VertexFactoryStatMap.FindOrAdd(VertexFactoryTypeName); Stats.Name = VertexFactoryTypeName; int32 CurrentValue = Stats.GetStat(StatsType, TrackingType); Stats.SetStat(StatsType, TrackingType, CurrentValue + Iter.Value); } };
1535 Вызывает AddVertexFactoryStats(EStatsType::Full, ETrackingType::Precached, FullPSOPrecacheStats.PrecacheData.PerVertexFactoryCount)
1536 Вызывает AddVertexFactoryStats(EStatsType::Full, ETrackingType::Used, FullPSOPrecacheStats.UsageData.PerVertexFactoryCount)
1537 Вызывает AddVertexFactoryStats(EStatsType::Full, ETrackingType::Missed, FullPSOPrecacheStats.MissData.PerVertexFactoryCount)
1538 Вызывает AddVertexFactoryStats(EStatsType::Full, ETrackingType::TooLate, FullPSOPrecacheStats.TooLateData.PerVertexFactoryCount)
1539 Вызывает AddVertexFactoryStats(EStatsType::Full, ETrackingType::Untracked, FullPSOPrecacheStats.UntrackedData.PerVertexFactoryCount)
1541 Вызывает AddVertexFactoryStats(EStatsType::ShaderOnly, ETrackingType::Precached, ShaderOnlyPSOPrecacheStats.PrecacheData.PerVertexFactoryCount)
1542 Вызывает AddVertexFactoryStats(EStatsType::ShaderOnly, ETrackingType::Used, ShaderOnlyPSOPrecacheStats.UsageData.PerVertexFactoryCount)
1543 Вызывает AddVertexFactoryStats(EStatsType::ShaderOnly, ETrackingType::Missed, ShaderOnlyPSOPrecacheStats.MissData.PerVertexFactoryCount)
1545 Вызывает AddVertexFactoryStats(EStatsType::Minimal, ETrackingType::Precached, MinimalPSOPrecacheStats.PrecacheData.PerVertexFactoryCount)
1546 Вызывает AddVertexFactoryStats(EStatsType::Minimal, ETrackingType::Used, MinimalPSOPrecacheStats.UsageData.PerVertexFactoryCount)
1547 Вызывает AddVertexFactoryStats(EStatsType::Minimal, ETrackingType::Missed, MinimalPSOPrecacheStats.MissData.PerVertexFactoryCount)
1549 Объявляет — TArray<FPerTypeStats> VertexFactoryStats;
1550 Перебор — for (auto StatEntry : VertexFactoryStatMap)
1552   Объявляет — FPerTypeStats& Stat = StatEntry.Value;
1553   Записывает в Stat.TotalCompileTime значение GetPSOPrecacheMaterialCompileTime(nullptr, *Stat.Name)
1554   Вызывает VertexFactoryStats.Add(Stat)
1557 Вызывает AddStatsToCSVFile(TEXT("VertexFactoryType"), true, VertexFactoryStats)
1560 Операция — delete CSVFile
1561 Записывает в CSVFile значение nullptr
```

<a id="sym-1341131"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00602

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1376 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00602(const TCHAR* TypeName, bool bSort, TArray<FPerTypeStats>& TypeStats)
```

Лямбда AST · строки 1376–1430

```
1375 Захват лямбды — [CSVFile]
1377 Если (bSort)
1379   Вызывает Algo::Sort(TypeStats, [](FPerTypeStats& LHS, FPerTypeStats& RHS) { return LHS.GetStat(EStatsType::Full, ETrackingType::Precached) > RHS.GetStat(EStatsType::Full, ETrackingType::Precached); })
1385 Объявляет — FString Header = FString::Printf(TEXT("%s,Total Time (sec),Average Time (msec),Full Precached,Full Used,Full Usage,Full Missed,Full TooLate,Full Untracked,ShaderOnly Precached,ShaderOnly Used,ShaderOnly Usage,ShaderOnly Missed,Minimal Precached,Minimal Used,Minimal Usage,Minimal Missed\n"), TypeName);
1386 Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Header), Header.Len())
1388 Перебор — for (auto Stats : TypeStats)
1390   Объявляет — auto AddStats = [CSVFile, Stats](EStatsType StatsType) { int32 Precached = Stats.GetStat(StatsType, ETrackingType::Precached); int32 Used = Stats.GetStat(StatsType, ETrackingType::Used); float Usage = Precached > 0 ? float(Used) / Precached : 0.0f; int32 Missed = Stats.GetStat(StatsType, ETrackingType::Missed); FString Row = FString::Printf(TEXT(",%d,%d,%0.2f,%d"), Precached, Used, Usage, Missed); CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len()); };
1401   Объявляет — int32 FullPrecached = Stats.GetStat(EStatsType::Full, ETrackingType::Precached);
1402   Объявляет — int32 FullUsed = Stats.GetStat(EStatsType::Full, ETrackingType::Used);
1403   Объявляет — int32 FullMissed = Stats.GetStat(EStatsType::Full, ETrackingType::Missed);
1405   Если (FullPrecached != 0 || FullUsed != 0 || FullMissed != 0)
1407     Объявляет — FString NameEntry = FString::Printf(TEXT("%s"), *Stats.Name);
1408     Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*NameEntry), NameEntry.Len())
1410     Объявляет — float TotalTimeInSeconds = FPlatformTime::ToSeconds64(Stats.TotalCompileTime);
1411     Объявляет — float AverageTimeInMsec = FullPrecached > 0.0f ? TotalTimeInSeconds / FullPrecached * 1000.0f : 0.0f;
1412     Объявляет — FString CompileTimeData = FString::Printf(TEXT(",%3.2f,%3.2f"), TotalTimeInSeconds, AverageTimeInMsec);
1413     Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*CompileTimeData), CompileTimeData.Len())
1415     Вызывает AddStats(EStatsType::Full)
1417     Объявляет — FString Row = FString::Printf(TEXT(",%d,%d"), Stats.GetStat(EStatsType::Full, ETrackingType::TooLate), Stats.GetStat(EStatsType::Full, ETrackingType::Untracked));
1418     Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len())
1420     Вызывает AddStats(EStatsType::ShaderOnly)
1421     Вызывает AddStats(EStatsType::Minimal)
1423     Объявляет — FString NewLine(TEXT("\n"));
1424     Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*NewLine), NewLine.Len())
1428 Объявляет — const TCHAR* Footer = TEXT("\n\n\n");
1429 Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(Footer), FPlatformString::Strlen(Footer))
```

<a id="sym-1341132"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00602::__anond79648f00702

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1380 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00602::__anond79648f00702(FPerTypeStats& LHS, FPerTypeStats& RHS)
```

Лямбда AST · строки 1380–1382

```
1379 Захват лямбды — []
1381 Возвращает LHS.GetStat(EStatsType::Full, ETrackingType::Precached) > RHS.GetStat(EStatsType::Full, ETrackingType::Precached)
```

<a id="sym-1341133"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00602::__anond79648f00802

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1391 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00602::__anond79648f00802(EStatsType StatsType)
```

Лямбда AST · строки 1391–1399

```
1390 Захват лямбды — [CSVFile, Stats]
1392 Объявляет — int32 Precached = Stats.GetStat(StatsType, ETrackingType::Precached);
1393 Объявляет — int32 Used = Stats.GetStat(StatsType, ETrackingType::Used);
1394 Объявляет — float Usage = Precached > 0 ? float(Used) / Precached : 0.0f;
1395 Объявляет — int32 Missed = Stats.GetStat(StatsType, ETrackingType::Missed);
1397 Объявляет — FString Row = FString::Printf(TEXT(",%d,%d,%0.2f,%d"), Precached, Used, Usage, Missed);
1398 Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len())
```

<a id="sym-1341134"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00902

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1442 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00902(FPrecacheUsageData& UsageData)
```

Лямбда AST · строки 1442–1442

```
1442 Захват лямбды — []
1442 Возвращает UsageData.GetTotalCount()
```

<a id="sym-1341135"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00a02

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1450 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00a02(FPrecacheUsageData& UsageData)
```

Лямбда AST · строки 1450–1450

```
1450 Захват лямбды — []
1450 Возвращает UsageData.GetTotalGlobalCount()
```

<a id="sym-1341136"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00b02

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1458 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00b02(FPrecacheUsageData& UsageData)
```

Лямбда AST · строки 1458–1458

```
1458 Захват лямбды — []
1458 Возвращает UsageData.GetTotalMeshPassCount()
```

<a id="sym-1341137"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00c02

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1525 · function

```
PSOCollectorStats::DumpPSOPrecacheValidationStats::__anond79648f00c02(EStatsType StatsType, ETrackingType TrackingType, PSOCollectorStats::VertexFactoryCountTableType PerVertexFactoryCounts)
```

Лямбда AST · строки 1525–1534

```
1524 Захват лямбды — [&VertexFactoryStatMap]
1526 Перебор — for (auto Iter : PerVertexFactoryCounts)
1528   Объявляет — FString VertexFactoryTypeName = Iter.Key->GetName();
1529   Объявляет — FPerTypeStats& Stats = VertexFactoryStatMap.FindOrAdd(VertexFactoryTypeName);
1530   Записывает в Stats.Name значение VertexFactoryTypeName
1531   Объявляет — int32 CurrentValue = Stats.GetStat(StatsType, TrackingType);
1532   Вызывает Stats.SetStat(StatsType, TrackingType, CurrentValue + Iter.Value)
```

<a id="sym-1341138"></a>

## __anond79648f00d02

Source/Runtime/Engine/Private/PSOPrecacheValidation.cpp, строка 1568 · function

```
__anond79648f00d02(const TArray<FString>& Args)
```

Лямбда AST · строки 1568–1570

```
1567 Захват лямбды — []
1569 Вызывает PSOCollectorStats::DumpPSOPrecacheValidationStats()
```

<a id="sym-1341139"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 44 · prototype

```
CSV_DEFINE_CATEGORY(PackageMap,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1341140"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetPackageMapRemoteObject,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1341141"></a>

## UE::Net::ObjectLevelHasFinishedLoading

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 76 · function

```
bool UE::Net::ObjectLevelHasFinishedLoading(UObject * Object,UNetDriver * Driver)
```

AST · строки 76–91

```
78 Если (Object != nullptr && Driver != nullptr && Driver->GetWorld() != nullptr)
81   Объявляет — AActor* Actor = Cast<AActor>(Object);
82   Объявляет — ULevel* Level = Actor ? Actor->GetLevel() : Object->GetTypedOuter<ULevel>();
84   Если (Level != nullptr && Level != Driver->GetWorld()->PersistentLevel)
86     Возвращает Level->bIsVisible
90 Возвращает true
```

<a id="sym-1341142"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::Add

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 97 · function

```
void UE::Net::Private::FRefCountedNetGUIDArray::Add(FNetworkGUID NetGUID)
```

AST · строки 97–112

```
99 Объявляет — const int32 FoundIndex = NetGUIDs.IndexOfByKey(NetGUID);
101 Если (RefCounts.IsValidIndex(FoundIndex))
103   Операция — ++RefCounts[FoundIndex]
105 Иначе
107   Вызывает NetGUIDs.Add(NetGUID)
108   Вызывает RefCounts.Add(1)
110   Вызывает ensureMsgf(NetGUIDs.Num() == RefCounts.Num(), TEXT("FRefCountedNetGUIDArray::Add: arrays out of sync"))
```

<a id="sym-1341143"></a>

## UE::Net::Private::FRefCountedNetGUIDArray::RemoveSwap

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 114 · function

```
void UE::Net::Private::FRefCountedNetGUIDArray::RemoveSwap(FNetworkGUID NetGUID)
```

AST · строки 114–130

```
116 Объявляет — const int32 FoundIndex = NetGUIDs.IndexOfByKey(NetGUID);
118 Если (RefCounts.IsValidIndex(FoundIndex))
120   Операция — --RefCounts[FoundIndex]
122   Вызывает ensureMsgf(RefCounts[FoundIndex] >= 0, TEXT("FRefCountedNetGUIDArray::RemoveSwap: invalid RefCount %d at index %d"), RefCounts[FoundIndex], FoundIndex)
124   Если (RefCounts[FoundIndex] == 0)
126     Вызывает NetGUIDs.RemoveAtSwap(FoundIndex)
127     Вызывает RefCounts.RemoveAtSwap(FoundIndex)
```

<a id="sym-1341144"></a>

## BroadcastNetFailure

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 246 · function

```
void BroadcastNetFailure(UNetDriver * Driver,ENetworkFailure::Type FailureType,const FString & ErrorStr)
```

AST · строки 246–279

```
248 Объявляет — UWorld* World = Driver->GetWorld();
250 Объявляет — TWeakObjectPtr<UWorld> WeakWorld(World);
251 Объявляет — TWeakObjectPtr<UNetDriver> WeakDriver(Driver);
253 Объявляет — auto BroadcastFailureNextFrame = [WeakWorld, WeakDriver, FailureType, ErrorStr]() { UWorld* LambdaWorld = nullptr; UNetDriver* NetDriver = nullptr; if (WeakWorld.IsValid()) { LambdaWorld = WeakWorld.Get(); } if (WeakDriver.IsValid()) { NetDriver = WeakDriver.Get(); } GEngine->BroadcastNetworkFailure(LambdaWorld, NetDriver, FailureType, ErrorStr); };
270 Если (World)
272   Объявляет — FTimerManager& TM = World->GetTimerManager();
273   Вызывает TM.SetTimerForNextTick(FTimerDelegate::CreateLambda(BroadcastFailureNextFrame))
275 Иначе
277   Вызывает BroadcastFailureNextFrame()
```

<a id="sym-1341145"></a>

## BroadcastNetFailure::__anon828c5ba10102

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 254 · function

```
BroadcastNetFailure::__anon828c5ba10102()
```

Лямбда AST · строки 254–268

```
253 Захват лямбды — [WeakWorld, WeakDriver, FailureType, ErrorStr]
255 Объявляет — UWorld* LambdaWorld = nullptr;
256 Объявляет — UNetDriver* NetDriver = nullptr;
257 Если (WeakWorld.IsValid())
259   Записывает в LambdaWorld значение WeakWorld.Get()
262 Если (WeakDriver.IsValid())
264   Записывает в NetDriver значение WeakDriver.Get()
267 Вызывает GEngine->BroadcastNetworkFailure(LambdaWorld, NetDriver, FailureType, ErrorStr)
```

<a id="sym-1341146"></a>

## UPackageMapClient::UPackageMapClient

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 284 · function

```
UPackageMapClient::UPackageMapClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 284–289

```
285 Инициализирует — : Super(ObjectInitializer) , Connection(nullptr) , DelinquentQueuedActors(GDelinquencyNumberOfTopOffendersToTrack > 0 ? GDelinquencyNumberOfTopOffendersToTrack : 0)
288 Пустое тело функции.
```

<a id="sym-1341147"></a>

## UPackageMapClient::Initialize

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 291 · function

```
void UPackageMapClient::Initialize(UNetConnection * InConnection,TSharedPtr<FNetGUIDCache> InNetGUIDCache)
```

AST · строки 291–304

```
293 Записывает в Connection значение InConnection
294 Записывает в GuidCache значение InNetGUIDCache
295 Записывает в ExportNetGUIDCount значение 0
296 Записывает в OverrideAckState значение &AckState
299 Записывает в NetTokenResolveContext.NetTokenStore значение InConnection->GetDriver()->GetNetTokenStore()
300 Если (NetTokenResolveContext.NetTokenStore)
302   Записывает в NetTokenResolveContext.RemoteNetTokenStoreState значение NetTokenResolveContext.NetTokenStore->GetRemoteNetTokenStoreState(InConnection->GetConnectionHandle().GetParentConnectionId())
```

<a id="sym-1341148"></a>

## UPackageMapClient::SerializeObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 309 · function

```
bool UPackageMapClient::SerializeObject(FArchive & Ar,UClass * Class,UObject * & Object,FNetworkGUID * OutNetGUID)
```

AST · строки 309–445

```
311 Вызывает SCOPE_CYCLE_COUNTER(STAT_PackageMap_SerializeObjectTime)
313 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
314   Объявляет — static IConsoleVariable* DebugObjectCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.PackageMap.DebugObject"));
315   Объявляет — static IConsoleVariable* DebugAllObjectsCvar = IConsoleManager::Get().FindConsoleVariable(TEXT("net.PackageMap.DebugAll"));
316   Если (Object && ((DebugObjectCvar && !DebugObjectCvar->GetString().IsEmpty() && Object->GetName().Contains(DebugObjectCvar->GetString())) || (DebugAllObjectsCvar && DebugAllObjectsCvar->GetInt() != 0)))
320     Вызывает UE_LOGF(LogNetPackageMap, Log, "Serialized Object %ls", *Object->GetName())
324 Если (Ar.IsSaving())
329   Если (Object && !IsValid(Object))
331     Объявляет — UObject* NullObj = NULL;
332     Возвращает SerializeObject( Ar, Class, NullObj, OutNetGUID)
335   Объявляет — FNetworkGUID NetGUID = GuidCache->GetOrAssignNetGUID( Object );
338   Если (OutNetGUID)
340     Записывает в *OutNetGUID значение NetGUID
344   Вызывает InternalWriteObject( Ar, NetGUID, Object, TEXT( "" ), NULL )
347   Если (!NetGUID.IsDefault() && Object && ShouldSendFullPath(Object, NetGUID))
349     Вызывает check(IsNetGUIDAuthority())
350     Если ( !ExportNetGUID( NetGUID, Object, TEXT(""), NULL ) )
352       Вызывает UE_LOGF( LogNetPackageMap, Verbose, "Failed to export in ::SerializeObject %ls", *Object->GetName() )
356   Возвращает true
358 Иначе
358   Если (Ar.IsLoading())
360     Объявляет — FNetworkGUID NetGUID;
361     Объявляет — double LoadTime = 0.0;
363     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
364       Объявляет — FScopedDurationTimer NetSerializeTime(LoadTime);
370     Записывает в NetGUID значение InternalLoadObject(Ar, Object, 0)
373     Если (OutNetGUID)
375       Записывает в *OutNetGUID значение NetGUID
378     Ветка препроцессора — #if 0 // Enable this code to force any actor with missing/broken content to not load in replays
379       Если (NetGUID.IsValid() && Connection->IsInternalAck() && GuidCache->IsGUIDBroken(NetGUID, true))
381         Вызывает Ar.SetError()
382         Вызывает UE_LOGF(LogNetPackageMap, Warning, "UPackageMapClient::SerializeObject: InternalAck GUID broken.")
383         Возвращает false
392     Если (!ObjectLevelHasFinishedLoading(Object))
394       Вызывает UE_LOGF(LogNetPackageMap, Warning, "Using None instead of replicated reference to %ls because the level it's in has not been made visible", *Object->GetFullName())
395       Записывает в Object значение NULL
399     Если (Object && !(Class->HasAnyClassFlags(CLASS_Interface) ? Object->GetClass()->ImplementsInterface(Class) : Object->IsA(Class)))
401       Вызывает UE_LOGF(LogNetPackageMap, Warning, "Forged object: got %ls, expecting %ls", *Object->GetFullName(), *Class->GetFullName())
402       Записывает в Object значение NULL
405     Если ( NetGUID.IsValid() && bShouldTrackUnmappedGuids && !GuidCache->IsGUIDBroken( NetGUID, false ) )
407       Если ( Object == nullptr )
409         Вызывает TrackedUnmappedNetGuids.Add( NetGUID )
411       Иначе
411         Если ( NetGUID.IsDynamic() )
413           Вызывает TrackedMappedDynamicNetGuids.Add( NetGUID )
417     Если (bNetReportSyncLoads && NetGUID.IsValid())
420       Цикл — for (FNetworkGUID CurrentGUID = NetGUID; CurrentGUID.IsValid(); CurrentGUID = GuidCache->GetOuterNetGUID(CurrentGUID))
422         Если (GuidCache->WasGUIDSyncLoaded(CurrentGUID))
424           Вызывает TrackedSyncLoadedGUIDs.Add(CurrentGUID)
429     Вызывает UE_LOGF(LogNetPackageMap, VeryVerbose, "UPackageMapClient::SerializeObject Serialized Object %ls as <%ls>", Object ? *Object->GetPathName() : TEXT("NULL"), *NetGUID.ToString())
432     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
433       Объявляет — static IConsoleVariable* LongLoadThreshholdCVAR = IConsoleManager::Get().FindConsoleVariable(TEXT("net.PackageMap.LongLoadThreshhold"));
434       Если (LongLoadThreshholdCVAR && ((float)LoadTime > LongLoadThreshholdCVAR->GetFloat()))
436         Вызывает UE_LOGF(LogNetPackageMap, Warning, "Long net serialize: %fms, Serialized Object %ls", (float)LoadTime * 1000.0f, *GetNameSafe(Object))
441     Возвращает (Object != NULL || !NetGUID.IsValid())
444 Возвращает true
```

<a id="sym-1341149"></a>

## UPackageMapClient::WriteObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 452 · function

```
bool UPackageMapClient::WriteObject(FArchive & Ar,UObject * ObjOuter,FNetworkGUID NetGUID,FString ObjName)
```

AST · строки 452–468

```
454 Операция — Ar << NetGUID
455 Вызывает NET_CHECKSUM(Ar)
457 Вызывает UE_LOGF(LogNetPackageMap, Log, "WroteObject %ls NetGUID <%ls>", *ObjName, *NetGUID.ToString() )
459 Если (NetGUID.IsStatic() && !NetGUID.IsDefault() && !NetGUIDHasBeenAckd(NetGUID))
461   Если ( !ExportNetGUID( NetGUID, NULL, ObjName, ObjOuter ) )
463     Вызывает UE_LOGF( LogNetPackageMap, Warning, "Failed to export in ::WriteObject %ls", *ObjName )
467 Возвращает true
```

<a id="sym-1341150"></a>

## UPackageMapClient::IsUsingRemoteObjectReferences

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 470 · function

```
bool UPackageMapClient::IsUsingRemoteObjectReferences() const
```

AST · строки 470–480

```
472 Если (Connection)
474   Если (UNetDriver* Driver = Connection->Driver.Get())
476     Возвращает Driver->IsUsingRemoteObjectReferences()
479 Возвращает false
```

<a id="sym-1341151"></a>

## UPackageMapClient::SerializeNewActor

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 491 · function

```
bool UPackageMapClient::SerializeNewActor(FArchive & Ar,class UActorChannel * Channel,class AActor * & Actor)
```

AST с фрагментами · строки 491–826

```
493 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
495 Вызывает UE_LOGF( LogNetPackageMap, VeryVerbose, "SerializeNewActor START" )
497 Объявляет — uint8 bIsClosingChannel = 0;
499 Если (Ar.IsLoading() )
501   Объявляет — FInBunch* InBunch = (FInBunch*)&Ar;
502   Записывает в bIsClosingChannel значение InBunch->bClose
503   Вызывает UE_LOG(LogNetPackageMap, Log, TEXT("UPackageMapClient::SerializeNewActor BitPos: %" INT64_FMT), InBunch->GetPosBits() )
505   Вызывает ResetTrackedSyncLoadedGuids()
508 Вызывает NET_CHECKSUM(Ar)
510 Объявляет — FNetworkGUID NetGUID;
511 Объявляет — UObject *NewObj = Actor;
512 Вызывает SerializeObject(Ar, AActor::StaticClass(), NewObj, &NetGUID)
514 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
515   Вызывает UE_LOGF(LogNetPackageMapRemoteObject, Log, "UPackageMapClient::SerializeNewActor: Actor=%ls NetGUID=%ls", *GetNameSafe(NewObj), *NetGUID.ToString())
519 Если ( Ar.IsError() )
521   Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::SerializeNewActor: Ar.IsError after SerializeObject 1" )
522   Возвращает false
525 Если (UE::Net::FilterGuidRemapping == 0)
527   Если ( GuidCache.IsValid() )
529     Если (ensureMsgf(NetGUID.IsValid(), TEXT("Channel tried to add an invalid GUID to the import list: %s"), *Channel->Describe()))
531       Вызывает LLM_SCOPE_BYTAG(GuidCache)
532       Вызывает GuidCache->ImportedNetGuids.Add( NetGUID )
537 Записывает в Channel->ActorNetGUID значение NetGUID
539 Записывает в Actor значение Cast<AActor>(NewObj)
543 Объявляет — bool bActorWasSpawned = false;
545 Если ( Ar.AtEnd() && NetGUID.IsDynamic() )
551   Если ( bIsClosingChannel == 0 )
553     Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::SerializeNewActor: bIsClosingChannel == 0 : %ls [%ls]", *GetNameSafe(Actor), *NetGUID.ToString() )
554     Вызывает Ar.SetError()
555     Возвращает false
558   Вызывает UE_LOGF( LogNetPackageMap, Log, "UPackageMapClient::SerializeNewActor:  Skipping full read because we are deleting dynamic actor: %ls", *GetNameSafe(Actor) )
559   Возвращает false
562 Если (UE::Net::FilterGuidRemapping != 0)
565   Если ( GuidCache.IsValid() )
567     Если (ensureMsgf(NetGUID.IsValid(), TEXT("Channel tried to add an invalid GUID to the import list: %s"), *Channel->Describe()))
569       Вызывает LLM_SCOPE_BYTAG(GuidCache)
570       Вызывает GuidCache->ImportedNetGuids.Add(NetGUID)
575 Если ( NetGUID.IsDynamic() )
577   Объявляет — UObject* Archetype = nullptr;
578   Объявляет — UObject* ActorLevel = nullptr;
579   Объявляет — FVector Location = FVector::ZeroVector;
580   Объявляет — FVector Scale = FVector::OneVector;
581   Объявляет — FVector Velocity = FVector::ZeroVector;
582   Объявляет — FRotator Rotation = FRotator::ZeroRotator;
583   Объявляет — bool SerSuccess = false;
585   Если (Ar.IsSaving())
589     Если (UChildActorComponent* CAC = Actor->GetParentComponent())
591       Записывает в Archetype значение CAC->GetSpawnableChildActorTemplate()
593     Если (Archetype == nullptr)
595       Записывает в Archetype значение Actor->GetArchetype()
599     Если (UE::Net::Private::SerializeNewActorOverrideLevel)
601       Записывает в ActorLevel значение Actor->GetLevel()
604     Вызывает check( Archetype != nullptr )
605     Вызывает check( Actor->NeedsLoadForClient() )
606     Вызывает check( Archetype->NeedsLoadForClient() )
608     Объявляет — const USceneComponent* RootComponent = Actor->GetRootComponent();
610     Если (RootComponent)
612       Записывает в Location значение FRepMovement::RebaseOntoZeroOrigin(Actor->GetActorLocation(), Actor)
613       Записывает в Rotation значение Actor->GetActorRotation()
614       Записывает в Scale значение Actor->GetActorScale()
616       Если (USceneComponent* AttachParent = RootComponent->GetAttachParent())
622         Объявляет — FTransform ParentToWorld = AttachParent->GetSocketTransform(RootComponent->GetAttachSocketName());
623         Записывает в Scale значение Scale * ParentToWorld.GetSafeScaleReciprocal(ParentToWorld.GetScale3D())
625       Записывает в Velocity значение Actor->GetVelocity()
629   Объявляет — FNetworkGUID ArchetypeNetGUID;
630   Вызывает SerializeObject(Ar, UObject::StaticClass(), Archetype, &ArchetypeNetGUID)
632   Если (Ar.IsSaving() || (Connection && (Connection->GetNetworkCustomVersion(FEngineNetworkCustomVersion::Guid) >= FEngineNetworkCustomVersion::NewActorOverrideLevel)))
634     Вызывает SerializeObject(Ar, ULevel::StaticClass(), ActorLevel)
637   Ветка препроцессора — #if WITH_EDITOR
638     Объявляет — UObjectRedirector* ArchetypeRedirector = Cast<UObjectRedirector>(Archetype);
639     Если (ArchetypeRedirector)
642       Записывает в Archetype значение nullptr
646   Если ( ArchetypeNetGUID.IsValid() && Archetype == NULL )
648     Объявляет — const FNetGuidCacheObject* ExistingCacheObjectPtr = GuidCache->ObjectLookup.Find( ArchetypeNetGUID );
650     Если ( ExistingCacheObjectPtr != NULL )
652       Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::SerializeNewActor. Unresolved Archetype GUID. Path: %ls, NetGUID: %ls.", *ExistingCacheObjectPtr->PathName.ToString(), *ArchetypeNetGUID.ToString() )
654     Иначе
656       Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::SerializeNewActor. Unresolved Archetype GUID. Guid not registered! NetGUID: %ls.", *ArchetypeNetGUID.ToString() )
662   Объявляет — bool bSerializeLocation = false;
663   Объявляет — bool bSerializeRotation = false;
664   Объявляет — bool bSerializeScale = false;
665   Объявляет — bool bSerializeVelocity = false;
669   Если (Ar.IsSaving())
673     Объявляет — static constexpr float Epsilon_Quantized = 0.01f;
676     Объявляет — static constexpr float Epsilon = UE_KINDA_SMALL_NUMBER;
678     Записывает в bSerializeLocation значение !Location.Equals(FVector::ZeroVector, GbQuantizeActorLocationOnSpawn ? Epsilon_Quantized : Epsilon)
679     Записывает в bSerializeVelocity значение !Velocity.Equals(FVector::ZeroVector, GbQuantizeActorVelocityOnSpawn ? Epsilon_Quantized : Epsilon)
680     Записывает в bSerializeScale значение !Scale.Equals(FVector::OneVector, GbQuantizeActorScaleOnSpawn ? Epsilon_Quantized : Epsilon)
683     Записывает в bSerializeRotation значение !Rotation.IsNearlyZero(0.001f)
687   Объявляет — auto ConditionallySerializeQuantizedVector = [this, &Ar, &SerSuccess]( FVector& InOutValue, const FVector& DefaultValue, bool bShouldQuantize, bool& bWasSerialized) { Ar.SerializeBits(&bWasSerialized, 1); if (bWasSerialized) { if (Ar.IsLoading() && Ar.EngineNetVer() < FEngineNetworkCustomVersion::OptionallyQuantizeSpawnInfo) { bShouldQuantize = true; } else { Ar.SerializeBits(&bShouldQuantize, 1); } if (bShouldQuantize) { FVector_NetQuantize10 Temp = InOutValue; Temp.NetSerialize(Ar, this, SerSuccess); InOutValue = Temp; } else { Ar << InOutValue; } } else { InOutValue = DefaultValue; } };
722   Вызывает ConditionallySerializeQuantizedVector(Location, FVector::ZeroVector, GbQuantizeActorLocationOnSpawn, bSerializeLocation)
724   Вызывает Ar.SerializeBits(&bSerializeRotation, 1)
725   Если (bSerializeRotation)
727     Если (GbQuantizeActorRotationOnSpawn)
729       Вызывает Rotation.NetSerialize(Ar, this, SerSuccess)
731     Иначе
733       Операция — Ar << Rotation
736   Иначе
738     Записывает в Rotation значение FRotator::ZeroRotator
741   Вызывает ConditionallySerializeQuantizedVector(Scale, FVector::OneVector, GbQuantizeActorScaleOnSpawn, bSerializeScale)
742   Вызывает ConditionallySerializeQuantizedVector(Velocity, FVector::ZeroVector, GbQuantizeActorVelocityOnSpawn, bSerializeVelocity)
745   Если ( Ar.IsLoading() )
748     Если ( Actor == NULL )
750       Если ( Archetype )
756         Объявляет — ULevel* SpawnLevel = Cast<ULevel>(ActorLevel);
757         Если (SpawnLevel == nullptr || SpawnLevel->GetWorld() != nullptr)
759           Объявляет — FActorSpawnParameters SpawnInfo;
760           Записывает в SpawnInfo.Template значение Cast<AActor>(Archetype)
761           Записывает в SpawnInfo.OverrideLevel значение SpawnLevel
762           Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
763           Записывает в SpawnInfo.bRemoteOwned значение true
764           Записывает в SpawnInfo.bNoFail значение true
766           Объявляет — UWorld* World = Connection->Driver->GetWorld();
767           Объявляет — FVector SpawnLocation = FRepMovement::RebaseOntoLocalOrigin(Location, World->OriginLocation);
768           Записывает в Actor значение World->SpawnActorAbsolute(Archetype->GetClass(), FTransform(Rotation, SpawnLocation), SpawnInfo)
769           Если (Actor)
772             Если (bSerializeVelocity)
774               Вызывает Actor->PostNetReceiveVelocity(Velocity)
778             Если (bSerializeScale)
780               Вызывает Actor->SetActorRelativeScale3D(Scale)
783             Вызывает GuidCache->RegisterNetGUID_Client(NetGUID, Actor)
784             Записывает в bActorWasSpawned значение true
786           Иначе
788             Вызывает UE_LOGF(LogNetPackageMap, Warning, "SerializeNewActor: Failed to spawn actor for NetGUID: %ls, Channel: %d", *NetGUID.ToString(), Channel->ChIndex)
791         Иначе
793           Вызывает UE_LOGF(LogNetPackageMap, Log, "SerializeNewActor: Actor level has invalid world (may be streamed out). NetGUID: %ls, Channel: %d", *NetGUID.ToString(), Channel->ChIndex)
796       Иначе
798         Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::SerializeNewActor Unable to read Archetype for NetGUID %ls / %ls", *NetGUID.ToString(), *ArchetypeNetGUID.ToString() )
803 Иначе
803   Если ( Ar.IsLoading() && Actor == NULL )
806     Вызывает UE_CLOGF(!Connection->IsReplay(), LogNetPackageMap, Log, "SerializeNewActor: Failed to find static actor: FullNetGuidPath: %ls, Channel: %d", *GuidCache->FullNetGUIDPath(NetGUID), Channel->ChIndex)
808     Если (UE::Net::FilterGuidRemapping != 0)
811       Если ( GuidCache.IsValid() )
813         Вызывает GuidCache->ImportedNetGuids.Remove( NetGUID )
818 Если (Ar.IsLoading())
820   Вызывает ReportSyncLoadsForActorSpawn(Actor)
823 Вызывает UE_LOGF( LogNetPackageMap, Log, "SerializeNewActor END: Finished Serializing. Actor: %ls, FullNetGUIDPath: %ls, Channel: %d, IsLoading: %i, IsDynamic: %i", Actor ? *Actor->GetName() : TEXT("NULL"), *GuidCache->FullNetGUIDPath( NetGUID ), Channel->ChIndex, (int)Ar.IsLoading(), (int)NetGUID.IsDynamic() )
825 Возвращает bActorWasSpawned
```

<a id="sym-1341152"></a>

## UPackageMapClient::SerializeNewActor::__anon828c5ba10202

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 692 · function

```
UPackageMapClient::SerializeNewActor::__anon828c5ba10202( FVector& InOutValue, const FVector& DefaultValue, bool bShouldQuantize, bool& bWasSerialized)
```

Лямбда AST · строки 692–720

```
687 Захват лямбды — [this, &Ar, &SerSuccess]
693 Вызывает Ar.SerializeBits(&bWasSerialized, 1)
694 Если (bWasSerialized)
696   Если (Ar.IsLoading() && Ar.EngineNetVer() < FEngineNetworkCustomVersion::OptionallyQuantizeSpawnInfo)
698     Записывает в bShouldQuantize значение true
700   Иначе
702     Вызывает Ar.SerializeBits(&bShouldQuantize, 1)
705   Если (bShouldQuantize)
707     Объявляет — FVector_NetQuantize10 Temp = InOutValue;
708     Вызывает Temp.NetSerialize(Ar, this, SerSuccess)
709     Записывает в InOutValue значение Temp
711   Иначе
713     Операция — Ar << InOutValue
716 Иначе
718   Записывает в InOutValue значение DefaultValue
```

<a id="sym-1341153"></a>

## FExportFlags::FExportFlags

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 848 · function

```
FExportFlags::FExportFlags()
```

Выполняет присваивание Value из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 848–851

```
850 Записывает в Value значение 0
```

<a id="sym-1341154"></a>

## FNetGUIDCache::CanClientLoadObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 854 · function

```
bool FNetGUIDCache::CanClientLoadObject(const UObject * Object,const FNetworkGUID & NetGUID) const
```

AST · строки 854–893

```
856 Если ( !NetGUID.IsValid() || NetGUID.IsDynamic() )
858   Возвращает false
863 Если (Object)
865   Если (Object->GetPackage()->ContainsMap())
867     Возвращает false
870   Ветка препроцессора — #if WITH_EDITOR
873     Объявляет — UObject* OutermostObject = Object->GetOutermostObject();
874     Если (OutermostObject && OutermostObject->GetPackage()->ContainsMap())
876       Возвращает false
886 Если ( Object == nullptr && IsGUIDNoLoad(NetGUID) )
888   Возвращает false
892 Возвращает true
```

<a id="sym-1341155"></a>

## UPackageMapClient::InternalWriteObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 896 · function

```
void UPackageMapClient::InternalWriteObject(FArchive & Ar,FNetworkGUID NetGUID,UObject * Object,FString ObjectPathName,UObject * ObjectOuter)
```

AST · строки 896–1031

```
898 Вызывает check(Ar.IsSaving())
900 Объявляет — const bool bNoLoad = !GuidCache->CanClientLoadObject(Object, NetGUID);
902 Если (GuidCache->ShouldAsyncLoad() && IsNetGUIDAuthority() && !GuidCache->IsExportingNetGUIDBunch && !bNoLoad)
907   Вызывает MustBeMappedGuidsInLastBunch.AddUnique(NetGUID)
910 Операция — Ar << NetGUID
911 Вызывает NET_CHECKSUM(Ar)
913 Если (!NetGUID.IsValid())
916   Завершает вызов без значения
921 Объявляет — FExportFlags ExportFlags;
923 Записывает в ExportFlags.bHasNetworkChecksum значение (GuidCache->NetworkChecksumMode != FNetGUIDCache::ENetworkChecksumMode::None) ? 1 : 0
925 Если (NetGUID.IsDefault())
928   Вызывает check(!IsNetGUIDAuthority())
929   Записывает в ExportFlags.bHasPath значение 1
931   Операция — Ar << ExportFlags.Value
933 Иначе
933   Если (GuidCache->IsExportingNetGUIDBunch)
936     Вызывает check(IsNetGUIDAuthority())
938     Если (Object != nullptr)
940       Записывает в ExportFlags.bHasPath значение ShouldSendFullPath(Object, NetGUID) ? 1 : 0
942     Иначе
944       Записывает в ExportFlags.bHasPath значение ObjectPathName.IsEmpty() ? 0 : 1
947     Записывает в ExportFlags.bNoLoad значение bNoLoad ? 1 : 0
949     Операция — Ar << ExportFlags.Value
952 Если (ExportFlags.bHasPath)
954   Если (Object != nullptr)
957     Вызывает check(ObjectOuter == nullptr)
958     Вызывает check(ObjectPathName.IsEmpty())
959     Записывает в ObjectPathName значение Object->GetName()
960     Записывает в ObjectOuter значение Object->GetOuter()
962   Иначе
965     Вызывает checkf(ObjectOuter != nullptr, TEXT("ObjectOuter is null. NetGuid: %s. Object: %s. ObjectPathName: %s"), *NetGUID.ToString(), *GetPathNameSafe(Object), *ObjectPathName)
966     Вызывает checkf(!ObjectPathName.IsEmpty(), TEXT("ObjectPathName is empty. NetGuid: %s. Object: %s"), *NetGUID.ToString(), *GetPathNameSafe(Object))
969   Объявляет — const bool bIsPackage = (NetGUID.IsStatic() && Object != nullptr && Object->GetOuter() == nullptr);
971   Вызывает check(bIsPackage == (Cast<UPackage>(Object) != nullptr))
974   Объявляет — FNetworkGUID OuterNetGUID = GuidCache->GetOrAssignNetGUID(ObjectOuter);
976   Вызывает InternalWriteObject(Ar, OuterNetGUID, ObjectOuter, TEXT( "" ), nullptr)
979   Если (Connection->Driver)
981     Объявляет — const FName SearchPath = FName(*ObjectPathName);
982     Объявляет — const FName RenamedPath = Connection->Driver->RenamedStartupActors.FindRef(SearchPath);
983     Если (!RenamedPath.IsNone())
985       Записывает в ObjectPathName значение RenamedPath.ToString()
989   Ветка препроцессора — #if WITH_EDITOR
990     Объявляет — FString TempObjectName = ObjectPathName;
993   Вызывает GEngine->NetworkRemapPath(Connection, ObjectPathName, false)
995   Ветка препроцессора — #if WITH_EDITOR
996     Вызывает ensureMsgf(!ObjectPathName.IsEmpty(), TEXT("NetworkRemapPath found PathName: %s to be an invalid name for %s. This object will not replicate!"), *TempObjectName, *GetPathNameSafe(Object))
1000   Операция — Ar << ObjectPathName
1002   Объявляет — uint32 NetworkChecksum = 0;
1004   Если ( ExportFlags.bHasNetworkChecksum )
1006     Записывает в NetworkChecksum значение GuidCache->GetNetworkChecksum(Object)
1007     Операция — Ar << NetworkChecksum
1010   Если (FNetGuidCacheObject* CacheObject = GuidCache->ObjectLookup.Find(NetGUID))
1012     Если (CacheObject->PathName.IsNone())
1014       Записывает в CacheObject->PathName значение FName(*ObjectPathName)
1017     Записывает в CacheObject->OuterGUID значение OuterNetGUID
1018     Записывает в CacheObject->bNoLoad значение ExportFlags.bNoLoad
1019     Записывает в CacheObject->bIgnoreWhenMissing значение ExportFlags.bNoLoad
1020     Записывает в CacheObject->NetworkChecksum значение NetworkChecksum
1023   Если (GuidCache->IsExportingNetGUIDBunch)
1025     Вызывает CurrentExportNetGUIDs.Add(NetGUID)
1027     Объявляет — int32& ExportCount = NetGUIDExportCountMap.FindOrAdd(NetGUID);
1028     Операция — ExportCount++
```

<a id="sym-1341156"></a>

## SanityCheckExport

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1039 · function

```
void SanityCheckExport(const FNetGUIDCache * GuidCache,const UObject * Object,const FNetworkGUID & NetGUID,const FString & ExpectedPathName,const UObject * ExpectedOuter,const FNetworkGUID & ExpectedOuterGUID,const FExportFlags & ExportFlags)
```

AST · строки 1039–1085

```
1049 Вызывает check( GuidCache != NULL )
1050 Вызывает check( Object != NULL )
1052 Объявляет — const FNetGuidCacheObject* CacheObject = GuidCache->ObjectLookup.Find( NetGUID );
1054 Если ( CacheObject != NULL )
1056   Если ( CacheObject->OuterGUID != ExpectedOuterGUID )
1058     Вызывает UE_LOGF( LogNetPackageMap, Warning, "SanityCheckExport: CacheObject->OuterGUID != ExpectedOuterGUID. NetGUID: %ls, Object: %ls, Expected: %ls", *NetGUID.ToString(), *Object->GetPathName(), *ExpectedPathName )
1061 Иначе
1063   Вызывает UE_LOGF( LogNetPackageMap, Warning, "SanityCheckExport: CacheObject == NULL. NetGUID: %ls, Object: %ls, Expected: %ls", *NetGUID.ToString(), *Object->GetPathName(), *ExpectedPathName )
1066 Если ( Object->GetName() != ExpectedPathName )
1068   Вызывает UE_LOGF( LogNetPackageMap, Warning, "SanityCheckExport: Name mismatch. NetGUID: %ls, Object: %ls, Expected: %ls", *NetGUID.ToString(), *Object->GetPathName(), *ExpectedPathName )
1071 Если ( Object->GetOuter() != ExpectedOuter )
1073   Объявляет — const FString CurrentOuterName = Object->GetOuter() != NULL ? *Object->GetOuter()->GetName() : TEXT( "NULL" );
1074   Объявляет — const FString ExpectedOuterName = ExpectedOuter != NULL ? *ExpectedOuter->GetName() : TEXT( "NULL" );
1075   Вызывает UE_LOGF( LogNetPackageMap, Warning, "SanityCheckExport: Outer mismatch. Object: %ls, NetGUID: %ls, Current: %ls, Expected: %ls", *Object->GetPathName(), *NetGUID.ToString(), *CurrentOuterName, *ExpectedOuterName )
1078 Объявляет — const bool bIsPackage = ( NetGUID.IsStatic() && Object->GetOuter() == NULL );
1079 Объявляет — const UPackage* Package = Cast< const UPackage >( Object );
1081 Если ( bIsPackage != ( Package != NULL ) )
1083   Вызывает UE_LOGF( LogNetPackageMap, Warning, "SanityCheckExport: Package type mismatch. Object:%ls, NetGUID: %ls", *Object->GetPathName(), *NetGUID.ToString() )
```

<a id="sym-1341157"></a>

## UPackageMapClient::InternalLoadObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1088 · function

```
FNetworkGUID UPackageMapClient::InternalLoadObject(FArchive & Ar,UObject * & Object,const int32 InternalLoadObjectRecursionCount)
```

AST · строки 1088–1321

```
1090 Если ( InternalLoadObjectRecursionCount > INTERNAL_LOAD_OBJECT_RECURSION_LIMIT )
1092   Вызывает UE_LOGF( LogNetPackageMap, Warning, "InternalLoadObject: Hit recursion limit." )
1093   Вызывает Ar.SetError()
1094   Записывает в Object значение NULL
1095   Возвращает FNetworkGUID()
1101 Объявляет — FNetworkGUID NetGUID;
1102 Операция — Ar << NetGUID
1103 Вызывает NET_CHECKSUM_OR_END( Ar )
1105 Если ( Ar.IsError() )
1107   Записывает в Object значение NULL
1108   Возвращает NetGUID
1111 Если ( !NetGUID.IsValid() )
1113   Записывает в Object значение NULL
1114   Возвращает NetGUID
1120 Если ( NetGUID.IsValid() && !NetGUID.IsDefault() )
1122   Записывает в Object значение GetObjectFromNetGUID( NetGUID, GuidCache->IsExportingNetGUIDBunch )
1124   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1125     Вызывает UE_LOGF(LogNetPackageMapRemoteObject, Log, "Looking up NetGUID %ls in the local cache and found '%ls'", *NetGUID.ToString(), *GetNameSafe(Object))
1127     Если (Object == nullptr)
1129       Объявляет — FRemoteObjectId RemoteObjectId = FNetGUIDCache::GetRemoteObjectIdFromNetworkGUID(NetGUID);
1130       Если (UE::RemoteObject::Handle::GetResidence(RemoteObjectId) != EResidence::Local)
1132         Если (AutoRTFM::IsTransactional())
1134           Вызывает UE_LOGF(LogNetPackageMapRemoteObject, Log, "Dereferencing a remote NetGUID %ls (%ls).", *NetGUID.ToString(), *RemoteObjectId.ToString())
1135           Объявляет — TObjectPtr<UObject> RemoteObjectPtr = TObjectPtr<UObject>(FObjectPtr(RemoteObjectId));
1136           Записывает в Object значение RemoteObjectPtr.Get()
1138         Иначе
1140           Вызывает UE_LOGF(LogNetPackageMapRemoteObject, Log, "Dereferencing a remote NetGUID %ls (%ls) that is outside a transaction.", *NetGUID.ToString(), *RemoteObjectId.ToString())
1146   Вызывает UE_LOGF(LogNetPackageMap, VeryVerbose, "InternalLoadObject loaded %ls from NetGUID <%ls>", Object ? *Object->GetFullName() : TEXT( "NULL" ), *NetGUID.ToString() )
1152 Объявляет — FExportFlags ExportFlags;
1154 Если ( NetGUID.IsDefault() || GuidCache->IsExportingNetGUIDBunch )
1156   Операция — Ar << ExportFlags.Value
1158   Если ( Ar.IsError() )
1160     Записывает в Object значение NULL
1161     Возвращает NetGUID
1165 Если ( GuidCache->IsExportingNetGUIDBunch )
1167   Если (ensureMsgf(NetGUID.IsValid(), TEXT("InternalLoadObject tried to add an invalid GUID to the import list, Object: %s"), *GetFullNameSafe(Object)))
1169     Вызывает GuidCache->ImportedNetGuids.Add( NetGUID )
1173 Если ( ExportFlags.bHasPath )
1175   Объявляет — UObject* ObjOuter = NULL;
1177   Объявляет — FNetworkGUID OuterGUID = InternalLoadObject( Ar, ObjOuter, InternalLoadObjectRecursionCount + 1 );
1179   Объявляет — FString ObjectName;
1180   Объявляет — uint32 NetworkChecksum = 0;
1182   Операция — Ar << ObjectName
1184   Если ( ExportFlags.bHasNetworkChecksum )
1186     Операция — Ar << NetworkChecksum
1188     Вызывает UE_LOGF(LogNetPackageMap, Verbose, "%ls has network checksum %u", *ObjectName, NetworkChecksum)
1191   Объявляет — const bool bIsPackage = NetGUID.IsStatic() && !OuterGUID.IsValid();
1193   Если ( Ar.IsError() )
1195     Вызывает UE_LOGF( LogNetPackageMap, Error, "InternalLoadObject: Failed to load path name" )
1196     Записывает в Object значение NULL
1197     Возвращает NetGUID
1200   Ветка препроцессора — #if WITH_EDITOR
1201     Объявляет — FString TempObjectName = ObjectName;
1205   Вызывает GEngine->NetworkRemapPath( Connection, ObjectName, true )
1207   Ветка препроцессора — #if WITH_EDITOR
1208     Вызывает ensureMsgf(!ObjectName.IsEmpty(), TEXT("NetworkRemapPath found %s to be an invalid name. This object will not be binded and replicated!"), *TempObjectName)
1211   Если (NetGUID.IsDefault())
1216     Вызывает check(IsNetGUIDAuthority())
1220     Если (!bIsPackage && OuterGUID.IsValid() && ObjOuter == nullptr)
1222       Вызывает UE_LOGF( LogNetPackageMap, Log, "InternalLoadObject: couldn't find outer for non-package object. GUID: %ls, ObjectName: %ls", *NetGUID.ToString(), *ObjectName )
1223       Записывает в Object значение nullptr
1224       Возвращает NetGUID
1227     Записывает в Object значение StaticFindObject(UObject::StaticClass(), ObjOuter, *ObjectName, EFindObjectFlags::None)
1230     Если (Object == nullptr && bIsPackage)
1232       Объявляет — FPackagePath Path = FPackagePath::FromPackageNameChecked(ObjectName);
1233       Записывает в Object значение LoadPackage(nullptr, Path, LOAD_None)
1236     Если ( Object == NULL )
1238       Вызывает UE_LOGF( LogNetPackageMap, Warning, "UPackageMapClient::InternalLoadObject: Unable to resolve default guid from client: ObjectName: %ls, ObjOuter: %ls ", *ObjectName, ObjOuter != NULL ? *ObjOuter->GetPathName() : TEXT( "NULL" ) )
1239       Возвращает NetGUID
1242     Если (!IsValid(Object))
1244       Вызывает UE_LOGF( LogNetPackageMap, Warning, "UPackageMapClient::InternalLoadObject: Received reference to invalid object from client: ObjectName: %ls, ObjOuter: %ls ", *ObjectName, ObjOuter != NULL ? *ObjOuter->GetPathName() : TEXT( "NULL" ) )
1245       Записывает в Object значение NULL
1246       Возвращает NetGUID
1249     Если ( NetworkChecksum != 0 && GuidCache->NetworkChecksumMode == FNetGUIDCache::ENetworkChecksumMode::SaveAndUse && !CVarIgnoreNetworkChecksumMismatch.GetValueOnAnyThread() )
1251       Объявляет — const uint32 CompareNetworkChecksum = GuidCache->GetNetworkChecksum( Object );
1253       Если (CompareNetworkChecksum != NetworkChecksum )
1255         Объявляет — FString ErrorStr = FString::Printf(TEXT("UPackageMapClient::InternalLoadObject: Default object package network checksum mismatch! ObjectName: %s, ObjOuter: %s, GUID1: %u, GUID2: %u "), *ObjectName, ObjOuter != NULL ? *ObjOuter->GetPathName() : TEXT("NULL"), CompareNetworkChecksum, NetworkChecksum);
1256         Вызывает UE_LOGF( LogNetPackageMap, Error, "%ls", *ErrorStr)
1257         Записывает в Object значение NULL
1259         Вызывает BroadcastNetFailure(GuidCache->Driver, ENetworkFailure::NetChecksumMismatch, ErrorStr)
1260         Возвращает NetGUID
1264     Если ( bIsPackage )
1266       Объявляет — UPackage * Package = Cast< UPackage >( Object );
1268       Если ( Package == NULL )
1270         Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::InternalLoadObject: Default object not a package from client: ObjectName: %ls, ObjOuter: %ls ", *ObjectName, ObjOuter != NULL ? *ObjOuter->GetPathName() : TEXT( "NULL" ) )
1271         Записывает в Object значение NULL
1272         Возвращает NetGUID
1277     Записывает в NetGUID значение GuidCache->GetOrAssignNetGUID( Object )
1280     Вызывает HandleUnAssignedObject( Object )
1282     Возвращает NetGUID
1284   Иначе
1284     Если ( Object != nullptr )
1287       Вызывает SanityCheckExport( GuidCache.Get(), Object, NetGUID, ObjectName, ObjOuter, OuterGUID, ExportFlags )
1288       Возвращает NetGUID
1292   Если ( IsNetGUIDAuthority() )
1294     Вызывает UE_LOGF( LogNetPackageMap, Warning, "UPackageMapClient::InternalLoadObject: Server could not resolve non default guid from client. ObjectName: %ls, ObjOuter: %ls ", *ObjectName, ObjOuter != NULL ? *ObjOuter->GetPathName() : TEXT( "NULL" ) )
1295     Возвращает NetGUID
1302   Объявляет — const bool bIgnoreWhenMissing = ExportFlags.bNoLoad;
1305   Вызывает GuidCache->RegisterNetGUIDFromPath_Client( NetGUID, ObjectName, OuterGUID, NetworkChecksum, ExportFlags.bNoLoad, bIgnoreWhenMissing )
1308   Записывает в Object значение GuidCache->GetObjectFromNetGUID( NetGUID, GuidCache->IsExportingNetGUIDBunch )
1310   Если ( Object == NULL && !GuidCache->ShouldIgnoreWhenMissing( NetGUID ) )
1312     Вызывает UE_LOGF( LogNetPackageMap, Warning, "InternalLoadObject: Unable to resolve object from path. Path: %ls, Outer: %ls, NetGUID: %ls", *ObjectName, ObjOuter ? *ObjOuter->GetPathName() : TEXT( "NULL" ), *NetGUID.ToString() )
1315 Иначе
1315   Если ( Object == NULL && !GuidCache->ShouldIgnoreWhenMissing( NetGUID ) )
1317     Вызывает UE_LOGF( LogNetPackageMap, Warning, "InternalLoadObject: Unable to resolve object. FullNetGUIDPath: %ls", *GuidCache->FullNetGUIDPath( NetGUID ) )
1320 Возвращает NetGUID
```

<a id="sym-1341158"></a>

## UPackageMapClient::ResolvePathAndAssignNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1323 · function

```
UObject * UPackageMapClient::ResolvePathAndAssignNetGUID(const FNetworkGUID & NetGUID,const FString & PathName)
```

AST · строки 1323–1327

```
1325 Вызывает check( 0 )
1326 Возвращает NULL
```

<a id="sym-1341159"></a>

## UPackageMapClient::ExportNetGUIDForReplay

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1339 · function

```
bool UPackageMapClient::ExportNetGUIDForReplay(FNetworkGUID & NetGUID,UObject * Object,FString & PathName,UObject * ObjOuter)
```

AST · строки 1339–1379

```
1341 Объявляет — int32 const * const FoundExpectedPacketIdPtr = OverrideAckState->NetGUIDAckStatus.Find(NetGUID);
1342 Объявляет — const int32 ExpectedPacketId = FoundExpectedPacketIdPtr ? *FoundExpectedPacketIdPtr : OverrideAckState->NetGUIDAckStatus.Emplace(NetGUID, GUID_PACKET_NOT_ACKED);
1344 Если (GUID_PACKET_ACKED != ExpectedPacketId)
1346   Объявляет — TGuardValue<bool> ExportingGUID(GuidCache->IsExportingNetGUIDBunch, true);
1348   Объявляет — const int32 MaxReservedSize(CVarReservedNetGuidSize.GetValueOnAnyThread());
1350   Объявляет — TArray<uint8>& GUIDMemory = ExportGUIDArchives.Emplace_GetRef();
1351   Вызывает GUIDMemory.Reserve(MaxReservedSize)
1353   Объявляет — FNetGUIDCache::ENetworkChecksumMode RestoreMode = GuidCache->NetworkChecksumMode;
1355   Вызывает GuidCache->SetNetworkChecksumMode(FNetGUIDCache::ENetworkChecksumMode::None)
1357   Объявляет — FMemoryWriter Writer(GUIDMemory);
1358   Вызывает InternalWriteObject(Writer, NetGUID, Object, PathName, ObjOuter)
1360   Вызывает GuidCache->SetNetworkChecksumMode(RestoreMode)
1362   Вызывает check(!Writer.IsError())
1363   Вызывает ensureMsgf(GUIDMemory.Num() <= MaxReservedSize, TEXT("ExportNetGUIDForReplay exceeded CVarReservedNetGuidSize. Max=%d Count=%d"), MaxReservedSize, GUIDMemory.Num())
1365   Вызывает GUIDMemory.Shrink()
1369   Объявляет — int32* NewPacketIdPtr = OverrideAckState->NetGUIDAckStatus.Find(NetGUID);
1370   Если (ensureMsgf(NewPacketIdPtr != nullptr, TEXT("ExportNetGUIDForReplay PacketID was removed for %s %s"), *NetGUID.ToString(), *GetPathNameSafe(Object)))
1372     Записывает в *NewPacketIdPtr значение GUID_PACKET_ACKED
1376 Вызывает CurrentExportNetGUIDs.Empty()
1377 Записывает в ExportNetGUIDCount значение 0
1378 Возвращает true
```

<a id="sym-1341160"></a>

## UPackageMapClient::ExportNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1382 · function

```
bool UPackageMapClient::ExportNetGUID(FNetworkGUID NetGUID,UObject * Object,FString PathName,UObject * ObjOuter)
```

AST · строки 1382–1489

```
1384 Вызывает check( NetGUID.IsValid() )
1385 Вызывает check( ( Object == NULL ) == !PathName.IsEmpty() )
1386 Вызывает check( !NetGUID.IsDefault() )
1387 Вызывает check( Object == NULL || ShouldSendFullPath( Object, NetGUID ) )
1389 Если (Connection->IsInternalAck())
1391   Возвращает ExportNetGUIDForReplay(NetGUID, Object, PathName, ObjOuter)
1397 Цикл — for ( int32 NumTries = 0; NumTries < 2; NumTries++ )
1399   Если ( !CurrentExportBunch )
1401     Вызывает check( ExportNetGUIDCount == 0 )
1403     Записывает в CurrentExportBunch значение new FOutBunch(this, Connection->GetMaxSingleBunchSizeBits())
1405     Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1408       Вызывает SetTraceCollector(*CurrentExportBunch, UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Verbose))
1411     Вызывает CurrentExportBunch->SetAllowResize(false)
1412     Вызывает CurrentExportBunch->SetAllowOverflow(true)
1413     Записывает в CurrentExportBunch->bHasPackageMapExports значение true
1414     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1415       Записывает в CurrentExportBunch->DebugString значение TEXT("NetGUIDs")
1418     Вызывает UE_NET_TRACE_SCOPE(NetGUIDExportBuncheader, *CurrentExportBunch, GetTraceCollector(*CurrentExportBunch), ENetTraceVerbosity::Verbose)
1420     Вызывает CurrentExportBunch->WriteBit( 0 )
1422     Записывает в ExportNetGUIDCount значение 0
1423     Операция — *CurrentExportBunch << ExportNetGUIDCount
1424     Вызывает NET_CHECKSUM( *CurrentExportBunch )
1427   Если ( CurrentExportNetGUIDs.Num() != 0 )
1429     Вызывает UE_LOGF( LogNetPackageMap, Fatal, "ExportNetGUID - CurrentExportNetGUIDs.Num() != 0 (%ls).", Object ? *Object->GetName() : *PathName )
1430     Возвращает false
1433   Вызывает UE_NET_TRACE_OBJECT_SCOPE(NetGUID, *CurrentExportBunch, GetTraceCollector(*CurrentExportBunch), ENetTraceVerbosity::Verbose)
1436   Объявляет — FBitWriterMark LastExportMark;
1437   Вызывает LastExportMark.Init( *CurrentExportBunch )
1439   Записывает в GuidCache->IsExportingNetGUIDBunch значение true
1441   Вызывает InternalWriteObject( *CurrentExportBunch, NetGUID, Object, PathName, ObjOuter )
1443   Записывает в GuidCache->IsExportingNetGUIDBunch значение false
1445   Если ( CurrentExportNetGUIDs.Num() == 0 )
1449     Вызывает UE_LOGF( LogNetPackageMap, Warning, "ExportNetGUID - InternalWriteObject no GUID's were exported: %ls ", Object ? *Object->GetName() : *PathName )
1450     Вызывает LastExportMark.Pop( *CurrentExportBunch )
1451     Возвращает false
1454   Если ( !CurrentExportBunch->IsError() )
1457     Вызывает CurrentExportBunch->ExportNetGUIDs.Append( CurrentExportNetGUIDs.Array() )
1458     Вызывает CurrentExportNetGUIDs.Empty()
1459     Операция — ExportNetGUIDCount++
1460     Возвращает true
1464   Вызывает LastExportMark.Pop( *CurrentExportBunch )
1467   Вызывает CurrentExportNetGUIDs.Empty()
1469   Если ( ExportNetGUIDCount == 0 || NumTries == 1 )
1472     Вызывает UE_LOGF( LogNetPackageMap, Fatal, "ExportNetGUID - Failed to serialize NetGUID into single bunch. (%ls)", Object ? *Object->GetName() : *PathName )
1473     Возвращает false
1476   Цикл — for ( auto It = CurrentExportNetGUIDs.CreateIterator(); It; ++It )
1478     Объявляет — int32& Count = NetGUIDExportCountMap.FindOrAdd( *It );
1479     Операция — Count--
1483   Вызывает ExportNetGUIDHeader()
1486 Вызывает check( 0 )
1488 Возвращает false
```

<a id="sym-1341161"></a>

## PatchHeaderCount

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1491 · function

```
void PatchHeaderCount(FBitWriter & Writer,bool bHasRepLayoutExport,uint32 NewCount)
```

AST · строки 1491–1499

```
1493 Объявляет — FBitWriterMark Reset;
1494 Объявляет — FBitWriterMark Restore( Writer );
1495 Вызывает Reset.PopWithoutClear( Writer )
1496 Вызывает Writer.WriteBit( bHasRepLayoutExport ? 1 : 0 )
1497 Операция — Writer << NewCount
1498 Вызывает Restore.PopWithoutClear( Writer )
```

<a id="sym-1341162"></a>

## UPackageMapClient::ExportNetGUIDHeader

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1502 · function

```
void UPackageMapClient::ExportNetGUIDHeader()
```

AST с фрагментами · строки 1502–1535

```
1504 Вызывает check(CurrentExportBunch)
1506 Вызывает UE_LOG(LogNetPackageMap, Log, TEXT("	UPackageMapClient::ExportNetGUID. Bytes: %" INT64_FMT " Bits: %" INT64_FMT " ExportNetGUIDCount: %d"), CurrentExportBunch->GetNumBytes(), CurrentExportBunch->GetNumBits(), ExportNetGUIDCount)
1509 Вызывает PatchHeaderCount( *CurrentExportBunch, false, ExportNetGUIDCount )
1512 Если (UE_LOG_ACTIVE(LogNetPackageMap,Verbose))
1514   Вызывает UE_LOGF(LogNetPackageMap, Verbose, "ExportNetGUIDHeader: ")
1515   Цикл — for (auto It = CurrentExportBunch->ExportNetGUIDs.CreateIterator(); It; ++It)
1517     Вызывает UE_LOGF(LogNetPackageMap, Verbose, "  NetGUID: %ls", *It->ToString())
1522 Если ( CurrentExportBunch->ExportNetGUIDs.Num() != 0 )
1524   Вызывает ExportBunches.Add( CurrentExportBunch )
1526 Иначе
1528   Вызывает UE_LOGF(LogNetPackageMap, Warning, "Attempted to export a NetGUID Bunch with no NetGUIDs!")
1531 Вызывает CSV_CUSTOM_STAT(PackageMap, NetGuidExports, ExportNetGUIDCount, ECsvCustomStatOp::Accumulate)
1533 Записывает в CurrentExportBunch значение NULL
1534 Записывает в ExportNetGUIDCount значение 0
```

<a id="sym-1341163"></a>

## UPackageMapClient::ReceiveNetGUIDBunch

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1537 · function

```
void UPackageMapClient::ReceiveNetGUIDBunch(FInBunch & InBunch)
```

AST с фрагментами · строки 1537–1588

```
1539 Вызывает check( InBunch.bHasPackageMapExports )
1541 Объявляет — const int64 StartingBitPos = InBunch.GetPosBits();
1542 Объявляет — const bool bHasRepLayoutExport = InBunch.ReadBit() == 1 ? true : false;
1544 Если ( bHasRepLayoutExport )
1547   Вызывает ReceiveNetFieldExportsCompat( InBunch )
1548   Завершает вызов без значения
1551 Объявляет — TGuardValue<bool> IsExportingGuard(GuidCache->IsExportingNetGUIDBunch, true);
1553 Объявляет — int32 NumGUIDsInBunch = 0;
1554 Операция — InBunch << NumGUIDsInBunch
1556 Если ( NumGUIDsInBunch > UE::Net::MaxSerializedNetGuids )
1558   Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetGUIDBunch: NumGUIDsInBunch > MaxSerializedNetGuids (%d / %d)", NumGUIDsInBunch, UE::Net::MaxSerializedNetGuids)
1559   Вызывает InBunch.SetError()
1560   Завершает вызов без значения
1563 Вызывает NET_CHECKSUM(InBunch)
1565 Вызывает UE_LOGF(LogNetPackageMap, Log, "UPackageMapClient::ReceiveNetGUIDBunch %d NetGUIDs. PacketId %d. ChSequence %d. ChIndex %d", NumGUIDsInBunch, InBunch.PacketId, InBunch.ChSequence, InBunch.ChIndex )
1567 Вызывает UE_NET_TRACE(NetGUIDExportBuncheader, Connection->GetInTraceCollector(), StartingBitPos, InBunch.GetPosBits(), ENetTraceVerbosity::Verbose)
1569 Объявляет — int32 NumGUIDsRead = 0;
1570 Цикл с условием — while( NumGUIDsRead < NumGUIDsInBunch )
1572   Вызывает UE_NET_TRACE_NAMED_OBJECT_SCOPE(ObjectScope, FNetworkGUID(), InBunch, Connection->GetInTraceCollector(), ENetTraceVerbosity::Verbose)
1574   Объявляет — UObject* Obj = NULL;
1575   Объявляет — const FNetworkGUID LoadedGUID = InternalLoadObject( InBunch, Obj, 0 );
1577   Вызывает UE_NET_TRACE_SET_SCOPE_OBJECTID(ObjectScope, LoadedGUID)
1579   Если ( InBunch.IsError() )
1581     Вызывает UE_LOGF( LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetGUIDBunch: InBunch.IsError() after InternalLoadObject" )
1582     Завершает вызов без значения
1584   Операция — NumGUIDsRead++
1587 Вызывает UE_LOG(LogNetPackageMap, Log, TEXT("UPackageMapClient::ReceiveNetGUIDBunch end. BitPos: %" INT64_FMT), InBunch.GetPosBits())
```

<a id="sym-1341164"></a>

## UPackageMapClient::GetNetFieldExportGroup

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1590 · function

```
TSharedPtr<FNetFieldExportGroup> UPackageMapClient::GetNetFieldExportGroup(const FString & PathName)
```

Возвращает результат GuidCache->NetFieldExportGroupMap.FindRef с аргументами PathName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1590–1593

```
1592 Возвращает GuidCache->NetFieldExportGroupMap.FindRef(PathName)
```

<a id="sym-1341165"></a>

## UPackageMapClient::AddNetFieldExportGroup

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1595 · function

```
void UPackageMapClient::AddNetFieldExportGroup(const FString & PathName,TSharedPtr<FNetFieldExportGroup> NewNetFieldExportGroup)
```

AST · строки 1595–1607

```
1597 Вызывает check(!GuidCache->NetFieldExportGroupMap.Contains(NewNetFieldExportGroup->PathName))
1599 Записывает в NewNetFieldExportGroup->PathNameIndex значение ++GuidCache->UniqueNetFieldExportGroupPathIndex
1601 Вызывает check(!GuidCache->NetFieldExportGroupPathToIndex.Contains(NewNetFieldExportGroup->PathName))
1602 Вызывает check(!GuidCache->NetFieldExportGroupIndexToGroup.Contains(NewNetFieldExportGroup->PathNameIndex))
1604 Вызывает GuidCache->NetFieldExportGroupPathToIndex.Add(NewNetFieldExportGroup->PathName, NewNetFieldExportGroup->PathNameIndex)
1605 Вызывает GuidCache->NetFieldExportGroupIndexToGroup.Add(NewNetFieldExportGroup->PathNameIndex, NewNetFieldExportGroup.Get())
1606 Вызывает GuidCache->NetFieldExportGroupMap.Add(NewNetFieldExportGroup->PathName, NewNetFieldExportGroup)
```

<a id="sym-1341166"></a>

## UPackageMapClient::TrackNetFieldExport

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1609 · function

```
void UPackageMapClient::TrackNetFieldExport(FNetFieldExportGroup * NetFieldExportGroup,const int32 NetFieldExportHandle)
```

AST · строки 1609–1632

```
1611 Вызывает check(Connection->IsInternalAck())
1612 Вызывает check(NetFieldExportGroup)
1614 Вызывает checkf(NetFieldExportGroup->NetFieldExports.IsValidIndex(NetFieldExportHandle), TEXT("Invalid NetFieldExportHandle. GroupPath = %s, NumExports = %d, ExportHandle = %d"), *(NetFieldExportGroup->PathName), NetFieldExportGroup->NetFieldExports.Num(), NetFieldExportHandle)
1618 Вызывает checkf(NetFieldExportGroup->NetFieldExports[NetFieldExportHandle].Handle == NetFieldExportHandle, TEXT("NetFieldExportHandle Mismatch. GroupPath = %s, NumExports = %d, ExportHandle = %d, Expected Handle = %d"), *(NetFieldExportGroup->PathName), NetFieldExportGroup->NetFieldExports.Num(), NetFieldExportHandle, NetFieldExportGroup->NetFieldExports[NetFieldExportHandle].Handle)
1623 Записывает в NetFieldExportGroup->NetFieldExports[NetFieldExportHandle].bExported значение true
1625 Объявляет — const uint64 CmdHandle = ((uint64)NetFieldExportGroup->PathNameIndex) << 32 | (uint64)NetFieldExportHandle;
1628 Если (!OverrideAckState->NetFieldExportAcked.Contains(CmdHandle))
1630   Вызывает NetFieldExports.Add(CmdHandle)
```

<a id="sym-1341167"></a>

## UPackageMapClient::GetNetFieldExportGroupChecked

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1634 · function

```
TSharedPtr<FNetFieldExportGroup> UPackageMapClient::GetNetFieldExportGroupChecked(const FString & PathName) const
```

Возвращает результат GuidCache->NetFieldExportGroupMap.FindChecked с аргументами PathName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1634–1637

```
1636 Возвращает GuidCache->NetFieldExportGroupMap.FindChecked(PathName)
```

<a id="sym-1341168"></a>

## UPackageMapClient::SerializeNetFieldExportGroupMap

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1639 · function

```
void UPackageMapClient::SerializeNetFieldExportGroupMap(FArchive & Ar,bool bClearPendingExports)
```

AST · строки 1639–1707

```
1641 Если (Ar.IsSaving())
1643   Если (bClearPendingExports)
1645     Вызывает NetFieldExports.Empty()
1649   Объявляет — uint32 NumNetFieldExportGroups = GuidCache->NetFieldExportGroupMap.Num();
1650   Операция — Ar << NumNetFieldExportGroups
1653   Цикл — for (auto It = GuidCache->NetFieldExportGroupMap.CreateIterator(); It; ++It)
1656     Операция — Ar << *It.Value().Get()
1659 Иначе
1662   Вызывает GuidCache->NetFieldExportGroupMap.Reset()
1663   Вызывает GuidCache->NetFieldExportGroupPathToIndex.Reset()
1664   Вызывает GuidCache->NetFieldExportGroupIndexToGroup.Reset()
1667   Объявляет — uint32 NumNetFieldExportGroups = 0;
1668   Операция — Ar << NumNetFieldExportGroups
1670   Если (Ar.IsError())
1672     Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::SerializeNetFieldExportGroupMap - Archive error while reading NumNetFieldExportGroups")
1673     Завершает вызов без значения
1676   Если (NumNetFieldExportGroups > (uint32)UE::Net::MaxSerializedNetExportGroups)
1678     Вызывает Ar.SetError()
1679     Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::SerializeNetFieldExportGroupMap - NumNetFieldExportGroups exceeds MaxSerializedNetExportGroups (%u / %d)", NumNetFieldExportGroups, UE::Net::MaxSerializedNetExportGroups)
1680     Завершает вызов без значения
1684   Цикл — for (uint32 i = 0; i < NumNetFieldExportGroups; ++i)
1686     Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = MakeShared<FNetFieldExportGroup>();
1689     Операция — Ar << *NetFieldExportGroup.Get()
1691     Если (Ar.IsError())
1693       Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::SerializeNetFieldExportGroupMap - Archive error while loading FNetFieldExportGroup, Index: %u", i)
1694       Завершает вызов без значения
1697     Вызывает GEngine->NetworkRemapPath(Connection, NetFieldExportGroup->PathName, true)
1700     Вызывает GuidCache->NetFieldExportGroupPathToIndex.Add( NetFieldExportGroup->PathName, NetFieldExportGroup->PathNameIndex )
1701     Вызывает GuidCache->NetFieldExportGroupIndexToGroup.Add( NetFieldExportGroup->PathNameIndex, NetFieldExportGroup.Get() )
1704     Вызывает GuidCache->NetFieldExportGroupMap.Add( NetFieldExportGroup->PathName, NetFieldExportGroup )
```

<a id="sym-1341169"></a>

## UPackageMapClient::AppendExportData

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1709 · function

```
void UPackageMapClient::AppendExportData(FArchive & Archive)
```

AST · строки 1709–1715

```
1711 Вызывает check(Connection->IsInternalAck())
1713 Вызывает AppendNetFieldExports(Archive)
1714 Вызывает AppendNetExportGUIDs(Archive)
```

<a id="sym-1341170"></a>

## UPackageMapClient::ReceiveExportData

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1717 · function

```
void UPackageMapClient::ReceiveExportData(FArchive & Archive)
```

AST · строки 1717–1723

```
1719 Вызывает check(Connection->IsInternalAck())
1721 Вызывает ReceiveNetFieldExports(Archive)
1722 Вызывает ReceiveNetExportGUIDs(Archive)
```

<a id="sym-1341171"></a>

## UPackageMapClient::SerializeNetFieldExportDelta

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1725 · function

```
void UPackageMapClient::SerializeNetFieldExportDelta(FArchive & Ar)
```

AST · строки 1725–1763

```
1727 Если (Ar.IsSaving())
1729   Объявляет — TSet<uint64> DeltaNetFieldExports;
1731   Цикл — for ( auto It = GuidCache->NetFieldExportGroupMap.CreateIterator(); It; ++It )
1734     Объявляет — TSharedPtr<FNetFieldExportGroup> ExportGroup = It.Value();
1735     Если (ExportGroup.IsValid())
1737       Цикл — for ( int32 i = 0; i < ExportGroup->NetFieldExports.Num(); i++ )
1739         Если (ExportGroup->NetFieldExports[i].bExported && ExportGroup->NetFieldExports[i].bDirtyForReplay)
1741           Вызывает check(ExportGroup->PathNameIndex != 0)
1743           Объявляет — const uint64 CmdHandle = ((uint64)ExportGroup->PathNameIndex) << 32 | (uint64)i;
1745           Вызывает check(i == ExportGroup->NetFieldExports[i].Handle)
1747           Вызывает DeltaNetFieldExports.Add(CmdHandle)
1749           Записывает в ExportGroup->NetFieldExports[i].bDirtyForReplay значение false
1755   Вызывает AppendNetFieldExportsInternal(Ar, DeltaNetFieldExports, EAppendNetExportFlags::ForceExportDirtyGroups)
1757   Вызывает NetFieldExports.Empty()
1759 Иначе
1761   Вызывает ReceiveNetFieldExports(Ar)
```

<a id="sym-1341172"></a>

## UPackageMapClient::AppendNetFieldExports

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1765 · function

```
void UPackageMapClient::AppendNetFieldExports(FArchive & Archive)
```

AST · строки 1765–1769

```
1767 Вызывает AppendNetFieldExportsInternal(Archive, NetFieldExports, EAppendNetExportFlags::None)
1768 Вызывает NetFieldExports.Empty()
```

<a id="sym-1341173"></a>

## UPackageMapClient::AppendNetFieldExportsInternal

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1771 · function

```
void UPackageMapClient::AppendNetFieldExportsInternal(FArchive & Archive,const TSet<uint64> & InNetFieldExports,EAppendNetExportFlags Flags)
```

AST · строки 1771–1828

```
1773 Вызывает check(Connection->IsInternalAck())
1775 Объявляет — uint32 NetFieldCount = InNetFieldExports.Num();
1776 Вызывает Archive.SerializeIntPacked(NetFieldCount)
1778 Если (0 == NetFieldCount)
1780   Завершает вызов без значения
1783 Объявляет — TArray< uint32, TInlineAllocator<64> > ExportedPathInThisBunchAlready;
1784 Вызывает ExportedPathInThisBunchAlready.Reserve(NetFieldCount)
1786 Перебор — for (const uint64 FieldExport : InNetFieldExports)
1789   Объявляет — uint32 PathNameIndex = FieldExport >> 32;
1790   Объявляет — uint32 NetFieldExportHandle = FieldExport & (((uint64)1 << 32) - 1);
1792   Вызывает check(PathNameIndex != 0)
1794   Объявляет — FNetFieldExportGroup* NetFieldExportGroup = GuidCache->NetFieldExportGroupIndexToGroup.FindChecked(PathNameIndex);
1795   Объявляет — const FString& PathName = NetFieldExportGroup->PathName;
1797   Вызывает check(NetFieldExportHandle == NetFieldExportGroup->NetFieldExports[NetFieldExportHandle].Handle)
1801   Объявляет — const bool bForceExportDirty = EnumHasAnyFlags(Flags, EAppendNetExportFlags::ForceExportDirtyGroups) || NetFieldExportGroup->bDirtyForReplay;
1803   Объявляет — uint32 NeedsExport = ((bForceExportDirty || !OverrideAckState->NetFieldExportGroupPathAcked.Contains(PathNameIndex)) && !ExportedPathInThisBunchAlready.Contains(PathNameIndex)) ? 1 : 0;
1805   Вызывает Archive.SerializeIntPacked(PathNameIndex)
1806   Вызывает Archive.SerializeIntPacked(NeedsExport)
1808   Если (NeedsExport)
1810     Объявляет — uint32 NumExports = NetFieldExportGroup->NetFieldExports.Num();
1812     Операция — Archive << const_cast<FString&>(PathName)
1813     Вызывает Archive.SerializeIntPacked(NumExports)
1815     Вызывает ExportedPathInThisBunchAlready.Add(PathNameIndex)
1817     Если (bForceExportDirty)
1819       Записывает в NetFieldExportGroup->bDirtyForReplay значение false
1823   Операция — Archive << NetFieldExportGroup->NetFieldExports[NetFieldExportHandle]
1825   Вызывает OverrideAckState->NetFieldExportGroupPathAcked.Add( PathNameIndex )
1826   Вызывает OverrideAckState->NetFieldExportAcked.Add( FieldExport )
```

<a id="sym-1341174"></a>

## UPackageMapClient::ReceiveNetFieldExportsCompat

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1830 · function

```
void UPackageMapClient::ReceiveNetFieldExportsCompat(FInBunch & InBunch)
```

AST · строки 1830–1938

```
1832 Если (!Connection->IsInternalAck())
1834   Вызывает UE_LOGF(LogNetPackageMap, Error, "ReceiveNetFieldExportsCompat: connection is not a replay connection.")
1835   Вызывает InBunch.SetError()
1836   Завершает вызов без значения
1840 Объявляет — uint32 NumExportGroups = 0;
1841 Операция — InBunch << NumExportGroups
1843 Если (NumExportGroups > (uint32)UE::Net::MaxSerializedNetExportGroups)
1845   Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetFieldExportsCompat - NumExportGroups exceeds MaxSerializedNetExportGroups (%u / %d)", NumExportGroups, UE::Net::MaxSerializedNetExportGroups)
1846   Вызывает InBunch.SetError()
1847   Завершает вызов без значения
1850 Цикл — for (int32 i = 0; i < (int32)NumExportGroups; i++)
1853   Объявляет — uint32 PathNameIndex;
1854   Вызывает InBunch.SerializeIntPacked(PathNameIndex)
1856   Если (InBunch.IsError())
1858     Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetFieldExportsCompat - Error serializing export path index.")
1859     Завершает вызов без значения
1862   Объявляет — int32 NumExportsInGroup = 0;
1864   Объявляет — FNetFieldExportGroup* NetFieldExportGroup = nullptr;
1867   Если (InBunch.ReadBit() == 1)
1869     Объявляет — FString PathName;
1870     Операция — InBunch << PathName
1872     Если (InBunch.IsError())
1874       Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetFieldExportsCompat - Error serializing export path.")
1875       Завершает вызов без значения
1878     Операция — InBunch << NumExportsInGroup
1880     Если (NumExportsInGroup > UE::Net::MaxSerializedNetExportsPerGroup)
1882       Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetFieldExportsCompat - NumExportsInGroup exceeds MaxSerializedNetExportsPerGroup (%d / %d)", NumExportsInGroup, UE::Net::MaxSerializedNetExportsPerGroup)
1883       Вызывает InBunch.SetError()
1884       Завершает вызов без значения
1887     Вызывает GEngine->NetworkRemapPath(Connection, PathName, true)
1889     Записывает в NetFieldExportGroup значение GuidCache->NetFieldExportGroupMap.FindRef(PathName).Get()
1890     Если (!NetFieldExportGroup)
1892       Объявляет — TSharedPtr<FNetFieldExportGroup> NewNetFieldExportGroup(new FNetFieldExportGroup());
1893       Записывает в NetFieldExportGroup значение NewNetFieldExportGroup.Get()
1895       Записывает в NetFieldExportGroup->PathName значение PathName
1896       Записывает в NetFieldExportGroup->PathNameIndex значение PathNameIndex
1898       Вызывает NetFieldExportGroup->NetFieldExports.SetNum(NumExportsInGroup)
1900       Вызывает GuidCache->NetFieldExportGroupMap.Add(PathName, NewNetFieldExportGroup)
1903     Вызывает GuidCache->NetFieldExportGroupPathToIndex.Add(PathName, PathNameIndex)
1904     Вызывает GuidCache->NetFieldExportGroupIndexToGroup.Add(PathNameIndex, NetFieldExportGroup)
1906   Иначе
1908     Записывает в NetFieldExportGroup значение GuidCache->NetFieldExportGroupIndexToGroup.FindChecked(PathNameIndex)
1912   Объявляет — FNetFieldExport NetFieldExport;
1915   Операция — InBunch << NetFieldExport
1917   Если (InBunch.IsError())
1919     Завершает вызов без значения
1922   Объявляет — TArray<FNetFieldExport>& NetFieldExportsRef = NetFieldExportGroup->NetFieldExports;
1924   Если (NetFieldExportsRef.IsValidIndex((int32)NetFieldExport.Handle))
1927     Записывает в NetFieldExportGroup->NetFieldExports[NetFieldExport.Handle] значение NetFieldExport
1929   Иначе
1931     Вызывает UE_LOGF(LogNetPackageMap, Error, "ReceiveNetFieldExports: Invalid NetFieldExport Handle '%i', Max '%i'.", NetFieldExport.Handle, NetFieldExportsRef.Num())
1934     Вызывает InBunch.SetError()
1935     Завершает вызов без значения
```

<a id="sym-1341175"></a>

## UPackageMapClient::ReceiveNetFieldExports

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 1940 · function

```
void UPackageMapClient::ReceiveNetFieldExports(FArchive & Archive)
```

AST · строки 1940–2033

```
1942 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ReceiveNetFieldExports time"), STAT_ReceiveNetFieldExportsTime, STATGROUP_Net)
1944 Вызывает check(Connection->IsInternalAck())
1947 Объявляет — uint32 NumNetExports = 0;
1948 Вызывает Archive.SerializeIntPacked(NumNetExports)
1950 Если (NumNetExports > (uint32)UE::Net::MaxSerializedNetExportGroups)
1952   Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetFieldExports - NumNetExports exceeds MaxSerializedNetExportGroups (%u / %d)", NumNetExports, UE::Net::MaxSerializedNetExportGroups)
1953   Вызывает Archive.SetError()
1954   Завершает вызов без значения
1957 Цикл — for (int32 i = 0; i < (int32)NumNetExports; i++)
1959   Объявляет — uint32 PathNameIndex = 0;
1960   Объявляет — uint32 WasExported = 0;
1962   Вызывает Archive.SerializeIntPacked(PathNameIndex)
1963   Вызывает Archive.SerializeIntPacked(WasExported)
1965   Объявляет — FNetFieldExportGroup* NetFieldExportGroup = nullptr;
1966   Если (!!WasExported)
1968     Объявляет — FString PathName;
1969     Объявляет — uint32 NumExportsInGroup = 0;
1971     Операция — Archive << PathName
1972     Вызывает Archive.SerializeIntPacked(NumExportsInGroup)
1974     Если (NumExportsInGroup > (uint32)UE::Net::MaxSerializedNetExportsPerGroup)
1976       Вызывает UE_LOGF(LogNetPackageMap, Warning, "UPackageMapClient::ReceiveNetFieldExports - NumExportsInGroup exceeds MaxSerializedNetExportsPerGroup (%u / %d)", NumExportsInGroup, UE::Net::MaxSerializedNetExportsPerGroup)
1977       Вызывает Archive.SetError()
1978       Завершает вызов без значения
1981     Вызывает GEngine->NetworkRemapPath(Connection, PathName, true)
1983     Записывает в NetFieldExportGroup значение GuidCache->NetFieldExportGroupMap.FindRef(PathName).Get()
1984     Если (!NetFieldExportGroup)
1986       Объявляет — TSharedPtr<FNetFieldExportGroup> NewNetFieldExportGroup(new FNetFieldExportGroup());
1987       Записывает в NetFieldExportGroup значение NewNetFieldExportGroup.Get()
1989       Записывает в NetFieldExportGroup->PathName значение PathName
1990       Записывает в NetFieldExportGroup->PathNameIndex значение PathNameIndex
1991       Вызывает NetFieldExportGroup->NetFieldExports.SetNum(NumExportsInGroup)
1993       Вызывает GuidCache->NetFieldExportGroupMap.Add(PathName, NewNetFieldExportGroup)
1995     Иначе
1995       Если (NumExportsInGroup > (uint32)NetFieldExportGroup->NetFieldExports.Num())
1998         Вызывает NetFieldExportGroup->NetFieldExports.SetNum(NumExportsInGroup)
2001     Вызывает GuidCache->NetFieldExportGroupPathToIndex.Add(PathName, PathNameIndex)
2002     Вызывает GuidCache->NetFieldExportGroupIndexToGroup.Add(PathNameIndex, NetFieldExportGroup)
2004   Иначе
2006     Объявляет — FNetFieldExportGroup** FoundNetFieldExport = GuidCache->NetFieldExportGroupIndexToGroup.Find(PathNameIndex);
2007     Записывает в NetFieldExportGroup значение FoundNetFieldExport ? *FoundNetFieldExport : nullptr
2010   Объявляет — FNetFieldExport Export;
2011   Операция — Archive << Export
2013   Если (NetFieldExportGroup)
2015     Объявляет — TArray<FNetFieldExport>& Exports = NetFieldExportGroup->NetFieldExports;
2016     Если (Exports.IsValidIndex(Export.Handle))
2019       Записывает в Export.bIncompatible значение Exports[Export.Handle].bIncompatible
2020       Записывает в Exports[Export.Handle] значение Export
2022     Иначе
2024       Вызывает UE_LOGF(LogNetPackageMap, Error, "ReceiveNetFieldExports: Invalid NetFieldExportHandle '%i', Max '%i'", Export.Handle, Exports.Num())
2027   Иначе
2029     Вызывает UE_LOGF(LogNetPackageMap, Error, "ReceiveNetFieldExports: Unable to find NetFieldExportGroup for export. Export.Handle=%i, Export.Name=%ls, PathNameIndex=%lu, WasExported=%d, Archive.IsError()=%d", Export.Handle, *Export.ExportName.ToString(), PathNameIndex, !!WasExported, !!Archive.IsError())
```

<a id="sym-1341176"></a>

## UPackageMapClient::AppendNetExportGUIDs

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2035 · function

```
void UPackageMapClient::AppendNetExportGUIDs(FArchive & Archive)
```

AST · строки 2035–2048

```
2037 Вызывает check(Connection->IsInternalAck())
2039 Объявляет — uint32 NumGUIDs = ExportGUIDArchives.Num();
2040 Вызывает Archive.SerializeIntPacked(NumGUIDs)
2042 Перебор — for (TArray<uint8>& GUIDData : ExportGUIDArchives)
2044   Операция — Archive << GUIDData
2047 Вызывает ExportGUIDArchives.Empty()
```

<a id="sym-1341177"></a>

## UPackageMapClient::ReceiveNetExportGUIDs

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2050 · function

```
void UPackageMapClient::ReceiveNetExportGUIDs(FArchive & Archive)
```

AST · строки 2050–2098

```
2052 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ReceiveNetExportGUIDs time"), STAT_ReceiveNetExportGUIDsTime, STATGROUP_Net)
2054 Вызывает check(Connection->IsInternalAck())
2055 Объявляет — TGuardValue<bool> IsExportingGuard(GuidCache->IsExportingNetGUIDBunch, true);
2057 Объявляет — uint32 NumGUIDs = 0;
2058 Вызывает Archive.SerializeIntPacked(NumGUIDs)
2060 Если (Archive.IsError())
2062   Завершает вызов без значения
2065 Если (NumGUIDs > (uint32)UE::Net::MaxSerializedReplayNetGuids)
2067   Вызывает UE_LOGF(LogNetPackageMap, Error, "UPackageMapClient::ReceiveNetExportGUIDs: NumGUIDs > MaxSerializedReplayNetGuids (%u / %d)", NumGUIDs, UE::Net::MaxSerializedReplayNetGuids)
2068   Вызывает Archive.SetError()
2069   Завершает вызов без значения
2072 Если (bIgnoreReceivedExportGUIDs)
2080   Объявляет — int32 Count = 0;
2081   Цикл — for (uint32 i = 0; i < NumGUIDs; i++)
2083     Операция — Archive << Count
2084     Вызывает Archive.Seek(Count + Archive.Tell())
2087 Иначе
2089   Объявляет — TArray<uint8> GUIDData;
2090   Цикл — for (uint32 i = 0; i < NumGUIDs; i++)
2092     Операция — Archive << GUIDData
2093     Объявляет — FMemoryReader Reader(GUIDData);
2094     Объявляет — UObject* Object = nullptr;
2095     Вызывает InternalLoadObject(Reader, Object, 0)
```

<a id="sym-1341178"></a>

## UPackageMapClient::AppendExportBunches

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2100 · function

```
void UPackageMapClient::AppendExportBunches(TArray<FOutBunch * > & OutgoingBunches)
```

AST с фрагментами · строки 2100–2135

```
2102 Вызывает check(!Connection->IsInternalAck())
2103 Вызывает check(NetFieldExports.Num() == 0)
2106 Если (ExportNetGUIDCount > 0)
2108   Вызывает ExportNetGUIDHeader()
2112 Перебор — for (const FOutBunch* ExportBunch : ExportBunches )
2114   Если (ExportBunch != nullptr)
2116     Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackExportBunch(ExportBunch->GetNumBits(), Connection))
2121 Если (ExportBunches.Num() > 0)
2123   Если (UE_LOG_ACTIVE(LogNetPackageMap,Verbose))
2125     Вызывает UE_LOGF(LogNetPackageMap, Verbose, "AppendExportBunches. ExportBunches: %d, ExportNetGUIDCount: %d", ExportBunches.Num(), ExportNetGUIDCount)
2126     Цикл — for (auto It=ExportBunches.CreateIterator(); It; ++It)
2128       Вызывает UE_LOG(LogNetPackageMap, Verbose, TEXT("   BunchIndex: %d, ExportNetGUIDs: %d, NumBytes: %" INT64_FMT ", NumBits: %" INT64_FMT), It.GetIndex(), (*It)->ExportNetGUIDs.Num(), (*It)->GetNumBytes(), (*It)->GetNumBits() )
2132   Вызывает OutgoingBunches.Append(ExportBunches)
2133   Вызывает ExportBunches.Empty()
```

<a id="sym-1341179"></a>

## SplitAndAppendCustomExportsBunch

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2145 · function

```
bool SplitAndAppendCustomExportsBunch(TArray<FOutBunch * > & AdditionalRequiredBunches,FOutBunch * & OriginalBunch,int32 MaxBunchSizeInBits)
```

AST с фрагментами · строки 2145–2206

```
2148 Записывает в MaxBunchSizeInBits значение (MaxBunchSizeInBits & ~0x07)
2150 Объявляет — TArray<FOutBunch*, TInlineAllocator<8>> OutBunches;
2155 Если (OriginalBunch->GetNumBits() > MaxBunchSizeInBits)
2157   Объявляет — uint8* Data = OriginalBunch->GetData();
2158   Объявляет — int64 BitsLeft = OriginalBunch->GetNumBits();
2160   Цикл с условием — while(BitsLeft > 0)
2162     Объявляет — FOutBunch* PartialBunch = OriginalBunch->PackageMap ? new FOutBunch(OriginalBunch->PackageMap, MaxBunchSizeInBits) : new FOutBunch(OriginalBunch->Channel, false);
2163     Объявляет — int64 BitsThisBunch = FMath::Min<int64>(BitsLeft, MaxBunchSizeInBits);
2164     Вызывает PartialBunch->SerializeBits(Data, BitsThisBunch)
2165     Записывает в PartialBunch->bPartial значение true
2167     Ветка препроцессора — #if UE_NET_TRACE_ENABLED
2169       Вызывает SetTraceCollector(*PartialBunch, GetTraceCollector(*OriginalBunch))
2170       Вызывает SetTraceCollector(*OriginalBunch, nullptr)
2173     Вызывает OutBunches.Add(PartialBunch)
2175     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2176       Записывает в PartialBunch->DebugString значение FString::Printf(TEXT("Partial[%d]: %s"), OutBunches.Num(), *OriginalBunch->GetDebugString())
2179     Обновляет BitsLeft операцией -= с BitsThisBunch
2180     Обновляет Data операцией += с (BitsThisBunch >> 3)
2182     Вызывает UE_LOG(LogNetPackageMap, Verbose, TEXT("	Creating partial bunch %s. bitsThisBunch: %" INT64_FMT " bitsLeft: %" INT64_FMT), *OriginalBunch->GetDebugString(), BitsThisBunch, BitsLeft)
2184     Вызывает ensure(BitsLeft == 0 || BitsThisBunch % 8 == 0)
2188   Объявляет — FOutBunch* LastPartialBunch = OutBunches.Last();
2189   Если (ensure(LastPartialBunch))
2191     Записывает в LastPartialBunch->bPartialCustomExportsFinal значение OriginalBunch->bPartialCustomExportsFinal
2192     Записывает в LastPartialBunch->NetTokensPendingExport значение OriginalBunch->NetTokensPendingExport
2196   Операция — delete OriginalBunch
2197   Записывает в OriginalBunch значение nullptr
2199 Иначе
2201   Вызывает OutBunches.Add(OriginalBunch)
2204 Вызывает AdditionalRequiredBunches.Append(OutBunches)
2205 Возвращает OutBunches.Num() > 1
```

<a id="sym-1341180"></a>

## UPackageMapClient::GetAdditionalRequiredBunches

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2208 · function

```
TArray<FOutBunch * > UPackageMapClient::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

AST с фрагментами · строки 2208–2230

```
2210 Объявляет — TArray<FOutBunch*> AdditionalBunches;
2213 Если (!EnumHasAnyFlags(Flags, EChannelGetAdditionalRequiredBunchesFlags::SkipNetGUIDExports))
2215   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AppendExportBunches(AdditionalBunches);
2217   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2220 Если (FOutBunch* CustomExportsBunch = CreateCustomExportsBunch(OutgoingBunch))
2222   Вызывает ensureMsgf(CustomExportsBunch->bPartialCustomExportsFinal, TEXT("The Custom Exports Bunch must have bPartialCustomExportsFinal set."))
2226   Вызывает SplitAndAppendCustomExportsBunch(AdditionalBunches, CustomExportsBunch, Connection->GetMaxSingleBunchSizeBits())
2229 Возвращает AdditionalBunches
```

<a id="sym-1341181"></a>

## UPackageMapClient::CreateCustomExportsBunch

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2232 · function

```
FOutBunch * UPackageMapClient::CreateCustomExportsBunch(const FOutBunch & OutgoingBunch)
```

AST · строки 2232–2300

```
2234 Объявляет — FOutBunch* ExportsBunch = nullptr;
2238 Объявляет — using namespace UE::Net;
2239 Объявляет — TArray<UE::Net::FNetToken, TInlineAllocator<4>> NetTokensExportedInThisBunch;
2241 Если (OutgoingBunch.NetTokensPendingExport.Num() > 0)
2244   Объявляет — const bool bIsNetTokenAuthority = NetTokenResolveContext.NetTokenStore->IsAuthority();
2245   Перебор — for (const UE::Net::FNetToken& NetToken : OutgoingBunch.NetTokensPendingExport)
2248     Объявляет — const bool bShouldExportToken = bIsNetTokenAuthority || (NetToken.IsAssignedByAuthority() == bIsNetTokenAuthority);
2249     Если (bShouldExportToken && !(AcknowledgedExportedNetTokens.Contains(NetToken) || NetTokensExportedInThisBunch.Contains(NetToken)))
2251       Вызывает NetTokensExportedInThisBunch.Add(NetToken)
2256 Если (NetTokensExportedInThisBunch.IsEmpty())
2258   Возвращает ExportsBunch
2263 Объявляет — bool bHasAnyExports = false;
2264 Записывает в ExportsBunch значение new FOutBunch(this)
2265 Записывает в ExportsBunch->bPartialCustomExportsFinal значение true
2266 Вызывает ExportsBunch->SetAllowResize(true)
2267 Вызывает ExportsBunch->SetDebugString(FString::Printf(TEXT("%s ExportsBunch"), *OutgoingBunch.GetDebugString()))
2269 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
2272   Вызывает SetTraceCollector(*ExportsBunch, UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Verbose))
2274 Вызывает UE_NET_TRACE_SCOPE(CustomExportsBunch, *ExportsBunch, GetTraceCollector(*ExportsBunch), ENetTraceVerbosity::Verbose)
2278 Вызывает UE_NET_TRACE_SCOPE(NetTokenExports, *ExportsBunch, GetTraceCollector(*ExportsBunch), ENetTraceVerbosity::Verbose)
2279 Перебор — for (FNetToken NetToken : NetTokensExportedInThisBunch)
2281   Объявляет — bool bWroteExport = true;
2282   Вызывает ExportsBunch->SerializeBits(&bWroteExport, 1)
2284   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(*NetToken.ToString(), *ExportsBunch, GetTraceCollector(*ExportsBunch), ENetTraceVerbosity::VeryVerbose)
2287   Вызывает NetTokenResolveContext.NetTokenStore->WriteNetToken(*ExportsBunch, NetToken)
2288   Вызывает NetTokenResolveContext.NetTokenStore->WriteTokenData(*ExportsBunch, NetToken, this)
2291   Вызывает ExportsBunch->NetTokensPendingExport.Add(NetToken)
2293 Объявляет — bool bNetTokenExportStopBit = false;
2294 Вызывает ExportsBunch->SerializeBits(&bNetTokenExportStopBit, 1)
2297 Вызывает check(!ExportsBunch->IsError())
2299 Возвращает ExportsBunch
```

<a id="sym-1341182"></a>

## UPackageMapClient::ReceiveCustomExportsBunch

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2303 · function

```
void UPackageMapClient::ReceiveCustomExportsBunch(FInBunch & InBunch)
```

AST · строки 2303–2328

```
2305 Вызывает check(InBunch.bPartialCustomExportsFinal)
2308 Объявляет — using namespace UE::Net;
2311 Объявляет — bool bHasExportsToRead = false;
2312 Вызывает InBunch.SerializeBits(&bHasExportsToRead, 1)
2314 Объявляет — UE::Net::FNetTokenStore* NetTokenStore = NetTokenResolveContext.NetTokenStore;
2315 Объявляет — UE::Net::FNetTokenStoreState* RemoteNetTokenStoreState = NetTokenStore->GetRemoteNetTokenStoreState(Connection->GetConnectionHandle().GetParentConnectionId());
2317 Цикл с условием — while (bHasExportsToRead && !InBunch.IsError())
2319   Объявляет — FNetToken ImportedNetToken = NetTokenStore->ReadNetToken(InBunch);
2321   Вызывает NetTokenStore->ReadTokenData(InBunch, ImportedNetToken, *RemoteNetTokenStoreState, this)
2323   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "%s: Imported token %ls", __func__, *ImportedNetToken.ToString())
2326   Вызывает InBunch.SerializeBits(&bHasExportsToRead, 1)
```

<a id="sym-1341183"></a>

## UPackageMapClient::GetNumExportBunches

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2330 · function

```
int32 UPackageMapClient::GetNumExportBunches() const
```

Возвращает результат ExportBunches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2330–2333

```
2332 Возвращает ExportBunches.Num()
```

<a id="sym-1341184"></a>

## UPackageMapClient::SyncPackageMapExportAckStatus

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2335 · function

```
void UPackageMapClient::SyncPackageMapExportAckStatus(const UPackageMapClient * Source)
```

Выполняет присваивание AckState из Source->AckState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2335–2338

```
2337 Записывает в AckState значение Source->AckState
```

<a id="sym-1341185"></a>

## UPackageMapClient::SavePackageMapExportAckStatus

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2340 · function

```
void UPackageMapClient::SavePackageMapExportAckStatus(FPackageMapAckState & OutState)
```

Выполняет присваивание OutState из AckState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2340–2343

```
2342 Записывает в OutState значение AckState
```

<a id="sym-1341186"></a>

## UPackageMapClient::RestorePackageMapExportAckStatus

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2345 · function

```
void UPackageMapClient::RestorePackageMapExportAckStatus(const FPackageMapAckState & InState)
```

Выполняет присваивание AckState из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2345–2348

```
2347 Записывает в AckState значение InState
```

<a id="sym-1341187"></a>

## UPackageMapClient::OverridePackageMapExportAckStatus

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2350 · function

```
void UPackageMapClient::OverridePackageMapExportAckStatus(FPackageMapAckState * NewState)
```

AST · строки 2350–2353

```
2352 Записывает в OverrideAckState значение NewState ? NewState : &AckState
```

<a id="sym-1341188"></a>

## UPackageMapClient::ResetAckState

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2355 · function

```
void UPackageMapClient::ResetAckState()
```

AST · строки 2355–2359

```
2357 Вызывает AckState.Reset()
2358 Вызывает PendingAckGUIDs.Empty()
```

<a id="sym-1341189"></a>

## UPackageMapClient::NotifyBunchCommit

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2371 · function

```
void UPackageMapClient::NotifyBunchCommit(const int32 OutPacketId,const FOutBunch * OutBunch)
```

AST · строки 2371–2427

```
2376 Цикл — for (int32 i = 0; i < OutBunch->NetFieldExports.Num(); i++)
2378   Вызывает OverrideAckState->NetFieldExportGroupPathAcked.Add(OutBunch->NetFieldExports[i] >> 32)
2379   Вызывает OverrideAckState->NetFieldExportAcked.Add(OutBunch->NetFieldExports[i])
2383 Если (OutBunch->bPartialCustomExportsFinal)
2385   Объявляет — using namespace UE::Net;
2386   Перебор — for (const UE::Net::FNetToken& NetToken : OutBunch->NetTokensPendingExport)
2388     Вызывает NetTokenPendingAckMap.Add(OutPacketId, NetToken)
2392 Объявляет — const TArray<FNetworkGUID>& ExportNetGUIDs = OutBunch->ExportNetGUIDs;
2394 Если (ExportNetGUIDs.Num() == 0)
2396   Завершает вызов без значения
2399 Вызывает check(OutPacketId > GUID_PACKET_ACKED)
2401 Цикл — for (int32 i = 0; i < ExportNetGUIDs.Num(); i++)
2403   Если (!OverrideAckState->NetGUIDAckStatus.Contains(ExportNetGUIDs[i]))
2405     Вызывает OverrideAckState->NetGUIDAckStatus.Add(ExportNetGUIDs[i], GUID_PACKET_NOT_ACKED)
2408   Объявляет — int32& ExpectedPacketIdRef = OverrideAckState->NetGUIDAckStatus.FindChecked(ExportNetGUIDs[i]);
2413   Если (ExpectedPacketIdRef == GUID_PACKET_NOT_ACKED)
2415     Если (Connection->IsInternalAck())
2418       Записывает в ExpectedPacketIdRef значение GUID_PACKET_ACKED
2419       Переходит к следующей итерации — continue;
2422     Записывает в ExpectedPacketIdRef значение OutPacketId
2423     Вызывает check( !PendingAckGUIDs.Contains(ExportNetGUIDs[i]))
2424     Вызывает PendingAckGUIDs.AddUnique(ExportNetGUIDs[i])
```

<a id="sym-1341190"></a>

## UPackageMapClient::ReceivedAck

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2433 · function

```
void UPackageMapClient::ReceivedAck(const int32 AckPacketId)
```

AST · строки 2433–2455

```
2435 Цикл — for ( int32 Index = PendingAckGUIDs.Num() - 1; Index >= 0; Index-- )
2437   Объявляет — int32& ExpectedPacketIdRef = OverrideAckState->NetGUIDAckStatus.FindChecked( PendingAckGUIDs[Index] );
2439   Вызывает check( ExpectedPacketIdRef > GUID_PACKET_ACKED )
2441   Если ( ExpectedPacketIdRef > GUID_PACKET_ACKED && ExpectedPacketIdRef <= AckPacketId )
2443     Записывает в ExpectedPacketIdRef значение GUID_PACKET_ACKED
2444     Вызывает PendingAckGUIDs.RemoveAt( Index )
2449 Цикл — for (TMultiMap<int32, UE::Net::FNetToken>::TConstKeyIterator It = NetTokenPendingAckMap.CreateConstKeyIterator(AckPacketId); It; ++It)
2451   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "%s: Acked token %ls", __func__, *(It.Value().ToString()))
2452   Вызывает AcknowledgedExportedNetTokens.Add(It.Value())
2454 Вызывает NetTokenPendingAckMap.Remove(AckPacketId)
```

<a id="sym-1341191"></a>

## UPackageMapClient::ReceivedNak

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2461 · function

```
void UPackageMapClient::ReceivedNak(const int32 NakPacketId)
```

AST · строки 2461–2480

```
2463 Цикл — for ( int32 i = PendingAckGUIDs.Num() - 1; i >= 0; i-- )
2465   Объявляет — int32& ExpectedPacketIdRef = OverrideAckState->NetGUIDAckStatus.FindChecked( PendingAckGUIDs[i] );
2467   Вызывает check( ExpectedPacketIdRef > GUID_PACKET_ACKED )
2469   Если ( ExpectedPacketIdRef == NakPacketId )
2471     Записывает в ExpectedPacketIdRef значение GUID_PACKET_NOT_ACKED
2474     Вызывает PendingAckGUIDs.RemoveAt( i )
2479 Вызывает NetTokenPendingAckMap.Remove(NakPacketId)
```

<a id="sym-1341192"></a>

## UPackageMapClient::NetGUIDHasBeenAckd

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2485 · function

```
bool UPackageMapClient::NetGUIDHasBeenAckd(FNetworkGUID NetGUID)
```

AST · строки 2485–2525

```
2487 Если (!NetGUID.IsValid())
2490   Возвращает true
2493 Если (NetGUID.IsDefault())
2496   Возвращает false
2499 Если (!IsNetGUIDAuthority())
2502   Возвращает true
2506 Если ( !OverrideAckState->NetGUIDAckStatus.Contains( NetGUID ) )
2508   Вызывает OverrideAckState->NetGUIDAckStatus.Add( NetGUID, GUID_PACKET_NOT_ACKED )
2511 Объявляет — int32& AckPacketId = OverrideAckState->NetGUIDAckStatus.FindChecked( NetGUID );
2513 Если ( AckPacketId == GUID_PACKET_ACKED )
2516   Вызывает UE_LOGF( LogNetPackageMap, Verbose, "NetGUID <%ls> is fully ACKd (AckPacketId: %d <= Connection->OutAckPacketIdL %d) ", *NetGUID.ToString(), AckPacketId, Connection->OutAckPacketId )
2517   Возвращает true
2519 Иначе
2519   Если ( AckPacketId == GUID_PACKET_NOT_ACKED )
2524 Возвращает false
```

<a id="sym-1341193"></a>

## UPackageMapClient::HandleUnAssignedObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2528 · function

```
void UPackageMapClient::HandleUnAssignedObject(UObject * Obj)
```

AST · строки 2528–2541

```
2530 Вызывает check( Obj != NULL )
2532 Объявляет — FNetworkGUID NetGUID = GuidCache->GetOrAssignNetGUID( Obj );
2534 Если ( !NetGUID.IsDefault() && ShouldSendFullPath( Obj, NetGUID ) )
2536   Если ( !ExportNetGUID( NetGUID, Obj, TEXT( "" ), NULL ) )
2538     Вызывает UE_LOGF( LogNetPackageMap, Verbose, "Failed to export in ::HandleUnAssignedObject %ls", Obj ? *Obj->GetName() : TEXT("NULL") )
```

<a id="sym-1341194"></a>

## UPackageMapClient::ShouldSendFullPath

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2550 · function

```
bool UPackageMapClient::ShouldSendFullPath(const UObject * Object,const FNetworkGUID & NetGUID)
```

AST · строки 2550–2583

```
2552 Если ( !Connection )
2554   Возвращает false
2558 Если ( CurrentExportBunch != NULL && CurrentExportBunch->ExportNetGUIDs.Contains( NetGUID ) )
2560   Возвращает false
2563 Если ( !NetGUID.IsValid() )
2565   Возвращает false
2568 Если ( !Object->IsNameStableForNetworking() )
2570   Вызывает checkf( !NetGUID.IsDefault(), TEXT("Non-stably named object %s has a default NetGUID. %s"), *GetFullNameSafe(Object), *Connection->Describe() )
2571   Вызывает checkf( NetGUID.IsDynamic(), TEXT("Non-stably named object %s has static NetGUID [%s]. %s"), *GetFullNameSafe(Object), *NetGUID.ToString(), *Connection->Describe() )
2572   Возвращает false
2575 Если ( NetGUID.IsDefault() )
2577   Вызывает checkf( !IsNetGUIDAuthority(), TEXT("A default NetGUID for object %s is being exported on the server. %s"), *GetFullNameSafe(Object), *Connection->Describe() )
2578   Вызывает checkf( Object->IsNameStableForNetworking(), TEXT("A default NetGUID is being exported for non-stably named object %s. %s"), *GetFullNameSafe(Object), *Connection->Describe() )
2579   Возвращает true
2582 Возвращает !NetGUIDHasBeenAckd( NetGUID )
```

<a id="sym-1341195"></a>

## UPackageMapClient::ReportSyncLoadsForProperty

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2585 · function

```
void UPackageMapClient::ReportSyncLoadsForProperty(const FProperty * Property,const UObject * Object)
```

AST · строки 2585–2607

```
2587 Если (bNetReportSyncLoads)
2589   Перебор — for (FNetworkGUID SyncLoadedGUID : TrackedSyncLoadedGUIDs)
2591     Объявляет — const UObject* LoadedObject = GetObjectFromNetGUID(SyncLoadedGUID, false);
2593     Объявляет — FNetSyncLoadReport Report;
2594     Записывает в Report.Type значение ENetSyncLoadType::PropertyReference
2595     Записывает в Report.NetDriver значение Connection ? Connection->Driver.Get() : nullptr
2596     Записывает в Report.OwningObject значение Object
2597     Записывает в Report.Property значение Property
2598     Записывает в Report.LoadedObject значение LoadedObject
2599     Вызывает FNetDelegates::OnSyncLoadDetected.Broadcast(Report)
2602     Вызывает GuidCache->ClearSyncLoadedGUID(SyncLoadedGUID)
2606 Вызывает ResetTrackedSyncLoadedGuids()
```

<a id="sym-1341196"></a>

## UPackageMapClient::ReportSyncLoadsForActorSpawn

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2609 · function

```
void UPackageMapClient::ReportSyncLoadsForActorSpawn(const AActor * Actor)
```

AST · строки 2609–2630

```
2611 Если (bNetReportSyncLoads)
2613   Перебор — for (FNetworkGUID SyncLoadedGUID : TrackedSyncLoadedGUIDs)
2615     Объявляет — const UObject* LoadedObject = GetObjectFromNetGUID(SyncLoadedGUID, false);
2617     Объявляет — FNetSyncLoadReport Report;
2618     Записывает в Report.Type значение ENetSyncLoadType::ActorSpawn
2619     Записывает в Report.NetDriver значение Connection ? Connection->Driver.Get() : nullptr
2620     Записывает в Report.OwningObject значение Actor
2621     Записывает в Report.LoadedObject значение LoadedObject
2622     Вызывает FNetDelegates::OnSyncLoadDetected.Broadcast(Report)
2625     Вызывает GuidCache->ClearSyncLoadedGUID(SyncLoadedGUID)
2629 Вызывает ResetTrackedSyncLoadedGuids()
```

<a id="sym-1341197"></a>

## UPackageMapClient::LogDebugInfo

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2635 · function

```
void UPackageMapClient::LogDebugInfo(FOutputDevice & Ar)
```

AST · строки 2635–2664

```
2637 Цикл — for ( auto It = GuidCache->NetGUIDLookup.CreateIterator(); It; ++It )
2639   Объявляет — FNetworkGUID NetGUID = It.Value();
2641   Объявляет — FString Status = "Unused";
2642   Если ( OverrideAckState->NetGUIDAckStatus.Contains( NetGUID ) )
2644     Объявляет — const int32 PacketId = OverrideAckState->NetGUIDAckStatus.FindRef(NetGUID);
2645     Если ( PacketId == GUID_PACKET_NOT_ACKED )
2647       Записывает в Status значение TEXT("UnAckd")
2649     Иначе
2649       Если ( PacketId == GUID_PACKET_ACKED )
2651         Записывает в Status значение TEXT("Ackd")
2653       Иначе
2655         Записывает в Status значение TEXT("Pending")
2659   Объявляет — UObject *Obj = It.Key().Get();
2660   Объявляет — FString Str = FString::Printf(TEXT("%s [%s] [%s] - %s"), *NetGUID.ToString(), *Status, NetGUID.IsDynamic() ? TEXT("Dynamic") : TEXT("Static") , Obj ? *Obj->GetFullName() : TEXT("NULL"));
2661   Вызывает Ar.Logf(TEXT("%s"), *Str)
2662   Вызывает UE_LOGF(LogNetPackageMap, Log, "%ls", *Str)
```

<a id="sym-1341198"></a>

## UPackageMapClient::ObjectLevelHasFinishedLoading

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2669 · function

```
bool UPackageMapClient::ObjectLevelHasFinishedLoading(UObject * Object) const
```

Возвращает результат UE::Net::ObjectLevelHasFinishedLoading с аргументами Object, Connection != nullptr ? Connection->Driver : nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2669–2672

```
2671 Возвращает UE::Net::ObjectLevelHasFinishedLoading(Object, Connection != nullptr ? Connection->Driver : nullptr)
```

<a id="sym-1341199"></a>

## UPackageMapClient::IsNetGUIDAuthority

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2679 · function

```
bool UPackageMapClient::IsNetGUIDAuthority() const
```

Возвращает результат GuidCache->IsNetGUIDAuthority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2679–2682

```
2681 Возвращает GuidCache->IsNetGUIDAuthority()
```

<a id="sym-1341200"></a>

## UPackageMapClient::GetNetGUIDStats

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2687 · function

```
void UPackageMapClient::GetNetGUIDStats(int32 & AckCount,int32 & UnAckCount,int32 & PendingCount)
```

AST · строки 2687–2711

```
2689 Записывает в AckCount значение UnAckCount = PendingCount = 0
2690 Цикл — for ( auto It = OverrideAckState->NetGUIDAckStatus.CreateIterator(); It; ++It )
2693   Вызывает check( ( It.Value() > GUID_PACKET_ACKED ) == PendingAckGUIDs.Contains( It.Key() ) )
2695   Если ( It.Value() == GUID_PACKET_NOT_ACKED )
2697     Операция — UnAckCount++
2699   Иначе
2699     Если ( It.Value() == GUID_PACKET_ACKED )
2701       Операция — AckCount++
2703     Иначе
2705       Операция — PendingCount++
2710 Вызывает check( PendingAckGUIDs.Num() == PendingCount )
```

<a id="sym-1341201"></a>

## UPackageMapClient::AddReferencedObjects

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2713 · function

```
void UPackageMapClient::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

Возвращает результат Super::AddReferencedObjects с аргументами InThis, Collector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2713–2716

```
2715 Возвращает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1341202"></a>

## UPackageMapClient::NotifyStreamingLevelUnload

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2718 · function

```
void UPackageMapClient::NotifyStreamingLevelUnload(UObject * UnloadedLevel)
```

AST · строки 2718–2720

```
2719 Пустое тело функции.
```

<a id="sym-1341203"></a>

## UPackageMapClient::PrintExportBatch

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2722 · function

```
bool UPackageMapClient::PrintExportBatch()
```

AST · строки 2722–2758

```
2724 Если ( ExportNetGUIDCount <= 0 && CurrentExportBunch == NULL )
2726   Возвращает false
2730 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2731   Если (FNetGUIDCache::IsHistoryEnabled())
2733     Цикл — for (auto It = GuidCache->History.CreateIterator(); It; ++It)
2735       Объявляет — FString Str = It.Value();
2736       Объявляет — FNetworkGUID NetGUID = It.Key();
2737       Вызывает UE_LOGF(LogNetPackageMap, Warning, "<%ls> - %ls", *NetGUID.ToString(), *Str)
2742 Вызывает UE_LOGF(LogNetPackageMap, Warning, "\n\n")
2743 Если ( CurrentExportBunch != NULL )
2745   Цикл — for (auto It = CurrentExportBunch->ExportNetGUIDs.CreateIterator(); It; ++It)
2747     Вызывает UE_LOGF(LogNetPackageMap, Warning, "  CurrentExportBunch->ExportNetGUIDs: %ls", *It->ToString())
2751 Вызывает UE_LOGF(LogNetPackageMap, Warning, "\n")
2752 Цикл — for (auto It = CurrentExportNetGUIDs.CreateIterator(); It; ++It)
2754   Вызывает UE_LOGF(LogNetPackageMap, Warning, "  CurrentExportNetGUIDs: %ls", *It->ToString())
2757 Возвращает true
```

<a id="sym-1341204"></a>

## UPackageMapClient::GetObjectFromNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2760 · function

```
UObject * UPackageMapClient::GetObjectFromNetGUID(const FNetworkGUID & NetGUID,const bool bIgnoreMustBeMapped)
```

Возвращает результат GuidCache->GetObjectFromNetGUID с аргументами  NetGUID, bIgnoreMustBeMapped . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2760–2763

```
2762 Возвращает GuidCache->GetObjectFromNetGUID( NetGUID, bIgnoreMustBeMapped )
```

<a id="sym-1341205"></a>

## UPackageMapClient::GetNetGUIDFromObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2765 · function

```
FNetworkGUID UPackageMapClient::GetNetGUIDFromObject(const UObject * InObject) const
```

Возвращает результат GuidCache->GetNetGUID с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2765–2768

```
2767 Возвращает GuidCache->GetNetGUID(InObject)
```

<a id="sym-1341206"></a>

## UPackageMapClient::IsGUIDPending

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2770 · function

```
bool UPackageMapClient::IsGUIDPending(const FNetworkGUID & NetGUID) const
```

AST · строки 2770–2798

```
2772 Объявляет — FNetworkGUID NetGUIDToSearch = NetGUID;
2775 Цикл с условием — while (NetGUIDToSearch.IsValid())
2777   Если (CurrentQueuedBunchNetGUIDs.Contains(NetGUIDToSearch))
2779     Возвращает true
2782   Объявляет — const FNetGuidCacheObject* CacheObjectPtr = GuidCache->ObjectLookup.Find(NetGUIDToSearch);
2784   Если (!CacheObjectPtr)
2786     Возвращает false
2789   Если (CacheObjectPtr->bIsPending)
2791     Возвращает true
2794   Записывает в NetGUIDToSearch значение CacheObjectPtr->OuterGUID
2797 Возвращает false
```

<a id="sym-1341207"></a>

## UPackageMapClient::SetHasQueuedBunches

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2800 · function

```
void UPackageMapClient::SetHasQueuedBunches(const FNetworkGUID & NetGUID,bool bHasQueuedBunches)
```

AST · строки 2800–2865

```
2802 Если (bHasQueuedBunches)
2804   Если (GPackageMapTrackQueuedActorThreshold > 0.f)
2806     Если (UNetDriver const * const NetDriver = ((Connection) ? Connection->GetDriver() : nullptr))
2808       Вызывает CurrentQueuedBunchNetGUIDs.Emplace(NetGUID, NetDriver->GetElapsedTime())
2812   Записывает в DelinquentQueuedActors.MaxConcurrentQueuedActors значение FMath::Max<uint32>(DelinquentQueuedActors.MaxConcurrentQueuedActors, CurrentQueuedBunchNetGUIDs.Num())
2814 Иначе
2816   Объявляет — double StartTime = 0.f;
2818   Объявляет — const bool bNormalQueueEnabled = GPackageMapTrackQueuedActorThreshold > 0.f;
2820   Ветка препроцессора — #if CSV_PROFILER_STATS
2821     Объявляет — const bool bOwnerQueueEnabled = GPackageMapTrackQueuedActorThresholdOwner > 0.f;
2822     Ветка препроцессора — #else
2823       Объявляет — constexpr bool bOwnerQueueEnabled = false;
2830   Если (CurrentQueuedBunchNetGUIDs.RemoveAndCopyValue(NetGUID, StartTime) && (bNormalQueueEnabled || bOwnerQueueEnabled) && GuidCache)
2834     Если (UNetDriver const * const NetDriver = ((Connection) ? Connection->GetDriver() : nullptr))
2836       Объявляет — const double QueuedTime = NetDriver->GetElapsedTime() - StartTime;
2837       Объявляет — const bool bAboveNormalQueuedTime = bNormalQueueEnabled && QueuedTime > GPackageMapTrackQueuedActorThreshold;
2838       Объявляет — const bool bAboveOwnerQueuedTime = bOwnerQueueEnabled && QueuedTime > GPackageMapTrackQueuedActorThresholdOwner;
2840       Если (bAboveNormalQueuedTime || bAboveOwnerQueuedTime)
2842         Если (FNetGuidCacheObject const * const CacheObject = GuidCache->ObjectLookup.Find(NetGUID))
2844           Если (UObject const * const Object = CacheObject->Object.Get())
2846             Объявляет — const FName ObjectClass = Object->GetClass()->GetFName();
2848             Если (bAboveNormalQueuedTime)
2850               Вызывает DelinquentQueuedActors.DelinquentQueuedActors.Emplace(ObjectClass, QueuedTime)
2853             Ветка препроцессора — #if CSV_PROFILER_STATS
2854               Если (bAboveOwnerQueuedTime && GuidCache->IsTrackingOwnerOrPawn())
2856                 Вызывает CSV_EVENT(PackageMap, TEXT("Owner Net Stall Queued Actor (QueueTime=%.2f)"), QueuedTime)
```

<a id="sym-1341208"></a>

## UPackageMapClient::Serialize

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2867 · function

```
void UPackageMapClient::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 2867–2914

```
2869 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UPackageMapClient::Serialize")
2871 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Super", Super::Serialize(Ar))
2873 Если (Ar.IsCountingMemory())
2878   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetGUIDExportCountMap", NetGUIDExportCountMap.CountBytes(Ar))
2880   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ExportGUIDArchives", ExportGUIDArchives.CountBytes(Ar)
2882   Перебор — for (const TArray<uint8>& Archive : ExportGUIDArchives)
2884     Вызывает Archive.CountBytes(Ar)
2886   Фрагмент с неоднозначным синтаксисом — )
2886   Операция — ;
2888   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CurrentExportNetGUIDS", CurrentExportNetGUIDs.CountBytes(Ar))
2889   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CurrentQueuedBunchNetGUIDs", CurrentQueuedBunchNetGUIDs.CountBytes(Ar))
2890   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingAckGUIDs", PendingAckGUIDs.CountBytes(Ar))
2893   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("AckState", AckState.CountBytes(Ar))
2895   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ExportBunches", ExportBunches.CountBytes(Ar)
2897   Перебор — for (FOutBunch const * const ExportBunch : ExportBunches)
2899     Если (ExportBunch)
2901       Вызывает ExportBunch->CountMemory(Ar)
2904   Фрагмент с неоднозначным синтаксисом — )
2904   Операция — ;
2906   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("MustBeMappedGuidsInLastBunch", MustBeMappedGuidsInLastBunch.CountBytes(Ar))
2907   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetFieldExports", NetFieldExports.CountBytes(Ar))
2909   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DelinquentQueuedActors", DelinquentQueuedActors.CountBytes(Ar))
```

<a id="sym-1341209"></a>

## FNetGUIDCache::FindUnmappedStablyNamedGuidsWithOuter

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2916 · function

```
const TArray<FNetworkGUID> * FNetGUIDCache::FindUnmappedStablyNamedGuidsWithOuter(FNetworkGUID OuterGUID) const
```

AST · строки 2916–2927

```
2918 Объявляет — using namespace UE::Net::Private;
2920 Объявляет — const FRefCountedNetGUIDArray* Found = UnmappedStablyNamedGuids_OuterToInner.Find(OuterGUID);
2921 Если (Found)
2923   Возвращает &Found->GetNetGUIDs()
2926 Возвращает nullptr
```

<a id="sym-1341210"></a>

## FNetGUIDCache::GetNetworkGUIDFromRemoteObjectId

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2930 · function

```
FNetworkGUID FNetGUIDCache::GetNetworkGUIDFromRemoteObjectId(const FRemoteObjectId RemoteObjectId,const bool bIsStatic)
```

AST · строки 2930–2934

```
2933 Возвращает FNetworkGUID::CreateFromIndex(RemoteObjectId.GetIdNumber() >> 1, bIsStatic)
```

<a id="sym-1341211"></a>

## FNetGUIDCache::GetRemoteObjectIdFromNetworkGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2936 · function

```
FRemoteObjectId FNetGUIDCache::GetRemoteObjectIdFromNetworkGUID(const FNetworkGUID NetGuid)
```

AST · строки 2936–2941

```
2940 Возвращает FRemoteObjectId::CreateFromInt(NetGuid.ObjectId & ~1).GetLocalized()
```

<a id="sym-1341212"></a>

## UPackageMapClient::AddUnmappedNetGUIDReference

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2944 · function

```
void UPackageMapClient::AddUnmappedNetGUIDReference(FNetworkGUID UnmappedGUID)
```

AST · строки 2944–2962

```
2946 Объявляет — using namespace UE::Net::Private;
2948 Если (bRemapStableSubobjects && GuidCache)
2953   Объявляет — const FNetGuidCacheObject* CacheObject = GuidCache->GetCacheObject(UnmappedGUID);
2954   Если (CacheObject && CacheObject->OuterGUID.IsValid() && !CacheObject->PathName.IsNone())
2956     Объявляет — FRefCountedNetGUIDArray& Inners = GuidCache->UnmappedStablyNamedGuids_OuterToInner.FindOrAdd(CacheObject->OuterGUID);
2957     Вызывает Inners.Add(UnmappedGUID)
2959     Вызывает UE_LOGF(LogNetPackageMap, VeryVerbose, "Adding unmapped stably-named inner object NetGUID to tracking map: %ls. With outer: %ls", *GuidCache->Describe(UnmappedGUID), *GuidCache->Describe(CacheObject->OuterGUID))
```

<a id="sym-1341213"></a>

## UPackageMapClient::RemoveUnmappedNetGUIDReference

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2964 · function

```
void UPackageMapClient::RemoveUnmappedNetGUIDReference(FNetworkGUID NetGUID)
```

AST · строки 2964–2989

```
2966 Объявляет — using namespace UE::Net::Private;
2968 Если (bRemapStableSubobjects && GuidCache)
2972   Объявляет — const FNetGuidCacheObject* CacheObject = GuidCache->GetCacheObject(NetGUID);
2973   Если (CacheObject)
2975     Объявляет — FRefCountedNetGUIDArray* FoundInners = GuidCache->UnmappedStablyNamedGuids_OuterToInner.Find(CacheObject->OuterGUID);
2976     Если (FoundInners)
2978       Вызывает UE_LOGF(LogNetPackageMap, VeryVerbose, "Removing stably-named inner GUID from tracking map: %ls. With outer: %ls", *GuidCache->Describe(NetGUID), *GuidCache->Describe(CacheObject->OuterGUID))
2980       Вызывает FoundInners->RemoveSwap(NetGUID)
2982       Если (FoundInners->GetNetGUIDs().Num() == 0)
2984         Вызывает GuidCache->RemoveUnmappedStablyNamedGuidsWithOuter(CacheObject->OuterGUID)
```

<a id="sym-1341214"></a>

## FNetGUIDCache::FNetGUIDCache

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 2995 · function

```
FNetGUIDCache::FNetGUIDCache(UNetDriver * InDriver,uint64 NetworkGuidSeed)
```

AST · строки 2995–3012

```
2996 Инициализирует — : Driver(InDriver) , NetworkChecksumMode(ENetworkChecksumMode::SaveAndUse) , AsyncLoadMode(EAsyncLoadMode::UseCVar) , IsExportingNetGUIDBunch(false) , DelinquentAsyncLoads(GDelinquencyNumberOfTopOffendersToTrack > 0 ? GDelinquencyNumberOfTopOffendersToTrack : 0)
3002 Записывает в UniqueNetFieldExportGroupPathIndex значение 0
3004 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3005   Вызывает FParse::Value(FCommandLine::Get(), TEXT("NetworkGuidSeed="), NetworkGuidSeed)
3008 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UniqueNetIDs[0] = UniqueNetIDs[1] = (int32)NetworkGuidSeed;
3010 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NetworkGuidIndex[0] = NetworkGuidIndex[1] = NetworkGuidSeed;
```

<a id="sym-1341215"></a>

## FArchiveCountMemGUID::FArchiveCountMemGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3017 · function

```
FArchiveCountMemGUID::FArchiveCountMemGUID()
```

AST · строки 3017–3017

```
3017 Инициализирует — : Mem( 0 )
3017 Записывает в ArIsCountingMemory значение true
```

<a id="sym-1341216"></a>

## FArchiveCountMemGUID::CountBytes

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3018 · function

```
void FArchiveCountMemGUID::CountBytes(SIZE_T InNum,SIZE_T InMax)
```

AST · строки 3018–3018

```
3018 Обновляет Mem операцией += с InMax
```

<a id="sym-1341217"></a>

## FNetGUIDCache::CleanReferences

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3022 · function

```
void FNetGUIDCache::CleanReferences()
```

AST с фрагментами · строки 3022–3116

```
3024 Объявляет — const double Time = FPlatformTime::Seconds();
3026 Объявляет — TMap<TWeakObjectPtr<UObject>, FNetworkGUID> StaticObjectGuids;
3030 Цикл — for (auto It = ObjectLookup.CreateIterator(); It; ++It)
3032   Объявляет — const FNetworkGUID& Guid = It.Key();
3033   Объявляет — FNetGuidCacheObject& CacheObject = It.Value();
3035   Если (CacheObject.ReadOnlyTimestamp != 0)
3038     Объявляет — const double NETWORK_GUID_TIMEOUT = 90;
3040     Если (Time - CacheObject.ReadOnlyTimestamp > NETWORK_GUID_TIMEOUT)
3042       Вызывает It.RemoveCurrent()
3045   Иначе
3045     Если (!CacheObject.Object.IsValid())
3048       Записывает в CacheObject.ReadOnlyTimestamp значение Time
3058     Иначе
3058       Если (Guid.IsStatic())
3060         Объявляет — FNetworkGUID& FoundGuid = StaticObjectGuids.FindOrAdd(CacheObject.Object);
3063         Если (!FoundGuid.IsValid())
3065           Записывает в FoundGuid значение Guid
3070         Иначе
3070           Если (FoundGuid < Guid)
3072             Записывает в ObjectLookup[FoundGuid].ReadOnlyTimestamp значение Time
3073             Записывает в FoundGuid значение Guid
3077           Иначе
3079             Записывает в CacheObject.ReadOnlyTimestamp значение Time
3084 Цикл — for (auto It = NetGUIDLookup.CreateIterator(); It; ++It)
3086   Если (!It.Key().IsValid() || !ObjectLookup.Contains(It.Value()))
3088     Вызывает It.RemoveCurrent()
3094 Цикл — for (auto It = ObjectLookup.CreateIterator(); It; ++It)
3096   Вызывает check(!It.Key().IsDefault())
3097   Вызывает check(It.Key().IsStatic() != It.Key().IsDynamic())
3099   Вызывает checkf(!It.Value().Object.IsValid() || NetGUIDLookup.FindRef(It.Value().Object) == It.Key() || It.Value().ReadOnlyTimestamp != 0, TEXT("Failed to validate ObjectLookup map in UPackageMap. Object '%s' was not in the NetGUIDLookup map with with value '%s'." ), *It.Value().Object.Get()->GetPathName(), *It.Key().ToString())
3102 Ветка препроцессора — #if !UE_BUILD_SHIPPING || !UE_BUILD_TEST
3103   Цикл — for (auto It = NetGUIDLookup.CreateIterator(); It; ++It)
3105     Вызывает check(It.Key().IsValid())
3106     Вызывает checkf(ObjectLookup.FindRef(It.Value() ).Object == It.Key(), TEXT("Failed to validate NetGUIDLookup map in UPackageMap. GUID '%s' was not in the ObjectLookup map with with object '%s'."), *It.Value().ToString(), *It.Key().Get()->GetPathName())
3110 Объявляет — FArchiveCountMemGUID CountBytesAr;
3112 Вызывает ObjectLookup.CountBytes( CountBytesAr )
3113 Вызывает NetGUIDLookup.CountBytes( CountBytesAr )
3115 Вызывает UE_LOG(LogNetPackageMap, Log, TEXT("FNetGUIDCache::CleanReferences: ObjectLookup: %i, NetGUIDLookup: %i, Mem: %" SIZE_T_FMT " kB"), ObjectLookup.Num(), NetGUIDLookup.Num(), (CountBytesAr.Mem / 1024))
```

<a id="sym-1341218"></a>

## FNetGUIDCache::SupportsObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3118 · function

```
bool FNetGUIDCache::SupportsObject(const UObject * Object,const TWeakObjectPtr<UObject> * WeakObjectPtr) const
```

AST · строки 3118–3178

```
3121 Если ( !Object )
3123   Возвращает true
3127 Объявляет — const TWeakObjectPtr<UObject>& WeakObject = WeakObjectPtr ? *WeakObjectPtr : MakeWeakObjectPtr<UObject>(const_cast<UObject*>(Object));
3131 Объявляет — FNetworkGUID NetGUID = NetGUIDLookup.FindRef( WeakObject );
3133 Если ( NetGUID.IsValid() )
3135   Возвращает true
3138 Ветка препроцессора — #if WITH_EDITOR
3139   Объявляет — const UPackage* ObjectPackage = Object->GetPackage();
3140   Если (ObjectPackage->HasAnyPackageFlags(PKG_PlayInEditor))
3142     Объявляет — const int32 DriverPIEInstanceID = Driver->GetWorld() ? Driver->GetWorld()->GetPackage()->GetPIEInstanceID() : INDEX_NONE;
3143     Объявляет — const int32 ObjectPIEInstanceID = ObjectPackage->GetPIEInstanceID();
3145     Если (!ensureAlwaysMsgf(DriverPIEInstanceID == ObjectPIEInstanceID, TEXT("FNetGUIDCache::SupportsObject: Object %s is not supported since its PIE InstanceID: %d differs from the one of the NetDriver's world PIE InstanceID: %d, it will replicate as an invalid reference."), *GetPathNameSafe(Object), ObjectPIEInstanceID, DriverPIEInstanceID))
3148       Возвращает false
3153 Если ( Object->IsFullNameStableForNetworking() )
3156   Возвращает true
3159 Если ( Object->IsSupportedForNetworking() )
3162   Возвращает true
3167 Объявляет — bool bDisplayWarning = true;
3168 Если (UWorld* World = Object->GetWorld())
3170   Записывает в bDisplayWarning значение !World->IsRecordingClientReplay()
3172 Если (bDisplayWarning)
3174   Вызывает UE_LOGF(LogNetPackageMap, Warning, "FNetGUIDCache::SupportsObject: %ls NOT Supported.", *Object->GetFullName())
3177 Возвращает false
```

<a id="sym-1341219"></a>

## FNetGUIDCache::IsDynamicObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3184 · function

```
bool FNetGUIDCache::IsDynamicObject(const UObject * Object)
```

AST · строки 3184–3191

```
3186 Вызывает check( Object != NULL )
3187 Вызывает check( Object->IsSupportedForNetworking() )
3190 Возвращает !Object->IsFullNameStableForNetworking()
```

<a id="sym-1341220"></a>

## FNetGUIDCache::IsNetGUIDAuthority

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3193 · function

```
bool FNetGUIDCache::IsNetGUIDAuthority() const
```

AST · строки 3193–3196

```
3195 Возвращает Driver == NULL || Driver->IsServer()
```

<a id="sym-1341221"></a>

## FNetGUIDCache::GetOrAssignNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3199 · function

```
FNetworkGUID FNetGUIDCache::GetOrAssignNetGUID(UObject * Object,const TWeakObjectPtr<UObject> * WeakObjectPtr)
```

AST · строки 3199–3258

```
3202 Объявляет — const TWeakObjectPtr<UObject>& WeakObject = WeakObjectPtr ? *WeakObjectPtr : MakeWeakObjectPtr(const_cast<UObject*>(Object));
3204 Если (!Object || !SupportsObject(Object, &WeakObject))
3207   Вызывает UE_LOGF(LogNetPackageMap, Verbose, "GetOrAssignNetGUID: Object is not supported. Object %ls", *GetPathNameSafe(Object))
3208   Возвращает FNetworkGUID()
3215 Объявляет — const bool bIsNetGUIDAuthority = IsNetGUIDAuthority();
3216 Объявляет — FNetworkGUID NetGUID = NetGUIDLookup.FindRef(WeakObject);
3218 Если (NetGUID.IsValid())
3220   Объявляет — FNetGuidCacheObject* CacheObject = ObjectLookup.Find(NetGUID);
3224   Объявляет — const bool bReadOnly = CacheObject != nullptr && CacheObject->ReadOnlyTimestamp > 0;
3226   Если (bReadOnly)
3229     Вызывает UE_LOGF(LogNetPackageMap, Warning, "GetOrAssignNetGUID: Attempt to reassign read-only guid. FullNetGUIDPath: %ls", *FullNetGUIDPath(NetGUID))
3231     Объявляет — const bool bAllowClientRemap = !bIsNetGUIDAuthority && GbAllowClientRemapCacheObject;
3232     Если (bAllowClientRemap)
3234       Записывает в CacheObject->ReadOnlyTimestamp значение 0
3235       Возвращает NetGUID
3237     Иначе
3239       Вызывает NetGUIDLookup.Remove(WeakObject)
3242   Иначе
3244     Возвращает NetGUID
3248 Если (!bIsNetGUIDAuthority)
3253   Вызывает UE_LOGF(LogNetPackageMap, Verbose, "GetOrAssignNetGUID: NetGUIDLookup did not contain object on client, returning default. Object %ls", *Object->GetPathName())
3254   Возвращает FNetworkGUID::GetDefault()
3257 Возвращает AssignNewNetGUID_Server(Object)
```

<a id="sym-1341222"></a>

## FNetGUIDCache::GetNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3260 · function

```
FNetworkGUID FNetGUIDCache::GetNetGUID(const UObject * Object) const
```

AST · строки 3260–3272

```
3262 Объявляет — TWeakObjectPtr<UObject> WeakObj(const_cast<UObject*>(Object));
3264 Если ( !Object || !SupportsObject( Object, &WeakObj ) )
3267   Возвращает FNetworkGUID()
3270 Объявляет — FNetworkGUID NetGUID = NetGUIDLookup.FindRef( WeakObj );
3271 Возвращает NetGUID
```

<a id="sym-1341223"></a>

## FNetGUIDCache::AssignNewNetGUID_Server

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3277 · function

```
FNetworkGUID FNetGUIDCache::AssignNewNetGUID_Server(UObject * Object)
```

AST · строки 3277–3302

```
3279 Вызывает check( IsNetGUIDAuthority() )
3282 Объявляет — const int32 IsStatic = IsDynamicObject( Object ) ? 0 : 1;
3284 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3285   Объявляет — const FRemoteObjectId RemoteObjectId = TObjectPtr<UObject>(Object).GetRemoteId();
3286   Объявляет — const FNetworkGUID NewNetGuid = GetNetworkGUIDFromRemoteObjectId(RemoteObjectId, IsStatic != 0);
3288   Вызывает UE_LOGF(LogNetPackageMapRemoteObject, Log, "Assigning object %ls to use NetGUID %ls based on remote object id %ls", *Object->GetName(), *NewNetGuid.ToString(), *RemoteObjectId.ToString())
3293   Ветка препроцессора — #else
3294     Объявляет — const FNetworkGUID NewNetGuid = FNetworkGUID::CreateFromIndex(++NetworkGuidIndex[IsStatic], IsStatic != 0);
3297 Вызывает RegisterNetGUID_Server( NewNetGuid, Object )
3299 Вызывает UE_NET_TRACE_ASSIGNED_GUID(Driver->GetNetTraceId(), NewNetGuid, Object->GetClass()->GetFName(), 0)
3301 Возвращает NewNetGuid
```

<a id="sym-1341224"></a>

## FNetGUIDCache::AssignNewNetGUIDFromPath_Server

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3304 · function

```
FNetworkGUID FNetGUIDCache::AssignNewNetGUIDFromPath_Server(const FString & PathName,UObject * ObjOuter,UClass * ObjClass)
```

AST · строки 3304–3332

```
3306 Если ( !IsNetGUIDAuthority() )
3308   Возвращает FNetworkGUID::GetDefault()
3311 Объявляет — FNetworkGUID OuterGUID = GetOrAssignNetGUID( ObjOuter );
3314 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3315   Объявляет — const FRemoteObjectId RemoteObjectId = TObjectPtr<UObject>(ObjOuter).GetRemoteId();
3316   Объявляет — const FNetworkGUID NewNetGuid = FNetworkGUID::CreateFromIndex(RemoteObjectId.GetIdNumber(), true);
3318   Вызывает UE_LOGF(LogNetPackageMapRemoteObject, Log, "Assigning object %ls from path %ls to use NetGUID %ls based on remote object id %ls", *ObjOuter->GetName(), *PathName, *NewNetGuid.ToString(), *RemoteObjectId.ToString())
3323   Ветка препроцессора — #else
3324     Объявляет — const FNetworkGUID NewNetGuid = FNetworkGUID::CreateFromIndex(++NetworkGuidIndex[1], true);
3327 Объявляет — uint32 NetworkChecksum = GetClassNetworkChecksum( ObjClass );
3329 Вызывает RegisterNetGUIDFromPath_Server( NewNetGuid, PathName, OuterGUID, NetworkChecksum, true, true )
3331 Возвращает NewNetGuid
```

<a id="sym-1341225"></a>

## FNetGUIDCache::RegisterNetGUID_Internal

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3334 · function

```
void FNetGUIDCache::RegisterNetGUID_Internal(const FNetworkGUID & NetGUID,const FNetGuidCacheObject & CacheObject)
```

AST · строки 3334–3368

```
3336 Вызывает LLM_SCOPE_BYTAG(GuidCache)
3339 Вызывает check( !ObjectLookup.Contains( NetGUID ) )
3341 Вызывает ObjectLookup.Add( NetGUID, CacheObject )
3343 Если ( CacheObject.Object != NULL )
3345   Вызывает check( !NetGUIDLookup.Contains( CacheObject.Object ) )
3348   Вызывает NetGUIDLookup.Add( CacheObject.Object, NetGUID )
3350   Вызывает UE_NET_TRACE_ASSIGNED_GUID(Driver->GetNetTraceId(), NetGUID, CacheObject.Object->GetClass()->GetFName(), IsNetGUIDAuthority() ? 0U : 1U)
3352   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3353     Если (IsHistoryEnabled())
3355       Вызывает History.Add(NetGUID, CacheObject.Object->GetPathName())
3359 Иначе
3361   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3362     Если (IsHistoryEnabled())
3364       Вызывает History.Add(NetGUID, CacheObject.PathName.ToString())
```

<a id="sym-1341226"></a>

## FNetGUIDCache::RegisterNetGUID_Server

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3374 · function

```
void FNetGUIDCache::RegisterNetGUID_Server(const FNetworkGUID & NetGUID,UObject * Object)
```

AST · строки 3374–3391

```
3376 Вызывает check( IsValid(Object) )
3377 Вызывает check( IsNetGUIDAuthority() )
3378 Вызывает check( !NetGUID.IsDefault() )
3379 Вызывает check( !ObjectLookup.Contains( NetGUID ) )
3381 Объявляет — FNetGuidCacheObject CacheObject;
3383 Записывает в CacheObject.Object значение MakeWeakObjectPtr(const_cast<UObject*>(Object))
3384 Записывает в CacheObject.OuterGUID значение GetOrAssignNetGUID( Object->GetOuter() )
3385 Записывает в CacheObject.PathName значение Object->GetFName()
3386 Записывает в CacheObject.NetworkChecksum значение GetNetworkChecksum( Object )
3387 Записывает в CacheObject.bNoLoad значение !CanClientLoadObject( Object, NetGUID )
3388 Записывает в CacheObject.bIgnoreWhenMissing значение CacheObject.bNoLoad
3390 Вызывает RegisterNetGUID_Internal( NetGUID, CacheObject )
```

<a id="sym-1341227"></a>

## FNetGUIDCache::RegisterNetGUID_Client

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3397 · function

```
void FNetGUIDCache::RegisterNetGUID_Client(const FNetworkGUID & NetGUID,const UObject * Object)
```

AST · строки 3397–3461

```
3399 Вызывает check( !IsNetGUIDAuthority() )
3400 Вызывает check( !Object || IsValid(Object) )
3401 Вызывает check( !NetGUID.IsDefault() )
3402 Вызывает check( NetGUID.IsDynamic() )
3404 Вызывает UE_LOGF( LogNetPackageMap, Log, "RegisterNetGUID_Client: NetGUID: %ls, Object: %ls", *NetGUID.ToString(), Object ? *Object->GetName() : TEXT( "NULL" ) )
3411 Объявляет — const FNetGuidCacheObject* ExistingCacheObjectPtr = ObjectLookup.Find( NetGUID );
3413 Если ( ExistingCacheObjectPtr )
3415   Если ( ExistingCacheObjectPtr->PathName != NAME_None )
3417     Вызывает UE_LOGF( LogNetPackageMap, Warning, "RegisterNetGUID_Client: Guid with pathname. FullNetGUIDPath: %ls", *FullNetGUIDPath( NetGUID ) )
3431   Объявляет — const UObject* OldObject = ExistingCacheObjectPtr->Object.Get();
3433   Если ( OldObject != NULL && OldObject != Object )
3435     Вызывает UE_LOGF( LogNetPackageMap, Warning, "RegisterNetGUID_Client: Reassigning NetGUID <%ls> to %ls (was assigned to object %ls)", *NetGUID.ToString(), Object ? *Object->GetPathName() : TEXT( "NULL" ), OldObject ? *OldObject->GetPathName() : TEXT( "NULL" ) )
3437   Иначе
3439     Вызывает UE_LOGF( LogNetPackageMap, Verbose, "RegisterNetGUID_Client: Reassigning NetGUID <%ls> to %ls (was assigned to object %ls)", *NetGUID.ToString(), Object ? *Object->GetPathName() : TEXT( "NULL" ), OldObject ? *OldObject->GetPathName() : TEXT( "NULL" ) )
3442   Вызывает NetGUIDLookup.Remove( ExistingCacheObjectPtr->Object )
3443   Вызывает ObjectLookup.Remove( NetGUID )
3446 Объявляет — const FNetworkGUID* ExistingNetworkGUIDPtr = NetGUIDLookup.Find( MakeWeakObjectPtr( const_cast<UObject*>( Object ) ) );
3448 Если ( ExistingNetworkGUIDPtr )
3451   Вызывает UE_LOGF( LogNetPackageMap, Warning, "Changing NetGUID on object %ls from <%ls:%ls> to <%ls:%ls>", Object ? *Object->GetPathName() : TEXT( "NULL" ), *ExistingNetworkGUIDPtr->ToString(), ExistingNetworkGUIDPtr->IsDynamic() ? TEXT("TRUE") : TEXT("FALSE"), *NetGUID.ToString(), NetGUID.IsDynamic() ? TEXT("TRUE") : TEXT("FALSE") )
3452   Вызывает ObjectLookup.Remove( *ExistingNetworkGUIDPtr )
3453   Вызывает NetGUIDLookup.Remove( MakeWeakObjectPtr( const_cast<UObject*>( Object ) ) )
3456 Объявляет — FNetGuidCacheObject CacheObject;
3458 Записывает в CacheObject.Object значение MakeWeakObjectPtr(const_cast<UObject*>(Object))
3460 Вызывает RegisterNetGUID_Internal( NetGUID, CacheObject )
```

<a id="sym-1341228"></a>

## FNetGUIDCache::RegisterNetGUIDFromPath_Client

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3467 · function

```
void FNetGUIDCache::RegisterNetGUIDFromPath_Client(const FNetworkGUID & NetGUID,const FString & PathName,const FNetworkGUID & OuterGUID,const uint32 NetworkChecksum,const bool bNoLoad,const bool bIgnoreWhenMissing)
```

AST · строки 3467–3529

```
3469 Вызывает check( !IsNetGUIDAuthority() )
3470 Вызывает check( !NetGUID.IsDefault() )
3472 Вызывает UE_LOGF( LogNetPackageMap, Log, "RegisterNetGUIDFromPath_Client: NetGUID: %ls, PathName: %ls, OuterGUID: %ls", *NetGUID.ToString(), *PathName, *OuterGUID.ToString() )
3474 Объявляет — const FNetGuidCacheObject* ExistingCacheObjectPtr = ObjectLookup.Find( NetGUID );
3477 Если ( ExistingCacheObjectPtr != NULL )
3479   Объявляет — FString ErrorStr;
3480   Объявляет — bool bPathnameMismatch = false;
3481   Объявляет — bool bOuterMismatch = false;
3482   Объявляет — bool bNetGuidMismatch = false;
3484   Если ( ExistingCacheObjectPtr->PathName.ToString() != PathName )
3486     Вызывает UE_LOGF( LogNetPackageMap, Warning, "FNetGUIDCache::RegisterNetGUIDFromPath_Client: Path mismatch. Path: %ls, Expected: %ls, NetGUID: %ls", *PathName, *ExistingCacheObjectPtr->PathName.ToString(), *NetGUID.ToString() )
3488     Записывает в ErrorStr значение FString::Printf(TEXT("Path mismatch. Path: %s, Expected: %s, NetGUID: %s"), *PathName, *ExistingCacheObjectPtr->PathName.ToString(), *NetGUID.ToString())
3489     Записывает в bPathnameMismatch значение true
3492   Если ( ExistingCacheObjectPtr->OuterGUID != OuterGUID )
3494     Вызывает UE_LOGF( LogNetPackageMap, Warning, "FNetGUIDCache::RegisterNetGUIDFromPath_Client: Outer mismatch. Path: %ls, Outer: %ls, Expected: %ls, NetGUID: %ls", *PathName, *OuterGUID.ToString(), *ExistingCacheObjectPtr->OuterGUID.ToString(), *NetGUID.ToString() )
3495     Записывает в ErrorStr значение FString::Printf(TEXT("Outer mismatch. Path: %s, Outer: %s, Expected: %s, NetGUID: %s"), *PathName, *OuterGUID.ToString(), *ExistingCacheObjectPtr->OuterGUID.ToString(), *NetGUID.ToString())
3496     Записывает в bOuterMismatch значение true
3499   Если ( ExistingCacheObjectPtr->Object != NULL )
3501     Объявляет — FNetworkGUID CurrentNetGUID = NetGUIDLookup.FindRef( ExistingCacheObjectPtr->Object );
3503     Если ( CurrentNetGUID != NetGUID )
3505       Вызывает UE_LOGF( LogNetPackageMap, Warning, "FNetGUIDCache::RegisterNetGUIDFromPath_Client: Netguid mismatch. Path: %ls, NetGUID: %ls, Expected: %ls", *PathName, *NetGUID.ToString(), *CurrentNetGUID.ToString() )
3506       Записывает в ErrorStr значение FString::Printf(TEXT("Netguid mismatch. Path: %s, NetGUID: %s, Expected: %s"), *PathName, *NetGUID.ToString(), *CurrentNetGUID.ToString())
3507       Записывает в bNetGuidMismatch значение true
3511   Если (bPathnameMismatch || bOuterMismatch || bNetGuidMismatch)
3513     Вызывает BroadcastNetFailure(Driver, ENetworkFailure::NetGuidMismatch, ErrorStr)
3516   Завершает вызов без значения
3520 Объявляет — FNetGuidCacheObject CacheObject;
3522 Записывает в CacheObject.PathName значение FName( *PathName )
3523 Записывает в CacheObject.OuterGUID значение OuterGUID
3524 Записывает в CacheObject.NetworkChecksum значение NetworkChecksum
3525 Записывает в CacheObject.bNoLoad значение bNoLoad
3526 Записывает в CacheObject.bIgnoreWhenMissing значение bIgnoreWhenMissing
3528 Вызывает RegisterNetGUID_Internal( NetGUID, CacheObject )
```

<a id="sym-1341229"></a>

## FNetGUIDCache::RegisterNetGUIDFromPath_Server

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3535 · function

```
void FNetGUIDCache::RegisterNetGUIDFromPath_Server(const FNetworkGUID & NetGUID,const FString & PathName,const FNetworkGUID & OuterGUID,const uint32 NetworkChecksum,const bool bNoLoad,const bool bIgnoreWhenMissing)
```

AST · строки 3535–3584

```
3537 Вызывает check( IsNetGUIDAuthority() )
3538 Вызывает check( !NetGUID.IsDefault() )
3540 Вызывает UE_LOGF( LogNetPackageMap, Log, "RegisterNetGUIDFromPath_Server: NetGUID: %ls, PathName: %ls, OuterGUID: %ls", *NetGUID.ToString(), *PathName, *OuterGUID.ToString() )
3542 Объявляет — const FNetGuidCacheObject* ExistingCacheObjectPtr = ObjectLookup.Find( NetGUID );
3545 Если ( ExistingCacheObjectPtr != nullptr )
3547   Объявляет — FString ErrorStr;
3548   Объявляет — bool bPathnameMismatch = false;
3549   Объявляет — bool bOuterMismatch = false;
3551   Если ( ExistingCacheObjectPtr->PathName.ToString() != PathName )
3553     Вызывает UE_LOGF( LogNetPackageMap, Warning, "FNetGUIDCache::RegisterNetGUIDFromPath_Server: Path mismatch. Path: %ls, Expected: %ls, NetGUID: %ls", *PathName, *ExistingCacheObjectPtr->PathName.ToString(), *NetGUID.ToString() )
3555     Записывает в ErrorStr значение FString::Printf(TEXT("Path mismatch. Path: %s, Expected: %s, NetGUID: %s"), *PathName, *ExistingCacheObjectPtr->PathName.ToString(), *NetGUID.ToString())
3556     Записывает в bPathnameMismatch значение true
3559   Если ( ExistingCacheObjectPtr->OuterGUID != OuterGUID )
3561     Вызывает UE_LOGF( LogNetPackageMap, Warning, "FNetGUIDCache::RegisterNetGUIDFromPath_Server: Outer mismatch. Path: %ls, Outer: %ls, Expected: %ls, NetGUID: %ls", *PathName, *OuterGUID.ToString(), *ExistingCacheObjectPtr->OuterGUID.ToString(), *NetGUID.ToString() )
3562     Записывает в ErrorStr значение FString::Printf(TEXT("Outer mismatch. Path: %s, Outer: %s, Expected: %s, NetGUID: %s"), *PathName, *OuterGUID.ToString(), *ExistingCacheObjectPtr->OuterGUID.ToString(), *NetGUID.ToString())
3563     Записывает в bOuterMismatch значение true
3566   Если (bPathnameMismatch || bOuterMismatch)
3568     Вызывает BroadcastNetFailure(Driver, ENetworkFailure::NetGuidMismatch, ErrorStr)
3571   Завершает вызов без значения
3575 Объявляет — FNetGuidCacheObject CacheObject;
3577 Записывает в CacheObject.PathName значение FName( *PathName )
3578 Записывает в CacheObject.OuterGUID значение OuterGUID
3579 Записывает в CacheObject.NetworkChecksum значение NetworkChecksum
3580 Записывает в CacheObject.bNoLoad значение bNoLoad
3581 Записывает в CacheObject.bIgnoreWhenMissing значение bIgnoreWhenMissing
3583 Вызывает RegisterNetGUID_Internal( NetGUID, CacheObject )
```

<a id="sym-1341230"></a>

## FNetGUIDCache::ValidateAsyncLoadingPackage

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3586 · function

```
void FNetGUIDCache::ValidateAsyncLoadingPackage(FNetGuidCacheObject & CacheObject,const FNetworkGUID NetGUID)
```

AST с фрагментами · строки 3586–3617

```
3595 Объявляет — FPendingAsyncLoadRequest& PendingLoadRequest = PendingAsyncLoadRequests[CacheObject.PathName];
3597 Вызывает PendingLoadRequest.Merge(NetGUID)
3598 Записывает в CacheObject.bIsPending значение true
3600 Если (PendingLoadRequest.NetGUIDs.Last() != NetGUID)
3602   Вызывает UE_LOGF(LogNetPackageMap, Log, "ValidateAsyncLoadingPackage: Already async loading package with a different NetGUID. Path: %ls, original NetGUID: %ls, new NetGUID: %ls", *CacheObject.PathName.ToString(), *PendingLoadRequest.NetGUIDs.Last().ToString(), *NetGUID.ToString())
3605   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PendingAsyncPackages[CacheObject.PathName] = NetGUID;
3607   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3609 Иначе
3611   Вызывает UE_LOGF(LogNetPackageMap, Log, "ValidateAsyncLoadingPackage: Already async loading package. Path: %ls, NetGUID: %ls", *CacheObject.PathName.ToString(), *NetGUID.ToString())
3614 Ветка препроцессора — #if CSV_PROFILER_STATS
3615   Обновляет PendingLoadRequest.bWasRequestedByOwnerOrPawn операцией |= с IsTrackingOwnerOrPawn()
```

<a id="sym-1341231"></a>

## FNetGUIDCache::StartAsyncLoadingPackage

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3619 · function

```
void FNetGUIDCache::StartAsyncLoadingPackage(FNetGuidCacheObject & CacheObject,const FNetworkGUID NetGUID,const bool bWasAlreadyAsyncLoading)
```

AST с фрагментами · строки 3619–3657

```
3621 Вызывает LLM_SCOPE_BYTAG(GuidCache)
3624 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PendingAsyncPackages.Add(CacheObject.PathName, NetGUID);
3626 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FPendingAsyncLoadRequest LoadRequest(NetGUID, Driver->GetElapsedTime());
3630 Ветка препроцессора — #if CSV_PROFILER_STATS
3631   Записывает в LoadRequest.bWasRequestedByOwnerOrPawn значение IsTrackingOwnerOrPawn()
3634 Записывает в CacheObject.bIsPending значение true
3636 Объявляет — FPendingAsyncLoadRequest* ExistingRequest = PendingAsyncLoadRequests.Find(CacheObject.PathName);
3637 Если (ExistingRequest)
3640   Вызывает ExistingRequest->Merge(LoadRequest)
3641   Завершает вызов без значения
3644 Вызывает PendingAsyncLoadRequests.Emplace(CacheObject.PathName, MoveTemp(LoadRequest))
3646 Записывает в DelinquentAsyncLoads.MaxConcurrentAsyncLoads значение FMath::Max<uint32>(DelinquentAsyncLoads.MaxConcurrentAsyncLoads, PendingAsyncLoadRequests.Num())
3648 Объявляет — FLoadPackageAsyncDelegate LoadPackageCompleteDelegate = FLoadPackageAsyncDelegate::CreateWeakLambda(Driver, [NetDriver = Driver](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) { if (NetDriver->GetNetGuidCache().IsValid()) { NetDriver->GetNetGuidCache()->AsyncPackageCallback(PackageName, Package, Result); } });
3656 Вызывает LoadPackageAsync(CacheObject.PathName.ToString(), LoadPackageCompleteDelegate)
```

<a id="sym-1341232"></a>

## FNetGUIDCache::StartAsyncLoadingPackage::__anon828c5ba10502

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3649 · function

```
FNetGUIDCache::StartAsyncLoadingPackage::__anon828c5ba10502(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 3649–3654

```
3648 Захват лямбды — [NetDriver = Driver]
3650 Если (NetDriver->GetNetGuidCache().IsValid())
3652   Вызывает NetDriver->GetNetGuidCache()->AsyncPackageCallback(PackageName, Package, Result)
```

<a id="sym-1341233"></a>

## FNetGUIDCache::AsyncPackageCallback

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3659 · function

```
void FNetGUIDCache::AsyncPackageCallback(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

AST с фрагментами · строки 3659–3734

```
3661 Вызывает LLM_SCOPE_BYTAG(GuidCache)
3663 Вызывает check(Package == nullptr || Package->IsFullyLoaded())
3665 Если (FPendingAsyncLoadRequest const * const PendingLoadRequest = PendingAsyncLoadRequests.Find(PackageName))
3667   Объявляет — const bool bIsBroken = (Package == nullptr);
3669   Перебор — for (FNetworkGUID NetGUIDToProcess : PendingLoadRequest->NetGUIDs)
3671     Если (FNetGuidCacheObject* CacheObject = ObjectLookup.Find(NetGUIDToProcess))
3673       Если (!CacheObject->bIsPending)
3675         Вызывает UE_LOGF(LogNetPackageMap, Error, "AsyncPackageCallback: Package wasn't pending. Path: %ls, NetGUID: %ls", *PackageName.ToString(), *NetGUIDToProcess.ToString())
3678       Записывает в CacheObject->bIsPending значение false
3680       Если (bIsBroken)
3682         Записывает в CacheObject->bIsBroken значение true
3683         Вызывает UE_LOGF(LogNetPackageMap, Error, "AsyncPackageCallback: Package FAILED to load. Path: %ls, NetGUID: %ls", *PackageName.ToString(), *NetGUIDToProcess.ToString())
3686       Если (UObject* Object = CacheObject->Object.Get())
3688         Вызывает UpdateQueuedBunchObjectReference(NetGUIDToProcess, Object)
3690         Если (UWorld* World = Object->GetWorld())
3692           Если (AGameStateBase* GS = World->GetGameState())
3694             Вызывает GS->AsyncPackageLoaded(Object)
3699     Иначе
3701       Вызывает UE_LOGF(LogNetPackageMap, Error, "AsyncPackageCallback: Could not find net guid. Path: %ls, NetGUID: %ls", *PackageName.ToString(), *NetGUIDToProcess.ToString())
3707   Объявляет — const double LoadTime = (Driver->GetElapsedTime() - PendingLoadRequest->RequestStartTime);
3708   Если (GGuidCacheTrackAsyncLoadingGUIDThreshold > 0.f && LoadTime >= GGuidCacheTrackAsyncLoadingGUIDThreshold)
3711     Вызывает DelinquentAsyncLoads.DelinquentAsyncLoads.Emplace(PackageName, LoadTime)
3714   Ветка препроцессора — #if CSV_PROFILER_STATS
3715     Если (PendingLoadRequest->bWasRequestedByOwnerOrPawn && GGuidCacheTrackAsyncLoadingGUIDThresholdOwner > 0.f && LoadTime >= GGuidCacheTrackAsyncLoadingGUIDThresholdOwner && Driver->ServerConnection)
3720       Вызывает CSV_EVENT(PackageMap, TEXT("Owner Net Stall Async Load (Package=%s|LoadTime=%.2f)"), *PackageName.ToString(), LoadTime)
3724   Вызывает PendingAsyncLoadRequests.Remove(PackageName)
3726   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PendingAsyncPackages.Remove(PackageName);
3728   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3730 Иначе
3732   Вызывает UE_LOGF(LogNetPackageMap, Error, "AsyncPackageCallback: Could not find package. Path: %ls", *PackageName.ToString())
```

<a id="sym-1341234"></a>

## FNetGUIDCache::GetObjectFromNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 3736 · function

```
UObject * FNetGUIDCache::GetObjectFromNetGUID(const FNetworkGUID & NetGUID,const bool bIgnoreMustBeMapped)
```

AST с фрагментами · строки 3736–4027

```
3738 Вызывает LLM_SCOPE_BYTAG(GuidCache)
3740 Если ( !ensure( NetGUID.IsValid() ) )
3742   Возвращает NULL
3745 Если ( !ensure( !NetGUID.IsDefault() ) )
3747   Возвращает NULL
3750 Объявляет — FNetGuidCacheObject * CacheObjectPtr = ObjectLookup.Find( NetGUID );
3752 Если ( CacheObjectPtr == NULL )
3755   Возвращает NULL
3758 Объявляет — UObject* Object = nullptr;
3760 Если (CacheObjectPtr->Object.IsValid() #if UE_WITH_REMOTE_OBJECT_HANDLE && (UE::RemoteObject::Handle::GetResidence(FWeakObjectPtr(CacheObjectPtr->Object).GetRemoteId()) != EResidence::Remote) #endif )
3766   Записывает в Object значение CacheObjectPtr->Object.Get()
3769   Вызывает checkf( Object->GetFName() == CacheObjectPtr->PathName || NetGUID.IsDynamic() || IsNetGUIDAuthority(), TEXT("ObjectName: '%s', CacheObjectPathName: '%s'"), *Object->GetName(), *CacheObjectPtr->PathName.ToString())
3771   Возвращает Object
3774 Если ( CacheObjectPtr->bIsBroken )
3778   Возвращает NULL
3781 Если ( CacheObjectPtr->bIsPending )
3784   Возвращает NULL
3787 Если ( CacheObjectPtr->PathName == NAME_None )
3790   Вызывает check( NetGUID.IsDynamic() )
3791   Возвращает NULL
3795 Объявляет — UObject* ObjOuter = NULL;
3797 Если ( CacheObjectPtr->OuterGUID.IsValid() )
3800   Объявляет — FNetGuidCacheObject * OuterCacheObject = ObjectLookup.Find( CacheObjectPtr->OuterGUID );
3802   Если ( OuterCacheObject == NULL )
3805     Если ( CacheObjectPtr->OuterGUID.IsStatic() )
3807       Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Static outer not registered. FullNetGUIDPath: %ls", *FullNetGUIDPath( NetGUID ) )
3808       Записывает в CacheObjectPtr->bIsBroken значение 1
3810     Возвращает NULL
3814   Если ( OuterCacheObject->bIsBroken )
3816     Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Outer is broken. FullNetGUIDPath: %ls", *FullNetGUIDPath( NetGUID ) )
3817     Записывает в CacheObjectPtr->bIsBroken значение 1
3818     Возвращает NULL
3822   Записывает в ObjOuter значение GetObjectFromNetGUID( CacheObjectPtr->OuterGUID, bIgnoreMustBeMapped )
3825   Если ( ObjOuter == NULL )
3828     Если ( !ShouldIgnoreWhenMissing( CacheObjectPtr->OuterGUID ) )
3830       Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Failed to find outer. FullNetGUIDPath: %ls", *FullNetGUIDPath( NetGUID ) )
3833     Возвращает NULL
3837 Объявляет — const uint32 TreatAsLoadedFlags = EPackageFlags::PKG_CompiledIn | EPackageFlags::PKG_PlayInEditor;
3840 Вызывает check( !CacheObjectPtr->bIsPending )
3842 Если (!ensure(ObjOuter == nullptr || ObjOuter->GetPackage()->IsFullyLoaded() || ObjOuter->GetPackage()->HasAnyPackageFlags(TreatAsLoadedFlags)))
3844   Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Outer is null or package is not fully loaded.  FullNetGUIDPath: %ls Outer: %ls", *FullNetGUIDPath( NetGUID ), *GetFullNameSafe(ObjOuter) )
3848 Записывает в Object значение FindObjectFast<UObject>(ObjOuter, CacheObjectPtr->PathName)
3849 Ветка препроцессора — #if WITH_EDITOR
3851   Если (Object && Object->GetPackage()->IsDynamicPIEPackagePending())
3853     Записывает в Object значение NULL
3858 Объявляет — const bool bIsPackage = NetGUID.IsStatic() && !CacheObjectPtr->OuterGUID.IsValid();
3859 Объявляет — const bool bIsNetGUIDAuthority = IsNetGUIDAuthority();
3861 Если ( Object == NULL && !CacheObjectPtr->bNoLoad )
3863   Если (bIsNetGUIDAuthority)
3866     Вызывает UE_LOGF(LogNetPackageMap, Warning, "GetObjectFromNetGUID: Server re-loading object (might have been GC'd). FullNetGUIDPath: %ls", *FullNetGUIDPath(NetGUID))
3869   Если ( bIsPackage )
3877     Если ( ShouldAsyncLoad() )
3879       Если (!PendingAsyncLoadRequests.Contains(CacheObjectPtr->PathName))
3881         Вызывает StartAsyncLoadingPackage(*CacheObjectPtr, NetGUID, false)
3882         Вызывает UE_LOGF(LogNetPackageMap, Log, "GetObjectFromNetGUID: Async loading package. Path: %ls, NetGUID: %ls", *CacheObjectPtr->PathName.ToString(), *NetGUID.ToString())
3884       Иначе
3886         Вызывает ValidateAsyncLoadingPackage(*CacheObjectPtr, NetGUID)
3890       Возвращает NULL
3892     Иначе
3895       Объявляет — FPackagePath Path = FPackagePath::FromPackageNameChecked(CacheObjectPtr->PathName);
3896       Записывает в Object значение LoadPackage(nullptr, Path, LOAD_None)
3897       Вызывает SyncLoadedGUIDs.AddUnique(NetGUID)
3900   Иначе
3906     Записывает в Object значение StaticLoadObject( UObject::StaticClass(), ObjOuter, *CacheObjectPtr->PathName.ToString(), NULL, LOAD_NoWarn )
3908     Если ( ShouldAsyncLoad() )
3910       Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Forced blocking load. Path: %ls, NetGUID: %ls", *CacheObjectPtr->PathName.ToString(), *NetGUID.ToString() )
3915 Если ( Object == NULL )
3917   Если ( !CacheObjectPtr->bIgnoreWhenMissing )
3919     Записывает в CacheObjectPtr->bIsBroken значение 1
3920     Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Failed to resolve path. FullNetGUIDPath: %ls", *FullNetGUIDPath( NetGUID ) )
3923   Возвращает NULL
3926 Если ( bIsPackage )
3928   Объявляет — UPackage * Package = Cast< UPackage >( Object );
3930   Если ( Package == NULL )
3933     Записывает в CacheObjectPtr->bIsBroken значение true
3934     Вызывает UE_LOGF( LogNetPackageMap, Error, "GetObjectFromNetGUID: Object is not a package but should be! Path: %ls, NetGUID: %ls", *CacheObjectPtr->PathName.ToString(), *NetGUID.ToString() )
3935     Возвращает NULL
3938   Если (!Package->IsFullyLoaded() && !Package->HasAnyPackageFlags( TreatAsLoadedFlags ))
3941     Если (ShouldAsyncLoad() && Package->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
3944       Вызывает StartAsyncLoadingPackage(*CacheObjectPtr, NetGUID, true)
3945       Вызывает UE_LOGF(LogNetPackageMap, Log, "GetObjectFromNetGUID: Listening to existing async load. Path: %ls, NetGUID: %ls", *CacheObjectPtr->PathName.ToString(), *NetGUID.ToString())
3948       Возвращает nullptr
3950     Иначе
3950       Если (!GbNetCheckNoLoadPackages || !CacheObjectPtr->bNoLoad)
3953         Вызывает UE_LOGF(LogNetPackageMap, Log, "GetObjectFromNetGUID: Blocking load of %ls, NetGUID: %ls", *CacheObjectPtr->PathName.ToString(), *NetGUID.ToString())
3954         Записывает в Object значение LoadPackage(NULL, *CacheObjectPtr->PathName.ToString(), LOAD_None)
3955         Вызывает SyncLoadedGUIDs.AddUnique(NetGUID)
3957       Иначе
3960         Возвращает nullptr
3965 Если ( CacheObjectPtr->NetworkChecksum != 0 && !CVarIgnoreNetworkChecksumMismatch.GetValueOnAnyThread() )
3967   Объявляет — const uint32 NetworkChecksum = GetNetworkChecksum( Object );
3969   Если (CacheObjectPtr->NetworkChecksum != NetworkChecksum )
3971     Если ( NetworkChecksumMode == ENetworkChecksumMode::SaveAndUse )
3973       Объявляет — FString ErrorStr = FString::Printf(TEXT("GetObjectFromNetGUID: Network checksum mismatch. FullNetGUIDPath: %s, %u, %u"), *FullNetGUIDPath(NetGUID), CacheObjectPtr->NetworkChecksum, NetworkChecksum);
3974       Вызывает UE_LOGF( LogNetPackageMap, Warning, "%ls", *ErrorStr )
3976       Записывает в CacheObjectPtr->bIsBroken значение true
3978       Вызывает BroadcastNetFailure(Driver, ENetworkFailure::NetChecksumMismatch, ErrorStr)
3979       Возвращает NULL
3981     Иначе
3983       Вызывает UE_LOGF( LogNetPackageMap, Verbose, "GetObjectFromNetGUID: Network checksum mismatch. FullNetGUIDPath: %ls, %u, %u", *FullNetGUIDPath( NetGUID ), CacheObjectPtr->NetworkChecksum, NetworkChecksum )
3988 Если ( Object && !UE::Net::ObjectLevelHasFinishedLoading( Object, Driver ) )
3990   Вызывает UE_LOGF(LogNetPackageMap, Verbose, "GetObjectFromNetGUID: Forcing object to NULL since level is not loaded yet. Object: %ls", *GetFullNameSafe(Object))
3991   Возвращает NULL
3995 Записывает в CacheObjectPtr->Object значение Object
4000 Объявляет — const bool bAllowClientRemap = !bIsNetGUIDAuthority && GbAllowClientRemapCacheObject;
4001 Объявляет — const bool bIsNotReadOnlyOrAllowRemap = (CacheObjectPtr->ReadOnlyTimestamp == 0 || bAllowClientRemap);
4003 Если (bIsNotReadOnlyOrAllowRemap || !NetGUIDLookup.Contains(Object))
4005   Если (CacheObjectPtr->ReadOnlyTimestamp > 0)
4007     Вызывает UE_LOGF( LogNetPackageMap, Warning, "GetObjectFromNetGUID: Attempt to reassign read-only guid. FullNetGUIDPath: %ls", *FullNetGUIDPath( NetGUID ) )
4009     Если (bAllowClientRemap)
4011       Записывает в CacheObjectPtr->ReadOnlyTimestamp значение 0
4015   Вызывает NetGUIDLookup.Add( Object, NetGUID )
4017   Если (Object)
4019     Вызывает UE_NET_TRACE_ASSIGNED_GUID(Driver->GetNetTraceId(), NetGUID, Object->GetClass()->GetFName(), IsNetGUIDAuthority() ? 0U : 1U)
4024 Вызывает UpdateQueuedBunchObjectReference(NetGUID, Object)
4026 Возвращает Object
```

<a id="sym-1341235"></a>

## FNetGUIDCache::ShouldIgnoreWhenMissing

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4029 · function

```
bool FNetGUIDCache::ShouldIgnoreWhenMissing(const FNetworkGUID & NetGUID) const
```

AST · строки 4029–4083

```
4031 Если (NetGUID.IsDynamic())
4033   Возвращает true
4036 Если ( IsNetGUIDAuthority() )
4038   Возвращает false
4041 Объявляет — const FNetGuidCacheObject* CacheObject = ObjectLookup.Find( NetGUID );
4043 Если ( CacheObject == NULL )
4045   Возвращает false
4048 Объявляет — const FNetGuidCacheObject* OutermostCacheObject = CacheObject;
4050 Цикл с условием — while ( OutermostCacheObject != NULL && OutermostCacheObject->OuterGUID.IsValid() )
4052   Записывает в OutermostCacheObject значение ObjectLookup.Find( OutermostCacheObject->OuterGUID )
4055 Если ( OutermostCacheObject != NULL )
4058   Если ( OutermostCacheObject->bIsPending )
4061     Возвращает true
4064   Если ( OutermostCacheObject->Object != NULL )
4066     Ветка препроцессора — #if WITH_EDITOR
4068       Если ( OutermostCacheObject->Object->GetPackage()->IsDynamicPIEPackagePending() )
4070         Возвращает true
4074     Если ( !OutermostCacheObject->Object->GetPackage()->IsFullyLoaded() )
4076       Возвращает true
4082 Возвращает CacheObject->bIgnoreWhenMissing
```

<a id="sym-1341236"></a>

## FNetGUIDCache::IsGUIDRegistered

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4085 · function

```
bool FNetGUIDCache::IsGUIDRegistered(const FNetworkGUID & NetGUID) const
```

AST · строки 4085–4098

```
4087 Если ( !NetGUID.IsValid() )
4089   Возвращает false
4092 Если ( NetGUID.IsDefault() )
4094   Возвращает false
4097 Возвращает ObjectLookup.Contains( NetGUID )
```

<a id="sym-1341237"></a>

## FNetGUIDCache::GetCacheObject

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4100 · function

```
FNetGuidCacheObject const * const FNetGUIDCache::GetCacheObject(const FNetworkGUID & NetGUID) const
```

AST · строки 4100–4103

```
4102 Возвращает (!NetGUID.IsValid() || NetGUID.IsDefault()) ? nullptr : ObjectLookup.Find(NetGUID)
```

<a id="sym-1341238"></a>

## FNetGUIDCache::IsGUIDLoaded

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4105 · function

```
bool FNetGUIDCache::IsGUIDLoaded(const FNetworkGUID & NetGUID) const
```

AST · строки 4105–4109

```
4107 Объявляет — FNetGuidCacheObject const * const CacheObjectPtr = GetCacheObject(NetGUID);
4108 Возвращает CacheObjectPtr && CacheObjectPtr->Object != nullptr
```

<a id="sym-1341239"></a>

## FNetGUIDCache::IsGUIDBroken

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4111 · function

```
bool FNetGUIDCache::IsGUIDBroken(const FNetworkGUID & NetGUID,const bool bMustBeRegistered) const
```

AST · строки 4111–4129

```
4113 Если (!NetGUID.IsValid())
4115   Возвращает false
4118 Если (NetGUID.IsDefault())
4120   Возвращает false
4123 Если (FNetGuidCacheObject const * const CacheObjectPtr = ObjectLookup.Find(NetGUID))
4125   Возвращает CacheObjectPtr->bIsBroken
4128 Возвращает bMustBeRegistered
```

<a id="sym-1341240"></a>

## FNetGUIDCache::IsGUIDNoLoad

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4131 · function

```
bool FNetGUIDCache::IsGUIDNoLoad(const FNetworkGUID & NetGUID) const
```

AST · строки 4131–4135

```
4133 Объявляет — FNetGuidCacheObject const * const CacheObjectPtr = GetCacheObject(NetGUID);
4134 Возвращает CacheObjectPtr && CacheObjectPtr->bNoLoad
```

<a id="sym-1341241"></a>

## FNetGUIDCache::IsGUIDPending

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4137 · function

```
bool FNetGUIDCache::IsGUIDPending(const FNetworkGUID & NetGUID) const
```

AST · строки 4137–4141

```
4139 Объявляет — FNetGuidCacheObject const * const CacheObjectPtr = GetCacheObject(NetGUID);
4140 Возвращает CacheObjectPtr && CacheObjectPtr->bIsPending
```

<a id="sym-1341242"></a>

## FNetGUIDCache::GetOuterNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4143 · function

```
FNetworkGUID FNetGUIDCache::GetOuterNetGUID(const FNetworkGUID & NetGUID) const
```

AST · строки 4143–4153

```
4145 Объявляет — FNetworkGUID OuterGUID;
4147 Если (FNetGuidCacheObject const * const CacheObjectPtr = GetCacheObject(NetGUID))
4149   Записывает в OuterGUID значение CacheObjectPtr->OuterGUID
4152 Возвращает OuterGUID
```

<a id="sym-1341243"></a>

## FNetGUIDCache::FullNetGUIDPath

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4155 · function

```
FString FNetGUIDCache::FullNetGUIDPath(const FNetworkGUID & NetGUID) const
```

AST · строки 4155–4162

```
4157 Объявляет — FString FullPath;
4159 Вызывает GenerateFullNetGUIDPath_r( NetGUID, FullPath )
4161 Возвращает FullPath
```

<a id="sym-1341244"></a>

## FNetGUIDCache::Describe

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4164 · function

```
FString FNetGUIDCache::Describe(const FNetworkGUID & NetGUID) const
```

AST · строки 4164–4178

```
4166 Объявляет — FString Desc = FString::Printf(TEXT("NetworkGUID [%s]"), *NetGUID.ToString());
4168 Если (FNetGuidCacheObject const* const CacheObjectPtr = GetCacheObject(NetGUID))
4170   Обновляет Desc операцией += с FString::Printf(TEXT(" NoLoad [%d] Pending [%d] Broken [%d] Outer [%s] FullPath [%s] Object [%s]"), !!CacheObjectPtr->bNoLoad, !!CacheObjectPtr->bIsPending, !!CacheObjectPtr->bIsBroken, *CacheObjectPtr->OuterGUID.ToString(), *FullNetGUIDPath(NetGUID), *GetFullNameSafe(CacheObjectPtr->Object.Get()))
4172 Иначе
4174   Обновляет Desc операцией += с TEXT(" Unregistered")
4177 Возвращает Desc
```

<a id="sym-1341245"></a>

## FNetGUIDCache::RemoveNetGUID

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4180 · function

```
bool FNetGUIDCache::RemoveNetGUID(const UObject * Object)
```

AST · строки 4180–4195

```
4182 Объявляет — FNetworkGUID* NetGUIDPtr = NetGUIDLookup.Find(Object);
4183 Если (NetGUIDPtr)
4185   Объявляет — FNetworkGUID NetGUID = *NetGUIDPtr;
4187   Вызывает ensure(ObjectLookup.Contains(NetGUID))
4188   Вызывает ObjectLookup.Remove(NetGUID)
4189   Вызывает NetGUIDLookup.Remove(Object)
4191   Возвращает true
4194 Возвращает false
```

<a id="sym-1341246"></a>

## FNetGUIDCache::RemoveActorNetGUIDs

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4197 · function

```
void FNetGUIDCache::RemoveActorNetGUIDs(const AActor * Actor)
```

AST · строки 4197–4220

```
4199 Объявляет — using namespace UE::Net;
4201 Объявляет — auto RemoveSubObjectsFromGuidCache = [this](const FSubObjectRegistry* SubObjectRegistry) { if (SubObjectRegistry) { for (const FSubObjectRegistry::FEntry& SubObjectInfo : SubObjectRegistry->GetRegistryList()) { RemoveNetGUID(SubObjectInfo.GetSubObject()); } } };
4212 Вызывает RemoveNetGUID(Actor)
4213 Вызывает RemoveSubObjectsFromGuidCache(&FSubObjectRegistryGetter::GetSubObjects(Actor))
4215 Перебор — for (UActorComponent* Component : Actor->GetComponents())
4217   Вызывает RemoveNetGUID(Component)
4218   Вызывает RemoveSubObjectsFromGuidCache(FSubObjectRegistryGetter::GetSubObjectsOfActorComponent(Actor, Component))
```

<a id="sym-1341247"></a>

## FNetGUIDCache::RemoveActorNetGUIDs::__anon828c5ba10602

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4202 · function

```
FNetGUIDCache::RemoveActorNetGUIDs::__anon828c5ba10602(const FSubObjectRegistry* SubObjectRegistry)
```

Лямбда AST · строки 4202–4210

```
4201 Захват лямбды — [this]
4203 Если (SubObjectRegistry)
4205   Перебор — for (const FSubObjectRegistry::FEntry& SubObjectInfo : SubObjectRegistry->GetRegistryList())
4207     Вызывает RemoveNetGUID(SubObjectInfo.GetSubObject())
```

<a id="sym-1341248"></a>

## FNetGUIDCache::GenerateFullNetGUIDPath_r

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4222 · function

```
void FNetGUIDCache::GenerateFullNetGUIDPath_r(const FNetworkGUID & NetGUID,FString & FullPath) const
```

AST · строки 4222–4270

```
4224 Если ( !NetGUID.IsValid() )
4227   Завершает вызов без значения
4230 Объявляет — const FNetGuidCacheObject* CacheObject = ObjectLookup.Find( NetGUID );
4232 Если ( CacheObject == nullptr )
4236   Обновляет FullPath операцией += с FString::Printf( TEXT( "[%s]NOT_IN_CACHE" ), *NetGUID.ToString() )
4237   Завершает вызов без значения
4240 Вызывает GenerateFullNetGUIDPath_r( CacheObject->OuterGUID, FullPath )
4242 Если ( !FullPath.IsEmpty() )
4244   Обновляет FullPath операцией += с TEXT( "." )
4248 Если ( CacheObject->Object.IsValid() )
4251   Если ( !CacheObject->PathName.IsNone() && CacheObject->Object->GetFName() != CacheObject->PathName )
4253     Вызывает UE_LOGF( LogNetPackageMap, Warning, "GenerateFullNetGUIDPath_r: Name mismatch! %ls != %ls", *CacheObject->PathName.ToString(), *CacheObject->Object->GetName() )
4256   Обновляет FullPath операцией += с FString::Printf( TEXT( "[%s]%s" ), *NetGUID.ToString(), *CacheObject->Object->GetName() )
4258 Иначе
4260   Если (CacheObject->PathName.IsNone())
4263     Обновляет FullPath операцией += с FString::Printf( TEXT( "[%s]EMPTY" ), *NetGUID.ToString() )
4265   Иначе
4267     Обновляет FullPath операцией += с FString::Printf( TEXT( "[%s]%s" ), *NetGUID.ToString(), *CacheObject->PathName.ToString() )
```

<a id="sym-1341249"></a>

## FNetGUIDCache::GetClassNetworkChecksum

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4272 · function

```
uint32 FNetGUIDCache::GetClassNetworkChecksum(UClass * Class)
```

AST · строки 4272–4275

```
4274 Возвращает Driver->NetCache->GetClassNetCache( Class )->GetClassChecksum()
```

<a id="sym-1341250"></a>

## FNetGUIDCache::GetNetworkChecksum

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4277 · function

```
uint32 FNetGUIDCache::GetNetworkChecksum(UObject * Obj)
```

AST · строки 4277–4288

```
4279 Если ( Obj == NULL )
4281   Возвращает 0
4285 Объявляет — UClass* Class = Cast< UClass >( Obj );
4287 Возвращает ( Class != NULL ) ? GetClassNetworkChecksum( Class ) : GetClassNetworkChecksum( Obj->GetClass() )
```

<a id="sym-1341251"></a>

## FNetGUIDCache::SetNetworkChecksumMode

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4290 · function

```
void FNetGUIDCache::SetNetworkChecksumMode(const ENetworkChecksumMode NewMode)
```

Выполняет присваивание NetworkChecksumMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4290–4293

```
4292 Записывает в NetworkChecksumMode значение NewMode
```

<a id="sym-1341252"></a>

## FNetGUIDCache::SetAsyncLoadMode

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4295 · function

```
void FNetGUIDCache::SetAsyncLoadMode(const EAsyncLoadMode NewMode)
```

Выполняет присваивание AsyncLoadMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4295–4298

```
4297 Записывает в AsyncLoadMode значение NewMode
```

<a id="sym-1341253"></a>

## FNetGUIDCache::ShouldAsyncLoad

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4300 · function

```
bool FNetGUIDCache::ShouldAsyncLoad() const
```

AST · строки 4300–4309

```
4302 Выбор ветви — switch ( AsyncLoadMode )
4304   Ветка EAsyncLoadMode::UseCVar
4304     Возвращает CVarAllowAsyncLoading.GetValueOnAnyThread() > 0
4305   Ветка EAsyncLoadMode::ForceDisable
4305     Возвращает false
4306   Ветка EAsyncLoadMode::ForceEnable
4306     Возвращает true
4307   Ветка default
4307     Вызывает ensureMsgf( false, TEXT( "Invalid AsyncLoadMode: %i" ), (int32)AsyncLoadMode )
4307     Возвращает false
```

<a id="sym-1341254"></a>

## FNetGUIDCache::ResetCacheForDemo

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4311 · function

```
void FNetGUIDCache::ResetCacheForDemo()
```

AST · строки 4311–4319

```
4313 Вызывает ObjectLookup.Reset()
4314 Вызывает NetGUIDLookup.Reset()
4316 Вызывает NetFieldExportGroupMap.Reset()
4317 Вызывает NetFieldExportGroupIndexToGroup.Reset()
4318 Вызывает NetFieldExportGroupPathToIndex.Reset()
```

<a id="sym-1341255"></a>

## FNetGUIDCache::IsHistoryEnabled

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4329 · function

```
const bool FNetGUIDCache::IsHistoryEnabled()
```

AST · строки 4329–4332

```
4331 Возвращает !!bIsNetGuidCacheHistoryEnabled
```

<a id="sym-1341256"></a>

## FNetGUIDCache::CountBytes

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4335 · function

```
void FNetGUIDCache::CountBytes(FArchive & Ar) const
```

AST с фрагментами · строки 4335–4404

```
4337 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "FNetGuidCache::CountBytes")
4338 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ObjectLookup", ObjectLookup.CountBytes(Ar))
4339 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetGUIDLookup", NetGUIDLookup.CountBytes(Ar))
4340 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ImportedNetGuids", ImportedNetGuids.CountBytes(Ar))
4342 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingOuterNetGuids", PendingOuterNetGuids.CountBytes(Ar)
4345 Перебор — for (const auto& PendingOuterNetGuidPar : PendingOuterNetGuids)
4347   Вызывает PendingOuterNetGuidPar.Value.CountBytes(Ar)
4349 Фрагмент с неоднозначным синтаксисом — )
4349 Операция — ;
4351 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingAsyncPackages", PendingAsyncPackages.CountBytes(Ar));
4353 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetFieldExportGroupMap", NetFieldExportGroupMap.CountBytes(Ar);
4358 Перебор — for (const auto& NetfieldExportGroupPair : NetFieldExportGroupMap)
4360   Вызывает NetfieldExportGroupPair.Key.CountBytes(Ar)
4361   Если (FNetFieldExportGroup const * const NetfieldExportGroup = NetfieldExportGroupPair.Value.Get())
4363     Вызывает Ar.CountBytes(sizeof(FNetFieldExportGroup), sizeof(FNetFieldExportGroup))
4364     Вызывает NetfieldExportGroup->CountBytes(Ar)
4367 Фрагмент с неоднозначным синтаксисом — )
4367 Операция — ;
4369 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetFieldExportGroupPathToIndex", NetFieldExportGroupPathToIndex.CountBytes(Ar)
4372 Перебор — for (const auto& NetFieldExportGroupPathToIndexPair : NetFieldExportGroupPathToIndex)
4374   Вызывает NetFieldExportGroupPathToIndexPair.Key.CountBytes(Ar)
4376 Фрагмент с неоднозначным синтаксисом — )
4376 Операция — ;
4378 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NetFieldExportGroupIndexToGroup", NetFieldExportGroupIndexToGroup.CountBytes(Ar))
4380 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4382   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("History", History.CountBytes(Ar)
4384   Перебор — for (const auto& HistoryPairs : History)
4386     Вызывает HistoryPairs.Value.CountBytes(Ar)
4388   Фрагмент с неоднозначным синтаксисом — )
4388   Операция — ;
4391 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DelinquentAsyncLoads", DelinquentAsyncLoads.CountBytes(Ar))
4393 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedBunchObjectReferences", QueuedBunchObjectReferences.CountBytes(Ar)
4396 Перебор — for (const auto& QueuedBunchObjectReferencePair : QueuedBunchObjectReferences)
4398   Если (QueuedBunchObjectReferencePair.Value.IsValid())
4400     Вызывает Ar.CountBytes(sizeof(FQueuedBunchObjectReference), sizeof(FQueuedBunchObjectReference))
4403 Фрагмент с неоднозначным синтаксисом — )
4403 Операция — ;
```

<a id="sym-1341257"></a>

## FNetFieldExport::CountBytes

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4406 · function

```
void FNetFieldExport::CountBytes(FArchive & Ar) const
```

AST · строки 4406–4409

```
4407 Пустое тело функции.
```

<a id="sym-1341258"></a>

## operator <<

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4411 · function

```
FArchive & operator <<(FArchive & Ar,FNetFieldExport & C)
```

Границы Ctags · строки 4411–4457

```
4413 Объявляет — uint8 Flags = 0;
4414 Обновляет Flags операцией |= с C.bExported ? (1 << 0) : 0
4415 Обновляет Flags операцией |= с C.bExportBlob ? (1 << 1) : 0
4416 Операция — Ar << Flags
4417 Если (Ar.IsLoading())
4419   Записывает в C.bExported значение Flags & (1 << 0)
4420   Записывает в C.bExportBlob значение Flags & (1 << 1)
4423 Если (C.bExported)
4425   Вызывает Ar.SerializeIntPacked(C.Handle)
4426   Операция — Ar << C.CompatibleChecksum
4428   Если (Ar.IsLoading() && Ar.EngineNetVer() < FEngineNetworkCustomVersion::NetExportSerialization)
4430     Объявляет — FName TempName;
4431     Объявляет — FString TempType;
4433     Операция — Ar << TempName
4434     Операция — Ar << TempType
4436     Записывает в C.ExportName значение TempName
4438   Иначе
4440     Если (Ar.IsLoading() && Ar.EngineNetVer() < FEngineNetworkCustomVersion::NetExportSerializeFix)
4442       Операция — Ar << C.ExportName
4444     Иначе
4446       Вызывает UPackageMap::StaticSerializeName(Ar, C.ExportName)
4450   Если (C.bExportBlob)
4452     Вызывает SafeNetSerializeTArray_Default<4096>(Ar,C.Blob)
4456 Возвращает Ar
```

<a id="sym-1341259"></a>

## FNetFieldExportGroup::CountBytes

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4459 · function

```
void FNetFieldExportGroup::CountBytes(FArchive & Ar) const
```

AST · строки 4459–4467

```
4461 Вызывает PathName.CountBytes(Ar)
4462 Вызывает NetFieldExports.CountBytes(Ar)
4463 Перебор — for (const FNetFieldExport& NetFieldExport : NetFieldExports)
4465   Вызывает NetFieldExport.CountBytes(Ar)
```

<a id="sym-1341260"></a>

## operator <<

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4469 · function

```
FArchive & operator <<(FArchive & Ar,FNetFieldExportGroup & C)
```

Границы Ctags · строки 4469–4496

```
4471 Операция — Ar << C.PathName
4473 Вызывает Ar.SerializeIntPacked(C.PathNameIndex)
4475 Объявляет — uint32 NumNetFieldExports = C.NetFieldExports.Num();
4476 Вызывает Ar.SerializeIntPacked(NumNetFieldExports)
4478 Если (Ar.IsLoading())
4480   Если (NumNetFieldExports > (uint32)UE::Net::MaxSerializedNetExportsPerGroup)
4482     Вызывает UE_LOGF(LogNetPackageMap, Error, "FNetFieldExportGroup - NumNetFieldExports exceeds MaxSerializedNetExportsPerGroup (%d / %d)", NumNetFieldExports, UE::Net::MaxSerializedNetExportsPerGroup)
4483     Вызывает Ar.SetError()
4484     Возвращает Ar
4487   Вызывает C.NetFieldExports.AddDefaulted((int32)NumNetFieldExports)
4490 Цикл — for (int32 i = 0; i < C.NetFieldExports.Num(); i++)
4492   Операция — Ar << C.NetFieldExports[i]
4495 Возвращает Ar
```

<a id="sym-1341261"></a>

## FPackageMapAckState::CountBytes

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4498 · function

```
void FPackageMapAckState::CountBytes(FArchive & Ar) const
```

AST · строки 4498–4503

```
4500 Вызывает NetGUIDAckStatus.CountBytes(Ar)
4501 Вызывает NetFieldExportGroupPathAcked.CountBytes(Ar)
4502 Вызывает NetFieldExportAcked.CountBytes(Ar)
```

<a id="sym-1341262"></a>

## UPackageMapClient::GetNumQueuedBunchNetGUIDs

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4505 · function

```
int32 UPackageMapClient::GetNumQueuedBunchNetGUIDs() const
```

Возвращает результат CurrentQueuedBunchNetGUIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4505–4508

```
4507 Возвращает CurrentQueuedBunchNetGUIDs.Num()
```

<a id="sym-1341263"></a>

## FNetGUIDCache::ConsumeAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4510 · function

```
void FNetGUIDCache::ConsumeAsyncLoadDelinquencyAnalytics(FNetAsyncLoadDelinquencyAnalytics & Out)
```

AST · строки 4510–4514

```
4512 Записывает в Out значение MoveTemp(DelinquentAsyncLoads)
4513 Записывает в DelinquentAsyncLoads.MaxConcurrentAsyncLoads значение PendingAsyncLoadRequests.Num()
```

<a id="sym-1341264"></a>

## FNetGUIDCache::GetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4516 · function

```
const FNetAsyncLoadDelinquencyAnalytics & FNetGUIDCache::GetAsyncLoadDelinquencyAnalytics() const
```

Границы Ctags · строки 4516–4519

```
4518 Возвращает DelinquentAsyncLoads
```

<a id="sym-1341265"></a>

## FNetGUIDCache::ResetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4521 · function

```
void FNetGUIDCache::ResetAsyncLoadDelinquencyAnalytics()
```

Передаёт управление DelinquentAsyncLoads.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4521–4524

```
4523 Вызывает DelinquentAsyncLoads.Reset()
```

<a id="sym-1341266"></a>

## UPackageMapClient::ConsumeQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4526 · function

```
void UPackageMapClient::ConsumeQueuedActorDelinquencyAnalytics(FNetQueuedActorDelinquencyAnalytics & Out)
```

AST · строки 4526–4530

```
4528 Записывает в Out значение MoveTemp(DelinquentQueuedActors)
4529 Записывает в DelinquentQueuedActors.MaxConcurrentQueuedActors значение CurrentQueuedBunchNetGUIDs.Num()
```

<a id="sym-1341267"></a>

## UPackageMapClient::GetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4532 · function

```
const FNetQueuedActorDelinquencyAnalytics & UPackageMapClient::GetQueuedActorDelinquencyAnalytics() const
```

Границы Ctags · строки 4532–4535

```
4534 Возвращает DelinquentQueuedActors
```

<a id="sym-1341268"></a>

## UPackageMapClient::ResetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4537 · function

```
void UPackageMapClient::ResetQueuedActorDelinquencyAnalytics()
```

Передаёт управление DelinquentQueuedActors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4537–4540

```
4539 Вызывает DelinquentQueuedActors.Reset()
```

<a id="sym-1341269"></a>

## FNetGUIDCache::CollectReferences

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4542 · function

```
void FNetGUIDCache::CollectReferences(class FReferenceCollector & ReferenceCollector)
```

AST · строки 4542–4571

```
4544 Цикл — for (auto It = QueuedBunchObjectReferences.CreateIterator(); It; ++It)
4546   Объявляет — TSharedPtr<FQueuedBunchObjectReference> SharedQueuedObjectReference = It.Value().Pin();
4547   Объявляет — FQueuedBunchObjectReference* ObjectRefPtr = SharedQueuedObjectReference.Get();
4548   Если (ObjectRefPtr)
4551     Если (ObjectRefPtr->Object)
4554       Вызывает ReferenceCollector.AddReferencedObject(ObjectRefPtr->Object, Driver)
4556       Если (!ObjectRefPtr->Object)
4558         Вызывает UE_LOGF(LogNetPackageMap, Warning, "FNetGUIDCache::CollectReferences: QueuedBunchObjectReference was killed by GC. NetGUID=%ls", *It.Key().ToString())
4562   Иначе
4566     Вызывает It.RemoveCurrent()
4570 Вызывает QueuedBunchObjectReferences.Compact()
```

<a id="sym-1341270"></a>

## FNetGUIDCache::TrackQueuedBunchObjectReference

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4573 · function

```
TSharedRef<FQueuedBunchObjectReference> FNetGUIDCache::TrackQueuedBunchObjectReference(const FNetworkGUID InNetGUID,UObject * InObject)
```

AST · строки 4573–4588

```
4575 Если (TWeakPtr<FQueuedBunchObjectReference>* ExistingRef = QueuedBunchObjectReferences.Find(InNetGUID))
4577   Объявляет — TSharedPtr<FQueuedBunchObjectReference> ExistingRefShared = ExistingRef->Pin();
4578   Если (ExistingRefShared.IsValid())
4580     Возвращает ExistingRefShared.ToSharedRef()
4585 Объявляет — TSharedRef<FQueuedBunchObjectReference> NewRef = MakeShareable<FQueuedBunchObjectReference>(new FQueuedBunchObjectReference(InNetGUID, InObject));
4586 Вызывает QueuedBunchObjectReferences.Add(InNetGUID, NewRef)
4587 Возвращает NewRef
```

<a id="sym-1341271"></a>

## FNetGUIDCache::UpdateQueuedBunchObjectReference

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4590 · function

```
void FNetGUIDCache::UpdateQueuedBunchObjectReference(const FNetworkGUID NetGUID,UObject * NewObject)
```

AST · строки 4590–4600

```
4592 Если (TWeakPtr<FQueuedBunchObjectReference>* WeakObjectReference = QueuedBunchObjectReferences.Find(NetGUID))
4594   Объявляет — TSharedPtr<FQueuedBunchObjectReference> SharedObjectReference = WeakObjectReference->Pin();
4595   Если (FQueuedBunchObjectReference* ObjectReference = SharedObjectReference.Get())
4597     Записывает в ObjectReference->Object значение NewObject
```

<a id="sym-1341272"></a>

## FNetGUIDCache::ReportSyncLoadedGUIDs

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4602 · function

```
void FNetGUIDCache::ReportSyncLoadedGUIDs()
```

AST · строки 4602–4619

```
4604 Если (bNetReportSyncLoads)
4607   Перебор — for (FNetworkGUID SyncLoadedGUID : SyncLoadedGUIDs)
4609     Объявляет — const UObject* LoadedObject = GetObjectFromNetGUID(SyncLoadedGUID, false);
4611     Объявляет — FNetSyncLoadReport Report;
4612     Записывает в Report.Type значение ENetSyncLoadType::Unknown
4613     Записывает в Report.NetDriver значение Driver
4614     Записывает в Report.LoadedObject значение LoadedObject
4615     Вызывает FNetDelegates::OnSyncLoadDetected.Broadcast(Report)
4618 Вызывает SyncLoadedGUIDs.Reset()
```

<a id="sym-1341273"></a>

## ListNetGUIDExports

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4629 · function

```
void ListNetGUIDExports()
```

AST с фрагментами · строки 4629–4651

```
4631 Операция — struct FCompareNetGUIDCount { FORCEINLINE bool operator()( const int32& A, const int32& B ) const { return A > B; } }
4636 Цикл — for (TObjectIterator<UPackageMapClient> PmIt; PmIt; ++PmIt)
4638   Объявляет — UPackageMapClient *PackageMap = *PmIt;
4641   Вызывает PackageMap->NetGUIDExportCountMap.ValueSort(FCompareNetGUIDCount())
4644   Вызывает UE_LOGF(LogNetPackageMap, Warning, "-----------------------")
4645   Цикл — for (auto It = PackageMap->NetGUIDExportCountMap.CreateIterator(); It; ++It)
4647     Вызывает UE_LOGF(LogNetPackageMap, Warning, "NetGUID <%ls> - %d", *(It.Key().ToString()), It.Value() )
4649   Вызывает UE_LOGF(LogNetPackageMap, Warning, "-----------------------")
```

<a id="sym-1341274"></a>

## ListNetGUIDExports::FCompareNetGUIDCount::operator ()

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4633 · function

```
bool ListNetGUIDExports::FCompareNetGUIDCount::operator ()(const int32 & A,const int32 & B) const
```

Результат определяет оператор > для левого операнда A и правого операнда B.

AST · строки 4633–4633

```
4633 Возвращает A > B
```

<a id="sym-1341275"></a>

## FNetGUIDCache::IsTrackingOwnerOrPawn

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4662 · function

```
bool FNetGUIDCache::IsTrackingOwnerOrPawn() const
```

AST · строки 4662–4665

```
4664 Возвращает TrackingOwnerOrPawnHelper && TrackingOwnerOrPawnHelper->IsOwnerOrPawn()
```

<a id="sym-1341276"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4667 · function

```
FNetGUIDCache::FIsOwnerOrPawnHelper::FIsOwnerOrPawnHelper(FNetGUIDCache * InGuidCache,const AActor * InConnectionActor,const AActor * InChannelActor)
```

Границы Ctags · строки 4667–4680

```
4676 Если (GuidCache)
4678   Записывает в GuidCache->TrackingOwnerOrPawnHelper значение this
```

<a id="sym-1341277"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::~FIsOwnerOrPawnHelper

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4682 · function

```
FNetGUIDCache::FIsOwnerOrPawnHelper::~FIsOwnerOrPawnHelper()
```

Границы Ctags · строки 4682–4688

```
4684 Если (GuidCache)
4686   Записывает в GuidCache->TrackingOwnerOrPawnHelper значение nullptr
```

<a id="sym-1341278"></a>

## FNetGUIDCache::FIsOwnerOrPawnHelper::IsOwnerOrPawn

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4690 · function

```
bool FNetGUIDCache::FIsOwnerOrPawnHelper::IsOwnerOrPawn() const
```

Границы Ctags · строки 4690–4709

```
4692 Если (CachedResult == INDEX_NONE)
4694   Объявляет — bool bIsOwnerOrPawn = false;
4695   Если (ChannelActor && ConnectionActor)
4697     Записывает в bIsOwnerOrPawn значение (ChannelActor == ConnectionActor)
4698     Если (!bIsOwnerOrPawn)
4700       Объявляет — const AController* Controller = Cast<AController>(ConnectionActor);
4701       Записывает в bIsOwnerOrPawn значение Controller ? (Controller->GetPawn() == ChannelActor) : false
4705   Записывает в CachedResult значение bIsOwnerOrPawn ? 1 : 0
4708 Возвращает !!CachedResult
```

<a id="sym-1341279"></a>

## FNetGUIDCache::ResetReplayDirtyTracking

Source/Runtime/Engine/Private/PackageMapClient.cpp, строка 4712 · function

```
void FNetGUIDCache::ResetReplayDirtyTracking()
```

AST · строки 4712–4736

```
4715 Цикл — for (auto It = ObjectLookup.CreateIterator(); It; ++It)
4717   Объявляет — FNetGuidCacheObject& CacheObject = It.Value();
4718   Записывает в CacheObject.bDirtyForReplay значение true
4722 Цикл — for (auto It = NetFieldExportGroupMap.CreateIterator(); It; ++It)
4724   Объявляет — TSharedPtr<FNetFieldExportGroup>& ExportGroup = It.Value();
4725   Если (ExportGroup.IsValid())
4728     Перебор — for (FNetFieldExport& Export : ExportGroup->NetFieldExports)
4730       Записывает в Export.bDirtyForReplay значение true
4733     Записывает в ExportGroup->bDirtyForReplay значение true
```

<a id="sym-1341280"></a>

## APackedLevelActor::APackedLevelActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 15 · function

```
APackedLevelActor::APackedLevelActor()
```

AST · строки 15–26

```
16 Инициализирует — : Super() #if WITH_EDITOR , bChildChanged(false) , bLoadForPacking(false)
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Вызывает SetDesiredRuntimeBehavior(ELevelInstanceRuntimeBehavior::None)
```

<a id="sym-1341281"></a>

## APackedLevelActor::Serialize

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 28 · function

```
void APackedLevelActor::Serialize(FArchive & Ar)
```

AST · строки 28–40

```
30 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
31 Вызывает Super::Serialize(Ar)
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Если (!Ar.IsFilterEditorOnly() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::PackedLevelInstanceVersion)
37     Операция — Ar << PackedVersion
```

<a id="sym-1341282"></a>

## APackedLevelActor::IsLoadingEnabled

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 42 · function

```
bool APackedLevelActor::IsLoadingEnabled() const
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Возвращает HasChildEdit() || IsLoaded() || ShouldLoadForPacking()
46   Ветка препроцессора — #else
47     Возвращает false
```

<a id="sym-1341283"></a>

## APackedLevelActor::PostLoad

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 53 · function

```
void APackedLevelActor::PostLoad()
```

AST · строки 53–63

```
55 Вызывает Super::PostLoad()
58 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) && GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::PackedLevelInstanceVersion)
60   Объявляет — const static FGuid NoVersionGUID(0x50817615, 0x74A547A3, 0x9295D655, 0x8A852C0F);
61   Записывает в PackedVersion значение NoVersionGUID
```

<a id="sym-1341284"></a>

## APackedLevelActor::RerunConstructionScripts

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 65 · function

```
void APackedLevelActor::RerunConstructionScripts()
```

AST · строки 65–99

```
67 Объявляет — bool bShouldRerunConstructionScript = true;
69 Если (GetWorld() && GetWorld()->IsGameWorld())
71   Записывает в bShouldRerunConstructionScript значение false
74   Если (PackedVersion != GetClass()->GetDefaultObject<APackedLevelActor>()->PackedVersion)
76     Записывает в bShouldRerunConstructionScript значение true
77     Вызывает UE_LOGF(LogLevelInstance, Verbose, "RerunConstructionScript was executed on %ls (%ls) because its version (%ls) doesn't match latest version (%ls). Resaving this actor will fix this", *GetPathName(), *GetPackage()->GetPathName(), *PackedVersion.ToString(), *GetClass()->GetDefaultObject<APackedLevelActor>()->PackedVersion.ToString())
85 Если (bShouldRerunConstructionScript)
90   Объявляет — TArray<UActorComponent*> PackedComponents;
91   Вызывает GetPackedComponents(PackedComponents)
92   Перебор — for (UActorComponent* PackedComponent : PackedComponents)
94     Записывает в PackedComponent->bEditableWhenInherited значение false
96   Вызывает Super::RerunConstructionScripts()
97   Записывает в PackedVersion значение GetClass()->GetDefaultObject<APackedLevelActor>()->PackedVersion
```

<a id="sym-1341285"></a>

## APackedLevelActor::GetDetailsFilterTypes

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 101 · function

```
EWorldPartitionActorFilterType APackedLevelActor::GetDetailsFilterTypes() const
```

AST · строки 101–109

```
103 Если (IsEditing())
105   Возвращает Super::GetDetailsFilterTypes()
108 Возвращает IsRootBlueprintTemplate() ? EWorldPartitionActorFilterType::All : EWorldPartitionActorFilterType::None
```

<a id="sym-1341286"></a>

## APackedLevelActor::GetLoadingFilterTypes

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 111 · function

```
EWorldPartitionActorFilterType APackedLevelActor::GetLoadingFilterTypes() const
```

AST · строки 111–119

```
113 Если (IsEditing())
115   Возвращает Super::GetLoadingFilterTypes()
118 Возвращает ShouldLoadForPacking() ? EWorldPartitionActorFilterType::All : EWorldPartitionActorFilterType::None
```

<a id="sym-1341287"></a>

## APackedLevelActor::IsRootBlueprintTemplate

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 121 · function

```
bool APackedLevelActor::IsRootBlueprintTemplate() const
```

AST · строки 121–124

```
123 Возвращает IsTemplate() && IsRootBlueprint(GetClass())
```

<a id="sym-1341288"></a>

## APackedLevelActor::IsRootBlueprint

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 126 · function

```
bool APackedLevelActor::IsRootBlueprint(UClass * InClass)
```

AST · строки 126–129

```
128 Возвращает InClass && InClass->ClassGeneratedBy != nullptr && InClass->GetSuperClass()->IsNative()
```

<a id="sym-1341289"></a>

## APackedLevelActor::GetRootBlueprint

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 131 · function

```
UBlueprint * APackedLevelActor::GetRootBlueprint() const
```

AST · строки 131–140

```
133 Объявляет — UClass* Class = GetClass();
134 Цикл с условием — while (Class->GetSuperClass() && !Class->GetSuperClass()->IsNative())
136   Записывает в Class значение Class->GetSuperClass()
139 Возвращает Cast<UBlueprint>(Class->ClassGeneratedBy)
```

<a id="sym-1341290"></a>

## APackedLevelActor::OnFilterChanged

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 142 · function

```
void APackedLevelActor::OnFilterChanged()
```

AST · строки 142–152

```
144 Вызывает Super::OnFilterChanged()
146 Если (IsRootBlueprintTemplate())
149   Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = FPackedLevelActorBuilder::CreateDefaultBuilder();
150   Вызывает Builder->UpdateBlueprint(GetRootBlueprint(), false)
```

<a id="sym-1341291"></a>

## APackedLevelActor::ShouldLoadForPacking

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 154 · function

```
bool APackedLevelActor::ShouldLoadForPacking() const
```

AST · строки 154–179

```
156 Если (bLoadForPacking)
158   Возвращает true
161 Объявляет — bool bAncestorLoadForPacking = false;
162 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem())
164   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestors(this, [&bAncestorLoadForPacking](const ILevelInstanceInterface* LevelInstanceInterface) { if(const APackedLevelActor* PackedAncestor = Cast<APackedLevelActor>(LevelInstanceInterface)) { if (PackedAncestor->bLoadForPacking) { bAncestorLoadForPacking = true; return false; } } return true; })
178 Возвращает bAncestorLoadForPacking
```

<a id="sym-1341292"></a>

## APackedLevelActor::ShouldLoadForPacking::__anonfa9afc190102

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 165 · function

```
APackedLevelActor::ShouldLoadForPacking::__anonfa9afc190102(const ILevelInstanceInterface* LevelInstanceInterface)
```

Лямбда AST · строки 165–175

```
164 Захват лямбды — [&bAncestorLoadForPacking]
166 Если (const APackedLevelActor* PackedAncestor = Cast<APackedLevelActor>(LevelInstanceInterface))
168   Если (PackedAncestor->bLoadForPacking)
170     Записывает в bAncestorLoadForPacking значение true
171     Возвращает false
174 Возвращает true
```

<a id="sym-1341293"></a>

## APackedLevelActor::CreateClassActorDesc

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 181 · function

```
TUniquePtr<class FWorldPartitionActorDesc> APackedLevelActor::CreateClassActorDesc() const
```

AST · строки 181–184

```
183 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FPackedLevelActorDesc())
```

<a id="sym-1341294"></a>

## APackedLevelActor::GetPackedComponentTag

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 186 · function

```
FName APackedLevelActor::GetPackedComponentTag()
```

AST · строки 186–190

```
188 Объявляет — static FName PackedComponentTag("PackedComponent");
189 Возвращает PackedComponentTag
```

<a id="sym-1341295"></a>

## APackedLevelActor::UpdateLevelInstanceFromWorldAsset

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 192 · function

```
void APackedLevelActor::UpdateLevelInstanceFromWorldAsset()
```

AST · строки 192–208

```
194 Вызывает Super::UpdateLevelInstanceFromWorldAsset()
196 Если (!GetRootBlueprint())
198   Если (IsWorldAssetValid())
200     Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = FPackedLevelActorBuilder::CreateDefaultBuilder();
201     Вызывает Builder->PackActor(this, GetWorldAsset())
203   Иначе
205     Вызывает DestroyPackedComponents()
```

<a id="sym-1341296"></a>

## APackedLevelActor::OnEditChild

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 210 · function

```
void APackedLevelActor::OnEditChild()
```

AST · строки 210–216

```
212 Вызывает Super::OnEditChild()
214 Вызывает check(GetLevelInstanceSubsystem()->GetLevelInstanceLevel(this) != nullptr)
215 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-1341297"></a>

## APackedLevelActor::OnCommitChild

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 218 · function

```
void APackedLevelActor::OnCommitChild(bool bChanged)
```

AST · строки 218–252

```
220 Вызывает Super::OnCommitChild(bChanged)
222 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetLevelInstanceSubsystem();
223 Вызывает check(GetLevelInstanceSubsystem()->GetLevelInstanceLevel(this))
224 Обновляет bChildChanged операцией |= с bChanged
225 Если (!HasChildEdit())
227   Вызывает UnloadLevelInstance()
230   Вызывает MarkComponentsRenderStateDirty()
232   Если (bChildChanged)
234     Записывает в bChildChanged значение false
237     Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = FPackedLevelActorBuilder::CreateDefaultBuilder();
239     Если (UBlueprint* BlueprintToPack = GetRootBlueprint())
241       Вызывает Builder->UpdateBlueprint(BlueprintToPack)
244       Завершает вызов без значения
246     Иначе
248       Вызывает Builder->PackActor(this, GetWorldAsset())
```

<a id="sym-1341298"></a>

## APackedLevelActor::OnEdit

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 254 · function

```
void APackedLevelActor::OnEdit()
```

AST · строки 254–258

```
256 Вызывает Super::OnEdit()
257 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-1341299"></a>

## APackedLevelActor::OnCommit

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 260 · function

```
void APackedLevelActor::OnCommit(bool bChanged)
```

AST · строки 260–278

```
262 Вызывает Super::OnCommit(bChanged)
265 Вызывает MarkComponentsRenderStateDirty()
267 Если (bChanged)
269   Если (UBlueprint* BlueprintToPack = GetRootBlueprint())
271     Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = FPackedLevelActorBuilder::CreateDefaultBuilder();
272     Вызывает Builder->UpdateBlueprint(BlueprintToPack)
275     Завершает вызов без значения
```

<a id="sym-1341300"></a>

## APackedLevelActor::IsHiddenEd

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 280 · function

```
bool APackedLevelActor::IsHiddenEd() const
```

AST · строки 280–287

```
282 Если (UWorld* World = GetWorld(); World && World->IsGameWorld())
284   Возвращает Super::IsHiddenEd()
286 Возвращает Super::IsHiddenEd() || IsEditing() || HasChildEdit() || ShouldLoadForPacking()
```

<a id="sym-1341301"></a>

## APackedLevelActor::CanEditChange

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 289 · function

```
bool APackedLevelActor::CanEditChange(const FProperty * InProperty) const
```

AST · строки 289–303

```
291 Если (!Super::CanEditChange(InProperty))
293   Возвращает false
297 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(APackedLevelActor, WorldAsset))
299   Возвращает false
302 Возвращает true
```

<a id="sym-1341302"></a>

## APackedLevelActor::GetPackedComponents

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 305 · function

```
void APackedLevelActor::GetPackedComponents(TArray<UActorComponent * > & OutPackedComponents) const
```

AST · строки 305–317

```
307 Объявляет — const TSet<UActorComponent*>& Components = GetComponents();
308 Вызывает OutPackedComponents.Reserve(Components.Num())
310 Перебор — for (UActorComponent* Component : Components)
312   Если (Component && Component->ComponentHasTag(GetPackedComponentTag()))
314     Вызывает OutPackedComponents.Add(Component)
```

<a id="sym-1341303"></a>

## APackedLevelActor::DestroyPackedComponents

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActor.cpp, строка 319 · function

```
void APackedLevelActor::DestroyPackedComponents()
```

AST · строки 319–329

```
321 Вызывает Modify()
322 Объявляет — TArray<UActorComponent*> PackedComponents;
323 Вызывает GetPackedComponents(PackedComponents)
324 Перебор — for (UActorComponent* PackedComponent : PackedComponents)
326   Вызывает PackedComponent->Modify()
327   Вызывает PackedComponent->DestroyComponent()
```

<a id="sym-1341304"></a>

## FPackedLevelActorBuilderContext::FindOrAddCluster

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 42 · function

```
void FPackedLevelActorBuilderContext::FindOrAddCluster(FPackedLevelActorBuilderClusterID && InClusterID,UActorComponent * InComponent)
```

AST · строки 42–50

```
44 Объявляет — TArray<UActorComponent*>& ClusterComponents = Clusters.FindOrAdd(MoveTemp(InClusterID));
45 Если (InComponent)
47   Вызывает ClusterComponents.Add(InComponent)
48   Вызывает PerActorClusteredComponents.FindChecked(InComponent->GetOwner()).Add(InComponent)
```

<a id="sym-1341305"></a>

## FPackedLevelActorBuilderContext::DiscardActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 52 · function

```
void FPackedLevelActorBuilderContext::DiscardActor(AActor * InActor)
```

Передаёт управление ActorDiscards.Add с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ActorDiscards.Add(InActor)
```

<a id="sym-1341306"></a>

## FPackedLevelActorBuilder::FPackedLevelActorBuilder

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 57 · function

```
FPackedLevelActorBuilder::FPackedLevelActorBuilder()
```

AST · строки 57–60

```
58 Инициализирует — : PreviewScene(FPreviewScene::ConstructionValues().SetTransactional(false))
59 Пустое тело функции.
```

<a id="sym-1341307"></a>

## FPackedLevelActorBuilder::GetPackedBPPrefix

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 62 · function

```
const FString & FPackedLevelActorBuilder::GetPackedBPPrefix()
```

Границы Ctags · строки 62–66

```
64 Объявляет — static FString BPPrefix = "BPP_";
65 Возвращает BPPrefix
```

<a id="sym-1341308"></a>

## FPackedLevelActorBuilder::CreatePackedLevelActorBlueprintWithDialog

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 68 · function

```
UBlueprint * FPackedLevelActorBuilder::CreatePackedLevelActorBlueprintWithDialog(TSoftObjectPtr<UBlueprint> InBlueprintAsset,TSoftObjectPtr<UWorld> InWorldAsset,bool bInCompile)
```

AST · строки 68–92

```
70 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
71 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
72 Записывает в SaveAssetDialogConfig.DefaultPath значение FPaths::GetPath(InBlueprintAsset.GetLongPackageName())
73 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InBlueprintAsset.GetAssetName()
74 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
76 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
77 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
79 Если (!SaveObjectPath.IsEmpty())
81   Объявляет — TSoftObjectPtr<UBlueprint> ExistingBPAsset = TSoftObjectPtr<UBlueprint>(FSoftObjectPath(SaveObjectPath));
83   Если (UBlueprint* BP = ExistingBPAsset.LoadSynchronous())
85     Возвращает BP
88   Возвращает CreatePackedLevelActorBlueprint(ExistingBPAsset, InWorldAsset, bInCompile)
91 Возвращает nullptr
```

<a id="sym-1341309"></a>

## FPackedLevelActorBuilder::CreatePackedLevelActorBlueprint

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 94 · function

```
UBlueprint * FPackedLevelActorBuilder::CreatePackedLevelActorBlueprint(TSoftObjectPtr<UBlueprint> InBlueprintAsset,TSoftObjectPtr<UWorld> InWorldAsset,bool bInCompile)
```

AST · строки 94–125

```
96 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
98 Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
99 Записывает в BlueprintFactory->ParentClass значение APackedLevelActor::StaticClass()
100 Записывает в BlueprintFactory->bSkipClassPicker значение true
102 Вызывает FEditorDelegates::OnConfigureNewAssetProperties.Broadcast(BlueprintFactory)
103 Если (BlueprintFactory->ConfigureProperties())
105   Объявляет — FString PackageDir = FPaths::GetPath(InBlueprintAsset.GetLongPackageName());
106   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, PackageDir)
108   Если (UBlueprint* NewBP = Cast<UBlueprint>(AssetTools.CreateAsset(InBlueprintAsset.GetAssetName(), PackageDir, UBlueprint::StaticClass(), BlueprintFactory, FName("Create LevelInstance Blueprint"))))
110     Объявляет — APackedLevelActor* CDO = CastChecked<APackedLevelActor>(NewBP->GeneratedClass->GetDefaultObject());
111     Вызывает CDO->SetWorldAsset(InWorldAsset)
113     Если (bInCompile)
115       Вызывает FKismetEditorUtilities::CompileBlueprint(NewBP, EBlueprintCompileOptions::None)
118     Вызывает AssetTools.SyncBrowserToAssets(TArray<UObject*>{ NewBP })
120     Возвращает NewBP
124 Возвращает nullptr
```

<a id="sym-1341310"></a>

## FPackedLevelActorBuilder::CreateDefaultBuilder

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 127 · function

```
TSharedPtr<FPackedLevelActorBuilder> FPackedLevelActorBuilder::CreateDefaultBuilder()
```

AST · строки 127–147

```
129 Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = MakeShared<FPackedLevelActorBuilder>();
134 Объявляет — UClass* ChaosDebugClass = FindObject<UClass>(nullptr, TEXT("/Script/ChaosSolverEngine.ChaosDebugDrawComponent"));
135 Если (ChaosDebugClass)
137   Вызывает Builder->ClassDiscards.Add(ChaosDebugClass)
141 Вызывает Builder->ClassDiscards.Add(USceneComponent::StaticClass())
143 Вызывает Builder->AddBuilder<FPackedLevelActorRecursiveBuilder>()
144 Вызывает Builder->AddBuilder<FPackedLevelActorISMBuilder>()
146 Возвращает Builder
```

<a id="sym-1341311"></a>

## FPackedLevelActorBuilder::ClusterActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 149 · function

```
void FPackedLevelActorBuilder::ClusterActor(FPackedLevelActorBuilderContext & InContext,AActor * InActor)
```

AST · строки 149–160

```
151 Если (!InContext.ActorDiscards.Contains(InActor))
153   Вызывает InContext.PerActorClusteredComponents.FindOrAdd(InActor)
155   Перебор — for (const auto& Pair : Builders)
157     Вызывает Pair.Value->GetPackClusters(InContext, InActor)
```

<a id="sym-1341312"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 162 · function

```
bool FPackedLevelActorBuilder::PackActor(APackedLevelActor * InPackedLevelActor)
```

Возвращает результат PackActor с аргументами InPackedLevelActor, InPackedLevelActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает PackActor(InPackedLevelActor, InPackedLevelActor)
```

<a id="sym-1341313"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 167 · function

```
bool FPackedLevelActorBuilder::PackActor(APackedLevelActor * InPackedLevelActor,ILevelInstanceInterface * InLevelInstanceToPack)
```

AST · строки 167–171

```
169 Объявляет — FPackedLevelActorBuilderContext Context(InPackedLevelActor, InLevelInstanceToPack, ClassDiscards);
170 Возвращает PackActor(Context)
```

<a id="sym-1341314"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 173 · function

```
bool FPackedLevelActorBuilder::PackActor(FPackedLevelActorBuilderContext & InContext)
```

AST · строки 173–217

```
175 Объявляет — FMessageLog Log("PackedLevelActor");
176 Вызывает Log.Info(FText::Format(LOCTEXT("PackingStarted", "Packing of '{0}' started..."), FText::FromString(InContext.GetPackedLevelActor()->GetWorldAssetPackage())))
178 Вызывает InContext.GetPackedLevelActor()->DestroyPackedComponents()
180 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubystem = InContext.GetPackedLevelActor()->GetLevelInstanceSubsystem();
181 Вызывает check(LevelInstanceSubystem)
183 Объявляет — ULevel* SourceLevel = LevelInstanceSubystem->GetLevelInstanceLevel(InContext.GetLevelInstanceToPack());
184 Если (!SourceLevel)
186   Вызывает Log.Error(FText::Format(LOCTEXT("FailedPackingNoLevel", "Packing of '{0}' failed"), FText::FromString(InContext.GetPackedLevelActor()->GetWorldAssetPackage())))
187   Возвращает false
190 Объявляет — ULevelStreaming* SourceLevelStreaming = ULevelStreaming::FindStreamingLevel(SourceLevel);
191 Объявляет — AWorldSettings* WorldSettings = SourceLevel->GetWorldSettings();
194 Объявляет — FTransform CurrentPivotTransform(SourceLevelStreaming->LevelTransform.GetRelativeTransform(InContext.GetPackedLevelActor()->GetActorTransform()).GetTranslation());
195 Объявляет — FTransform NewPivotTransform(WorldSettings->LevelInstancePivotOffset);
196 Объявляет — FTransform RelativePivotTransform(NewPivotTransform.GetRelativeTransform(CurrentPivotTransform));
198 Вызывает InContext.SetRelativePivotTransform(RelativePivotTransform)
199 Вызывает ClusterActor(InContext, CastChecked<AActor>(InContext.GetLevelInstanceToPack()))
201 Объявляет — TArray<uint32> HashArray;
202 Перебор — for (const auto& Pair : InContext.GetClusters())
204   Объявляет — TUniquePtr<IPackedLevelActorBuilder>& Builder = Builders.FindChecked(Pair.Key.GetBuilderID());
205   Вызывает HashArray.Add(Builder->PackActors(InContext, Pair.Key, Pair.Value))
207 Вызывает HashArray.Sort()
208 Объявляет — FArchiveCrc32 Ar;
211 Объявляет — static FGuid CodeVersionGuid = FGuid(0xE023D897, 0x4F404333, 0xAD604BB9, 0x8CC6B959);
212 Операция — Ar << CodeVersionGuid
213 Операция — Ar << HashArray
214 Вызывает InContext.GetPackedLevelActor()->SetPackedHash(Ar.GetCrc())
215 Вызывает InContext.Report(Log)
216 Возвращает true
```

<a id="sym-1341315"></a>

## FPackedLevelActorBuilderContext::ShouldPackComponent

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 219 · function

```
bool FPackedLevelActorBuilderContext::ShouldPackComponent(UActorComponent * ActorComponent) const
```

AST · строки 219–222

```
221 Возвращает ActorComponent && !ActorComponent->IsVisualizationComponent()
```

<a id="sym-1341316"></a>

## FPackedLevelActorBuilderContext::Report

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 224 · function

```
void FPackedLevelActorBuilderContext::Report(FMessageLog & Log) const
```

AST · строки 224–296

```
226 Объявляет — TSet<UActorComponent*> NotClusteredComponents;
227 Объявляет — uint32 TotalWarningCount = 0;
229 Перебор — for (const auto& Pair : PerActorClusteredComponents)
231   Объявляет — AActor* Actor = Pair.Key;
232   Объявляет — const TSet<UActorComponent*>& ClusteredComponents = Pair.Value;
234   Если (ActorDiscards.Contains(Actor))
236     Вызывает Log.Info(FText::Format(LOCTEXT("ActorDiscard", "Actor '{0}' ignored (Actor Discard)"), FText::FromString(Actor->GetPathName())))
237     Переходит к следующей итерации — continue;
240   Если (Actor->GetClass()->HasAnyClassFlags(CLASS_Transient))
242     Вызывает Log.Info(FText::Format(LOCTEXT("ActorTransientClassDiscard", "Actor '{0}' of type '{1}' ignored (Transient Class Discard)"), FText::FromString(Actor->GetPathName()), FText::FromString(Actor->GetClass()->GetPathName())))
243     Переходит к следующей итерации — continue;
247   Если (ClassDiscards.Contains(Actor->GetClass()))
249     Вызывает Log.Info(FText::Format(LOCTEXT("ActorClassDiscard", "Actor '{0}' of type '{1}' ignored (Class Discard)"), FText::FromString(Actor->GetPathName()), FText::FromString(Actor->GetClass()->GetPathName())))
250     Переходит к следующей итерации — continue;
253   Записывает в NotClusteredComponents значение Actor->GetComponents().Difference(ClusteredComponents)
254   Объявляет — uint32 WarningCount = 0;
255   Перебор — for (UActorComponent* Component : NotClusteredComponents)
257     Если (!ShouldPackComponent(Component))
259       Переходит к следующей итерации — continue;
262     Если (ClassDiscards.Contains(Component->GetClass()))
264       Вызывает Log.Info(FText::Format(LOCTEXT("ComponentClassDiscard", "Component '{0}' of type '{1}' ignored (Class Discard)"), FText::FromString(Component->GetPathName()), FText::FromString(Component->GetClass()->GetPathName())))
265       Переходит к следующей итерации — continue;
268     Если (Actor->GetClass()->HasAnyClassFlags(CLASS_Transient))
270       Вызывает Log.Info(FText::Format(LOCTEXT("ComopnentTransientClassDiscard", "Component '{0}' of type '{1}' ignored (Transient Class Discard)"), FText::FromString(Component->GetPathName()), FText::FromString(Component->GetClass()->GetPathName())))
271       Переходит к следующей итерации — continue;
274     Операция — WarningCount++
276     Вызывает Log.Warning(FText::Format(LOCTEXT("ComponentNotPacked", "Component '{0}' was not packed"), FText::FromString(Component->GetPathName())))
279   Если (WarningCount)
281     Вызывает Log.Warning(FText::Format(LOCTEXT("ActorNotPacked", "Actor '{0}' was not packed completely ({1} warning(s))"), FText::FromString(Actor->GetPathName()), FText::AsNumber(WarningCount)))
283   Иначе
285     Вызывает Log.Info(FText::Format(LOCTEXT("ActorPacked", "Actor '{0}' packed successfully"), FText::FromString(Actor->GetPathName())))
287   Обновляет TotalWarningCount операцией += с WarningCount
290 Если (TotalWarningCount)
292   Вызывает Log.Warning(LOCTEXT("WarningsReported", "Warnings have been reported. Consider using a regular ALevelInstance instead."))
293   Вызывает Log.Open()
295 Вызывает Log.Info(FText::Format(LOCTEXT("PackCompleted", "Packing '{0}' completed with {1} warning(s)"), FText::FromString(PackedLevelActor->GetWorldAssetPackage()), FText::AsNumber(TotalWarningCount)))
```

<a id="sym-1341317"></a>

## FPackedLevelActorBuilder::CreateTransientLevelInstanceForPacking

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 298 · function

```
ALevelInstance * FPackedLevelActorBuilder::CreateTransientLevelInstanceForPacking(TSoftObjectPtr<UWorld> InWorldAsset,const FVector & InLocation,const FRotator & InRotator,const FWorldPartitionActorFilter & InFilter)
```

AST · строки 298–323

```
301 Объявляет — FActorSpawnParameters SpawnParams;
302 Записывает в SpawnParams.bCreateActorPackage значение false
303 Записывает в SpawnParams.bHideFromSceneOutliner значение true
304 Записывает в SpawnParams.bNoFail значение true
305 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
307 Объявляет — UWorld* World = PreviewScene.GetWorld();
308 Записывает в SpawnParams.OverrideLevel значение World->PersistentLevel
312 Объявляет — const FGuid PackingActorGuid(0x626EAF37, 0x1F7E47B9, 0x8C4788DC, 0x85F52822);
313 Записывает в SpawnParams.OverrideActorGuid значение PackingActorGuid
314 Объявляет — APackedLevelActor* LevelInstance = World->SpawnActor<APackedLevelActor>(InLocation, InRotator, SpawnParams);
315 Вызывает LevelInstance->SetFilter(InFilter, false)
316 Вызывает LevelInstance->SetShouldLoadForPacking(true)
317 Вызывает LevelInstance->SetWorldAsset(InWorldAsset)
320 Вызывает LevelInstance->GetLevelInstanceSubsystem()->BlockLoadLevelInstance(LevelInstance)
322 Возвращает LevelInstance
```

<a id="sym-1341318"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 325 · function

```
bool FPackedLevelActorBuilder::PackActor(APackedLevelActor * InActor,TSoftObjectPtr<UWorld> InWorldAsset)
```

AST с фрагментами · строки 325–334

```
327 Объявляет — ALevelInstance* TransientLevelInstance = CreateTransientLevelInstanceForPacking(InWorldAsset, InActor->GetActorLocation(), InActor->GetActorRotation(), InActor->GetFilter());
328 Операция — ON_SCOPE_EXIT { TransientLevelInstance->GetWorld()->DestroyActor(TransientLevelInstance); }
333 Возвращает PackActor(InActor, TransientLevelInstance)
```

<a id="sym-1341319"></a>

## FPackedLevelActorBuilder::UpdateBlueprint

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 336 · function

```
void FPackedLevelActorBuilder::UpdateBlueprint(UBlueprint * Blueprint,bool bCheckoutAndSave)
```

AST · строки 336–342

```
338 Объявляет — APackedLevelActor* CDO = CastChecked<APackedLevelActor>(Blueprint->GeneratedClass->GetDefaultObject());
339 Вызывает check(CDO)
341 Вызывает CreateOrUpdateBlueprint(CDO->GetWorldAsset(), Blueprint, bCheckoutAndSave, /*bPromptForSave=*/false)
```

<a id="sym-1341320"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprint

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 344 · function

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprint(TSoftObjectPtr<UWorld> InWorldAsset,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

AST · строки 344–365

```
346 Объявляет — bool bResult = true;
349 Объявляет — FWorldPartitionActorFilter Filter;
350 Если (!InBlueprintAsset.IsNull())
352   Если (UBlueprint* BP = InBlueprintAsset.LoadSynchronous())
354     Записывает в Filter значение CastChecked<APackedLevelActor>(BP->GeneratedClass->GetDefaultObject())->GetFilter()
358 Объявляет — ALevelInstance* TransientLevelInstance = CreateTransientLevelInstanceForPacking(InWorldAsset, FVector::ZeroVector, FRotator::ZeroRotator, Filter);
360 Записывает в bResult значение CreateOrUpdateBlueprintFromUnpacked(TransientLevelInstance, InBlueprintAsset, bCheckoutAndSave, bPromptForSave)
362 Вызывает TransientLevelInstance->GetWorld()->DestroyActor(TransientLevelInstance)
364 Возвращает bResult
```

<a id="sym-1341321"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprint

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 367 · function

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprint(ILevelInstanceInterface * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

AST · строки 367–375

```
369 Если (APackedLevelActor* PackedLevelActor = Cast<APackedLevelActor>(InLevelInstance))
371   Возвращает CreateOrUpdateBlueprintFromPacked(PackedLevelActor, InBlueprintAsset, bCheckoutAndSave, bPromptForSave)
374 Возвращает CreateOrUpdateBlueprintFromUnpacked(InLevelInstance, InBlueprintAsset, bCheckoutAndSave, bPromptForSave)
```

<a id="sym-1341322"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromUnpacked

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 377 · function

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromUnpacked(ILevelInstanceInterface * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

AST с фрагментами · строки 377–409

```
379 Объявляет — bool bResult = true;
380 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(InLevelInstance);
383 Объявляет — FActorSpawnParameters SpawnParams;
384 Записывает в SpawnParams.bCreateActorPackage значение false
385 Записывает в SpawnParams.bHideFromSceneOutliner значение true
386 Записывает в SpawnParams.bNoFail значение true
387 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
388 Обновляет SpawnParams.ObjectFlags операцией &= с ~RF_Transactional
390 Объявляет — UWorld* World = PreviewScene.GetWorld();
391 Записывает в SpawnParams.OverrideLevel значение World->PersistentLevel
393 Объявляет — APackedLevelActor* PackedLevelActor = World->SpawnActor<APackedLevelActor>(LevelInstanceActor->GetActorLocation(), LevelInstanceActor->GetActorRotation(), SpawnParams);
394 Вызывает PackedLevelActor->SetFilter(InLevelInstance->GetFilter(), false)
395 Вызывает PackedLevelActor->SetWorldAsset(InLevelInstance->GetWorldAsset())
396 Операция — ON_SCOPE_EXIT { LevelInstanceActor->GetWorld()->DestroyActor(PackedLevelActor); }
401 Если (!PackActor(PackedLevelActor, InLevelInstance))
403   Возвращает false
406 Обновляет bResult операцией &= с CreateOrUpdateBlueprintFromPacked(PackedLevelActor, InBlueprintAsset, bCheckoutAndSave, bPromptForSave)
408 Возвращает bResult
```

<a id="sym-1341323"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromPacked

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorBuilder.cpp, строка 411 · function

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromPacked(APackedLevelActor * InActor,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptToSave)
```

AST · строки 411–536

```
413 Если (GEditor->Trans)
415   Вызывает GEditor->Trans->Reset(LOCTEXT("BlueprintPacking", "Blueprint Packing"))
418 Объявляет — UBlueprint* BP = nullptr;
419 Если (!InBlueprintAsset.IsNull())
421   Записывает в BP значение InBlueprintAsset.LoadSynchronous()
424 Если (!BP)
426   Объявляет — int32 LastSlashIndex = 0;
427   Объявляет — FString LongPackageName = InActor->GetWorldAsset().GetLongPackageName();
428   Вызывает LongPackageName.FindLastChar('/', LastSlashIndex)
430   Объявляет — FString PackagePath = LongPackageName.Mid(0, LastSlashIndex == INDEX_NONE ? MAX_int32 : LastSlashIndex);
431   Объявляет — FString AssetName = GetPackedBPPrefix() + InActor->GetWorldAsset().GetAssetName();
432   Объявляет — const bool bCompile = false;
434   Объявляет — FString AssetPath = PackagePath + AssetName + "." + AssetName;
435   Записывает в BP значение CreatePackedLevelActorBlueprintWithDialog(TSoftObjectPtr<UBlueprint>(FSoftObjectPath(AssetPath)), InActor->GetWorldAsset(), bCompile)
438 Если (!BP || !BP->SimpleConstructionScript)
440   Возвращает false
444 Объявляет — FMessageLog Log("PackedLevelActor");
445 Объявляет — uint32 PackedHash = CastChecked<APackedLevelActor>(BP->GeneratedClass->GetDefaultObject())->GetPackedHash();
446 Если (PackedHash != 0 && PackedHash == InActor->GetPackedHash())
448   Вызывает Log.Info(FText::Format(LOCTEXT("PackedBlueprintUpToDate", "Packed Blueprint '{0}' already up to date"), FText::FromString(InBlueprintAsset.ToString())))
449   Возвращает true
452 Вызывает BP->Modify()
454 Объявляет — TArray<USCS_Node*> AllNodes = BP->SimpleConstructionScript->GetAllNodes();
455 Перебор — for (USCS_Node* Node : AllNodes)
457   Вызывает BP->SimpleConstructionScript->RemoveNodeAndPromoteChildren(Node)
459 Вызывает FKismetEditorUtilities::GenerateBlueprintSkeleton(BP,true)
462 Записывает в BP->bRunConstructionScriptOnDrag значение false
465 Объявляет — FGuid NewVersion = FGuid::NewGuid();
466 Объявляет — APackedLevelActor* CDO = CastChecked<APackedLevelActor>(BP->GeneratedClass->GetDefaultObject());
469 Объявляет — FKismetEditorUtilities::FAddComponentsToBlueprintParams AddCompToBPParams;
470 Записывает в AddCompToBPParams.HarvestMode значение FKismetEditorUtilities::EAddComponentToBPHarvestMode::None
471 Записывает в AddCompToBPParams.bKeepMobility значение true
474 Объявляет — TArray<UActorComponent*> PackedComponents;
475 Вызывает InActor->GetPackedComponents(PackedComponents)
477 Перебор — for (UActorComponent* PackedComponent : PackedComponents)
480   Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(PackedComponent))
482     Записывает в ISMComponent->bInheritPerInstanceData значение true
487   Записывает в PackedComponent->bEditableWhenInherited значение false
490 Вызывает FKismetEditorUtilities::AddComponentsToBlueprint(BP, PackedComponents, AddCompToBPParams)
492 Если (UBlueprint* GeneratedBy = Cast<UBlueprint>(InActor->GetClass()->ClassGeneratedBy))
494   Вызывает InActor->DestroyPackedComponents()
498 Объявляет — TArray<UObject*> ObjectsOfClass;
499 Вызывает GetObjectsOfClass(BP->GeneratedClass, ObjectsOfClass, true, RF_NoFlags, EInternalObjectFlags::Garbage)
500 Перебор — for (UObject* ObjectOfClass : ObjectsOfClass)
502   Объявляет — const bool bWasDirty = ObjectOfClass->GetPackage()->IsDirty();
504   Объявляет — APackedLevelActor* PackedLevelActor = CastChecked<APackedLevelActor>(ObjectOfClass);
506   Вызывает PackedLevelActor->Modify(false)
507   Вызывает PackedLevelActor->SetWorldAsset(InActor->GetWorldAsset())
508   Вызывает PackedLevelActor->SetFilter(InActor->GetFilter(), false)
509   Вызывает PackedLevelActor->SetPackedVersion(NewVersion)
510   Вызывает PackedLevelActor->SetPackedHash(InActor->GetPackedHash())
512   Объявляет — USceneComponent* Root = PackedLevelActor->GetRootComponent();
513   Вызывает Root->SetMobility(InActor->GetRootComponent()->Mobility)
515   Если (!bWasDirty && ObjectOfClass->GetPackage()->IsDirty())
517     Вызывает ObjectOfClass->GetPackage()->SetDirtyFlag(false)
523 Вызывает FKismetEditorUtilities::CompileBlueprint(BP, EBlueprintCompileOptions::SkipGarbageCollection)
524 Вызывает Log.Info(FText::Format(LOCTEXT("PackedBlueprintUpdated", "Updated Packed Blueprint '{0}'"), FText::FromString(InBlueprintAsset.ToString())))
526 Если (bCheckoutAndSave)
528   Объявляет — const bool bCheckDirty = false;
529   Объявляет — TArray<UPackage*> OutFailedPackages;
530   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ BP->GetPackage() }, bCheckDirty, bPromptToSave, &OutFailedPackages)
532   Возвращает !OutFailedPackages.Num()
535 Возвращает true
```

<a id="sym-1341324"></a>

## FPackedLevelActorISMBuilder::GetID

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 21 · function

```
FPackedLevelActorBuilderID FPackedLevelActorISMBuilder::GetID() const
```

AST · строки 21–24

```
23 Возвращает BuilderID
```

<a id="sym-1341325"></a>

## FPackedLevelActorISMBuilder::GetPackClusters

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 26 · function

```
void FPackedLevelActorISMBuilder::GetPackClusters(FPackedLevelActorBuilderContext & InContext,AActor * InActor) const
```

AST · строки 26–49

```
29 Если (APackedLevelActor* PackedLevelActor = Cast<APackedLevelActor>(InActor))
31   Если (PackedLevelActor->ShouldLoadForPacking())
33     Завершает вызов без значения
37 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
38 Вызывает InActor->GetComponents(StaticMeshComponents)
40 Перебор — for(UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
42   Если (InContext.ShouldPackComponent(StaticMeshComponent))
44     Объявляет — FPackedLevelActorBuilderClusterID ClusterID(MakeUnique<FPackedLevelActorISMBuilderCluster>(GetID(), StaticMeshComponent));
46     Вызывает InContext.FindOrAddCluster(MoveTemp(ClusterID), StaticMeshComponent)
```

<a id="sym-1341326"></a>

## FPackedLevelActorISMBuilder::PackActors

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 51 · function

```
uint32 FPackedLevelActorISMBuilder::PackActors(FPackedLevelActorBuilderContext & InContext,const FPackedLevelActorBuilderClusterID & InClusterID,const TArray<UActorComponent * > & InComponents) const
```

AST · строки 51–92

```
53 Вызывает check(InClusterID.GetBuilderID() == GetID())
54 Объявляет — APackedLevelActor* PackingActor = InContext.GetPackedLevelActor();
55 Объявляет — FTransform ActorTransform = PackingActor->GetActorTransform();
57 Объявляет — FPackedLevelActorISMBuilderCluster* ISMCluster = (FPackedLevelActorISMBuilderCluster*)InClusterID.GetData();
58 Вызывает check(ISMCluster)
60 Объявляет — FISMComponentBatcher ISMComponentBatcher;
61 Объявляет — TArray<UActorComponent*> Components(InComponents);
64 Вызывает Components.Sort([](const UActorComponent& LHS, const UActorComponent& RHS) { return LHS.GetPathName() < RHS.GetPathName(); })
69 Вызывает ISMComponentBatcher.Append(Components, [&ActorTransform, &InContext](const FTransform& InTransform) { return InTransform.GetRelativeTransform(ActorTransform) * InContext.GetRelativePivotTransform() * ActorTransform; })
71 Объявляет — TSubclassOf<UInstancedStaticMeshComponent> ComponentClass = UInstancedStaticMeshComponent::StaticClass();
72 Если (ISMComponentBatcher.GetNumInstances() > 1 && ISMCluster->ISMDescriptor.StaticMesh && !ISMCluster->ISMDescriptor.StaticMesh->IsNaniteEnabled())
75   Записывает в ComponentClass значение UHierarchicalInstancedStaticMeshComponent::StaticClass()
78 Объявляет — UInstancedStaticMeshComponent* PackComponent = PackingActor->AddPackedComponent<UInstancedStaticMeshComponent>(ComponentClass);
79 Вызывает PackComponent->AttachToComponent(PackingActor->GetRootComponent(), FAttachmentTransformRules::SnapToTargetIncludingScale)
82 Вызывает ISMCluster->ISMDescriptor.InitComponent(PackComponent)
85 Вызывает ISMComponentBatcher.InitComponent(PackComponent)
87 Вызывает PackComponent->RegisterComponent()
89 Объявляет — uint32 Hash = FCrc::StrCrc32(*ComponentClass->GetPathName(), 0);
90 Записывает в Hash значение HashCombine(Hash, HashCombine(InClusterID.GetHash(), ISMComponentBatcher.GetHash()))
91 Возвращает Hash
```

<a id="sym-1341327"></a>

## FPackedLevelActorISMBuilder::PackActors::__anonbea1eb890102

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 65 · function

```
FPackedLevelActorISMBuilder::PackActors::__anonbea1eb890102(const UActorComponent& LHS, const UActorComponent& RHS)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает LHS.GetPathName() < RHS.GetPathName()
```

<a id="sym-1341328"></a>

## FPackedLevelActorISMBuilder::PackActors::__anonbea1eb890202

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 69 · function

```
FPackedLevelActorISMBuilder::PackActors::__anonbea1eb890202(const FTransform& InTransform)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [&ActorTransform, &InContext]
69 Возвращает InTransform.GetRelativeTransform(ActorTransform) * InContext.GetRelativePivotTransform() * ActorTransform
```

<a id="sym-1341329"></a>

## FPackedLevelActorISMBuilderCluster::FPackedLevelActorISMBuilderCluster

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 94 · function

```
FPackedLevelActorISMBuilderCluster::FPackedLevelActorISMBuilderCluster(FPackedLevelActorBuilderID InBuilderID,UStaticMeshComponent * InComponent)
```

AST · строки 94–104

```
95 Инициализирует — : FPackedLevelActorBuilderCluster(InBuilderID)
97 Вызывает ISMDescriptor.InitFrom(InComponent, /** bInitBodyInstance= */ false)
99 Записывает в ISMDescriptor.ComponentClass значение nullptr
101 Обновляет ISMDescriptor.bHiddenInGame операцией |= с InComponent->GetOwner()->IsHidden()
102 Вызывает ISMDescriptor.BodyInstance.CopyRuntimeBodyInstancePropertiesFrom(&InComponent->BodyInstance)
103 Вызывает ISMDescriptor.ComputeHash()
```

<a id="sym-1341330"></a>

## FPackedLevelActorISMBuilderCluster::ComputeHash

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 106 · function

```
uint32 FPackedLevelActorISMBuilderCluster::ComputeHash() const
```

AST · строки 106–109

```
108 Возвращает HashCombine(FPackedLevelActorBuilderCluster::ComputeHash(), ISMDescriptor.Hash)
```

<a id="sym-1341331"></a>

## FPackedLevelActorISMBuilderCluster::Equals

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.cpp, строка 111 · function

```
bool FPackedLevelActorISMBuilderCluster::Equals(const FPackedLevelActorBuilderCluster & InOther) const
```

AST · строки 111–120

```
113 Если (!FPackedLevelActorBuilderCluster::Equals(InOther))
115   Возвращает false
118 Объявляет — const FPackedLevelActorISMBuilderCluster& ISMOther = (const FPackedLevelActorISMBuilderCluster&)InOther;
119 Возвращает ISMDescriptor == ISMOther.ISMDescriptor
```

<a id="sym-1341332"></a>

## FPackedLevelActorISMBuilder::FPackedLevelActorISMBuilder

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 16 · function

```
FPackedLevelActorISMBuilder::FPackedLevelActorISMBuilder(FPackedLevelActorBuilder & InOwner)
```

AST · строки 16–17

```
17 Инициализирует — : IPackedLevelActorBuilder(InOwner)
17 Пустое тело функции.
```

<a id="sym-1341333"></a>

## FPackedLevelActorISMBuilder::GetID

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 21 · prototype

```
FPackedLevelActorBuilderID FPackedLevelActorISMBuilder::GetID() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341324)

<a id="sym-1341334"></a>

## FPackedLevelActorISMBuilder::GetPackClusters

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 22 · prototype

```
void FPackedLevelActorISMBuilder::GetPackClusters(FPackedLevelActorBuilderContext & InContext,AActor * InActor) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341325)

<a id="sym-1341335"></a>

## FPackedLevelActorISMBuilder::PackActors

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 23 · prototype

```
uint32 FPackedLevelActorISMBuilder::PackActors(FPackedLevelActorBuilderContext & InContext,const FPackedLevelActorBuilderClusterID & InClusterID,const TArray<UActorComponent * > & InComponents) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341326)

<a id="sym-1341336"></a>

## FPackedLevelActorISMBuilderCluster::FPackedLevelActorISMBuilderCluster

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 29 · prototype

```
FPackedLevelActorISMBuilderCluster::FPackedLevelActorISMBuilderCluster(FPackedLevelActorBuilderID InBuilderID,UStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341329)

<a id="sym-1341337"></a>

## FPackedLevelActorISMBuilderCluster::Equals

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 31 · prototype

```
bool FPackedLevelActorISMBuilderCluster::Equals(const FPackedLevelActorBuilderCluster & InOther) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341331)

<a id="sym-1341338"></a>

## FPackedLevelActorISMBuilderCluster::ComputeHash

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorISMBuilder.h, строка 32 · prototype

```
uint32 FPackedLevelActorISMBuilderCluster::ComputeHash() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341330)

<a id="sym-1341339"></a>

## FPackedLevelActorRecursiveBuilder::GetID

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorRecursiveBuilder.cpp, строка 20 · function

```
FPackedLevelActorBuilderID FPackedLevelActorRecursiveBuilder::GetID() const
```

AST · строки 20–23

```
22 Возвращает BuilderID
```

<a id="sym-1341340"></a>

## FPackedLevelActorRecursiveBuilder::GetPackClusters

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorRecursiveBuilder.cpp, строка 25 · function

```
void FPackedLevelActorRecursiveBuilder::GetPackClusters(FPackedLevelActorBuilderContext & InContext,AActor * InActor) const
```

AST · строки 25–54

```
27 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActor))
30   Вызывает InContext.DiscardActor(InActor)
32   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = LevelInstance->GetLevelInstanceSubsystem();
33   Вызывает check(LevelInstanceSubsystem)
34   Если (ULevel* Level = LevelInstanceSubsystem->GetLevelInstanceLevel(LevelInstance))
36     Перебор — for (AActor* LevelActor : Level->Actors)
38       Если (LevelActor)
40         Если (LevelActor == Level->GetDefaultBrush() || LevelActor == Level->GetWorldSettings() || LevelActor->IsMainWorldOnly())
44           Вызывает InContext.DiscardActor(LevelActor)
46         Иначе
48           Вызывает Owner.ClusterActor(InContext, LevelActor)
```

<a id="sym-1341341"></a>

## FPackedLevelActorRecursiveBuilder::FPackedLevelActorRecursiveBuilder

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorRecursiveBuilder.h, строка 15 · function

```
FPackedLevelActorRecursiveBuilder::FPackedLevelActorRecursiveBuilder(FPackedLevelActorBuilder & InOwner)
```

AST · строки 15–16

```
16 Инициализирует — : IPackedLevelActorBuilder(InOwner)
16 Пустое тело функции.
```

<a id="sym-1341342"></a>

## FPackedLevelActorRecursiveBuilder::GetID

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorRecursiveBuilder.h, строка 20 · prototype

```
FPackedLevelActorBuilderID FPackedLevelActorRecursiveBuilder::GetID() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341339)

<a id="sym-1341343"></a>

## FPackedLevelActorRecursiveBuilder::GetPackClusters

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorRecursiveBuilder.h, строка 21 · prototype

```
void FPackedLevelActorRecursiveBuilder::GetPackClusters(FPackedLevelActorBuilderContext & InContext,AActor * InActor) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341340)

<a id="sym-1341344"></a>

## FPackedLevelActorRecursiveBuilder::PackActors

Source/Runtime/Engine/Private/PackedLevelActor/PackedLevelActorRecursiveBuilder.h, строка 22 · function

```
uint32 FPackedLevelActorRecursiveBuilder::PackActors(FPackedLevelActorBuilderContext & InContext,const FPackedLevelActorBuilderClusterID & InClusterID,const TArray<UActorComponent * > & InComponents) const
```

AST · строки 22–22

```
22 Возвращает 0
```

<a id="sym-1341345"></a>

## UEngineHandlerComponentFactory::UEngineHandlerComponentFactory

Source/Runtime/Engine/Private/PacketHandlers/EngineHandlerComponentFactory.cpp, строка 12 · function

```
UEngineHandlerComponentFactory::UEngineHandlerComponentFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1341346"></a>

## UEngineHandlerComponentFactory::CreateComponentInstance

Source/Runtime/Engine/Private/PacketHandlers/EngineHandlerComponentFactory.cpp, строка 17 · function

```
TSharedPtr<HandlerComponent> UEngineHandlerComponentFactory::CreateComponentInstance(FString & Options)
```

AST · строки 17–25

```
19 Если (Options == TEXT("StatelessConnectHandlerComponent"))
21   Возвращает MakeShareable(new StatelessConnectHandlerComponent)
24 Возвращает nullptr
```

<a id="sym-1341347"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogHandshake)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1341348"></a>

## UE::Net::LexToString

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 338 · function

```
const TCHAR * UE::Net::LexToString(EHandshakePacketType PacketType)
```

AST · строки 338–355

```
340 Операция — static_assert(EHandshakePacketType::Last == EHandshakePacketType::VersionUpgrade && static_cast<uint8>(EHandshakePacketType::VersionUpgrade) == 6, "Add new EHandshakePacketType entries to LexToString.");
343 Выбор ветви — switch (PacketType)
345   Ветка EHandshakePacketType::InitialPacket
345     Возвращает TEXT("InitialPacket")
346   Ветка EHandshakePacketType::Challenge
346     Возвращает TEXT("Challenge")
347   Ветка EHandshakePacketType::Response
347     Возвращает TEXT("Response")
348   Ветка EHandshakePacketType::Ack
348     Возвращает TEXT("Ack")
349   Ветка EHandshakePacketType::RestartHandshake
349     Возвращает TEXT("RestartHandshake")
350   Ветка EHandshakePacketType::RestartResponse
350     Возвращает TEXT("RestartResponse")
351   Ветка EHandshakePacketType::VersionUpgrade
351     Возвращает TEXT("VersionUpgrade")
354 Возвращает TEXT("Unknown")
```

<a id="sym-1341349"></a>

## UE::Net::FStatelessHandshakeFailureInfo::FStatelessHandshakeFailureInfo

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 362 · function

```
UE::Net::FStatelessHandshakeFailureInfo::FStatelessHandshakeFailureInfo()
```

AST · строки 362–365

```
363 Инициализирует — : RemoteNetworkFeatures(EEngineNetworkRuntimeFeatures::None)
364 Пустое тело функции.
```

<a id="sym-1341350"></a>

## StatelessConnectHandlerComponent::FCommonSendToClientParams::FCommonSendToClientParams

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 373 · function

```
StatelessConnectHandlerComponent::FCommonSendToClientParams::FCommonSendToClientParams(const TSharedPtr<const FInternetAddr> & InClientAddress,EHandshakeVersion InHandshakeVersion,uint32 InClientID)
```

Границы Ctags · строки 373–379

```
378 Пустое тело функции.
```

<a id="sym-1341351"></a>

## StatelessConnectHandlerComponent::FParsedHandshakeData::FParsedHandshakeData

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 381 · function

```
StatelessConnectHandlerComponent::FParsedHandshakeData::FParsedHandshakeData()
```

Границы Ctags · строки 381–384

```
383 Пустое тело функции.
```

<a id="sym-1341352"></a>

## StatelessConnectHandlerComponent::StatelessConnectHandlerComponent

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 386 · function

```
StatelessConnectHandlerComponent::StatelessConnectHandlerComponent()
```

AST · строки 386–446

```
387 Инициализирует — : HandlerComponent(FName("StatelessConnectHandlerComponent")) , Driver(nullptr) , HandshakeSecret() , ActiveSecret(255) , LastSecretUpdateTimestamp(0.0) , LastChallengeSuccessAddress(nullptr) , LastServerSequence(0) , LastClientSequence(0) , MinClientHandshakeVersion(static_cast<EHandshakeVersion>(UE::Net::CurrentHandshakeVersion)) , LastClientSendTimestamp(UE::Net::UninitializedLastClientSendTimestamp) , LastChallengeTimestamp(0.0) , LastRestartPacketTimestamp(0.0) , LastSecretId(0) , LastTimestamp(0.0) , LastCookie() , bRestartedHandshake(false) , AuthorisedCookie() , MagicHeader() , LastRemoteHandshakeVersion(static_cast<EHandshakeVersion>(UE::Net::CurrentHandshakeVersion))
407 Вызывает SetActive(true)
409 Записывает в bRequiresHandshake значение true
411 Объявляет — FString MagicHeaderStr = CVarNetMagicHeader.GetValueOnAnyThread();
413 Если (!MagicHeaderStr.IsEmpty())
415   Объявляет — int32 HeaderStrLen = MagicHeaderStr.Len();
417   Если (HeaderStrLen <= 32)
419     Объявляет — bool bValidBinaryStr = true;
421     Цикл — for (int32 i=0; i<MagicHeaderStr.Len() && bValidBinaryStr; i++)
423       Объявляет — const TCHAR& CurChar = MagicHeaderStr[i];
425       Записывает в bValidBinaryStr значение CurChar == '0' || CurChar == '1'
427       Вызывает MagicHeader.Add(CurChar != '0')
430     Если (bValidBinaryStr)
432       Записывает в MagicHeaderUint значение *static_cast<uint32*>(MagicHeader.GetData())
434     Иначе
436       Вызывает UE_LOGF(LogHandshake, Error, "CVar net.MagicHeader must be a binary string, containing only 1's and 0's, e.g.: 00010101. Current string: %ls", *MagicHeaderStr)
438       Вызывает MagicHeader.Empty()
441   Иначе
443     Вызывает UE_LOGF(LogHandshake, Error, "CVar net.MagicHeader is too long (%i), maximum size is 32 bits: %ls", MagicHeaderStr.Len(), *MagicHeaderStr)
```

<a id="sym-1341353"></a>

## StatelessConnectHandlerComponent::CountBytes

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 448 · function

```
void StatelessConnectHandlerComponent::CountBytes(FArchive & Ar) const
```

AST · строки 448–458

```
450 Вызывает HandlerComponent::CountBytes(Ar)
452 Объявляет — const SIZE_T SizeOfThis = sizeof(*this) - sizeof(HandlerComponent);
454 Цикл — for (int32 i = 0; i < SECRET_COUNT; ++i)
456   Вызывает HandshakeSecret[i].CountBytes(Ar)
```

<a id="sym-1341354"></a>

## StatelessConnectHandlerComponent::NotifyHandshakeBegin

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 460 · function

```
void StatelessConnectHandlerComponent::NotifyHandshakeBegin()
```

AST · строки 460–465

```
462 Объявляет — using namespace UE::Net;
464 Вызывает SendInitialPacket(static_cast<EHandshakeVersion>(CurrentHandshakeVersion))
```

<a id="sym-1341355"></a>

## StatelessConnectHandlerComponent::SendInitialPacket

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 467 · function

```
void StatelessConnectHandlerComponent::SendInitialPacket(EHandshakeVersion HandshakeVersion)
```

AST · строки 467–498

```
469 Объявляет — using namespace UE::Net;
471 Если (Handler->Mode == UE::Handler::Mode::Client)
473   Объявляет — UNetConnection* ServerConn = (Driver != nullptr ? ToRawPtr(Driver->ServerConnection) : nullptr);
475   Если (ServerConn != nullptr)
477     Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits(HANDSHAKE_PACKET_SIZE_BITS, HandshakeVersion);
478     Объявляет — FBitWriter InitialPacket(AdjustedSize + (BaseRandomDataLengthBytes * 8) + 1 /* Termination bit */);
480     Вызывает BeginHandshakePacket(InitialPacket, EHandshakePacketType::InitialPacket, HandshakeVersion, SentHandshakePacketCount, CachedClientID, (bRestartedHandshake ? EHandshakePacketModifier::RestartHandshake : EHandshakePacketModifier::None))
483     Объявляет — uint8 SecretIdPad = 0;
484     Объявляет — uint8 PacketSizeFiller[28];
486     Вызывает InitialPacket.WriteBit(SecretIdPad)
488     Вызывает FMemory::Memzero(PacketSizeFiller, UE_ARRAY_COUNT(PacketSizeFiller))
489     Вызывает InitialPacket.Serialize(PacketSizeFiller, UE_ARRAY_COUNT(PacketSizeFiller))
491     Вызывает SendToServer(HandshakeVersion, EHandshakePacketType::InitialPacket, InitialPacket)
493   Иначе
495     Вызывает UE_LOGF(LogHandshake, Error, "Tried to send handshake connect packet without a server connection.")
```

<a id="sym-1341356"></a>

## StatelessConnectHandlerComponent::SendConnectChallenge

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 500 · function

```
void StatelessConnectHandlerComponent::SendConnectChallenge(FCommonSendToClientParams CommonParams,uint8 ClientSentHandshakePacketCount)
```

AST · строки 500–532

```
502 Объявляет — using namespace UE::Net;
504 Если (Driver != nullptr)
506   Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits(HANDSHAKE_PACKET_SIZE_BITS, CommonParams.HandshakeVersion);
507   Объявляет — FBitWriter ChallengePacket(AdjustedSize + (BaseRandomDataLengthBytes * 8) + 1 /* Termination bit */);
509   Вызывает BeginHandshakePacket(ChallengePacket, EHandshakePacketType::Challenge, CommonParams.HandshakeVersion, ClientSentHandshakePacketCount, CommonParams.ClientID)
512   Объявляет — double Timestamp = Driver->GetElapsedTime();
513   Объявляет — uint8 Cookie[COOKIE_BYTE_SIZE];
515   Вызывает GenerateCookie(CommonParams.ClientAddress, ActiveSecret, Timestamp, Cookie)
517   Вызывает ChallengePacket.WriteBit(ActiveSecret)
519   Операция — ChallengePacket << Timestamp
521   Вызывает ChallengePacket.Serialize(Cookie, UE_ARRAY_COUNT(Cookie))
523   Ветка препроцессора — #if !UE_BUILD_SHIPPING
524     Объявляет — FDDoSDetection* DDoS = Handler->GetDDoS();
526     Вызывает UE_CLOGF((DDoS == nullptr || !DDoS->CheckLogRestrictions()), LogHandshake, Log, "SendConnectChallenge. Timestamp: %f, Cookie: %ls", Timestamp, *FString::FromBlob(Cookie, UE_ARRAY_COUNT(Cookie)))
530   Вызывает SendToClient(CommonParams, EHandshakePacketType::Challenge, ChallengePacket)
```

<a id="sym-1341357"></a>

## StatelessConnectHandlerComponent::SendChallengeResponse

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 534 · function

```
void StatelessConnectHandlerComponent::SendChallengeResponse(EHandshakeVersion HandshakeVersion,uint8 InSecretId,double InTimestamp,uint8 InCookie[COOKIE_BYTE_SIZE])
```

AST · строки 534–583

```
537 Объявляет — using namespace UE::Net;
539 Объявляет — UNetConnection* ServerConn = (Driver != nullptr ? ToRawPtr(Driver->ServerConnection) : nullptr);
541 Если (ServerConn != nullptr)
543   Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits((bRestartedHandshake ? RESTART_RESPONSE_SIZE_BITS : HANDSHAKE_PACKET_SIZE_BITS), HandshakeVersion);
545   Объявляет — FBitWriter ResponsePacket(AdjustedSize + (BaseRandomDataLengthBytes * 8) + 1 /* Termination bit */);
546   Объявляет — EHandshakePacketType HandshakePacketType = bRestartedHandshake ? EHandshakePacketType::RestartResponse : EHandshakePacketType::Response;
548   Вызывает BeginHandshakePacket(ResponsePacket, HandshakePacketType, HandshakeVersion, SentHandshakePacketCount, CachedClientID, (bRestartedHandshake ? EHandshakePacketModifier::RestartHandshake : EHandshakePacketModifier::None))
551   Вызывает ResponsePacket.WriteBit(InSecretId)
553   Операция — ResponsePacket << InTimestamp
554   Вызывает ResponsePacket.Serialize(InCookie, COOKIE_BYTE_SIZE)
556   Если (bRestartedHandshake)
558     Вызывает ResponsePacket.Serialize(AuthorisedCookie, COOKIE_BYTE_SIZE)
561   Ветка препроцессора — #if !UE_BUILD_SHIPPING
562     Вызывает UE_LOGF(LogHandshake, Log, "SendChallengeResponse. Timestamp: %f, Cookie: %ls", InTimestamp, *FString::FromBlob(InCookie, COOKIE_BYTE_SIZE))
566   Вызывает SendToServer(HandshakeVersion, HandshakePacketType, ResponsePacket)
569   Объявляет — int16* CurSequence = (int16*)InCookie;
571   Записывает в LastSecretId значение InSecretId
572   Записывает в LastTimestamp значение InTimestamp
573   Записывает в LastServerSequence значение *CurSequence & (MAX_PACKETID - 1)
574   Записывает в LastClientSequence значение *(CurSequence + 1) & (MAX_PACKETID - 1)
575   Записывает в LastRemoteHandshakeVersion значение HandshakeVersion
577   Вызывает FMemory::Memcpy(LastCookie, InCookie, UE_ARRAY_COUNT(LastCookie))
579 Иначе
581   Вызывает UE_LOGF(LogHandshake, Error, "Tried to send handshake response packet without a server connection.")
```

<a id="sym-1341358"></a>

## StatelessConnectHandlerComponent::SendChallengeAck

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 585 · function

```
void StatelessConnectHandlerComponent::SendChallengeAck(FCommonSendToClientParams CommonParams,uint8 ClientSentHandshakePacketCount,uint8 InCookie[COOKIE_BYTE_SIZE])
```

AST · строки 585–613

```
588 Объявляет — using namespace UE::Net;
590 Если (Driver != nullptr)
592   Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits(HANDSHAKE_PACKET_SIZE_BITS, CommonParams.HandshakeVersion);
593   Объявляет — FBitWriter AckPacket(AdjustedSize + (BaseRandomDataLengthBytes * 8) + 1 /* Termination bit */);
595   Вызывает BeginHandshakePacket(AckPacket, EHandshakePacketType::Ack, CommonParams.HandshakeVersion, ClientSentHandshakePacketCount, CommonParams.ClientID)
599   Объявляет — double Timestamp = -1.0;
600   Объявляет — uint8 ActiveSecret_Unused = 1;
602   Вызывает AckPacket.WriteBit(ActiveSecret_Unused)
604   Операция — AckPacket << Timestamp
605   Вызывает AckPacket.Serialize(InCookie, COOKIE_BYTE_SIZE)
607   Ветка препроцессора — #if !UE_BUILD_SHIPPING
608     Вызывает UE_LOGF(LogHandshake, Log, "SendChallengeAck. InCookie: %ls", *FString::FromBlob(InCookie, COOKIE_BYTE_SIZE))
611   Вызывает SendToClient(CommonParams, EHandshakePacketType::Ack, AckPacket)
```

<a id="sym-1341359"></a>

## StatelessConnectHandlerComponent::SendRestartHandshakeRequest

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 615 · function

```
void StatelessConnectHandlerComponent::SendRestartHandshakeRequest(FCommonSendToClientParams CommonParams)
```

AST · строки 615–635

```
617 Объявляет — using namespace UE::Net;
619 Если (Driver != nullptr)
621   Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits(RESTART_HANDSHAKE_PACKET_SIZE_BITS, CommonParams.HandshakeVersion);
622   Объявляет — FBitWriter RestartPacket(AdjustedSize + (BaseRandomDataLengthBytes * 8) + 1 /* Termination bit */);
624   Вызывает BeginHandshakePacket(RestartPacket, EHandshakePacketType::RestartHandshake, CommonParams.HandshakeVersion, SentHandshakePacketCount, CommonParams.ClientID, EHandshakePacketModifier::RestartHandshake)
627   Ветка препроцессора — #if !UE_BUILD_SHIPPING
628     Объявляет — FDDoSDetection* DDoS = Handler->GetDDoS();
630     Вызывает UE_CLOGF((DDoS == nullptr || !DDoS->CheckLogRestrictions()), LogHandshake, Verbose, "SendRestartHandshakeRequest.")
633   Вызывает SendToClient(CommonParams, EHandshakePacketType::RestartHandshake, RestartPacket)
```

<a id="sym-1341360"></a>

## StatelessConnectHandlerComponent::SendVersionUpgradeMessage

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 637 · function

```
void StatelessConnectHandlerComponent::SendVersionUpgradeMessage(FCommonSendToClientParams CommonParams)
```

AST · строки 637–651

```
639 Объявляет — using namespace UE::Net;
641 Если (Driver != nullptr)
643   Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits(VERSION_UPGRADE_SIZE_BITS, CommonParams.HandshakeVersion);
644   Объявляет — FBitWriter UpgradePacket(AdjustedSize + (BaseRandomDataLengthBytes * 8) + 1 /* Termination bit */);
646   Вызывает BeginHandshakePacket(UpgradePacket, EHandshakePacketType::VersionUpgrade, CommonParams.HandshakeVersion, SentHandshakePacketCount, CommonParams.ClientID)
649   Вызывает SendToClient(CommonParams, EHandshakePacketType::VersionUpgrade, UpgradePacket)
```

<a id="sym-1341361"></a>

## StatelessConnectHandlerComponent::BeginHandshakePacket

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 653 · function

```
void StatelessConnectHandlerComponent::BeginHandshakePacket(FBitWriter & HandshakePacket,EHandshakePacketType HandshakePacketType,EHandshakeVersion HandshakeVersion,uint8 SentHandshakePacketCount_LocalOrRemote,uint32 ClientID,EHandshakePacketModifier HandshakePacketModifier)
```

AST · строки 653–700

```
658 Объявляет — using namespace UE::Net;
660 Объявляет — uint8 bHandshakePacket = 1;
661 Объявляет — uint8 bRestartHandshake = EnumHasAnyFlags(HandshakePacketModifier, EHandshakePacketModifier::RestartHandshake) ? 1 : 0;
663 Если (MagicHeader.Num() > 0)
665   Вызывает HandshakePacket.SerializeBits(MagicHeader.GetData(), MagicHeader.Num())
668 Если (HandshakeVersion >= EHandshakeVersion::SessionClientId)
670   Вызывает HandshakePacket.SerializeBits(&CachedGlobalNetTravelCount, SessionIDSizeBits)
671   Вызывает HandshakePacket.SerializeBits(&ClientID, ClientIDSizeBits)
674 Вызывает HandshakePacket.WriteBit(bHandshakePacket)
675 Вызывает HandshakePacket.WriteBit(bRestartHandshake)
677 Если (HandshakeVersion >= EHandshakeVersion::Randomized)
679   Объявляет — uint8 MinVersion = MinSupportedHandshakeVersion;
680   Объявляет — uint8 CurVersion = static_cast<uint8>(HandshakeVersion);
681   Объявляет — uint8 HandshakePacketTypeUint = static_cast<uint8>(HandshakePacketType);
683   Операция — HandshakePacket << MinVersion
684   Операция — HandshakePacket << CurVersion
685   Операция — HandshakePacket << HandshakePacketTypeUint
686   Операция — HandshakePacket << SentHandshakePacketCount_LocalOrRemote
689 Если (HandshakeVersion >= EHandshakeVersion::NetCLVersion)
691   Объявляет — uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
692   Объявляет — EEngineNetworkRuntimeFeatures LocalNetworkFeatures = (Driver != nullptr ? Driver->GetNetworkRuntimeFeatures() : EEngineNetworkRuntimeFeatures::None);
695   Операция — static_assert(sizeof(EEngineNetworkRuntimeFeatures) == 2, "If EEngineNetworkRuntimeFeatures size changes, adjust BASE_PACKET_SIZE_BITS");
697   Операция — HandshakePacket << LocalNetworkVersion
698   Операция — HandshakePacket << LocalNetworkFeatures
```

<a id="sym-1341362"></a>

## StatelessConnectHandlerComponent::SendToServer

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 702 · function

```
void StatelessConnectHandlerComponent::SendToServer(EHandshakeVersion HandshakeVersion,EHandshakePacketType PacketType,FBitWriter & Packet)
```

AST с фрагментами · строки 702–739

```
704 Если (UNetConnection* ServerConn = (Driver != nullptr ? Driver->ServerConnection.Get() : nullptr))
706   Вызывает CapHandshakePacket(Packet, HandshakeVersion)
710   Вызывает Handler->SetRawSend(true)
712   Ветка препроцессора — #if !UE_BUILD_SHIPPING && PACKETLOSS_TEST
713     Объявляет — bool bRandFail = FMath::RandBool();
715     Если (bRandFail)
717       Вызывает UE_LOGF(LogHandshake, Log, "Triggering random '%ls' packet fail.", ToCStr(LexToString(PacketType)))
720     Если (!bRandFail)
720       Операция — 
723   Если (Driver->IsNetResourceValid())
725     Объявляет — FOutPacketTraits Traits;
727     Вызывает Driver->ServerConnection->LowLevelSend(Packet.GetData(), Packet.GetNumBits(), Traits)
728     Записывает в LastClientSendTimestamp значение Driver->GetElapsedTime()
730   Иначе
733     Записывает в LastClientSendTimestamp значение Driver->GetElapsedTime() - UE::Net::HandshakeResendInterval + 0.01f
737   Вызывает Handler->SetRawSend(false)
```

<a id="sym-1341363"></a>

## StatelessConnectHandlerComponent::SendToClient

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 741 · function

```
void StatelessConnectHandlerComponent::SendToClient(FCommonSendToClientParams CommonParams,EHandshakePacketType PacketType,FBitWriter & Packet)
```

AST с фрагментами · строки 741–781

```
743 Если (Driver != nullptr)
745   Вызывает CapHandshakePacket(Packet, CommonParams.HandshakeVersion)
749   Объявляет — PacketHandler* ConnectionlessHandler = Driver->ConnectionlessHandler.Get();
751   Если (ConnectionlessHandler != nullptr)
753     Вызывает ConnectionlessHandler->SetRawSend(true)
756   Ветка препроцессора — #if !UE_BUILD_SHIPPING && PACKETLOSS_TEST
757     Объявляет — bool bRandFail = FMath::RandBool();
759     Если (bRandFail)
761       Вызывает UE_LOGF(LogHandshake, Log, "Triggering random '%ls' packet fail.", ToCStr(LexToString(PacketType)))
764     Если (!bRandFail)
764       Операция — 
767   Если (Driver->IsNetResourceValid())
769     Объявляет — FOutPacketTraits Traits;
771     Вызывает Driver->LowLevelSend(CommonParams.ClientAddress, Packet.GetData(), Packet.GetNumBits(), Traits)
776   Если (ConnectionlessHandler != nullptr)
778     Вызывает ConnectionlessHandler->SetRawSend(false)
```

<a id="sym-1341364"></a>

## StatelessConnectHandlerComponent::CapHandshakePacket

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 783 · function

```
void StatelessConnectHandlerComponent::CapHandshakePacket(FBitWriter & HandshakePacket,EHandshakeVersion HandshakeVersion)
```

AST · строки 783–834

```
785 Объявляет — using namespace UE::Net;
787 Объявляет — uint32 NumBits = HandshakePacket.GetNumBits() - GetAdjustedSizeBits(0, HandshakeVersion);
789 Ветка препроцессора — #if !UE_BUILD_SHIPPING
790   Если (HandshakeVersion == EHandshakeVersion::Original)
792     Вызывает check(NumBits == OriginalHandshakePacketSizeBits || NumBits == OriginalRestartHandshakePacketSizeBits || NumBits == OriginalRestartResponseSizeBits)
795   Иначе
795     Если (HandshakeVersion == EHandshakeVersion::Randomized)
797       Вызывает check(NumBits == VerRandomizedHandshakePacketSizeBits || NumBits == VerRandomizedRestartHandshakePacketSizeBits || NumBits == VerRandomizedRestartResponseSizeBits)
800     Иначе
802       Вызывает check(NumBits == HANDSHAKE_PACKET_SIZE_BITS || NumBits == RESTART_HANDSHAKE_PACKET_SIZE_BITS || NumBits == RESTART_RESPONSE_SIZE_BITS || NumBits == VERSION_UPGRADE_SIZE_BITS)
807 Вызывает FPacketAudit::AddStage(TEXT("PostPacketHandler"), HandshakePacket)
809 Если (HandshakeVersion >= EHandshakeVersion::Randomized)
811   Объявляет — int32 RandomDataLengthBytes = BaseRandomDataLengthBytes - FMath::RandRange(0, RandomDataLengthVarianceBytes);
814   Если (HandshakeVersion < EHandshakeVersion::SessionClientId)
816     Если (NumBits + (RandomDataLengthBytes * 8) == OriginalRestartResponseSizeBits)
818       Записывает в RandomDataLengthBytes значение FMath::Max(0, RandomDataLengthBytes - 1)
822   Цикл — for (int32 RandIdx=0; RandIdx<RandomDataLengthBytes; RandIdx++)
824     Объявляет — uint8 RandVal = FMath::Rand() % 255;
826     Операция — HandshakePacket << RandVal
831 Вызывает HandshakePacket.WriteBit(1)
833 Операция — SentHandshakePacketCount++
```

<a id="sym-1341365"></a>

## StatelessConnectHandlerComponent::SetDriver

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 836 · function

```
void StatelessConnectHandlerComponent::SetDriver(UNetDriver * InDriver)
```

AST · строки 836–887

```
838 Записывает в Driver значение InDriver
840 Если (Handler->Mode == UE::Handler::Mode::Server)
842   Объявляет — StatelessConnectHandlerComponent* StatelessComponent = Driver->StatelessConnectComponent.Pin().Get();
844   Если (StatelessComponent != nullptr)
846     Если (StatelessComponent == this)
848       Вызывает UpdateSecret()
850     Иначе
852       Вызывает InitFromConnectionless(StatelessComponent)
856   Записывает в CachedGlobalNetTravelCount значение Driver->GetCachedGlobalNetTravelCount() & ((1 << SessionIDSizeBits) - 1)
858 Иначе
861   Объявляет — TStringBuilder<256> ConfigSection;
862   Объявляет — const FString NetDriverDef = Driver->GetNetDriverDefinition().ToString();
864   Вызывает ConfigSection.Append(ToCStr(NetDriverDef))
865   Вызывает ConfigSection.Append(TEXT(" StatelessConnectHandlerComponent"))
867   Объявляет — const TCHAR* ConfigKey = TEXT("CachedClientID");
868   Объявляет — int32 ConfigCachedClientID = 0;
870   Вызывает GConfig->GetInt(ConfigSection.ToString(), ConfigKey, ConfigCachedClientID, GEngineIni)
872   Записывает в CachedClientID значение FMath::Max(ConfigCachedClientID, 0) + 1
874   Если (CachedClientID > static_cast<uint32>(std::numeric_limits<int32>::max()))
876     Записывает в CachedClientID значение 0
879   Вызывает GConfig->SetInt(ConfigSection.ToString(), ConfigKey, CachedClientID, GEngineIni)
880   Вызывает GConfig->Flush(false, GEngineIni)
882   Записывает в CachedClientID значение CachedClientID & ((1 << ClientIDSizeBits) - 1)
884   Вызывает UE_LOGF(LogHandshake, Log, "Stateless Handshake: NetDriverDefinition '%ls' CachedClientID: %u", ToCStr(NetDriverDef), CachedClientID)
```

<a id="sym-1341366"></a>

## StatelessConnectHandlerComponent::Initialize

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 889 · function

```
void StatelessConnectHandlerComponent::Initialize()
```

AST · строки 889–934

```
891 Объявляет — using namespace UE::Net;
894 Если (Handler->Mode == UE::Handler::Mode::Server)
896   Вызывает Initialized()
898   Ветка препроцессора — #if !UE_BUILD_SHIPPING
899     Объявляет — const EHandshakeVersion CurHandshakeVersion = static_cast<EHandshakeVersion>(CurrentHandshakeVersion);
900     Объявляет — const EHandshakeVersion MinHandshakeVersion = static_cast<EHandshakeVersion>(MinSupportedHandshakeVersion);
902     Если (CurHandshakeVersion > EHandshakeVersion::Latest)
904       Вызывает UE_LOGF(LogHandshake, Error, "net.CurrentHandshakeVersion value '%i' is invalid. Maximum value: %i", CurrentHandshakeVersion, static_cast<int32>(EHandshakeVersion::Latest))
907     Иначе
909       Объявляет — EHandshakeVersion CompatibleRangeStart = EHandshakeVersion::Original;
910       Объявляет — EHandshakeVersion CompatibleRangeEnd = EHandshakeVersion::Latest;
912       Перебор — for (EHandshakeVersion CurBreakVersion : HandshakeCompatibilityBreaks)
914         Если (CurBreakVersion <= CurHandshakeVersion)
916           Записывает в CompatibleRangeStart значение CurBreakVersion
918         Иначе
918           Если (CurBreakVersion > CurHandshakeVersion)
920             Записывает в CompatibleRangeEnd значение static_cast<EHandshakeVersion>(static_cast<uint8>(CurBreakVersion) - 1)
921             Выходит из ближайшего цикла или switch — break;
925       Если (MinHandshakeVersion < CompatibleRangeStart || MinHandshakeVersion > CompatibleRangeEnd)
927         Вызывает UE_LOGF(LogHandshake, Error, "net.MinHandshakeVersion value '%i' is invalid relative to net.CurrentHandshakeVersion value '%i'. " "Minimum value: %u, Maximum value: %u", MinSupportedHandshakeVersion, CurrentHandshakeVersion, static_cast<uint8>(CompatibleRangeStart), static_cast<uint8>(CompatibleRangeEnd))
```

<a id="sym-1341367"></a>

## StatelessConnectHandlerComponent::InitFromConnectionless

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 936 · function

```
void StatelessConnectHandlerComponent::InitFromConnectionless(StatelessConnectHandlerComponent * InConnectionlessHandler)
```

AST · строки 936–946

```
939 Записывает в LastChallengeSuccessAddress значение InConnectionlessHandler->LastChallengeSuccessAddress
940 Записывает в LastRemoteHandshakeVersion значение InConnectionlessHandler->LastRemoteHandshakeVersion
941 Записывает в CachedClientID значение InConnectionlessHandler->CachedClientID
943 Вызывает FMemory::Memcpy(AuthorisedCookie, InConnectionlessHandler->AuthorisedCookie, UE_ARRAY_COUNT(AuthorisedCookie))
945 Записывает в LastInitTimestamp значение (Driver != nullptr ? Driver->GetElapsedTime() : 0.0)
```

<a id="sym-1341368"></a>

## StatelessConnectHandlerComponent::SetHandshakeFailureCallback

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 948 · function

```
void StatelessConnectHandlerComponent::SetHandshakeFailureCallback(FHandshakeFailureFunc && InHandshakeFailureFunc)
```

AST · строки 948–951

```
950 Записывает в HandshakeFailureCallback значение MoveTemp(InHandshakeFailureFunc)
```

<a id="sym-1341369"></a>

## StatelessConnectHandlerComponent::SupportsParallelConnectionOutgoing

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 953 · function

```
bool StatelessConnectHandlerComponent::SupportsParallelConnectionOutgoing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 953–956

```
955 Возвращает true
```

<a id="sym-1341370"></a>

## StatelessConnectHandlerComponent::Incoming

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 958 · function

```
void StatelessConnectHandlerComponent::Incoming(FBitReader & Packet)
```

AST с фрагментами · строки 958–1252

```
960 Объявляет — using namespace UE::Net;
962 Если (MagicHeader.Num() > 0)
965   Объявляет — uint32 ReadMagic = 0;
966   Вызывает Packet.SerializeBits(&ReadMagic, MagicHeader.Num())
969 Объявляет — bool bHasValidSessionID = true;
970 Объявляет — bool bHasValidClientID = true;
971 Объявляет — uint8 SessionID = 0;
972 Объявляет — uint8 ClientID = 0;
974 Если (LastRemoteHandshakeVersion >= EHandshakeVersion::SessionClientId)
976   Вызывает Packet.SerializeBits(&SessionID, SessionIDSizeBits)
977   Вызывает Packet.SerializeBits(&ClientID, ClientIDSizeBits)
979   Записывает в bHasValidSessionID значение GVerifyNetSessionID == 0 || (SessionID == CachedGlobalNetTravelCount && !Packet.IsError())
980   Записывает в bHasValidClientID значение GVerifyNetClientID == 0 || (ClientID == CachedClientID && !Packet.IsError())
983 Объявляет — bool bHandshakePacket = !!Packet.ReadBit() && !Packet.IsError();
985 Если (bHandshakePacket)
987   Объявляет — FParsedHandshakeData HandshakeData;
989   Записывает в bHandshakePacket значение ParseHandshakePacket(Packet, HandshakeData)
991   Если (bHandshakePacket)
993     Объявляет — const bool bIsChallengePacket = HandshakeData.HandshakePacketType == EHandshakePacketType::Challenge && HandshakeData.Timestamp > 0.0;
994     Объявляет — const bool bIsInitialChallengePacket = bIsChallengePacket && State != UE::Handler::Component::State::Initialized;
995     Объявляет — const bool bIsUpgradePacket = HandshakeData.HandshakePacketType == EHandshakePacketType::VersionUpgrade;
997     Если (Handler->Mode == UE::Handler::Mode::Client && bHasValidClientID && (bHasValidSessionID || bIsInitialChallengePacket || bIsUpgradePacket))
999       Если (State == UE::Handler::Component::State::UnInitialized || State == UE::Handler::Component::State::InitializedOnLocal)
1001         Если (HandshakeData.bRestartHandshake)
1003           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1004             Вызывает UE_LOGF(LogHandshake, Log, "Ignoring restart handshake request, while already restarted.")
1008         Иначе
1008           Если (bIsChallengePacket)
1010             Ветка препроцессора — #if !UE_BUILD_SHIPPING
1011               Вызывает UE_LOGF(LogHandshake, Log, "Cached server SessionID: %u", SessionID)
1014             Записывает в CachedGlobalNetTravelCount значение SessionID
1016             Записывает в LastChallengeTimestamp значение (Driver != nullptr ? Driver->GetElapsedTime() : 0.0)
1018             Вызывает SendChallengeResponse(HandshakeData.RemoteCurVersion, HandshakeData.SecretId, HandshakeData.Timestamp, HandshakeData.Cookie)
1021             Вызывает SetState(UE::Handler::Component::State::InitializedOnLocal)
1024           Иначе
1024             Если (HandshakeData.HandshakePacketType == EHandshakePacketType::Ack && HandshakeData.Timestamp < 0.0)
1026               Если (!bRestartedHandshake)
1028                 Объявляет — UNetConnection* ServerConn = (Driver != nullptr ? ToRawPtr(Driver->ServerConnection) : nullptr);
1031                 Если (ensure(ServerConn != nullptr))
1033                   Объявляет — int16* CurSequence = (int16*)HandshakeData.Cookie;
1035                   Объявляет — int32 ServerSequence = *CurSequence & (MAX_PACKETID - 1);
1036                   Объявляет — int32 ClientSequence = *(CurSequence + 1) & (MAX_PACKETID - 1);
1038                   Вызывает ServerConn->InitSequence(ServerSequence, ClientSequence)
1042                 Вызывает FMemory::Memcpy(AuthorisedCookie, HandshakeData.Cookie, UE_ARRAY_COUNT(AuthorisedCookie))
1046               Вызывает SetState(UE::Handler::Component::State::Initialized)
1047               Вызывает Initialized()
1049               Записывает в bRestartedHandshake значение false
1052               Записывает в SentHandshakePacketCount значение 0
1054             Иначе
1054               Если (bIsUpgradePacket)
1056                 Объявляет — const uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
1057                 Объявляет — TStringBuilder<128> LocalNetFeaturesDescription;
1058                 Объявляет — TStringBuilder<128> RemoteNetFeaturesDescription;
1059                 Объявляет — EEngineNetworkRuntimeFeatures LocalNetworkFeatures = (Driver != nullptr ? Driver->GetNetworkRuntimeFeatures() : EEngineNetworkRuntimeFeatures::None);
1061                 Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(LocalNetworkFeatures, LocalNetFeaturesDescription)
1062                 Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(HandshakeData.RemoteNetworkFeatures, RemoteNetFeaturesDescription)
1064                 Вызывает UE_LOGF(LogHandshake, Log, "Server is running an incompatible version of the game, and has rejected the connection. " "Server version '%u', Local version '%u', Server features '%ls', Local features '%ls'.", HandshakeData.RemoteNetworkVersion, LocalNetworkVersion, ToCStr(RemoteNetFeaturesDescription.ToString()), ToCStr(LocalNetFeaturesDescription.ToString()))
1069                 Если (HandshakeFailureCallback)
1071                   Объявляет — FStatelessHandshakeFailureInfo FailureInfo;
1073                   Записывает в FailureInfo.FailureReason значение EHandshakeFailureReason::WrongVersion
1074                   Записывает в FailureInfo.RemoteNetworkVersion значение HandshakeData.RemoteNetworkVersion
1075                   Записывает в FailureInfo.RemoteNetworkFeatures значение HandshakeData.RemoteNetworkFeatures
1077                   Вызывает HandshakeFailureCallback(FailureInfo)
1081       Иначе
1081         Если (HandshakeData.bRestartHandshake)
1083           Объявляет — uint8 ZeroCookie[COOKIE_BYTE_SIZE] = {0};
1084           Объявляет — bool bValidAuthCookie = FMemory::Memcmp(AuthorisedCookie, ZeroCookie, COOKIE_BYTE_SIZE) != 0;
1088           Если (ensure(bValidAuthCookie))
1090             Объявляет — bool bPassedDelayCheck = false;
1091             Объявляет — bool bPassedDualIPCheck = false;
1092             Объявляет — double CurrentTime = FPlatformTime::Seconds();
1092             Операция — ;
1094             Если (!bRestartedHandshake)
1096               Объявляет — UNetConnection* ServerConn = (Driver != nullptr ? ToRawPtr(Driver->ServerConnection) : nullptr);
1097               Объявляет — double LastNetConnPacketTime = (ServerConn != nullptr ? ServerConn->LastReceiveRealtime : 0.0);
1098               Объявляет — const double DriverElapsedTime = (Driver != nullptr ? Driver->GetElapsedTime() : 0.0);
1101               Записывает в bPassedDelayCheck значение (DriverElapsedTime - LastClientSendTimestamp) > 10.0
1107               Объявляет — double LastRestartPacketTimeDiff = CurrentTime - LastRestartPacketTimestamp;
1108               Объявляет — double LastNetConnPacketTimeDiff = CurrentTime - LastNetConnPacketTime;
1110               Записывает в bPassedDualIPCheck значение LastRestartPacketTimestamp == 0.0 || LastRestartPacketTimeDiff > 1.1 || LastNetConnPacketTimeDiff > 1.0
1115             Записывает в LastRestartPacketTimestamp значение CurrentTime
1117             Объявляет — auto WithinHandshakeLogLimit = [&Driver = Driver]() -> bool { const double LogCountPeriod = 30.0; const int8 MaxLogCount = 3; static double LastLogStartTime = 0.0; static int32 LogCounter = 0; double CurTimeApprox = Driver->GetElapsedTime(); bool bWithinLimit = false; if ((CurTimeApprox - LastLogStartTime) > LogCountPeriod) { LastLogStartTime = CurTimeApprox; LogCounter = 1; bWithinLimit = true; } else if (LogCounter < MaxLogCount) { LogCounter++; bWithinLimit = true; } return bWithinLimit; };
1143             Если (!bRestartedHandshake && bPassedDelayCheck && bPassedDualIPCheck)
1145               Вызывает UE_LOGF(LogHandshake, Log, "Beginning restart handshake process.")
1147               Записывает в bRestartedHandshake значение true
1149               Вызывает SetState(UE::Handler::Component::State::UnInitialized)
1150               Вызывает SendInitialPacket(LastRemoteHandshakeVersion)
1152             Иначе
1152               Если (WithinHandshakeLogLimit())
1154                 Если (bRestartedHandshake)
1156                   Вызывает UE_LOGF(LogHandshake, Log, "Ignoring restart handshake request, while already restarted (this is normal).")
1158                 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1159                   Объявляет — else if (!bPassedDelayCheck)
1161                   Вызывает UE_LOGF(LogHandshake, Log, "Ignoring restart handshake request, due to < 10 seconds since last handshake.")
1163                   Операция — else // if (!bPassedDualIPCheck) { UE_LOGF(LogHandshake, Log, "Ignoring restart handshake request, due to recent NetConnection packets."); }
1170           Иначе
1172             Вызывает UE_LOGF(LogHandshake, Log, "Server sent restart handshake request, when we don't have an authorised cookie.")
1174             Вызывает Packet.SetError()
1177         Иначе
1182     Иначе
1182       Если (Handler->Mode == UE::Handler::Mode::Server && bHasValidSessionID && bHasValidClientID)
1184         Если (LastChallengeSuccessAddress.IsValid())
1188           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1189             Вызывает UE_LOGF(LogHandshake, Log, "Received unexpected post-connect handshake packet - resending ack for LastChallengeSuccessAddress %ls and LastCookie %ls.", *LastChallengeSuccessAddress->ToString(true), *FString::FromBlob(AuthorisedCookie, COOKIE_BYTE_SIZE))
1193           Вызывает SendChallengeAck(FCommonSendToClientParams(LastChallengeSuccessAddress, LastRemoteHandshakeVersion, CachedClientID), 0, AuthorisedCookie)
1197       Иначе
1197         Если (!bHasValidSessionID || !bHasValidClientID)
1199           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1200             Вызывает UE_CLOGF(TrackValidationLogs(), LogHandshake, Log, "Incoming: Rejecting handshake packet with invalid session id (%u vs %u) or connection id (%u vs %u).", SessionID, CachedGlobalNetTravelCount, ClientID, CachedClientID)
1206           Вызывает Packet.SetAtEnd()
1209   Иначе
1211     Вызывает Packet.SetError()
1213     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1214       Вызывает UE_LOGF(LogHandshake, Log, "Incoming: Error reading handshake packet.")
1218 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1219   Объявляет — else if (Packet.IsError())
1221   Вызывает UE_LOGF(LogHandshake, Log, "Incoming: Error reading session id, connection id and handshake bit from packet.")
1224 Объявляет — else if (!bHasValidSessionID || !bHasValidClientID)
1226 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1227   Вызывает UE_CLOGF(TrackValidationLogs(), LogHandshake, Log, "Incoming: Rejecting game packet with invalid session id (%u vs %u) or connection id (%u vs %u).", SessionID, CachedGlobalNetTravelCount, ClientID, CachedClientID)
1233 Вызывает Packet.SetAtEnd()
1235 Операция — else { // Servers should wipe LastChallengeSuccessAddress shortly after the first non-handshake packet is received by the client, // in order to disable challenge ack resending if (LastInitTimestamp != 0.0 && LastChallengeSuccessAddress.IsValid() && Handler->Mode == UE::Handler::Mode::Server) { // Restart handshakes require extra time before disabling challenge ack resends, as NetConnection packets will already be in flight const double RestartHandshakeAckResendWindow = 10.0; double CurTime = Driver != nullptr ? Driver->GetElapsedTime() : 0.0; if (CurTime - LastInitTimestamp >= RestartHandshakeAckResendWindow) { LastChallengeSuccessAddress.Reset(); LastInitTimestamp = 0.0; } } }
```

<a id="sym-1341371"></a>

## StatelessConnectHandlerComponent::Incoming::__anon7c08c0e30102

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1118 · function

```
bool StatelessConnectHandlerComponent::Incoming::__anon7c08c0e30102()
```

Лямбда AST · строки 1118–1141

```
1117 Захват лямбды — [&Driver = Driver]
1119 Объявляет — const double LogCountPeriod = 30.0;
1120 Объявляет — const int8 MaxLogCount = 3;
1122 Объявляет — static double LastLogStartTime = 0.0;
1123 Объявляет — static int32 LogCounter = 0;
1125 Объявляет — double CurTimeApprox = Driver->GetElapsedTime();
1126 Объявляет — bool bWithinLimit = false;
1128 Если ((CurTimeApprox - LastLogStartTime) > LogCountPeriod)
1130   Записывает в LastLogStartTime значение CurTimeApprox
1131   Записывает в LogCounter значение 1
1132   Записывает в bWithinLimit значение true
1134 Иначе
1134   Если (LogCounter < MaxLogCount)
1136     Операция — LogCounter++
1137     Записывает в bWithinLimit значение true
1140 Возвращает bWithinLimit
```

<a id="sym-1341372"></a>

## StatelessConnectHandlerComponent::Outgoing

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1254 · function

```
void StatelessConnectHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

AST · строки 1254–1291

```
1257 Объявляет — const int32 AdjustedSize = GetAdjustedSizeBits(Packet.GetNumBits(), LastRemoteHandshakeVersion);
1260 Объявляет — FBitWriter NewPacket = MoveTemp(OldPacket);
1261 Если (NewPacket.GetMaxBits() < AdjustedSize + 1)
1264   Записывает в NewPacket значение FBitWriter(FMath::Max(AdjustedSize + 1, MAX_PACKET_SIZE * 8), true)
1266 Иначе
1268   Вызывает NewPacket.Reset()
1271 Объявляет — uint8 bHandshakePacket = 0;
1273 Если (MagicHeader.Num() > 0)
1275   Вызывает NewPacket.SerializeBits(MagicHeader.GetData(), MagicHeader.Num())
1278 Если (LastRemoteHandshakeVersion >= EHandshakeVersion::SessionClientId)
1280   Вызывает NewPacket.SerializeBits(&CachedGlobalNetTravelCount, SessionIDSizeBits)
1281   Вызывает NewPacket.SerializeBits(&CachedClientID, ClientIDSizeBits)
1284 Вызывает NewPacket.WriteBit(bHandshakePacket)
1285 Вызывает NewPacket.SerializeBits(Packet.GetData(), Packet.GetNumBits())
1288 Записывает в OldPacket значение MoveTemp(Packet)
1290 Записывает в Packet значение MoveTemp(NewPacket)
```

<a id="sym-1341373"></a>

## StatelessConnectHandlerComponent::IncomingConnectionless

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1293 · function

```
void StatelessConnectHandlerComponent::IncomingConnectionless(FIncomingPacketRef PacketRef)
```

AST · строки 1293–1487

```
1295 Объявляет — using namespace UE::Net;
1297 Объявляет — FBitReader& Packet = PacketRef.Packet;
1298 Объявляет — const TSharedPtr<const FInternetAddr> Address = PacketRef.Address;
1300 Если (MagicHeader.Num() > 0)
1302   Объявляет — uint32 ReadMagic = 0;
1304   Вызывает Packet.SerializeBits(&ReadMagic, MagicHeader.Num())
1306   Если (GVerifyMagicHeader && ReadMagic != MagicHeaderUint)
1308     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1309       Вызывает UE_CLOGF(TrackValidationLogs(), LogNet, Log, "Rejecting packet with invalid magic header '%08X' vs '%08X' (%i bits)", ReadMagic, MagicHeaderUint, MagicHeader.Num())
1313     Вызывает Packet.SetError()
1315     Завершает вызов без значения
1320 Объявляет — bool bHasValidSessionID = true;
1321 Объявляет — uint8 SessionID = 0;
1322 Объявляет — uint8 ClientID = 0;
1324 Если (CurrentHandshakeVersion >= static_cast<uint8>(EHandshakeVersion::SessionClientId))
1326   Вызывает Packet.SerializeBits(&SessionID, SessionIDSizeBits)
1327   Вызывает Packet.SerializeBits(&ClientID, ClientIDSizeBits)
1329   Записывает в bHasValidSessionID значение GVerifyNetSessionID == 0 || (SessionID == CachedGlobalNetTravelCount && !Packet.IsError())
1334 Объявляет — const bool bHandshakePacket = !!Packet.ReadBit() && !Packet.IsError();
1336 Записывает в LastChallengeSuccessAddress значение nullptr
1338 Если (!bHandshakePacket)
1340   Если (Packet.IsError())
1342     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1343       Вызывает UE_LOGF(LogHandshake, Log, "IncomingConnectionless: Error reading session id, connection id and handshake bit from packet.")
1346   Иначе
1346     Если (bHasValidSessionID)
1349       Если (!Packet.IsError() && !PacketRef.Traits.bFromRecentlyDisconnected)
1353         Вызывает SendRestartHandshakeRequest(FCommonSendToClientParams(Address, static_cast<EHandshakeVersion>(MinSupportedHandshakeVersion), ClientID))
1357   Завершает вызов без значения
1360 Объявляет — FParsedHandshakeData HandshakeData;
1361 Объявляет — const bool bValidHandshakePacket = ParseHandshakePacket(Packet, HandshakeData);
1363 Если (UNLIKELY(!bValidHandshakePacket))
1365   Вызывает Packet.SetError()
1367   Объявляет — FDDoSDetection* DDoS = Handler->GetDDoS();
1369   Если (DDoS != nullptr)
1371     Вызывает DDoS->IncBadPacketCounter()
1374   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1375     Вызывает UE_CLOGF(DDoS == nullptr || !DDoS->CheckLogRestrictions(), LogHandshake, Log, "IncomingConnectionless: Error reading handshake packet.")
1378   Завершает вызов без значения
1381 Объявляет — const bool bIsServer = Handler->Mode == UE::Handler::Mode::Server;
1382 Если (UNLIKELY(!bIsServer))
1385   Завершает вызов без значения
1388 Объявляет — EHandshakeVersion TargetVersion = EHandshakeVersion::Latest;
1389 Объявляет — const bool bValidVersion = CheckVersion(HandshakeData, TargetVersion);
1390 Объявляет — const bool bInitialConnect = HandshakeData.HandshakePacketType == EHandshakePacketType::InitialPacket && HandshakeData.Timestamp == 0.0;
1391 Объявляет — const double ElapsedTime = Driver ? Driver->GetElapsedTime() : 0.0;
1393 Объявляет — const bool bIsValidRequest = bValidVersion && (bHasValidSessionID || bInitialConnect);
1396 Если (!bIsValidRequest)
1399   Если (bValidVersion && !bHasValidSessionID)
1401     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1402       Вызывает UE_LOGF(LogHandshake, Log, "IncomingConnectionless: Rejecting packet with invalid session id: %u vs %u.", SessionID, CachedGlobalNetTravelCount)
1404     Вызывает Packet.SetError()
1407   Иначе
1407     Если (!bValidVersion && bInitialConnect && HandshakeData.RemoteCurVersion >= EHandshakeVersion::NetCLUpgradeMessage)
1410       Объявляет — const uint32 NumUpgradeMessagesPerPeriod = 512;
1411       Объявляет — const double UpgradeMessagePeriod = 300;
1413       Если (ElapsedTime - LastUpgradeMessagePeriodStart >= UpgradeMessagePeriod)
1415         Записывает в LastUpgradeMessagePeriodStart значение ElapsedTime
1416         Записывает в UpgradeMessageCounter значение 0
1418       Иначе
1420         Операция — UpgradeMessageCounter++
1423       Если (UpgradeMessageCounter < NumUpgradeMessagesPerPeriod)
1425         Вызывает SendVersionUpgradeMessage(FCommonSendToClientParams(Address, TargetVersion, ClientID))
1429   Завершает вызов без значения
1432 Если (bInitialConnect)
1434   Вызывает SendConnectChallenge(FCommonSendToClientParams(Address, TargetVersion, ClientID), HandshakeData.RemoteSentHandshakePacketCount)
1436 Иначе
1441   Объявляет — bool bChallengeSuccess = false;
1442   Объявляет — const double CookieDelta = ElapsedTime - HandshakeData.Timestamp;
1443   Объявляет — const double SecretDelta = HandshakeData.Timestamp - LastSecretUpdateTimestamp;
1444   Объявляет — const bool bValidCookieLifetime = CookieDelta >= 0.0 && (MAX_COOKIE_LIFETIME - CookieDelta) > 0.0;
1445   Объявляет — const bool bValidSecretIdTimestamp = (HandshakeData.SecretId == ActiveSecret) ? (SecretDelta >= 0.0) : (SecretDelta <= 0.0);
1447   Если (bValidCookieLifetime && bValidSecretIdTimestamp)
1450     Объявляет — uint8 RegenCookie[COOKIE_BYTE_SIZE];
1452     Вызывает GenerateCookie(Address, HandshakeData.SecretId, HandshakeData.Timestamp, RegenCookie)
1454     Записывает в bChallengeSuccess значение FMemory::Memcmp(HandshakeData.Cookie, RegenCookie, COOKIE_BYTE_SIZE) == 0
1456     Если (bChallengeSuccess)
1458       Если (HandshakeData.bRestartHandshake)
1460         Вызывает FMemory::Memcpy(AuthorisedCookie, HandshakeData.OrigCookie, UE_ARRAY_COUNT(AuthorisedCookie))
1462       Иначе
1464         Объявляет — int16* CurSequence = (int16*)HandshakeData.Cookie;
1466         Записывает в LastServerSequence значение *CurSequence & (MAX_PACKETID - 1)
1467         Записывает в LastClientSequence значение *(CurSequence + 1) & (MAX_PACKETID - 1)
1469         Вызывает FMemory::Memcpy(AuthorisedCookie, HandshakeData.Cookie, UE_ARRAY_COUNT(AuthorisedCookie))
1472       Записывает в bRestartedHandshake значение HandshakeData.bRestartHandshake
1473       Записывает в LastChallengeSuccessAddress значение Address->Clone()
1474       Записывает в LastRemoteHandshakeVersion значение TargetVersion
1475       Записывает в CachedClientID значение ClientID
1477       Если (TargetVersion < MinClientHandshakeVersion && static_cast<uint8>(TargetVersion) >= MinSupportedHandshakeVersion)
1479         Записывает в MinClientHandshakeVersion значение TargetVersion
1483       Вызывает SendChallengeAck(FCommonSendToClientParams(Address, TargetVersion, ClientID), HandshakeData.RemoteSentHandshakePacketCount, AuthorisedCookie)
```

<a id="sym-1341374"></a>

## StatelessConnectHandlerComponent::ParseHandshakePacket

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1489 · function

```
bool StatelessConnectHandlerComponent::ParseHandshakePacket(FBitReader & Packet,FParsedHandshakeData & OutResult) const
```

AST · строки 1489–1618

```
1491 Объявляет — using namespace UE::Net;
1495 Объявляет — static constexpr int32 MinRandomBits = (BaseRandomDataLengthBytes - RandomDataLengthVarianceBytes) * 8;
1496 Объявляет — static constexpr int32 MaxRandomBits = BaseRandomDataLengthBytes * 8;
1497 Объявляет — static constexpr int32 MinHandshakePacketVariance = HANDSHAKE_PACKET_SIZE_BITS + MinRandomBits;
1498 Объявляет — static constexpr int32 MaxHandshakePacketVariance = HANDSHAKE_PACKET_SIZE_BITS + MaxRandomBits;
1499 Объявляет — static constexpr int32 MinRestartHandshakePacketVariance = RESTART_HANDSHAKE_PACKET_SIZE_BITS + MinRandomBits;
1500 Объявляет — static constexpr int32 MaxRestartHandshakePacketVariance = RESTART_HANDSHAKE_PACKET_SIZE_BITS + MaxRandomBits;
1501 Объявляет — static constexpr int32 MinRestartResponsePacketVariance = RESTART_RESPONSE_SIZE_BITS + MinRandomBits;
1502 Объявляет — static constexpr int32 MaxRestartResponsePacketVariance = RESTART_RESPONSE_SIZE_BITS + MaxRandomBits;
1503 Объявляет — static constexpr int32 MinVersionUpgradePacketVariance = VERSION_UPGRADE_SIZE_BITS + MinRandomBits;
1504 Объявляет — static constexpr int32 MaxVersionUpgradePacketVariance = VERSION_UPGRADE_SIZE_BITS + MaxRandomBits;
1506 Операция — static_assert(OriginalHandshakePacketSizeBits < MinHandshakePacketVariance || OriginalHandshakePacketSizeBits > MaxHandshakePacketVariance);
1507 Операция — static_assert(OriginalHandshakePacketSizeBits < MinRestartHandshakePacketVariance || OriginalHandshakePacketSizeBits > MaxRestartHandshakePacketVariance);
1509 Операция — static_assert(OriginalHandshakePacketSizeBits < MinRestartResponsePacketVariance || OriginalHandshakePacketSizeBits > MaxRestartResponsePacketVariance);
1511 Операция — static_assert(OriginalHandshakePacketSizeBits < MinVersionUpgradePacketVariance || OriginalHandshakePacketSizeBits > MaxVersionUpgradePacketVariance);
1513 Операция — static_assert(OriginalRestartHandshakePacketSizeBits < MinHandshakePacketVariance || OriginalRestartHandshakePacketSizeBits > MaxHandshakePacketVariance);
1515 Операция — static_assert(OriginalRestartHandshakePacketSizeBits < MinRestartHandshakePacketVariance || OriginalRestartHandshakePacketSizeBits > MaxRestartHandshakePacketVariance);
1517 Операция — static_assert(OriginalRestartHandshakePacketSizeBits < MinRestartResponsePacketVariance || OriginalRestartHandshakePacketSizeBits > MaxRestartResponsePacketVariance);
1519 Операция — static_assert(OriginalRestartHandshakePacketSizeBits < MinVersionUpgradePacketVariance || OriginalRestartHandshakePacketSizeBits > MaxVersionUpgradePacketVariance);
1521 Операция — ;
1523 Объявляет — bool bValidPacket = false;
1524 Объявляет — const int32 BitsLeft = Packet.GetBitsLeft();
1526 Если (MinSupportedHandshakeVersion == static_cast<uint8>(EHandshakeVersion::Original))
1528   Объявляет — const bool bOriginalVersion = BitsLeft == (OriginalHandshakePacketSizeBits - 1) || BitsLeft == (OriginalRestartHandshakePacketSizeBits - 1) || BitsLeft == (OriginalRestartResponseSizeBits - 1);
1531   Если (bOriginalVersion)
1533     Возвращает ParseHandshakePacketOriginal(Packet, OutResult)
1539 Объявляет — const int32 MinBitsLeftExclHandshake = BitsLeft - (HANDSHAKE_PACKET_SIZE_BITS - 1);
1540 Объявляет — const int32 MaxBitsLeftExclHandshake = BitsLeft - (VerRandomizedHandshakePacketSizeBits - 1);
1541 Объявляет — const int32 MinBitsLeftExclRestartHandshake = BitsLeft - (RESTART_HANDSHAKE_PACKET_SIZE_BITS - 1);
1542 Объявляет — const int32 MaxBitsLeftExclRestartHandshake = BitsLeft - (VerRandomizedRestartHandshakePacketSizeBits - 1);
1543 Объявляет — const int32 MinBitsLeftExclRestartResponse = BitsLeft - (RESTART_RESPONSE_SIZE_BITS - 1);
1544 Объявляет — const int32 MaxBitsLeftExclRestartResponse = BitsLeft - (VerRandomizedRestartResponseSizeBits - 1);
1545 Объявляет — const int32 MinBitsLeftExclVersionUpgrade = BitsLeft - (VERSION_UPGRADE_SIZE_BITS - 1);
1546 Объявляет — const int32 MaxBitsLeftExclVersionUpgrade = BitsLeft - (VERSION_UPGRADE_SIZE_BITS - 1);
1547 Объявляет — const int32 MinRandomBits = (BaseRandomDataLengthBytes - RandomDataLengthVarianceBytes) * 8;
1548 Объявляет — const int32 MaxRandomBits = BaseRandomDataLengthBytes * 8;
1549 Объявляет — const bool bMaybeHandshakePacket = MaxBitsLeftExclHandshake >= MinRandomBits && MinBitsLeftExclHandshake <= MaxRandomBits;
1550 Объявляет — const bool bMaybeRestartHandshakePacket = MaxBitsLeftExclRestartHandshake >= MinRandomBits && MinBitsLeftExclRestartHandshake <= MaxRandomBits;
1551 Объявляет — const bool bMaybeRestartResponsePacket = MaxBitsLeftExclRestartResponse >= MinRandomBits && MinBitsLeftExclRestartResponse <= MaxRandomBits;
1552 Объявляет — const bool bMaybeVersionUpgradePacket = MaxBitsLeftExclVersionUpgrade >= MinRandomBits && MinBitsLeftExclVersionUpgrade <= MaxRandomBits;
1554 Операция — static_assert(BASE_PACKET_SIZE_BITS == 82 && VERSION_UPGRADE_SIZE_BITS == 82, "MaxBitsLeftExclVersionUpgrade needs to be updated.");
1556 Записывает в OutResult.bRestartHandshake значение !!Packet.ReadBit()
1558 Объявляет — uint8 RemoteMinVersion = 0;
1559 Объявляет — uint8 RemoteCurVersion = 0;
1560 Объявляет — uint8 HandshakePacketType = 0;
1561 Объявляет — EHandshakePacketType& HandshakePacketTypeEnum = OutResult.HandshakePacketType;
1563 Операция — Packet << RemoteMinVersion
1564 Операция — Packet << RemoteCurVersion
1565 Операция — Packet << HandshakePacketType
1566 Операция — Packet << OutResult.RemoteSentHandshakePacketCount
1568 Записывает в OutResult.RemoteMinVersion значение static_cast<EHandshakeVersion>(RemoteMinVersion)
1569 Записывает в OutResult.RemoteCurVersion значение static_cast<EHandshakeVersion>(RemoteCurVersion)
1570 Записывает в HandshakePacketTypeEnum значение static_cast<EHandshakePacketType>(HandshakePacketType)
1572 Если (OutResult.RemoteCurVersion >= EHandshakeVersion::NetCLVersion)
1574   Операция — Packet << OutResult.RemoteNetworkVersion
1575   Операция — Packet << OutResult.RemoteNetworkFeatures
1579 Объявляет — const bool bHandshakePacket = bMaybeHandshakePacket && (HandshakePacketTypeEnum == EHandshakePacketType::InitialPacket || HandshakePacketTypeEnum == EHandshakePacketType::Challenge || HandshakePacketTypeEnum == EHandshakePacketType::Response || HandshakePacketTypeEnum == EHandshakePacketType::Ack);
1583 Объявляет — const bool bRestartHandshakePacket = bMaybeRestartHandshakePacket && HandshakePacketTypeEnum == EHandshakePacketType::RestartHandshake;
1584 Объявляет — const bool bRestartResponsePacket = bMaybeRestartResponsePacket && HandshakePacketTypeEnum == EHandshakePacketType::RestartResponse;
1585 Объявляет — const bool bVersionUpgradePacket = bMaybeVersionUpgradePacket && HandshakePacketTypeEnum == EHandshakePacketType::VersionUpgrade;
1588 Если (bHandshakePacket || bRestartResponsePacket)
1590   Записывает в OutResult.SecretId значение Packet.ReadBit()
1592   Операция — Packet << OutResult.Timestamp
1594   Вызывает Packet.Serialize(OutResult.Cookie, COOKIE_BYTE_SIZE)
1596   Если (bRestartResponsePacket)
1598     Вызывает Packet.Serialize(OutResult.OrigCookie, COOKIE_BYTE_SIZE)
1601   Записывает в bValidPacket значение !Packet.IsError()
1603 Иначе
1603   Если (bRestartHandshakePacket)
1605     Записывает в bValidPacket значение !Packet.IsError() && OutResult.bRestartHandshake && Handler->Mode == UE::Handler::Mode::Client
1607   Иначе
1607     Если (bVersionUpgradePacket)
1609       Записывает в bValidPacket значение !Packet.IsError() && !OutResult.bRestartHandshake && Handler->Mode == UE::Handler::Mode::Client
1612 Если (bValidPacket)
1614   Вызывает Packet.SetAtEnd()
1617 Возвращает bValidPacket
```

<a id="sym-1341375"></a>

## StatelessConnectHandlerComponent::ParseHandshakePacketOriginal

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1620 · function

```
bool StatelessConnectHandlerComponent::ParseHandshakePacketOriginal(FBitReader & Packet,FParsedHandshakeData & OutResult) const
```

AST · строки 1620–1677

```
1622 Объявляет — using namespace UE::Net;
1624 Объявляет — bool bValidPacket = false;
1625 Объявляет — uint32 BitsLeft = Packet.GetBitsLeft();
1626 Объявляет — bool bHandshakePacketSize = BitsLeft == (OriginalHandshakePacketSizeBits - 1);
1627 Объявляет — bool bRestartResponsePacketSize = BitsLeft == (OriginalRestartResponseSizeBits - 1);
1629 Записывает в OutResult.RemoteMinVersion значение EHandshakeVersion::Original
1630 Записывает в OutResult.RemoteCurVersion значение EHandshakeVersion::Original
1633 Если (bHandshakePacketSize || bRestartResponsePacketSize)
1635   Записывает в OutResult.bRestartHandshake значение !!Packet.ReadBit()
1636   Записывает в OutResult.SecretId значение Packet.ReadBit()
1638   Операция — Packet << OutResult.Timestamp
1640   Вызывает Packet.Serialize(OutResult.Cookie, COOKIE_BYTE_SIZE)
1642   Если (bRestartResponsePacketSize)
1644     Записывает в OutResult.HandshakePacketType значение EHandshakePacketType::RestartResponse
1645     Вызывает Packet.Serialize(OutResult.OrigCookie, COOKIE_BYTE_SIZE)
1647   Иначе
1647     Если (OutResult.Timestamp > 0.0)
1649       Если (Handler->Mode == UE::Handler::Mode::Client)
1651         Записывает в OutResult.HandshakePacketType значение EHandshakePacketType::Challenge
1653       Иначе
1655         Записывает в OutResult.HandshakePacketType значение EHandshakePacketType::Response
1658     Иначе
1658       Если (OutResult.Timestamp < 0.0)
1660         Записывает в OutResult.HandshakePacketType значение EHandshakePacketType::Ack
1662       Иначе
1664         Записывает в OutResult.HandshakePacketType значение EHandshakePacketType::InitialPacket
1667   Записывает в bValidPacket значение !Packet.IsError()
1669 Иначе
1669   Если (BitsLeft == (OriginalRestartHandshakePacketSizeBits - 1))
1671     Записывает в OutResult.HandshakePacketType значение EHandshakePacketType::RestartHandshake
1672     Записывает в OutResult.bRestartHandshake значение !!Packet.ReadBit()
1673     Записывает в bValidPacket значение !Packet.IsError() && OutResult.bRestartHandshake && Handler->Mode == UE::Handler::Mode::Client
1676 Возвращает bValidPacket
```

<a id="sym-1341376"></a>

## StatelessConnectHandlerComponent::CheckVersion

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1679 · function

```
bool StatelessConnectHandlerComponent::CheckVersion(const FParsedHandshakeData & HandshakeData,EHandshakeVersion & OutTargetVersion) const
```

AST · строки 1679–1755

```
1681 Объявляет — using namespace UE::Net;
1683 Объявляет — bool bValidHandshakeVersion = false;
1684 Объявляет — const uint8 RemoteMinVersionUint8 = static_cast<uint8>(HandshakeData.RemoteMinVersion);
1685 Объявляет — EHandshakeVersion LocalMaxVersion = EHandshakeVersion::Latest;
1686 Объявляет — bool bHasMaxVersion = false;
1688 Записывает в OutTargetVersion значение static_cast<EHandshakeVersion>(CurrentHandshakeVersion)
1690 Перебор — for (EHandshakeVersion CurBreakVersion : HandshakeCompatibilityBreaks)
1692   Если (CurBreakVersion > OutTargetVersion)
1695     Записывает в LocalMaxVersion значение static_cast<EHandshakeVersion>(static_cast<uint8>(CurBreakVersion) - 1)
1696     Записывает в bHasMaxVersion значение true
1698     Выходит из ближайшего цикла или switch — break;
1702 Если (RemoteMinVersionUint8 >= MinSupportedHandshakeVersion && HandshakeData.RemoteMinVersion <= OutTargetVersion && HandshakeData.RemoteMinVersion <= HandshakeData.RemoteCurVersion && (!bHasMaxVersion || HandshakeData.RemoteCurVersion <= LocalMaxVersion))
1706   Если (HandshakeData.RemoteCurVersion <= OutTargetVersion)
1708     Записывает в OutTargetVersion значение HandshakeData.RemoteCurVersion
1711   Записывает в bValidHandshakeVersion значение true
1714 Объявляет — const EEngineNetworkRuntimeFeatures LocalNetworkFeatures = Driver ? Driver->GetNetworkRuntimeFeatures() : EEngineNetworkRuntimeFeatures::None;
1715 Объявляет — bool bUEBuildShipping = UE_BUILD_SHIPPING;
1716 Объявляет — const bool bCheckNetVersion = !bUEBuildShipping || GHandshakeEnforceNetworkCLVersion;
1717 Объявляет — bool bValidNetCLVersion = true;
1718 Объявляет — bool bIsNetFeatureCompatible = true;
1720 Если (HandshakeData.RemoteCurVersion >= EHandshakeVersion::NetCLVersion)
1722   Если (bCheckNetVersion)
1724     Объявляет — const uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
1725     Записывает в bValidNetCLVersion значение FNetworkVersion::IsNetworkCompatible(LocalNetworkVersion, HandshakeData.RemoteNetworkVersion)
1729   Записывает в bIsNetFeatureCompatible значение FNetworkVersion::AreNetworkRuntimeFeaturesCompatible(LocalNetworkFeatures, HandshakeData.RemoteNetworkFeatures)
1732 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1733   Если (!bValidHandshakeVersion || !bValidNetCLVersion || !bIsNetFeatureCompatible)
1735     Объявляет — FDDoSDetection* DDoS = Handler->GetDDoS();
1736     Объявляет — const uint32 LocalNetworkVersion = FNetworkVersion::GetLocalNetworkVersion();
1737     Объявляет — TStringBuilder<128> LocalNetFeaturesDescription;
1738     Объявляет — TStringBuilder<128> RemoteNetFeaturesDescription;
1740     Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(LocalNetworkFeatures, LocalNetFeaturesDescription)
1741     Вызывает FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(HandshakeData.RemoteNetworkFeatures, RemoteNetFeaturesDescription)
1743     Вызывает UE_CLOGF((DDoS == nullptr || !DDoS->CheckLogRestrictions()), LogHandshake, Log, "CheckVersion: Incompatible version. bValidHandshakeVersion: %i, bValidNetVersion: %i, " "GHandshakeEnforceNetworkCLVersion: %i, RemoteMinVersion: %u, RemoteCurVersion: %u, MinSupportedHandshakeVersion: %i, " "CurrentHandshakeVersion: %i, RemoteNetworkVersion: %u, LocalNetworkVersion: %u, RemoteNetworkFeatures: %ls, " "LocalNetworkFeatures: %ls", (int32)bValidHandshakeVersion, (int32)bValidNetCLVersion, GHandshakeEnforceNetworkCLVersion, RemoteMinVersionUint8, static_cast<uint8>(HandshakeData.RemoteCurVersion), MinSupportedHandshakeVersion, CurrentHandshakeVersion, HandshakeData.RemoteNetworkVersion, LocalNetworkVersion, RemoteNetFeaturesDescription.ToString(), LocalNetFeaturesDescription.ToString())
1752 Объявляет — const bool bPassedNetVersionConditions = bValidNetCLVersion || !GHandshakeEnforceNetworkCLVersion;
1754 Возвращает bValidHandshakeVersion && bPassedNetVersionConditions && bIsNetFeatureCompatible
```

<a id="sym-1341377"></a>

## StatelessConnectHandlerComponent::GenerateCookie

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1757 · function

```
void StatelessConnectHandlerComponent::GenerateCookie(const TSharedPtr<const FInternetAddr> & ClientAddress,uint8 SecretId,double Timestamp,uint8 (& OutCookie)[20]) const
```

AST · строки 1757–1768

```
1760 Объявляет — TArray<uint8> CookieData;
1761 Объявляет — FMemoryWriter CookieArc(CookieData);
1762 Объявляет — FString ClientAddressString(ClientAddress->ToString(true));
1764 Операция — CookieArc << Timestamp
1765 Операция — CookieArc << ClientAddressString
1767 Вызывает FSHA1::HMACBuffer(HandshakeSecret[!!SecretId].GetData(), SECRET_BYTE_SIZE, CookieData.GetData(), CookieData.Num(), OutCookie)
```

<a id="sym-1341378"></a>

## StatelessConnectHandlerComponent::UpdateSecret

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1770 · function

```
void StatelessConnectHandlerComponent::UpdateSecret()
```

AST · строки 1770–1801

```
1772 Записывает в LastSecretUpdateTimestamp значение Driver != nullptr ? Driver->GetElapsedTime() : 0.0
1775 Если (ActiveSecret == 255)
1778   Вызывает HandshakeSecret[0].AddUninitialized(SECRET_BYTE_SIZE)
1779   Вызывает HandshakeSecret[1].AddUninitialized(SECRET_BYTE_SIZE)
1781   Объявляет — TArray<uint8>& CurArray = HandshakeSecret[1];
1783   Цикл — for (int32 i=0; i<SECRET_BYTE_SIZE; i++)
1785     Записывает в CurArray[i] значение FMath::Rand() % 255
1788   Записывает в ActiveSecret значение 0
1790 Иначе
1792   Записывает в ActiveSecret значение (uint8)!ActiveSecret
1795 Объявляет — TArray<uint8>& CurArray = HandshakeSecret[ActiveSecret];
1797 Цикл — for (int32 i=0; i<SECRET_BYTE_SIZE; i++)
1799   Записывает в CurArray[i] значение FMath::Rand() % 255
```

<a id="sym-1341379"></a>

## StatelessConnectHandlerComponent::GetReservedPacketBits

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1803 · function

```
int32 StatelessConnectHandlerComponent::GetReservedPacketBits() const
```

AST · строки 1803–1813

```
1806 Объявляет — int32 ReturnVal = MagicHeader.Num() + SessionIDSizeBits + ClientIDSizeBits + 1 /* bHandshakePacket */;
1808 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1809   Вызывает SET_DWORD_STAT(STAT_PacketReservedHandshake, ReturnVal)
1812 Возвращает ReturnVal
```

<a id="sym-1341380"></a>

## StatelessConnectHandlerComponent::GetAdjustedSizeBits

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1815 · function

```
int32 StatelessConnectHandlerComponent::GetAdjustedSizeBits(int32 InSizeBits,EHandshakeVersion HandshakeVersion) const
```

AST · строки 1815–1825

```
1817 Объявляет — int32 ReturnVal = MagicHeader.Num() + InSizeBits;
1819 Если (HandshakeVersion >= EHandshakeVersion::SessionClientId)
1821   Обновляет ReturnVal операцией += с SessionIDSizeBits + ClientIDSizeBits
1824 Возвращает ReturnVal
```

<a id="sym-1341381"></a>

## StatelessConnectHandlerComponent::Tick

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1827 · function

```
void StatelessConnectHandlerComponent::Tick(float DeltaTime)
```

AST · строки 1827–1898

```
1829 Объявляет — using namespace UE::Net;
1831 Если (Handler->Mode == UE::Handler::Mode::Client)
1833   Если (State != UE::Handler::Component::State::Initialized && LastClientSendTimestamp != UninitializedLastClientSendTimestamp)
1835     Вызывает ensureMsgf(Driver, TEXT("StatelessConnectHandlerComponent::Tick: Driver is null."))
1836     Объявляет — const double CurrentTime = Driver ? Driver->GetElapsedTime() : 0.0;
1838     Объявляет — const double LastSendTimeDiff = CurrentTime - LastClientSendTimestamp;
1840     Если (LastSendTimeDiff > UE::Net::HandshakeResendInterval)
1842       Объявляет — const bool bRestartChallenge = Driver != nullptr && ((Driver->GetElapsedTime() - LastChallengeTimestamp) > MIN_COOKIE_LIFETIME);
1844       Если (bRestartChallenge)
1846         Вызывает SetState(UE::Handler::Component::State::UnInitialized)
1849       Если (State == UE::Handler::Component::State::UnInitialized)
1851         Вызывает UE_LOGF(LogHandshake, Verbose, "Initial handshake packet timeout - resending.")
1853         Объявляет — EHandshakeVersion ResendVersion = static_cast<EHandshakeVersion>(CurrentHandshakeVersion);
1858         Если (!!CVarNetDoHandshakeVersionFallback.GetValueOnAnyThread() && FMath::RandBool())
1861           Объявляет — const int32 MinVersion = FMath::Max(MinSupportedHandshakeVersion, CurrentHandshakeVersion - SentHandshakePacketCount);
1863           Если (MinVersion != CurrentHandshakeVersion)
1865             Записывает в ResendVersion значение static_cast<EHandshakeVersion>(FMath::RandRange(MinVersion, CurrentHandshakeVersion))
1869         Вызывает SendInitialPacket(ResendVersion)
1871       Иначе
1871         Если (State == UE::Handler::Component::State::InitializedOnLocal && LastTimestamp != 0.0)
1873           Вызывает UE_LOGF(LogHandshake, Verbose, "Challenge response packet timeout - resending.")
1875           Вызывает SendChallengeResponse(LastRemoteHandshakeVersion, LastSecretId, LastTimestamp, LastCookie)
1880 Иначе
1882   Объявляет — const bool bConnectionlessHandler = Driver != nullptr && Driver->StatelessConnectComponent.HasSameObject(this);
1884   Если (bConnectionlessHandler)
1886     Объявляет — static float CurVariance = FMath::FRandRange(0.f, SECRET_UPDATE_TIME_VARIANCE);
1890     Если (((Driver->GetElapsedTime() - LastSecretUpdateTimestamp) - (SECRET_UPDATE_TIME + CurVariance)) > 0.0)
1892       Записывает в CurVariance значение FMath::FRandRange(0.f, SECRET_UPDATE_TIME_VARIANCE)
1894       Вызывает UpdateSecret()
```

<a id="sym-1341382"></a>

## StatelessConnectHandlerComponent::TrackValidationLogs

Source/Runtime/Engine/Private/PacketHandlers/StatelessConnectHandlerComponent.cpp, строка 1901 · function

```
bool StatelessConnectHandlerComponent::TrackValidationLogs()
```

AST · строки 1901–1918

```
1903 Объявляет — const uint32 NumValidationLogsPerPeriod = 10;
1904 Объявляет — const double ValidationLogPeriod = 30.0;
1905 Объявляет — const double ElapsedTime = Driver->GetElapsedTime();
1907 Если (ElapsedTime - LastValidationLogPeriodStart >= ValidationLogPeriod)
1909   Записывает в LastValidationLogPeriodStart значение ElapsedTime
1910   Записывает в ValidationLogCounter значение 0
1912 Иначе
1914   Операция — ValidationLogCounter++
1917 Возвращает ValidationLogCounter < NumValidationLogsPerPeriod
```

<a id="sym-1341383"></a>

## APainCausingVolume::APainCausingVolume

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 9 · function

```
APainCausingVolume::APainCausingVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–18

```
10 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bPainCausing значение true
14 Записывает в DamageType значение UDamageType::StaticClass()
15 Записывает в DamagePerSec значение 1.0f
16 Записывает в bEntryPain значение true
17 Записывает в PainInterval значение 1.0f
```

<a id="sym-1341384"></a>

## APainCausingVolume::PostInitializeComponents

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 20 · function

```
void APainCausingVolume::PostInitializeComponents()
```

AST · строки 20–25

```
22 Вызывает Super::PostInitializeComponents()
24 Записывает в BACKUP_bPainCausing значение bPainCausing
```

<a id="sym-1341385"></a>

## APainCausingVolume::EndPlay

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 27 · function

```
void APainCausingVolume::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 27–32

```
29 Вызывает Super::EndPlay(EndPlayReason)
31 Вызывает GetWorldTimerManager().ClearTimer(TimerHandle_PainTimer)
```

<a id="sym-1341386"></a>

## APainCausingVolume::Reset

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 34 · function

```
void APainCausingVolume::Reset()
```

AST · строки 34–38

```
36 Записывает в bPainCausing значение BACKUP_bPainCausing
37 Вызывает ForceNetUpdate()
```

<a id="sym-1341387"></a>

## APainCausingVolume::ActorEnteredVolume

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 40 · function

```
void APainCausingVolume::ActorEnteredVolume(AActor * Other)
```

AST · строки 40–53

```
42 Вызывает Super::ActorEnteredVolume(Other)
43 Если ( bPainCausing && bEntryPain && Other->CanBeDamaged() )
45   Вызывает CausePainTo(Other)
49 Если (!GetWorldTimerManager().IsTimerActive(TimerHandle_PainTimer))
51   Вызывает GetWorldTimerManager().SetTimer(TimerHandle_PainTimer, this, &APainCausingVolume::PainTimer, PainInterval, true)
```

<a id="sym-1341388"></a>

## APainCausingVolume::PainTimer

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 55 · function

```
void APainCausingVolume::PainTimer()
```

AST · строки 55–76

```
57 Если (bPainCausing)
59   Объявляет — TSet<AActor*> TouchingActors;
60   Вызывает GetOverlappingActors(TouchingActors)
62   Перебор — for (AActor* const A : TouchingActors)
64     Если (IsValid(A) && A->CanBeDamaged() && A->GetPhysicsVolume() == this)
66       Вызывает CausePainTo(A)
71   Если (TouchingActors.Num() == 0)
73     Вызывает GetWorldTimerManager().ClearTimer(TimerHandle_PainTimer)
```

<a id="sym-1341389"></a>

## APainCausingVolume::CausePainTo

Source/Runtime/Engine/Private/PainCausingVolume.cpp, строка 78 · function

```
void APainCausingVolume::CausePainTo(AActor * Other)
```

AST · строки 78–85

```
80 Если (DamagePerSec > 0.f)
82   Объявляет — TSubclassOf<UDamageType> DmgTypeClass = DamageType ? *DamageType : UDamageType::StaticClass();
83   Вызывает Other->TakeDamage(DamagePerSec*PainInterval, FDamageEvent(DmgTypeClass), DamageInstigator, this)
```

<a id="sym-1341390"></a>

## ParseExecCommands::ParseExecCmds

Source/Runtime/Engine/Private/ParseExecCommands.cpp, строка 11 · function

```
TArray<FString> ParseExecCommands::ParseExecCmds(const FString & Line)
```

AST · строки 11–55

```
16 Объявляет — TArray<FString> CommandArray;
17 Объявляет — FString CurrentCommand;
18 Объявляет — bool bInQuotes = false;
19 Объявляет — bool bSkippingWhitespace = true;
20 Цикл — for (int i = 0; i < Line.Len(); i++)
22   Объявляет — TCHAR CurrentChar = Line[i];
23   Если (CurrentChar == '\'')
25     Записывает в bInQuotes значение !bInQuotes
26     Обновляет CurrentCommand операцией += с "\""
28   Иначе
28     Если (CurrentChar == ',' && !bInQuotes)
30       Если (CurrentCommand.Len() > 0)
32         Вызывает CommandArray.Add(CurrentCommand)
33         Записывает в CurrentCommand значение ""
35       Записывает в bSkippingWhitespace значение true
37     Иначе
39       Если (bSkippingWhitespace)
41         Записывает в bSkippingWhitespace значение FChar::IsWhitespace(CurrentChar)
43       Если (!bSkippingWhitespace)
45         Обновляет CurrentCommand операцией += с CurrentChar
49 Если (CurrentCommand.Len() > 0)
51   Вызывает CommandArray.Add(CurrentCommand)
54 Возвращает CommandArray
```

<a id="sym-1341391"></a>

## ParseExecCommands::ParseExecCmdsFromCommandLine

Source/Runtime/Engine/Private/ParseExecCommands.cpp, строка 57 · function

```
TArray<FString> ParseExecCommands::ParseExecCmdsFromCommandLine(const FString & InKey)
```

AST · строки 57–69

```
59 Объявляет — TArray<FString> Result;
61 Объявляет — FString Line;
62 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
63 Цикл с условием — while (CommandLine && FParse::Value(CommandLine, *(InKey + TEXT("=")), Line, /*bShouldStopOnSeparator*/false, &CommandLine))
65   Вызывает Result.Append(ParseExecCmds(Line))
68 Возвращает Result
```

<a id="sym-1341392"></a>

## ParseExecCommands::QueueDeferredCommands

Source/Runtime/Engine/Private/ParseExecCommands.cpp, строка 71 · function

```
void ParseExecCommands::QueueDeferredCommands(const TArray<FString> & CommandArray)
```

AST · строки 71–77

```
73 Перебор — for (const FString& Command : CommandArray)
75   Вызывает GEngine->DeferredCommands.Add(Command)
```

<a id="sym-1341393"></a>

## ParseExecCommands::QueueDeferredCommands

Source/Runtime/Engine/Private/ParseExecCommands.cpp, строка 79 · function

```
void ParseExecCommands::QueueDeferredCommands(const FString & Line)
```

AST · строки 79–82

```
81 Вызывает QueueDeferredCommands(ParseExecCmds(Line))
```

<a id="sym-1341394"></a>

## FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 40 · function

```
FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc()
```

AST · строки 40–49

```
42 Записывает в SystemAsset значение nullptr
43 Записывает в DynamicData значение nullptr
44 Записывает в VisualizeLODIndex значение 0
45 Записывает в LODMethod значение 0
46 Записывает в bCanBeOccluded значение true
47 Записывает в bManagingSignificance значение false
48 Записывает в bAlwaysHasVelocity значение false
```

<a id="sym-1341395"></a>

## FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 51 · function

```
FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc(UParticleSystemComponent & Component,FParticleDynamicData * InDynamicData,bool InbCanBeOccluded)
```

AST · строки 51–71

```
52 Инициализирует — : FPrimitiveSceneProxyDesc(&Component)
54 Записывает в SystemAsset значение Component.Template
55 Записывает в DynamicData значение InDynamicData
57 Если (Component.GetCurrentLODIndex() >= 0 && Component.GetCurrentLODIndex() < Component.CachedViewRelevanceFlags.Num())
59   Записывает в MaterialRelevance значение Component.CachedViewRelevanceFlags[Component.GetCurrentLODIndex()]
61 Иначе
61   Если (Component.GetCurrentLODIndex() == -1 && Component.CachedViewRelevanceFlags.Num() >= 1)
63     Записывает в MaterialRelevance значение Component.CachedViewRelevanceFlags[0]
66 Записывает в VisualizeLODIndex значение Component.GetCurrentLODIndex()
67 Записывает в LODMethod значение Component.LODMethod
68 Записывает в bCanBeOccluded значение InbCanBeOccluded
69 Записывает в bManagingSignificance значение Component.ShouldManageSignificance()
70 Записывает в bAlwaysHasVelocity значение SystemAsset && SystemAsset->DoesAnyEmitterHaveMotionBlur(Component.GetCurrentLODIndex())
```

<a id="sym-1341396"></a>

## FParticleSystemSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 73 · function

```
void FParticleSystemSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 73–83

```
75 Если (Component)
77   Вызывает FPrimitiveSceneProxyDesc::GetUsedMaterials(OutMaterials, bGetDebugMaterials)
79 Иначе
```

<a id="sym-1341397"></a>

## FParticleSystemSceneProxy::FParticleSystemSceneProxy

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 89 · function

```
FParticleSystemSceneProxy::FParticleSystemSceneProxy(const FParticleSystemSceneProxyDesc & Desc)
```

AST · строки 89–120

```
90 Инициализирует — : FPrimitiveSceneProxy(Desc, Desc.SystemAsset ? Desc.SystemAsset->GetFName() : NAME_None) , bCastShadow(Desc.CastShadow) , bManagingSignificance(Desc.bManagingSignificance) , bCanBeOccluded(Desc.bCanBeOccluded) , bHasCustomOcclusionBounds(false) , FeatureLevel(GetScene().GetFeatureLevel()) , MaterialRelevance(Desc.MaterialRelevance) , DynamicData(Desc.DynamicData) , LastDynamicData(NULL) , DeselectedWireframeMaterialInstance(new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : NULL, GetSelectionColor(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f),false,false) )) , PendingLODDistance(0.0f) , VisualizeLODIndex(Desc.VisualizeLODIndex) , LastFramePreRendered(-1) , FirstFreeMeshBatch(0)
108 Вызывает SetWireframeColor(FLinearColor(3.0f, 0.0f, 0.0f))
110 Записывает в LODMethod значение Desc.LODMethod
113 Записывает в bAlwaysHasVelocity значение Desc.bAlwaysHasVelocity
115 Если (bCanBeOccluded && Desc.SystemAsset && (Desc.SystemAsset->OcclusionBoundsMethod == EPSOBM_CustomBounds))
117   Записывает в OcclusionBounds значение FBoxSphereBounds(Desc.SystemAsset->CustomOcclusionBounds)
118   Записывает в bHasCustomOcclusionBounds значение true
```

<a id="sym-1341398"></a>

## FParticleSystemSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 122 · function

```
SIZE_T FParticleSystemSceneProxy::GetTypeHash() const
```

AST · строки 122–126

```
124 Объявляет — static size_t UniquePointer;
125 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1341399"></a>

## FParticleSystemSceneProxy::~FParticleSystemSceneProxy

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 128 · function

```
FParticleSystemSceneProxy::~FParticleSystemSceneProxy()
```

AST · строки 128–137

```
130 Вызывает ReleaseRenderThreadResources()
132 Операция — delete DynamicData
133 Записывает в DynamicData значение NULL
135 Операция — delete DeselectedWireframeMaterialInstance
136 Записывает в DeselectedWireframeMaterialInstance значение nullptr
```

<a id="sym-1341400"></a>

## FParticleSystemSceneProxy::GetPooledMeshBatch

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 139 · function

```
FMeshBatch * FParticleSystemSceneProxy::GetPooledMeshBatch()
```

AST · строки 139–153

```
141 Объявляет — FMeshBatch* Batch = NULL;
142 Если (FirstFreeMeshBatch < MeshBatchPool.Num())
144   Записывает в Batch значение &MeshBatchPool[FirstFreeMeshBatch]
146 Иначе
148   Записывает в Batch значение new FMeshBatch()
149   Вызывает MeshBatchPool.Add(Batch)
151 Операция — FirstFreeMeshBatch++
152 Возвращает Batch
```

<a id="sym-1341401"></a>

## FParticleSystemSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 157 · function

```
void FParticleSystemSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 157–229

```
159 Объявляет — FInGameScopedCycleCounter InGameCycleCounter(GetScene().GetWorld(), EInGamePerfTrackers::VFXSignificance, EInGamePerfTrackerThreads::RenderThread, bManagingSignificance);
161 Вызывает SCOPE_CYCLE_COUNTER(STAT_FParticleSystemSceneProxy_GetMeshElements)
162 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticlesOverview_RT)
163 Вызывает PARTICLE_PERF_STAT_CYCLES_RT(PerfStatContext, GetDynamicMeshElements)
165 Если ((GIsEditor == true) || (GbEnableGameThreadLODCalculation == false))
167   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
169     Если (VisibilityMap & (1 << ViewIndex))
171       Объявляет — const FSceneView* View = Views[ViewIndex];
173       Вызывает const_cast<FParticleSystemSceneProxy*>(this)->DetermineLODDistance(View, ViewFamily.FrameNumber)
178 Если (ViewFamily.EngineShowFlags.Particles)
180   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleRenderingTime)
181   Объявляет — FScopeCycleCounter Context(GetStatId());
183   Объявляет — const double StartTime = GTrackParticleRenderingStats ? FPlatformTime::Seconds() : 0;
184   Объявляет — int32 NumDraws = 0;
186   Если (DynamicData != NULL)
188     Цикл — for (int32 Index = 0; Index < DynamicData->DynamicEmitterDataArray.Num(); Index++)
190       Объявляет — FDynamicEmitterDataBase* Data = DynamicData->DynamicEmitterDataArray[Index];
191       Если ((Data == NULL) || (Data->bValid != true))
193         Переходит к следующей итерации — continue;
195       Объявляет — FScopeCycleCounter AdditionalScope(Data->StatID);
198       Записывает в DynamicData->EmitterIndex значение Index
200       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
202         Если (VisibilityMap & (1 << ViewIndex))
204           Объявляет — const FSceneView* View = Views[ViewIndex];
205           Вызывает Data->GetDynamicMeshElementsEmitter(this, View, ViewFamily, ViewIndex, Collector)
206           Операция — NumDraws++
212   Вызывает INC_DWORD_STAT_BY(STAT_ParticleDrawCalls, NumDraws)
214   Если (ViewFamily.EngineShowFlags.Particles)
216     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
218       Если (VisibilityMap & (1 << ViewIndex))
220         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
221         Если (HasCustomOcclusionBounds())
223           Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetCustomOcclusionBounds(), IsSelected())
```

<a id="sym-1341402"></a>

## FParticleSystemSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 231 · function

```
void FParticleSystemSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

Передаёт управление CreateRenderThreadResourcesForEmitterData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает CreateRenderThreadResourcesForEmitterData()
```

<a id="sym-1341403"></a>

## FParticleSystemSceneProxy::ReleaseRenderThreadResources

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 236 · function

```
void FParticleSystemSceneProxy::ReleaseRenderThreadResources()
```

AST · строки 236–240

```
238 Вызывает ReleaseRenderThreadResourcesForEmitterData()
239 Вызывает WorldSpacePrimitiveUniformBuffer.ReleaseResource()
```

<a id="sym-1341404"></a>

## FParticleSystemSceneProxy::CreateRenderThreadResourcesForEmitterData

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 242 · function

```
void FParticleSystemSceneProxy::CreateRenderThreadResourcesForEmitterData()
```

AST · строки 242–256

```
244 Если (DynamicData != nullptr)
246   Цикл — for (int32 Index = 0; Index < DynamicData->DynamicEmitterDataArray.Num(); Index++)
248     Объявляет — FDynamicEmitterDataBase* Data = DynamicData->DynamicEmitterDataArray[Index];
249     Если (Data != NULL)
251       Объявляет — FScopeCycleCounter AdditionalScope(Data->StatID);
252       Вызывает Data->UpdateRenderThreadResourcesEmitter(this)
```

<a id="sym-1341405"></a>

## FParticleSystemSceneProxy::ReleaseRenderThreadResourcesForEmitterData

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 258 · function

```
void FParticleSystemSceneProxy::ReleaseRenderThreadResourcesForEmitterData()
```

AST · строки 258–272

```
260 Если (DynamicData)
262   Цикл — for (int32 Index = 0; Index < DynamicData->DynamicEmitterDataArray.Num(); Index++)
264     Объявляет — FDynamicEmitterDataBase* Data = DynamicData->DynamicEmitterDataArray[Index];
265     Если (Data != NULL)
267       Объявляет — FScopeCycleCounter AdditionalScope(Data->StatID);
268       Вызывает Data->ReleaseRenderThreadResources(this)
```

<a id="sym-1341406"></a>

## FParticleSystemSceneProxy::UpdateData

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 274 · function

```
void FParticleSystemSceneProxy::UpdateData(FParticleDynamicData * NewDynamicData)
```

AST с фрагментами · строки 274–291

```
276 Объявляет — FParticleSystemSceneProxy* Proxy = this;
277 Вызывает ENQUEUE_RENDER_COMMAND(ParticleUpdateDataCommand)( [Proxy, NewDynamicData](FRHICommandListImmediate& RHICmdList) { #if WITH_PARTICLE_PERF_STATS Proxy->PerfStatContext = NewDynamicData ? NewDynamicData->PerfStatContext : FParticlePerfStatsContext(); #endif CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ParticleUpdate); SCOPE_CYCLE_COUNTER(STAT_ParticleUpdateRTTime); STAT(FScopeCycleCounter Context(Proxy->GetStatId());) PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_RT(Proxy->PerfStatContext, RenderUpdate, 1); Proxy->UpdateData_RenderThread(NewDynamicData); } )
```

<a id="sym-1341407"></a>

## FParticleSystemSceneProxy::UpdateData::__anon95b76e210102

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 279 · function

```
FParticleSystemSceneProxy::UpdateData::__anon95b76e210102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 279–289

```
278 Захват лямбды — [Proxy, NewDynamicData]
280 Ветка препроцессора — #if WITH_PARTICLE_PERF_STATS
281   Записывает в Proxy->PerfStatContext значение NewDynamicData ? NewDynamicData->PerfStatContext : FParticlePerfStatsContext()
283 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ParticleUpdate)
284 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleUpdateRTTime)
285 Фрагмент с неоднозначным синтаксисом — STAT(FScopeCycleCounter Context(Proxy->GetStatId());)
286 Вызывает PARTICLE_PERF_STAT_CYCLES_WITH_COUNT_RT(Proxy->PerfStatContext, RenderUpdate, 1)
288 Вызывает Proxy->UpdateData_RenderThread(NewDynamicData)
```

<a id="sym-1341408"></a>

## FParticleSystemSceneProxy::UpdateData_RenderThread

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 293 · function

```
void FParticleSystemSceneProxy::UpdateData_RenderThread(FParticleDynamicData * NewDynamicData)
```

AST · строки 293–305

```
295 Объявляет — FInGameScopedCycleCounter InGameCycleCounter(GetScene().GetWorld(), EInGamePerfTrackers::VFXSignificance, EInGamePerfTrackerThreads::RenderThread, bManagingSignificance);
296 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticlesOverview_RT)
298 Вызывает ReleaseRenderThreadResourcesForEmitterData()
299 Если (DynamicData != NewDynamicData)
301   Операция — delete DynamicData
303 Записывает в DynamicData значение NewDynamicData
304 Вызывает CreateRenderThreadResourcesForEmitterData()
```

<a id="sym-1341409"></a>

## FParticleSystemSceneProxy::DetermineLODDistance

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 307 · function

```
void FParticleSystemSceneProxy::DetermineLODDistance(const FSceneView * View,int32 FrameNumber)
```

AST · строки 307–329

```
309 Если (LODMethod == PARTICLESYSTEMLODMETHOD_Automatic)
312   Объявляет — FVector CameraPosition = View->ViewMatrices.GetViewOrigin();
313   Объявляет — FVector ComponentPosition = GetLocalToWorld().GetOrigin();
314   Объявляет — FVector DistDiff = ComponentPosition - CameraPosition;
315   Объявляет — float Distance = DistDiff.Size() * View->LODDistanceFactor;
317   Если (FrameNumber != LastFramePreRendered)
320     Записывает в PendingLODDistance значение Distance
321     Записывает в LastFramePreRendered значение FrameNumber
323   Иначе
323     Если (Distance < PendingLODDistance)
326       Записывает в PendingLODDistance значение Distance
```

<a id="sym-1341410"></a>

## FParticleSystemSceneProxy::GetObjectPositionAndScale

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 339 · function

```
void FParticleSystemSceneProxy::GetObjectPositionAndScale(const FSceneView & View,FVector2D & ObjectNDCPosition,FVector2D & ObjectMacroUVScales) const
```

AST · строки 339–418

```
341 Объявляет — const FVector4 ObjectPostProjectionPositionWithW = View.ViewMatrices.GetWorldToClip().TransformPosition(DynamicData->SystemPositionForMacroUVs);
342 Записывает в ObjectNDCPosition значение FVector2D(ObjectPostProjectionPositionWithW / FMath::Max(ObjectPostProjectionPositionWithW.W, 0.00001f))
344 Объявляет — float MacroUVRadius = DynamicData->SystemRadiusForMacroUVs;
345 Объявляет — FVector MacroUVPosition = DynamicData->SystemPositionForMacroUVs;
347 Объявляет — uint32 Index = DynamicData->EmitterIndex;
348 Объявляет — const FMacroUVOverride& MacroUVOverride = DynamicData->DynamicEmitterDataArray[Index]->GetMacroUVOverride();
349 Если (MacroUVOverride.bOverride)
351   Записывает в MacroUVRadius значение MacroUVOverride.Radius
352   Записывает в MacroUVPosition значение GetLocalToWorld().TransformVector((FVector)MacroUVOverride.Position)
354   Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
355     Если (MacroUVPosition.ContainsNaN())
357       Вызывает UE_LOGF(LogParticles, Error, "MacroUVPosition.ContainsNaN()")
362 Записывает в ObjectMacroUVScales значение FVector2D(0,0)
363 Если (MacroUVRadius > 0.0f)
367   Объявляет — const FVector4 RightPostProjectionPosition = View.ViewMatrices.GetWorldToClip().TransformPosition(MacroUVPosition + MacroUVRadius * View.ViewMatrices.GetTranslatedViewMatrix().GetColumn(0));
368   Объявляет — const FVector4 UpPostProjectionPosition = View.ViewMatrices.GetWorldToClip().TransformPosition(MacroUVPosition + MacroUVRadius * View.ViewMatrices.GetTranslatedViewMatrix().GetColumn(1));
374   Объявляет — const FVector4::FReal RightNDCPosX = RightPostProjectionPosition.X / RightPostProjectionPosition.W;
375   Объявляет — const FVector4::FReal UpNDCPosY = UpPostProjectionPosition.Y / UpPostProjectionPosition.W;
376   Объявляет — FVector4::FReal DX = FMath::Min(RightNDCPosX - ObjectNDCPosition.X, WORLD_MAX);
377   Объявляет — FVector4::FReal DY = FMath::Min(UpNDCPosY - ObjectNDCPosition.Y, WORLD_MAX);
378   Если (DX != 0 && DY != 0 && !FMath::IsNaN(DX) && FMath::IsFinite(DX) && !FMath::IsNaN(DY) && FMath::IsFinite(DY))
380     Записывает в ObjectMacroUVScales значение FVector2D(1.0f / DX, -1.0f / DY)
382   Иначе
385     Если (GEnableMacroUVDebugSpam != 0)
387       Вызывает UE_LOGF(LogParticles, Error, "Bad values in FParticleSystemSceneProxy::GetObjectPositionAndScale")
388       Вызывает UE_LOGF(LogParticles, Error, "SystemPositionForMacroUVs: {%.6f, %.6f, %.6f}", DynamicData->SystemPositionForMacroUVs.X, DynamicData->SystemPositionForMacroUVs.Y, DynamicData->SystemPositionForMacroUVs.Z)
389       Вызывает UE_LOGF(LogParticles, Error, "ObjectPostProjectionPositionWithW: {%.6f, %.6f, %.6f, %.6f}", ObjectPostProjectionPositionWithW.X, ObjectPostProjectionPositionWithW.Y, ObjectPostProjectionPositionWithW.Z, ObjectPostProjectionPositionWithW.W)
390       Вызывает UE_LOGF(LogParticles, Error, "RightPostProjectionPosition: {%.6f, %.6f, %.6f, %.6f}", RightPostProjectionPosition.X, RightPostProjectionPosition.Y, RightPostProjectionPosition.Z, RightPostProjectionPosition.W)
391       Вызывает UE_LOGF(LogParticles, Error, "UpPostProjectionPosition: {%.6f, %.6f, %.6f, %.6f}", UpPostProjectionPosition.X, UpPostProjectionPosition.Y, UpPostProjectionPosition.Z, UpPostProjectionPosition.W)
392       Вызывает UE_LOGF(LogParticles, Error, "ObjectNDCPosition: {%.6f, %.6f}", ObjectNDCPosition.X, ObjectNDCPosition.Y)
393       Вызывает UE_LOGF(LogParticles, Error, "RightNDCPosX: %.6f", RightNDCPosX)
394       Вызывает UE_LOGF(LogParticles, Error, "UpNDCPosY: %.6f", UpNDCPosY)
395       Вызывает UE_LOGF(LogParticles, Error, "MacroUVPosition: {%.6f, %.6f, %.6f}", MacroUVPosition.X, MacroUVPosition.Y, MacroUVPosition.Z)
396       Вызывает UE_LOGF(LogParticles, Error, "MacroUVRadius: %.6f", MacroUVRadius)
397       Вызывает UE_LOGF(LogParticles, Error, "DX: %.6f", DX)
398       Вызывает UE_LOGF(LogParticles, Error, "DY: %.6f", DY)
399       Объявляет — FVector4 View0 = View.ViewMatrices.GetWorldToView().GetColumn(0);
400       Объявляет — FVector4 View1 = View.ViewMatrices.GetWorldToView().GetColumn(1);
401       Объявляет — FVector4 View2 = View.ViewMatrices.GetWorldToView().GetColumn(2);
402       Объявляет — FVector4 View3 = View.ViewMatrices.GetWorldToView().GetColumn(3);
403       Вызывает UE_LOGF(LogParticles, Error, "View0: {%.6f, %.6f, %.6f, %.6f}", View0.X, View0.Y, View0.Z, View0.W)
404       Вызывает UE_LOGF(LogParticles, Error, "View1: {%.6f, %.6f, %.6f, %.6f}", View1.X, View1.Y, View1.Z, View1.W)
405       Вызывает UE_LOGF(LogParticles, Error, "View2: {%.6f, %.6f, %.6f, %.6f}", View2.X, View2.Y, View2.Z, View2.W)
406       Вызывает UE_LOGF(LogParticles, Error, "View3: {%.6f, %.6f, %.6f, %.6f}", View3.X, View3.Y, View3.Z, View3.W)
407       Объявляет — FVector4 ViewProj0 = View.ViewMatrices.GetWorldToClip().GetColumn(0);
408       Объявляет — FVector4 ViewProj1 = View.ViewMatrices.GetWorldToClip().GetColumn(1);
409       Объявляет — FVector4 ViewProj2 = View.ViewMatrices.GetWorldToClip().GetColumn(2);
410       Объявляет — FVector4 ViewProj3 = View.ViewMatrices.GetWorldToClip().GetColumn(3);
411       Вызывает UE_LOGF(LogParticles, Error, "ViewProj0: {%.6f, %.6f, %.6f, %.6f}", ViewProj0.X, ViewProj0.Y, ViewProj0.Z, ViewProj0.W)
412       Вызывает UE_LOGF(LogParticles, Error, "ViewProj1: {%.6f, %.6f, %.6f, %.6f}", ViewProj1.X, ViewProj1.Y, ViewProj1.Z, ViewProj1.W)
413       Вызывает UE_LOGF(LogParticles, Error, "ViewProj2: {%.6f, %.6f, %.6f, %.6f}", ViewProj2.X, ViewProj2.Y, ViewProj2.Z, ViewProj2.W)
414       Вызывает UE_LOGF(LogParticles, Error, "ViewProj3: {%.6f, %.6f, %.6f, %.6f}", ViewProj3.X, ViewProj3.Y, ViewProj3.Z, ViewProj3.W)
```

<a id="sym-1341411"></a>

## FParticleSystemSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 423 · function

```
FPrimitiveViewRelevance FParticleSystemSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 423–453

```
425 Объявляет — FPrimitiveViewRelevance Result;
426 Записывает в Result.bDrawRelevance значение IsShown(View) && View->Family->EngineShowFlags.Particles
427 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
428 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
429 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
430 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
431 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
432 Записывает в Result.bDynamicRelevance значение true
433 Записывает в Result.bHasSimpleLights значение true
434 Если (!View->Family->EngineShowFlags.Wireframe && View->Family->EngineShowFlags.Materials)
436   Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
438 Если (View->Family->EngineShowFlags.Bounds || View->Family->EngineShowFlags.VectorFields)
440   Записывает в Result.bOpaque значение true
443 Если (DynamicData == NULL)
447   Записывает в Result.bOpaque значение true
450 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
452 Возвращает Result
```

<a id="sym-1341412"></a>

## FParticleSystemSceneProxy::OnTransformChanged

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 455 · function

```
void FParticleSystemSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

AST · строки 455–459

```
457 Вызывает WorldSpacePrimitiveUniformBuffer.ReleaseResource()
458 Записывает в WorldSpaceUBHash значение 0
```

<a id="sym-1341413"></a>

## FParticleSystemSceneProxy::UpdateWorldSpacePrimitiveUniformBuffer

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 461 · function

```
void FParticleSystemSceneProxy::UpdateWorldSpacePrimitiveUniformBuffer(FRHICommandListBase & RHICmdList) const
```

AST · строки 461–502

```
464 Объявляет — uint32 NewWorldSpaceUBHash = 0;
465 Объявляет — const FCustomPrimitiveData* LocalCustomPrimitiveData = GetCustomPrimitiveData();
466 Если (LocalCustomPrimitiveData && LocalCustomPrimitiveData->Data.Num())
468   Записывает в NewWorldSpaceUBHash значение FCrc::MemCrc32(LocalCustomPrimitiveData->Data.GetData(), LocalCustomPrimitiveData->Data.Num() * LocalCustomPrimitiveData->Data.GetTypeSize())
471 Объявляет — UE::TScopeLock Lock(WorldSpacePrimitiveUniformBufferMutex);
473 Объявляет — const bool bNeedsInit = !WorldSpacePrimitiveUniformBuffer.IsInitialized();
475 Если (bNeedsInit || (WorldSpaceUBHash != NewWorldSpaceUBHash))
477   Записывает в WorldSpaceUBHash значение NewWorldSpaceUBHash
478   Вызывает WorldSpacePrimitiveUniformBuffer.SetContents( RHICmdList, FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(FMatrix::Identity) .ActorWorldPosition(GetActorPosition()) .WorldBounds(GetBounds()) .LocalBounds(GetLocalBounds()) .ReceivesDecals(ReceivesDecals()) .OutputVelocity(AlwaysHasVelocity()) .LightingChannelMask(GetLightingChannelMask()) .UseSingleSampleShadowFromStationaryLights(UseSingleSampleShadowFromStationaryLights()) .UseVolumetricLightmap(GetScene().HasPrecomputedVolumetricLightmap_RenderThread()) .CustomPrimitiveData(GetCustomPrimitiveData()) .HasPixelAnimation(AnyMaterialHasPixelAnimation()) .IsFirstPerson(IsFirstPerson()) .Build() )
498 Если ( bNeedsInit)
500   Вызывает WorldSpacePrimitiveUniformBuffer.InitResource(RHICmdList)
```

<a id="sym-1341414"></a>

## FParticleSystemSceneProxy::GatherSimpleLights

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 504 · function

```
void FParticleSystemSceneProxy::GatherSimpleLights(const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

AST · строки 504–521

```
506 Объявляет — FInGameScopedCycleCounter InGameCycleCounter(GetScene().GetWorld(), EInGamePerfTrackers::VFXSignificance, EInGamePerfTrackerThreads::RenderThread, bManagingSignificance);
507 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticlesOverview_RT)
508 Если (DynamicData != NULL)
510   Объявляет — FScopeCycleCounter Context(GetStatId());
511   Цикл — for (int32 EmitterIndex = 0; EmitterIndex < DynamicData->DynamicEmitterDataArray.Num(); EmitterIndex++)
513     Объявляет — const FDynamicEmitterDataBase* DynamicEmitterData = DynamicData->DynamicEmitterDataArray[EmitterIndex];
514     Если (DynamicEmitterData)
516       Объявляет — FScopeCycleCounter AdditionalScope(DynamicEmitterData->StatID);
517       Вызывает DynamicEmitterData->GatherSimpleLights(this, ViewFamily, OutParticleLights)
```

<a id="sym-1341415"></a>

## UParticleSystemComponent::CreateSceneProxy

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 523 · function

```
FPrimitiveSceneProxy * UParticleSystemComponent::CreateSceneProxy()
```

AST · строки 523–581

```
525 Вызывает SCOPE_CYCLE_COUNTER(STAT_FParticleSystemSceneProxy_Create)
526 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticlesOverview_GT)
528 Объявляет — FParticleSystemSceneProxy* NewProxy = NULL;
532 Если ((IsActive() == true)/** && (EmitterInstances.Num() > 0)*/ && Template)
534   Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
535     Если (!PSOPrecacheComponentData.IsPSOPrecacheCalled())
537       Если (UPSOPrecacheSettingsManager::GetSettings().ParticlePrecachingTime == 1)
539         Вызывает Template->PrecacheAssetPSOs()
541       Вызывает PrecacheAssetPSOs(Template)
544     Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
546       Вызывает UE_LOGF(LogParticles, Verbose, "Skipping CreateSceneProxy for UParticleSystemComponent %ls (UParticleSystem PSOs are still compiling)", *GetFullName())
547       Возвращает nullptr
551   Объявляет — FInGameScopedCycleCounter InGameCycleCounter(GetWorld(), EInGamePerfTrackers::VFXSignificance, EInGamePerfTrackerThreads::GameThread, bIsManagingSignificance);
553   Вызывает UE_LOGF(LogParticles,Verbose, "CreateSceneProxy @ %fs %ls bIsActive=%d", GetWorld()->TimeSeconds, Template != NULL ? *Template->GetName() : TEXT("NULL"), IsActive())
557   Если (EmitterInstances.Num() > 0)
559     Вызывает CacheViewRelevanceFlags(Template)
563   Записывает в bParallelRenderThreadUpdate значение true
564   Объявляет — FParticleDynamicData* ParticleDynamicData = CreateDynamicData(GetScene()->GetFeatureLevel());
565   Записывает в bParallelRenderThreadUpdate значение false
567   Если (CanBeOccluded())
569     Записывает в Template->CustomOcclusionBounds.IsValid значение true
570     Записывает в NewProxy значение ::new FParticleSystemSceneProxy(FParticleSystemSceneProxyDesc(*this,ParticleDynamicData, true))
572   Иначе
574     Записывает в NewProxy значение ::new FParticleSystemSceneProxy(FParticleSystemSceneProxyDesc(*this,ParticleDynamicData, false))
576   Вызывает check (NewProxy)
580 Возвращает NewProxy
```

<a id="sym-1341416"></a>

## DrawParticleSystemHelpers

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 584 · function

```
void DrawParticleSystemHelpers(UParticleSystemComponent * InPSysComp,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 584–605

```
586 Если (InPSysComp != NULL)
588   Цикл — for (int32 EmitterIdx = 0; EmitterIdx < InPSysComp->EmitterInstances.Num(); EmitterIdx++)
590     Объявляет — FParticleEmitterInstance* EmitterInst = InPSysComp->EmitterInstances[EmitterIdx];
591     Если (EmitterInst && EmitterInst->SpriteTemplate)
593       Объявляет — UParticleLODLevel* LODLevel = EmitterInst->SpriteTemplate->GetCurrentLODLevel(EmitterInst);
594       Цикл — for (int32 ModuleIdx = 0; ModuleIdx < LODLevel->Modules.Num(); ModuleIdx++)
596         Объявляет — UParticleModule* Module = LODLevel->Modules[ModuleIdx];
597         Если (Module && Module->bSupported3DDrawMode && Module->b3DDrawMode)
599           Вызывает Module->Render3DPreview({ *EmitterInst, View, PDI })
```

<a id="sym-1341417"></a>

## DrawParticleSystemHelpers

Source/Runtime/Engine/Private/ParticleSystemSceneProxy.cpp, строка 607 · function

```
void DrawParticleSystemHelpers(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 607–619

```
609 Цикл — for (TObjectIterator<AActor> It; It; ++It)
611   Перебор — for (UActorComponent* Component : It->GetComponents())
613     Если (UParticleSystemComponent* PSC = Cast<UParticleSystemComponent>(Component))
615       Вызывает DrawParticleSystemHelpers(PSC, View, PDI)
```

<a id="sym-1341418"></a>

## AEmitter::AEmitter

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 24 · function

```
AEmitter::AEmitter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–78

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в ParticleSystemComponent значение CreateDefaultSubobject<UParticleSystemComponent>(TEXT("ParticleSystemComponent0"))
28 Записывает в ParticleSystemComponent->SecondsBeforeInactive значение 1
29 Записывает в RootComponent значение ParticleSystemComponent
31 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
33   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent0"))
35   Если (!IsRunningCommandlet())
38     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTextureObject; FName ID_Effects; FText NAME_Effects; FConstructorStatics() : SpriteTextureObject(TEXT("/Engine/EditorResources/S_Emitter")) , ID_Effects(TEXT("Effects")) , NAME_Effects(NSLOCTEXT("SpriteCategory", "Effects", "Effects")) { } }
50     Объявляет — static FConstructorStatics ConstructorStatics;
52     Если (SpriteComponent)
54       Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTextureObject.Get()
55       Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
56       Записывает в SpriteComponent->bHiddenInGame значение true
57       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
58       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Effects
59       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Effects
60       Вызывает SpriteComponent->SetupAttachment(ParticleSystemComponent)
61       Записывает в SpriteComponent->bReceivesDecals значение false
64     Если (ArrowComponent)
66       Записывает в ArrowComponent->ArrowColor значение FColor(0, 255, 128)
68       Записывает в ArrowComponent->ArrowSize значение 1.5f
69       Записывает в ArrowComponent->bTreatAsASprite значение true
70       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
71       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Effects
72       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Effects
73       Вызывает ArrowComponent->SetupAttachment(ParticleSystemComponent)
74       Вызывает ArrowComponent->SetUsingAbsoluteScale(true)
```

<a id="sym-1341419"></a>

## AEmitter::AEmitter::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 43 · function

```
AEmitter::AEmitter::FConstructorStatics::FConstructorStatics()
```

AST · строки 43–48

```
44 Инициализирует — : SpriteTextureObject(TEXT("/Engine/EditorResources/S_Emitter")) , ID_Effects(TEXT("Effects")) , NAME_Effects(NSLOCTEXT("SpriteCategory", "Effects", "Effects"))
47 Пустое тело функции.
```

<a id="sym-1341420"></a>

## AEmitter::PostActorCreated

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 80 · function

```
void AEmitter::PostActorCreated()
```

AST · строки 80–88

```
82 Вызывает Super::PostActorCreated()
84 Если (ParticleSystemComponent && bPostUpdateTickGroup)
86   Вызывает ParticleSystemComponent->SetTickGroup(TG_PostUpdateWork)
```

<a id="sym-1341421"></a>

## AEmitter::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 90 · function

```
void AEmitter::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 90–95

```
92 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
94 Вызывает DOREPLIFETIME(AEmitter, bCurrentlyActive)
```

<a id="sym-1341422"></a>

## AEmitter::SetTemplate

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 97 · function

```
void AEmitter::SetTemplate(UParticleSystem * NewTemplate)
```

AST · строки 97–107

```
99 Если (ParticleSystemComponent)
101   Вызывает ParticleSystemComponent->SetTemplate(NewTemplate)
102   Если (bPostUpdateTickGroup)
104     Вызывает ParticleSystemComponent->SetTickGroup(TG_PostUpdateWork)
```

<a id="sym-1341423"></a>

## AEmitter::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 109 · function

```
void AEmitter::AutoPopulateInstanceProperties()
```

AST · строки 109–115

```
111 Если (ParticleSystemComponent)
113   Вызывает ParticleSystemComponent->AutoPopulateInstanceProperties()
```

<a id="sym-1341424"></a>

## AEmitter::CheckForErrors

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 118 · function

```
void AEmitter::CheckForErrors()
```

AST · строки 118–131

```
120 Вызывает Super::CheckForErrors()
123 Если (!ParticleSystemComponent && GetLevel())
125   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_ParticleSystemComponentNull", "Emitter actor has NULL ParticleSystemComponent property - please delete"))) ->AddToken(FMapErrorToken::Create(FMapErrors::ParticleSystemComponentNull))
```

<a id="sym-1341425"></a>

## AEmitter::GetDetailedInfoInternal

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 135 · function

```
FString AEmitter::GetDetailedInfoInternal() const
```

AST · строки 135–149

```
137 Объявляет — FString Result;
139 Если (ParticleSystemComponent)
141   Записывает в Result значение ParticleSystemComponent->GetDetailedInfoInternal()
143 Иначе
145   Записывает в Result значение TEXT("No_ParticleSystemComponent")
148 Возвращает Result
```

<a id="sym-1341426"></a>

## AEmitter::ResetInLevel

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 153 · function

```
void AEmitter::ResetInLevel()
```

AST · строки 153–165

```
155 Если (ParticleSystemComponent)
158   Вызывает ParticleSystemComponent->ResetParticles()
159   Вызывает ParticleSystemComponent->ActivateSystem(true)
160   Записывает в ParticleSystemComponent->bIsViewRelevanceDirty значение true
161   Вызывает ParticleSystemComponent->CachedViewRelevanceFlags.Empty()
162   Вызывает ParticleSystemComponent->ConditionalCacheViewRelevanceFlags()
163   Вызывает ParticleSystemComponent->ReregisterComponent()
```

<a id="sym-1341427"></a>

## AEmitter::PostInitializeComponents

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 168 · function

```
void AEmitter::PostInitializeComponents()
```

AST · строки 168–189

```
170 Вызывает Super::PostInitializeComponents()
173 Если (IsNetMode(NM_DedicatedServer) && (GetRemoteRole() == ROLE_None || bNetTemporary))
175   Вызывает SetLifeSpan(0.2f)
179 Если (ParticleSystemComponent)
181   Вызывает ParticleSystemComponent->OnSystemFinished.AddUniqueDynamic(this, &AEmitter::OnParticleSystemFinished)
182   Записывает в bCurrentlyActive значение ParticleSystemComponent->bAutoActivate
185 Если (ParticleSystemComponent && bPostUpdateTickGroup)
187   Вызывает ParticleSystemComponent->SetTickGroup(TG_PostUpdateWork)
```

<a id="sym-1341428"></a>

## AEmitter::OnRep_bCurrentlyActive

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 191 · function

```
void AEmitter::OnRep_bCurrentlyActive()
```

Передаёт управление ParticleSystemComponent->SetActive с аргументами bCurrentlyActive. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает ParticleSystemComponent->SetActive(bCurrentlyActive)
```

<a id="sym-1341429"></a>

## AEmitter::OnParticleSystemFinished

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 196 · function

```
void AEmitter::OnParticleSystemFinished(UParticleSystemComponent * FinishedComponent)
```

AST · строки 196–203

```
198 Если (bDestroyOnSystemFinish)
200   Вызывает SetLifeSpan(0.0001f)
202 Записывает в bCurrentlyActive значение false
```

<a id="sym-1341430"></a>

## AEmitter::Activate

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 205 · function

```
void AEmitter::Activate()
```

AST · строки 205–212

```
207 Если (ParticleSystemComponent)
209   Вызывает ParticleSystemComponent->ActivateSystem(false)
211 Записывает в bCurrentlyActive значение true
```

<a id="sym-1341431"></a>

## AEmitter::Deactivate

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 214 · function

```
void AEmitter::Deactivate()
```

AST · строки 214–221

```
216 Если (ParticleSystemComponent)
218   Вызывает ParticleSystemComponent->DeactivateSystem()
220 Записывает в bCurrentlyActive значение false
```

<a id="sym-1341432"></a>

## AEmitter::ToggleActive

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 223 · function

```
void AEmitter::ToggleActive()
```

AST · строки 223–230

```
225 Если (ParticleSystemComponent)
227   Вызывает ParticleSystemComponent->ToggleActive()
228   Записывает в bCurrentlyActive значение ParticleSystemComponent->IsActive()
```

<a id="sym-1341433"></a>

## AEmitter::IsActive

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 232 · function

```
bool AEmitter::IsActive() const
```

AST · строки 232–242

```
234 Если (ParticleSystemComponent)
238   Возвращает ParticleSystemComponent->IsActive()
241 Возвращает false
```

<a id="sym-1341434"></a>

## AEmitter::SetFloatParameter

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 244 · function

```
void AEmitter::SetFloatParameter(FName ParameterName,float Param)
```

AST · строки 244–250

```
246 Если (ParticleSystemComponent)
248   Вызывает ParticleSystemComponent->SetFloatParameter(ParameterName, Param)
```

<a id="sym-1341435"></a>

## AEmitter::SetVectorParameter

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 252 · function

```
void AEmitter::SetVectorParameter(FName ParameterName,FVector Param)
```

AST · строки 252–258

```
254 Если (ParticleSystemComponent)
256   Вызывает ParticleSystemComponent->SetVectorParameter(ParameterName, Param)
```

<a id="sym-1341436"></a>

## AEmitter::SetColorParameter

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 260 · function

```
void AEmitter::SetColorParameter(FName ParameterName,FLinearColor Param)
```

AST · строки 260–266

```
262 Если (ParticleSystemComponent)
264   Вызывает ParticleSystemComponent->SetColorParameter(ParameterName, Param)
```

<a id="sym-1341437"></a>

## AEmitter::SetActorParameter

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 268 · function

```
void AEmitter::SetActorParameter(FName ParameterName,AActor * Param)
```

AST · строки 268–274

```
270 Если (ParticleSystemComponent)
272   Вызывает ParticleSystemComponent->SetActorParameter(ParameterName, Param)
```

<a id="sym-1341438"></a>

## AEmitter::SetMaterialParameter

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 276 · function

```
void AEmitter::SetMaterialParameter(FName ParameterName,UMaterialInterface * Param)
```

AST · строки 276–282

```
278 Если (ParticleSystemComponent)
280   Вызывает ParticleSystemComponent->SetMaterialParameter(ParameterName, Param)
```

<a id="sym-1341439"></a>

## AEmitter::GetReferencedContentObjects

Source/Runtime/Engine/Private/Particles/Emitter.cpp, строка 286 · function

```
bool AEmitter::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 286–295

```
288 Вызывает Super::GetReferencedContentObjects(Objects)
290 Если (ParticleSystemComponent->Template)
292   Вызывает Objects.Add(ParticleSystemComponent->Template)
294 Возвращает true
```

<a id="sym-1341440"></a>

## FParticlePerfStatsListener_FXBudget::FParticlePerfStatsListener_FXBudget

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 108 · function

```
FParticlePerfStatsListener_FXBudget::FParticlePerfStatsListener_FXBudget()
```

AST · строки 108–114

```
109 Инициализирует — : GTHistory(GFXBudget_HistorySize) , GTConcurrentHistory(GFXBudget_HistorySize) , RTHistory(GFXBudget_HistorySize)
112 Пустое тело функции.
```

<a id="sym-1341441"></a>

## FParticlePerfStatsListener_FXBudget::NeedsWorldStats

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 116 · function

```
bool FParticlePerfStatsListener_FXBudget::NeedsWorldStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-1341442"></a>

## FParticlePerfStatsListener_FXBudget::NeedsSystemStats

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 117 · function

```
bool FParticlePerfStatsListener_FXBudget::NeedsSystemStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-1341443"></a>

## FParticlePerfStatsListener_FXBudget::NeedsComponentStats

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 118 · function

```
bool FParticlePerfStatsListener_FXBudget::NeedsComponentStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-1341444"></a>

## FParticlePerfStatsListener_FXBudget::Begin

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 120 · function

```
void FParticlePerfStatsListener_FXBudget::Begin()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1341445"></a>

## FParticlePerfStatsListener_FXBudget::End

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 121 · function

```
void FParticlePerfStatsListener_FXBudget::End()
```

Передаёт управление FFXBudget::SetWorstAdjustedUsage с аргументами 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает FFXBudget::SetWorstAdjustedUsage(0.0f)
```

<a id="sym-1341446"></a>

## FParticlePerfStatsListener_FXBudget::Tick

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 126 · function

```
bool FParticlePerfStatsListener_FXBudget::Tick()
```

AST · строки 126–212

```
128 Если (FFXBudget::Enabled())
130   Вызывает FParticlePerfStatsManager::ForAllWorldStats( [&](TWeakObjectPtr<const UWorld>& WeakWorld, TUniquePtr<FParticlePerfStats>& Stats) { GTHistory.AddCycles(Stats->GetGameThreadStats().GetTotalCycles_GTOnly()); GTConcurrentHistory.AddCycles(Stats->GetGameThreadStats().GetTotalCycles()); } )
138   Вызывает GTHistory.NextFrame()
139   Вызывает GTConcurrentHistory.NextFrame()
141   Если (GFXTimeOverride_GameThread >= 0.0f)
143     Записывает в AverageTimesMs.GT значение GFXTimeOverride_GameThread
145   Иначе
145     Если (GFXBudget_GameThread > 0.0f)
147       Записывает в AverageTimesMs.GT значение FPlatformTime::ToMilliseconds64(GTHistory.GetAverageCycles())
149     Иначе
151       Записывает в AverageTimesMs.GT значение 0.0f
154   Если (GFXTimeOverride_GameThreadConcurrent >= 0.0f)
156     Записывает в AverageTimesMs.GTConcurrent значение GFXTimeOverride_GameThreadConcurrent
158   Иначе
158     Если (GFXBudget_GameThreadConcurrent > 0.0f)
160       Записывает в AverageTimesMs.GTConcurrent значение FPlatformTime::ToMilliseconds64(GTConcurrentHistory.GetAverageCycles())
162     Иначе
164       Записывает в AverageTimesMs.GTConcurrent значение 0.0f
168   Объявляет — uint64 CurrentCylces = FPlatformTime::Cycles64();
169   Объявляет — float Dt = FPlatformTime::ToSeconds64(CurrentCylces - PrevTickCycles);
170   Записывает в PrevTickCycles значение CurrentCylces
171   Объявляет — FFXTimeData TargetUsage = GetUsage();
172   Объявляет — float AllowedChange = (GFXBudget_AdjustedUsageDecayRate * Dt);
173   Объявляет — auto UpdateUsage = [&](float Target, float& Current) { //We only ever move to lower usage slowly. Any higher usage is immediately applied. float NewVal = Current - AllowedChange; if (Target > NewVal) { NewVal = Target; } Current = FMath::Min(GFXBudget_AdjustedUsageMax, NewVal); };
183   Вызывает UpdateUsage(TargetUsage.GT, AdjustedUsage.GT)
184   Вызывает UpdateUsage(TargetUsage.GTConcurrent, AdjustedUsage.GTConcurrent)
185   Вызывает UpdateUsage(TargetUsage.RT, AdjustedUsage.RT)
187   Вызывает FFXBudget::SetWorstAdjustedUsage(FMath::Max3(AdjustedUsage.GT, AdjustedUsage.GTConcurrent, AdjustedUsage.RT))
190 Ветка препроцессора — #if WITH_PARTICLE_PERF_CSV_STATS
191   Если (FCsvProfiler* CSVProfiler = FCsvProfiler::Get())
193     Если (CSVProfiler->IsCapturing() && FParticlePerfStats::GetCSVStatsEnabled())
195       Объявляет — static FName GTUsageStat("Budget/GT");
196       Объявляет — static FName GTCNCUsageStat("Budget/GTCNC");
197       Объявляет — static FName RTUsageStat("Budget/RT");
198       Объявляет — static FName AdjustedUsageStat("Budget/Adjusted");
200       Объявляет — const FFXTimeData& Usage = FFXBudget::GetUsage();
201       Объявляет — float WorstAdjusted = FFXBudget::GetWorstAdjustedUsage();
203       Вызывает CSVProfiler->RecordCustomStat(GTUsageStat, CSV_CATEGORY_INDEX(Particles), Usage.GT, ECsvCustomStatOp::Set)
204       Вызывает CSVProfiler->RecordCustomStat(GTCNCUsageStat, CSV_CATEGORY_INDEX(Particles), Usage.GTConcurrent, ECsvCustomStatOp::Set)
205       Вызывает CSVProfiler->RecordCustomStat(RTUsageStat, CSV_CATEGORY_INDEX(Particles), Usage.RT, ECsvCustomStatOp::Set)
206       Вызывает CSVProfiler->RecordCustomStat(AdjustedUsageStat, CSV_CATEGORY_INDEX(Particles), WorstAdjusted, ECsvCustomStatOp::Set)
211 Возвращает true
```

<a id="sym-1341447"></a>

## FParticlePerfStatsListener_FXBudget::Tick::__anon81b815e70102

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 132 · function

```
FParticlePerfStatsListener_FXBudget::Tick::__anon81b815e70102(TWeakObjectPtr<const UWorld>& WeakWorld, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [&]
133 Вызывает GTHistory.AddCycles(Stats->GetGameThreadStats().GetTotalCycles_GTOnly())
134 Вызывает GTConcurrentHistory.AddCycles(Stats->GetGameThreadStats().GetTotalCycles())
```

<a id="sym-1341448"></a>

## FParticlePerfStatsListener_FXBudget::Tick::__anon81b815e70202

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 174 · function

```
FParticlePerfStatsListener_FXBudget::Tick::__anon81b815e70202(float Target, float& Current)
```

Лямбда AST · строки 174–182

```
173 Захват лямбды — [&]
176 Объявляет — float NewVal = Current - AllowedChange;
177 Если (Target > NewVal)
179   Записывает в NewVal значение Target
181 Записывает в Current значение FMath::Min(GFXBudget_AdjustedUsageMax, NewVal)
```

<a id="sym-1341449"></a>

## FParticlePerfStatsListener_FXBudget::TickRT

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 214 · function

```
void FParticlePerfStatsListener_FXBudget::TickRT()
```

AST · строки 214–237

```
216 Вызывает FParticlePerfStatsManager::ForAllWorldStats( [&](TWeakObjectPtr<const UWorld>& WeakWorld, TUniquePtr<FParticlePerfStats>& Stats) { RTHistory.AddCycles(Stats->GetRenderThreadStats().GetTotalCycles()); } )
223 Вызывает RTHistory.NextFrame()
225 Если (GFXTimeOverride_RenderThread >= 0.0f)
227   Записывает в AverageTimesMs.RT значение GFXTimeOverride_RenderThread
229 Иначе
229   Если (GFXBudget_RenderThread > 0.0f)
231     Записывает в AverageTimesMs.RT значение FPlatformTime::ToMilliseconds64(RTHistory.GetAverageCycles())
233   Иначе
235     Записывает в AverageTimesMs.RT значение 0.0f
```

<a id="sym-1341450"></a>

## FParticlePerfStatsListener_FXBudget::TickRT::__anon81b815e70302

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 218 · function

```
FParticlePerfStatsListener_FXBudget::TickRT::__anon81b815e70302(TWeakObjectPtr<const UWorld>& WeakWorld, TUniquePtr<FParticlePerfStats>& Stats)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [&]
219 Вызывает RTHistory.AddCycles(Stats->GetRenderThreadStats().GetTotalCycles())
```

<a id="sym-1341451"></a>

## FParticlePerfStatsListener_FXBudget::GetTime

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 240 · function

```
FFXTimeData FParticlePerfStatsListener_FXBudget::GetTime() const
```

AST · строки 240–240

```
240 Возвращает AverageTimesMs
```

<a id="sym-1341452"></a>

## FParticlePerfStatsListener_FXBudget::GetBudget

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 242 · function

```
FFXTimeData FParticlePerfStatsListener_FXBudget::GetBudget() const
```

Возвращает результат FFXTimeData с аргументами GFXBudget_GameThread, GFXBudget_GameThreadConcurrent, GFXBudget_RenderThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает FFXTimeData(GFXBudget_GameThread, GFXBudget_GameThreadConcurrent, GFXBudget_RenderThread)
```

<a id="sym-1341453"></a>

## FParticlePerfStatsListener_FXBudget::GetUsage

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 244 · function

```
FFXTimeData FParticlePerfStatsListener_FXBudget::GetUsage()
```

AST · строки 244–265

```
246 Объявляет — FFXTimeData Time = GetTime();
247 Объявляет — FFXTimeData Usage;
249 Если (GFXBudget_GameThread > 0.0f)
251   Записывает в Usage.GT значение Time.GT / GFXBudget_GameThread
254 Если (GFXBudget_GameThreadConcurrent > 0.0f)
256   Записывает в Usage.GTConcurrent значение Time.GTConcurrent / GFXBudget_GameThreadConcurrent
259 Если (GFXBudget_RenderThread > 0.0f)
261   Записывает в Usage.RT значение Time.RT / GFXBudget_RenderThread
264 Возвращает Usage
```

<a id="sym-1341454"></a>

## FParticlePerfStatsListener_FXBudget::GetAdjustedUsage

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 267 · function

```
FFXTimeData FParticlePerfStatsListener_FXBudget::GetAdjustedUsage() const
```

AST · строки 267–267

```
267 Возвращает AdjustedUsage
```

<a id="sym-1341455"></a>

## FFXBudget::GetTime

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 289 · function

```
FFXTimeData FFXBudget::GetTime()
```

AST · строки 289–299

```
291 Если (Enabled() && StatsListener.IsValid())
293   Возвращает StatsListener->GetTime()
295 Иначе
297   Возвращает FFXTimeData()
```

<a id="sym-1341456"></a>

## FFXBudget::GetBudget

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 301 · function

```
FFXTimeData FFXBudget::GetBudget()
```

Возвращает результат FFXTimeData с аргументами GFXBudget_GameThread, GFXBudget_GameThreadConcurrent, GFXBudget_RenderThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает FFXTimeData(GFXBudget_GameThread, GFXBudget_GameThreadConcurrent, GFXBudget_RenderThread)
```

<a id="sym-1341457"></a>

## FFXBudget::GetUsage

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 306 · function

```
FFXTimeData FFXBudget::GetUsage()
```

AST · строки 306–316

```
308 Если (Enabled() && StatsListener.IsValid())
310   Возвращает StatsListener->GetUsage()
312 Иначе
314   Возвращает FFXTimeData()
```

<a id="sym-1341458"></a>

## FFXBudget::GetAdjustedUsage

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 318 · function

```
FFXTimeData FFXBudget::GetAdjustedUsage()
```

AST · строки 318–328

```
320 Если (Enabled() && StatsListener.IsValid())
322   Возвращает StatsListener->GetAdjustedUsage()
324 Иначе
326   Возвращает FFXTimeData()
```

<a id="sym-1341459"></a>

## FFXBudget::Reset

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 330 · function

```
void FFXBudget::Reset()
```

AST · строки 330–338

```
332 Если (StatsListener.IsValid())
334   Вызывает FParticlePerfStatsManager::RemoveListener(StatsListener)
335   Записывает в StatsListener значение MakeShared<FParticlePerfStatsListener_FXBudget, ESPMode::ThreadSafe>()
336   Вызывает FParticlePerfStatsManager::AddListener(StatsListener)
```

<a id="sym-1341460"></a>

## FFXBudget::OnEnabledCVarChanged

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 340 · function

```
void FFXBudget::OnEnabledCVarChanged(IConsoleVariable * CVar)
```

Передаёт управление OnEnabledChangedInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает OnEnabledChangedInternal()
```

<a id="sym-1341461"></a>

## FFXBudget::SetEnabled

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 345 · function

```
void FFXBudget::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1341462"></a>

## FFXBudget::OnEnabledChangedInternal

Source/Runtime/Engine/Private/Particles/FXBudget.cpp, строка 350 · function

```
void FFXBudget::OnEnabledChangedInternal()
```

AST · строки 350–374

```
352 Ветка препроцессора — #if WITH_EDITOR
354   Вызывает SetEnabled(GFXBudget_EnabledInEditor && CVarFXBudget_Enabled->GetBool())
357 Если (bEnabled)
359   Если (!StatsListener.IsValid())
361     Записывает в StatsListener значение MakeShared<FParticlePerfStatsListener_FXBudget, ESPMode::ThreadSafe>()
362     Вызывает FParticlePerfStatsManager::AddListener(StatsListener)
365 Иначе
368   Если (StatsListener.IsValid())
370     Вызывает FParticlePerfStatsManager::RemoveListener(StatsListener)
371     Вызывает StatsListener.Reset()
```

<a id="sym-1341463"></a>

## IsParticleCollisionModeSupported

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 27 · function

```
bool IsParticleCollisionModeSupported(EShaderPlatform InPlatform,EParticleCollisionShaderMode InCollisionShaderMode)
```

AST · строки 27–40

```
29 Выбор ветви — switch (InCollisionShaderMode)
31   Ветка PCM_None
32     Возвращает true
33   Ветка PCM_DepthBuffer
34     Возвращает IsFeatureLevelSupported(InPlatform, ERHIFeatureLevel::SM5)
35   Ветка PCM_DistanceField
36     Возвращает FDataDrivenShaderPlatformInfo::GetSupportsDistanceFields(InPlatform)
38 Вызывает check(0)
39 Возвращает IsFeatureLevelSupported(InPlatform, ERHIFeatureLevel::SM5)
```

<a id="sym-1341464"></a>

## FFXSystemInterface::FFXInterfaceDeletor::operator ()

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 42 · function

```
void FFXSystemInterface::FFXInterfaceDeletor::operator ()(FFXSystemInterface * ObjectToDelete) const
```

Границы Ctags · строки 42–51

```
44 Вызывает ENQUEUE_RENDER_COMMAND(FFXInterfaceDeletor) ( [ObjectToDelete](FRHICommandListImmediate&) { delete ObjectToDelete; } )
```

<a id="sym-1341465"></a>

## FFXSystemInterface::FFXInterfaceDeletor::operator ()::__anon586f60910102

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 47 · function

```
FFXSystemInterface::FFXInterfaceDeletor::operator ()::__anon586f60910102(FRHICommandListImmediate&)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [ObjectToDelete]
48 Операция — delete ObjectToDelete
```

<a id="sym-1341466"></a>

## FFXSystemInterface::Create

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 57 · function

```
TSharedRef<FFXSystemInterface> FFXSystemInterface::Create(ERHIFeatureLevel::Type InFeatureLevel,FSceneInterface * Scene)
```

AST · строки 57–96

```
59 Вызывает check(Scene)
60 Объявляет — EShaderPlatform InShaderPlatform = Scene->GetShaderPlatform();
64 Объявляет — TRefCountPtr<FGPUSortManager> GPUSortManager = new FGPUSortManager(InFeatureLevel);
66 Если (CreateCustomFXDelegates.Num())
68   Объявляет — TSharedRef<FFXSystemSet> Set = MakeShareable(new FFXSystemSet(GPUSortManager), FFXInterfaceDeletor());
69   Вызывает Scene->SetFXSystem(&Set.Get())
70   Вызывает Set->SetSceneInterface(Scene)
71   Вызывает Set->SetScene((FScene*)Scene)
73   Вызывает Set->FXSystems.Emplace(MakeShareable(new FFXSystem(InFeatureLevel, InShaderPlatform, GPUSortManager), FFXInterfaceDeletor()))
75   Цикл — for (TMap<FName, FCreateCustomFXSystemDelegate>::TConstIterator Ite(CreateCustomFXDelegates); Ite; ++Ite)
77     Объявляет — FFXSystemInterface* CustomFX = Ite.Value().Execute(InFeatureLevel, InShaderPlatform, GPUSortManager);
78     Если (CustomFX)
80       Вызывает CustomFX->SetSceneInterface(Scene)
81       Вызывает CustomFX->SetScene((FScene*)Scene)
82       Вызывает Set->FXSystems.Emplace(MakeShareable(CustomFX, FFXInterfaceDeletor()))
85   Возвращает Set
87 Иначе
89   Объявляет — TSharedRef<FFXSystemInterface> Ret = MakeShareable(new FFXSystem(InFeatureLevel, InShaderPlatform, GPUSortManager), FFXInterfaceDeletor());
90   Вызывает Scene->SetFXSystem(&Ret.Get())
91   Вызывает Ret->SetSceneInterface(Scene)
92   Вызывает Ret->SetScene((FScene*)Scene)
93   Возвращает Ret
```

<a id="sym-1341467"></a>

## FFXSystemInterface::QueueDestroyGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 97 · function

```
void FFXSystemInterface::QueueDestroyGPUSimulation(FFXSystemInterface * FXSystem)
```

AST · строки 97–105

```
99 Вызывает check(FXSystem)
100 Вызывает ENQUEUE_RENDER_COMMAND(FDestroyGPUSimulationCommand)( [FXSystem](FRHICommandList& RHICmdList) { FXSystem->DestroyGPUSimulation(); })
```

<a id="sym-1341468"></a>

## FFXSystemInterface::QueueDestroyGPUSimulation::__anon586f60910202

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 102 · function

```
FFXSystemInterface::QueueDestroyGPUSimulation::__anon586f60910202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [FXSystem]
103 Вызывает FXSystem->DestroyGPUSimulation()
```

<a id="sym-1341469"></a>

## FFXSystemInterface::MarkPendingKill

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 107 · function

```
void FFXSystemInterface::MarkPendingKill(FFXSystemInterface * FXSystem)
```

AST · строки 107–111

```
109 Вызывает check(FXSystem)
110 Вызывает FXSystem->OnMarkPendingKill()
```

<a id="sym-1341470"></a>

## FFXSystemInterface::Destroy

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 113 · function

```
void FFXSystemInterface::Destroy(FFXSystemInterface * FXSystem)
```

Передаёт управление MarkPendingKill с аргументами FXSystem. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает MarkPendingKill(FXSystem)
```

<a id="sym-1341471"></a>

## FFXSystemInterface::RegisterCustomFXSystem

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 118 · function

```
void FFXSystemInterface::RegisterCustomFXSystem(const FName & InterfaceName,const FCreateCustomFXSystemDelegate & InCreateDelegate)
```

Передаёт управление CreateCustomFXDelegates.Add с аргументами InterfaceName, InCreateDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает CreateCustomFXDelegates.Add(InterfaceName, InCreateDelegate)
```

<a id="sym-1341472"></a>

## FFXSystemInterface::UnregisterCustomFXSystem

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 123 · function

```
void FFXSystemInterface::UnregisterCustomFXSystem(const FName & InterfaceName)
```

Передаёт управление CreateCustomFXDelegates.Remove с аргументами InterfaceName. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает CreateCustomFXDelegates.Remove(InterfaceName)
```

<a id="sym-1341473"></a>

## FFXSystem::FFXSystem

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 234 · function

```
FFXSystem::FFXSystem(ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform,FGPUSortManager * InGPUSortManager)
```

AST · строки 234–263

```
235 Инициализирует — : ParticleSimulationResources(NULL) , FeatureLevel(InFeatureLevel) , GPUSortManager(nullptr) #if WITH_EDITOR , bSuspended(false)
243 Если (FeatureLevel >= ERHIFeatureLevel::SM5)
245   Записывает в GPUSortManager значение InGPUSortManager
248 Вызывает InitGPUSimulation()
254 Если (GPUSortManager)
256   Вызывает GPUSortManager->Register(FGPUSortKeyGenDelegate::CreateLambda([this](FRHICommandListImmediate& RHICmdList, int32 BatchId, int32 NumElementsInBatch, EGPUSortFlags Flags, FRHIUnorderedAccessView* KeysUAV, FRHIUnorderedAccessView* ValuesUAV) { GenerateSortKeys(RHICmdList, BatchId, NumElementsInBatch, Flags, KeysUAV, ValuesUAV); }), EGPUSortFlags::LowPrecisionKeys | EGPUSortFlags::KeyGenAfterPostRenderOpaque | EGPUSortFlags::AnySortLocation | EGPUSortFlags::ValuesAsG16R16F, Name)
```

<a id="sym-1341474"></a>

## FFXSystem::FFXSystem::__anon586f60910302

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 257 · function

```
FFXSystem::FFXSystem::__anon586f60910302(FRHICommandListImmediate& RHICmdList, int32 BatchId, int32 NumElementsInBatch, EGPUSortFlags Flags, FRHIUnorderedAccessView* KeysUAV, FRHIUnorderedAccessView* ValuesUAV)
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — [this]
258 Вызывает GenerateSortKeys(RHICmdList, BatchId, NumElementsInBatch, Flags, KeysUAV, ValuesUAV)
```

<a id="sym-1341475"></a>

## FFXSystem::~FFXSystem

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 265 · function

```
FFXSystem::~FFXSystem()
```

AST · строки 265–269

```
267 Вызывает ensure(GPUSimulations.Num() == 0)
268 Вызывает ensure(VectorFields.Num() == 0)
```

<a id="sym-1341476"></a>

## FFXSystem::GetInterface

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 273 · function

```
FFXSystemInterface * FFXSystem::GetInterface(const FName & InName)
```

AST · строки 273–276

```
275 Возвращает InName == Name ? this : nullptr
```

<a id="sym-1341477"></a>

## FFXSystem::Tick

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 278 · function

```
void FFXSystem::Tick(UWorld * World,float DeltaSeconds)
```

AST · строки 278–297

```
280 Если (RHISupportsGPUParticles())
283   Если (FXConsoleVariables::TestGPUSort.GetValueOnGameThread() != 0)
285     Вызывает TestGPUSort((EGPUSortTest)FXConsoleVariables::TestGPUSort.GetValueOnGameThread(), GetFeatureLevel())
287     Объявляет — static IConsoleVariable* CVarTestGPUSort = IConsoleManager::Get().FindConsoleVariable(TEXT("FX.TestGPUSort"));
290     Вызывает CVarTestGPUSort->Set(0, ECVF_SetByCode)
295   Вызывает GParticleCurveTexture.SubmitPendingCurves()
```

<a id="sym-1341478"></a>

## FFXSystem::OnMarkPendingKill

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 299 · function

```
void FFXSystem::OnMarkPendingKill()
```

AST · строки 299–319

```
301 Вызывает FFXSystemInterface::OnMarkPendingKill()
304 Вызывает ENQUEUE_RENDER_COMMAND(FOnMarkPendingKill)( [this](FRHICommandListImmediate&) { for (FVectorFieldInstance* VectorFieldInstance : VectorFields) { if (VectorFieldInstance) { delete VectorFieldInstance; } } VectorFields.Empty(); DestroyGPUSimulation(); } )
```

<a id="sym-1341479"></a>

## FFXSystem::OnMarkPendingKill::__anon586f60910402

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 306 · function

```
FFXSystem::OnMarkPendingKill::__anon586f60910402(FRHICommandListImmediate&)
```

Лямбда AST · строки 306–317

```
305 Захват лямбды — [this]
307 Перебор — for (FVectorFieldInstance* VectorFieldInstance : VectorFields)
309   Если (VectorFieldInstance)
311     Операция — delete VectorFieldInstance
314 Вызывает VectorFields.Empty()
316 Вызывает DestroyGPUSimulation()
```

<a id="sym-1341480"></a>

## FFXSystem::Suspend

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 322 · function

```
void FFXSystem::Suspend()
```

AST · строки 322–329

```
324 Если (!bSuspended && RHISupportsGPUParticles())
326   Вызывает ReleaseGPUResources()
327   Записывает в bSuspended значение true
```

<a id="sym-1341481"></a>

## FFXSystem::Resume

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 331 · function

```
void FFXSystem::Resume()
```

AST · строки 331–338

```
333 Если (bSuspended && RHISupportsGPUParticles())
335   Записывает в bSuspended значение false
336   Вызывает InitGPUResources()
```

<a id="sym-1341482"></a>

## FFXSystem::AddVectorField

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 345 · function

```
void FFXSystem::AddVectorField(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 345–372

```
347 Если (RHISupportsGPUParticles())
349   Вызывает check( VectorFieldComponent->VectorFieldInstance == NULL )
350   Вызывает checkSlow( VectorFieldComponent->FXSystem && VectorFieldComponent->FXSystem->GetInterface(Name) == this )
352   Если ( VectorFieldComponent->VectorField && !IsPendingKill() )
354     Объявляет — FVectorFieldInstance* Instance = new FVectorFieldInstance();
355     Вызывает VectorFieldComponent->VectorField->InitInstance(Instance, /*bPreviewInstance=*/ false)
356     Записывает в VectorFieldComponent->VectorFieldInstance значение Instance
357     Записывает в Instance->WorldBounds значение VectorFieldComponent->Bounds.GetBox()
358     Записывает в Instance->Intensity значение VectorFieldComponent->Intensity
359     Записывает в Instance->Tightness значение VectorFieldComponent->Tightness
361     Объявляет — FFXSystem* FXSystem = this;
362     Объявляет — FMatrix ComponentToWorld = VectorFieldComponent->GetComponentTransform().ToMatrixWithScale();
363     Вызывает ENQUEUE_RENDER_COMMAND(FAddVectorFieldCommand)( [FXSystem, Instance, ComponentToWorld](FRHICommandListImmediate& RHICmdList) { Instance->UpdateTransforms( ComponentToWorld ); Instance->Index = FXSystem->VectorFields.AddUninitialized().Index; FXSystem->VectorFields[ Instance->Index ] = Instance; })
```

<a id="sym-1341483"></a>

## FFXSystem::AddVectorField::__anon586f60910502

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 365 · function

```
FFXSystem::AddVectorField::__anon586f60910502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 365–369

```
364 Захват лямбды — [FXSystem, Instance, ComponentToWorld]
366 Вызывает Instance->UpdateTransforms( ComponentToWorld )
367 Записывает в Instance->Index значение FXSystem->VectorFields.AddUninitialized().Index
368 Записывает в FXSystem->VectorFields[ Instance->Index ] значение Instance
```

<a id="sym-1341484"></a>

## FFXSystem::RemoveVectorField

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 374 · function

```
void FFXSystem::RemoveVectorField(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 374–398

```
376 Если (RHISupportsGPUParticles())
378   Вызывает checkSlow(VectorFieldComponent->FXSystem && VectorFieldComponent->FXSystem->GetInterface(Name) == this)
380   Объявляет — FVectorFieldInstance* Instance = VectorFieldComponent->VectorFieldInstance;
381   Записывает в VectorFieldComponent->VectorFieldInstance значение NULL
384   Если ( Instance && !IsPendingKill() )
386     Объявляет — FFXSystem* FXSystem = this;
387     Вызывает ENQUEUE_RENDER_COMMAND(FRemoveVectorFieldCommand)( [FXSystem, Instance](FRHICommandListImmediate& RHICmdList) { if ( Instance->Index != INDEX_NONE ) { FXSystem->VectorFields.RemoveAt( Instance->Index ); delete Instance; } })
```

<a id="sym-1341485"></a>

## FFXSystem::RemoveVectorField::__anon586f60910602

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 389 · function

```
FFXSystem::RemoveVectorField::__anon586f60910602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 389–395

```
388 Захват лямбды — [FXSystem, Instance]
390 Если ( Instance->Index != INDEX_NONE )
392   Вызывает FXSystem->VectorFields.RemoveAt( Instance->Index )
393   Операция — delete Instance
```

<a id="sym-1341486"></a>

## FFXSystem::UpdateVectorField

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 400 · function

```
void FFXSystem::UpdateVectorField(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 400–435

```
402 Если (RHISupportsGPUParticles())
404   Вызывает checkSlow(VectorFieldComponent->FXSystem && VectorFieldComponent->FXSystem->GetInterface(Name) == this)
406   Объявляет — FVectorFieldInstance* Instance = VectorFieldComponent->VectorFieldInstance;
408   Если ( Instance && !IsPendingKill() )
410     Операция — struct FUpdateVectorFieldParams { FBox Bounds; FMatrix ComponentToWorld; float Intensity; float Tightness; }
418     Объявляет — FUpdateVectorFieldParams UpdateParams;
419     Записывает в UpdateParams.Bounds значение VectorFieldComponent->Bounds.GetBox()
420     Записывает в UpdateParams.ComponentToWorld значение VectorFieldComponent->GetComponentTransform().ToMatrixWithScale()
421     Записывает в UpdateParams.Intensity значение VectorFieldComponent->Intensity
422     Записывает в UpdateParams.Tightness значение VectorFieldComponent->Tightness
424     Объявляет — FFXSystem* FXSystem = this;
425     Вызывает ENQUEUE_RENDER_COMMAND(FUpdateVectorFieldCommand)( [FXSystem, Instance, UpdateParams](FRHICommandListImmediate& RHICmdList) { Instance->WorldBounds = UpdateParams.Bounds; Instance->Intensity = UpdateParams.Intensity; Instance->Tightness = UpdateParams.Tightness; Instance->UpdateTransforms( UpdateParams.ComponentToWorld ); })
```

<a id="sym-1341487"></a>

## FFXSystem::UpdateVectorField::__anon586f60910702

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 427 · function

```
FFXSystem::UpdateVectorField::__anon586f60910702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 427–432

```
426 Захват лямбды — [FXSystem, Instance, UpdateParams]
428 Записывает в Instance->WorldBounds значение UpdateParams.Bounds
429 Записывает в Instance->Intensity значение UpdateParams.Intensity
430 Записывает в Instance->Tightness значение UpdateParams.Tightness
431 Вызывает Instance->UpdateTransforms( UpdateParams.ComponentToWorld )
```

<a id="sym-1341488"></a>

## FFXSystem::DrawDebug

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 441 · function

```
void FFXSystem::DrawDebug(FCanvas * Canvas)
```

AST · строки 441–448

```
443 Если (FXConsoleVariables::VisualizeGPUSimulation > 0 && RHISupportsGPUParticles())
446   Вызывает VisualizeGPUParticles(Canvas)
```

<a id="sym-1341489"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 450 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(FXSystemPreInitViews)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1341490"></a>

## FFXSystem::PreInitViews

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 452 · function

```
void FFXSystem::PreInitViews(FRDGBuilder & GraphBuilder,bool bAllowGPUParticleUpdate,const TArrayView<const FSceneViewFamily * > & ViewFamilies,const FSceneViewFamily * CurrentFamily)
```

AST · строки 452–460

```
454 Если (RHISupportsGPUParticles())
458   Вызывает AdvanceGPUParticleFrame(GraphBuilder.RHICmdList, bAllowGPUParticleUpdate)
```

<a id="sym-1341491"></a>

## FFXSystem::PostInitViews

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 462 · function

```
void FFXSystem::PostInitViews(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,bool bAllowGPUParticleUpdate)
```

AST · строки 462–465

```
463 Пустое тело функции.
```

<a id="sym-1341492"></a>

## FFXSystem::UsesGlobalDistanceField

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 467 · function

```
bool FFXSystem::UsesGlobalDistanceField() const
```

AST · строки 467–475

```
469 Если (RHISupportsGPUParticles())
471   Возвращает UsesGlobalDistanceFieldInternal()
474 Возвращает false
```

<a id="sym-1341493"></a>

## FFXSystem::UsesDepthBuffer

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 477 · function

```
bool FFXSystem::UsesDepthBuffer() const
```

AST · строки 477–485

```
479 Если (RHISupportsGPUParticles())
481   Возвращает UsesDepthBufferInternal()
484 Возвращает false
```

<a id="sym-1341494"></a>

## FFXSystem::RequiresEarlyViewUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 487 · function

```
bool FFXSystem::RequiresEarlyViewUniformBuffer() const
```

AST · строки 487–495

```
489 Если (RHISupportsGPUParticles())
491   Возвращает RequiresEarlyViewUniformBufferInternal()
494 Возвращает false
```

<a id="sym-1341495"></a>

## FFXSystem::RequiresRayTracingScene

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 497 · function

```
bool FFXSystem::RequiresRayTracingScene() const
```

AST · строки 497–505

```
499 Если (RHISupportsGPUParticles())
501   Возвращает RequiresRayTracingSceneInternal()
504 Возвращает false
```

<a id="sym-1341496"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 507 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(FXSystemPreRender)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1341497"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 508 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(FXSystemPostRenderOpaque)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1341498"></a>

## FFXSystem::PreRender

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 510 · function

```
void FFXSystem::PreRender(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleSceneUpdate)
```

AST · строки 510–541

```
512 Записывает в bAllowGPUParticleSceneUpdate значение bAllowGPUParticleSceneUpdate && Views.Num() > 0 && Views[0].AllowGPUParticleUpdate()
514 Если (RHISupportsGPUParticles() && bAllowGPUParticleSceneUpdate)
516   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FXSystemPreRender, "FXSystemPreRender")
517   Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, FXSystem)
519   Объявляет — TUniformBufferRef<FViewUniformShaderParameters> ViewUniformBuffer = Views[0].ViewUniformBuffer;
520   Объявляет — const FGlobalDistanceFieldParameterData* GlobalDistanceFieldParameterData = GetRendererModule().GetGlobalDistanceFieldParameterData(Views[0]);
522   Вызывает AddPass( GraphBuilder, RDG_EVENT_NAME("FFXSystem::PreRender"), [this, ViewUniformBuffer, GlobalDistanceFieldParameterData](FRHICommandListImmediate& RHICmdList) { //SCOPE_CYCLE_COUNTER(STAT_FDeferredShadingSceneRenderer_FXSystem_PostRenderOpaque); SCOPED_DRAW_EVENT(RHICmdList, GPUParticles_PreRender); UpdateMultiGPUResources(RHICmdList); SimulateGPUParticles(RHICmdList, EParticleSimulatePhase::Main, {}, nullptr); if (IsParticleCollisionModeSupported(GetShaderPlatform(), PCM_DistanceField)) { SimulateGPUParticles(RHICmdList, EParticleSimulatePhase::CollisionDistanceField, ViewUniformBuffer, GlobalDistanceFieldParameterData); } } )
```

<a id="sym-1341499"></a>

## FFXSystem::PreRender::__anon586f60910802

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 526 · function

```
FFXSystem::PreRender::__anon586f60910802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 526–538

```
525 Захват лямбды — [this, ViewUniformBuffer, GlobalDistanceFieldParameterData]
529 Вызывает SCOPED_DRAW_EVENT(RHICmdList, GPUParticles_PreRender)
530 Вызывает UpdateMultiGPUResources(RHICmdList)
532 Вызывает SimulateGPUParticles(RHICmdList, EParticleSimulatePhase::Main, {}, nullptr)
534 Если (IsParticleCollisionModeSupported(GetShaderPlatform(), PCM_DistanceField))
536   Вызывает SimulateGPUParticles(RHICmdList, EParticleSimulatePhase::CollisionDistanceField, ViewUniformBuffer, GlobalDistanceFieldParameterData)
```

<a id="sym-1341500"></a>

## FFXSystem::PostRenderOpaque

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 543 · function

```
void FFXSystem::PostRenderOpaque(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleUpdate)
```

AST · строки 543–562

```
545 Записывает в bAllowGPUParticleUpdate значение bAllowGPUParticleUpdate && Views.Num() > 0 && Views[0].AllowGPUParticleUpdate()
547 Если (RHISupportsGPUParticles() && IsParticleCollisionModeSupported(GetShaderPlatform(), PCM_DepthBuffer) && bAllowGPUParticleUpdate)
549   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FXSystemPostRenderOpaque, "FXSystemPostRenderOpaque")
550   Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, FXSystem)
552   Объявляет — TUniformBufferRef<FViewUniformShaderParameters> ViewUniformBuffer = Views[0].ViewUniformBuffer;
554   Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("FFXSystem::PostRenderOpaque"), [this, ViewUniformBuffer](FRHICommandListImmediate& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, GPUParticles_PostRenderOpaque); SimulateGPUParticles(RHICmdList, EParticleSimulatePhase::CollisionDepthBuffer, ViewUniformBuffer, nullptr); } )
```

<a id="sym-1341501"></a>

## FFXSystem::PostRenderOpaque::__anon586f60910902

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 556 · function

```
FFXSystem::PostRenderOpaque::__anon586f60910902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 556–559

```
555 Захват лямбды — [this, ViewUniformBuffer]
557 Вызывает SCOPED_DRAW_EVENT(RHICmdList, GPUParticles_PostRenderOpaque)
558 Вызывает SimulateGPUParticles(RHICmdList, EParticleSimulatePhase::CollisionDepthBuffer, ViewUniformBuffer, nullptr)
```

<a id="sym-1341502"></a>

## FFXSystem::GetGPUSortManager

Source/Runtime/Engine/Private/Particles/FXSystem.cpp, строка 564 · function

```
FGPUSortManager * FFXSystem::GetGPUSortManager() const
```

AST · строки 564–567

```
566 Возвращает GPUSortManager
```

<a id="sym-1341503"></a>

## IsParticleCollisionModeSupported

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 63 · prototype

```
bool IsParticleCollisionModeSupported(EShaderPlatform InPlatform,EParticleCollisionShaderMode InCollisionShaderMode)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341463)

Комментарий исходника

```
Helper function to determine whether the given particle collision shader mode is supported on the given shader platform
```

<a id="sym-1341504"></a>

## GetLastParticleSimulationPhase

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 65 · function

```
EParticleSimulatePhase::Type GetLastParticleSimulationPhase(EShaderPlatform InPlatform)
```

AST · строки 65–68

```
67 Возвращает (IsParticleCollisionModeSupported(InPlatform, PCM_DepthBuffer) ? EParticleSimulatePhase::Last : EParticleSimulatePhase::Main)
```

<a id="sym-1341505"></a>

## FGPUSpriteVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 115 · prototype

```
FGPUSpriteVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FGPUSpriteVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1341506"></a>

## FGPUSpriteVertexFactory::FGPUSpriteVertexFactory

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 118 · function

```
FGPUSpriteVertexFactory::FGPUSpriteVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 118–121

```
119 Инициализирует — : FParticleVertexFactoryBase(InFeatureLevel)
120 Пустое тело функции.
```

<a id="sym-1341507"></a>

## FGPUSpriteVertexFactory::FGPUSpriteVertexFactory

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 140 · function

```
FGPUSpriteVertexFactory::FGPUSpriteVertexFactory()
```

AST · строки 140–148

```
141 Инициализирует — : FParticleVertexFactoryBase(PVFT_MAX, ERHIFeatureLevel::Num) , UnsortedParticleIndicesSRV(0) , PositionTextureRHI(nullptr) , VelocityTextureRHI(nullptr) , AttributesTextureRHI(nullptr) , LWCTile(FVector3f::ZeroVector) , TilePageScale(FVector3f::OneVector)
148 Пустое тело функции.
```

<a id="sym-1341508"></a>

## FGPUSpriteVertexFactory::InitRHI

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 153 · prototype

```
void FGPUSpriteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342069)

Комментарий исходника

```
Constructs render resources for this vertex factory.
```

<a id="sym-1341509"></a>

## FGPUSpriteVertexFactory::RendersPrimitivesAsCameraFacingSprites

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 154 · function

```
bool FGPUSpriteVertexFactory::RendersPrimitivesAsCameraFacingSprites() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-1341510"></a>

## FGPUSpriteVertexFactory::SetUnsortedParticleIndicesSRV

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 159 · function

```
void FGPUSpriteVertexFactory::SetUnsortedParticleIndicesSRV(FRHIShaderResourceView * VertexBuffer)
```

Выполняет присваивание UnsortedParticleIndicesSRV из VertexBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в UnsortedParticleIndicesSRV значение VertexBuffer
```

<a id="sym-1341511"></a>

## FGPUSpriteVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 167 · prototype

```
bool FGPUSpriteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342070)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1341512"></a>

## FGPUSpriteVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 172 · prototype

```
void FGPUSpriteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342071)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-1341513"></a>

## FGPUSpriteVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 177 · prototype

```
void FGPUSpriteVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342068)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1341514"></a>

## FFXSystem::FFXSystem

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 192 · prototype

```
FFXSystem::FFXSystem(ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform,FGPUSortManager * InGPUSortManager)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341473)

Комментарий исходника

```
Default constructoer.
```

<a id="sym-1341515"></a>

## FFXSystem::~FFXSystem

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 195 · prototype

```
FFXSystem::~FFXSystem()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341475)

Комментарий исходника

```
Destructor.
```

<a id="sym-1341516"></a>

## FFXSystem::GetInterface

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 198 · prototype

```
FFXSystemInterface * FFXSystem::GetInterface(const FName & InName)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341476)

<a id="sym-1341517"></a>

## FFXSystem::Tick

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 201 · prototype

```
void FFXSystem::Tick(UWorld * World,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341477)

Комментарий исходника

```
Begin FFXSystemInterface.
```

<a id="sym-1341518"></a>

## FFXSystem::OnMarkPendingKill

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 202 · prototype

```
void FFXSystem::OnMarkPendingKill()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341478)

<a id="sym-1341519"></a>

## FFXSystem::Suspend

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 204 · prototype

```
void FFXSystem::Suspend()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341480)

<a id="sym-1341520"></a>

## FFXSystem::Resume

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 205 · prototype

```
void FFXSystem::Resume()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341481)

<a id="sym-1341521"></a>

## FFXSystem::DrawDebug

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 207 · prototype

```
void FFXSystem::DrawDebug(FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341488)

<a id="sym-1341522"></a>

## FFXSystem::AddVectorField

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 208 · prototype

```
void FFXSystem::AddVectorField(UVectorFieldComponent * VectorFieldComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341482)

<a id="sym-1341523"></a>

## FFXSystem::RemoveVectorField

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 209 · prototype

```
void FFXSystem::RemoveVectorField(UVectorFieldComponent * VectorFieldComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341484)

<a id="sym-1341524"></a>

## FFXSystem::UpdateVectorField

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 210 · prototype

```
void FFXSystem::UpdateVectorField(UVectorFieldComponent * VectorFieldComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341486)

<a id="sym-1341525"></a>

## FFXSystem::CreateGPUSpriteEmitterInstance

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 211 · prototype

```
FParticleEmitterInstance * FFXSystem::CreateGPUSpriteEmitterInstance(IParticleEmitterInstanceOwner & InComponent,FGPUSpriteEmitterInfo & EmitterInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342253)

<a id="sym-1341526"></a>

## FFXSystem::PreInitViews

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 212 · prototype

```
void FFXSystem::PreInitViews(class FRDGBuilder & GraphBuilder,bool bAllowGPUParticleUpdate,const TArrayView<const FSceneViewFamily * > & ViewFamilies,const FSceneViewFamily * CurrentFamily)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341490)

<a id="sym-1341527"></a>

## FFXSystem::PostInitViews

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 213 · prototype

```
void FFXSystem::PostInitViews(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,bool bAllowGPUParticleUpdate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341491)

<a id="sym-1341528"></a>

## FFXSystem::UsesGlobalDistanceField

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 214 · prototype

```
bool FFXSystem::UsesGlobalDistanceField() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341492)

<a id="sym-1341529"></a>

## FFXSystem::UsesDepthBuffer

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 215 · prototype

```
bool FFXSystem::UsesDepthBuffer() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341493)

<a id="sym-1341530"></a>

## FFXSystem::RequiresEarlyViewUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 216 · prototype

```
bool FFXSystem::RequiresEarlyViewUniformBuffer() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341494)

<a id="sym-1341531"></a>

## FFXSystem::RequiresRayTracingScene

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 217 · prototype

```
bool FFXSystem::RequiresRayTracingScene() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341495)

<a id="sym-1341532"></a>

## FFXSystem::PreRender

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 218 · prototype

```
void FFXSystem::PreRender(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleUpdate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341498)

<a id="sym-1341533"></a>

## FFXSystem::PostRenderOpaque

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 219 · prototype

```
void FFXSystem::PostRenderOpaque(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleUpdate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341500)

<a id="sym-1341534"></a>

## FFXSystem::GetFeatureLevel

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 228 · function

```
ERHIFeatureLevel::Type FFXSystem::GetFeatureLevel() const
```

AST · строки 228–228

```
228 Возвращает FeatureLevel
```

<a id="sym-1341535"></a>

## FFXSystem::GetShaderPlatform

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 233 · function

```
EShaderPlatform FFXSystem::GetShaderPlatform() const
```

Возвращает результат индексирования GShaderPlatformForFeatureLevel значением FeatureLevel. Проверка допустимости индекса внутри оператора [] зависит от типа GShaderPlatformForFeatureLevel.

AST · строки 233–233

```
233 Возвращает GShaderPlatformForFeatureLevel[FeatureLevel]
```

<a id="sym-1341536"></a>

## FFXSystem::AddGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 239 · prototype

```
void FFXSystem::AddGPUSimulation(FParticleSimulationGPU * Simulation)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342233)

Комментарий исходника

```
Add a new GPU simulation to the system.
@param Simulation The GPU simulation to add.
```

<a id="sym-1341537"></a>

## FFXSystem::RemoveGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 245 · prototype

```
void FFXSystem::RemoveGPUSimulation(FParticleSimulationGPU * Simulation)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342235)

Комментарий исходника

```
Remove an existing GPU simulation to the system.
@param Simulation The GPU simulation to remove.
```

<a id="sym-1341538"></a>

## FFXSystem::OnSimulationPhaseChanged

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 251 · prototype

```
void FFXSystem::OnSimulationPhaseChanged(const FParticleSimulationGPU * Simulation,EParticleSimulatePhase::Type PrevPhase)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342249)

Комментарий исходника

```
Notifies the system that the SimulationPhase of a particular simulation has
changed.
```

<a id="sym-1341539"></a>

## FFXSystem::GetParticleSimulationResources

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 256 · function

```
FParticleSimulationResources * FFXSystem::GetParticleSimulationResources()
```

AST · строки 256–259

```
258 Возвращает ParticleSimulationResources
```

<a id="sym-1341540"></a>

## FFXSystem::AddSortedGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 271 · prototype

```
bool FFXSystem::AddSortedGPUSimulation(FRHICommandListBase & RHICmdList,FParticleSimulationGPU * Simulation,const FVector & ViewOrigin,bool bIsTranslucent,FGPUSortManager::FAllocationInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342237)

Комментарий исходника

```
Register work for GPU sorting (using the GPUSortManager). 
The initial keys and values are generated in the GenerateSortKeys() callback.

@param Simulation The simulation to be sorted.
@param ViewOrigin The origin of the view from which to sort.
@param bIsTranslucent Whether this is for sorting translucent particles or opaque particles, affect when the data is required for the rendering.
@param OutInfo The bindings for this GPU sort task, if success. 
@returns true if the work was registered, or false it GPU sorting is not available or impossible.
```

<a id="sym-1341541"></a>

## FFXSystem::GetGPUSortManager

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 274 · prototype

```
FGPUSortManager * FFXSystem::GetGPUSortManager() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341502)

Комментарий исходника

```
Get the shared SortManager, used in the rendering loop to call FGPUSortManager::OnPreRender() and FGPUSortManager::OnPostRenderOpaque()
```

<a id="sym-1341542"></a>

## FFXSystem::SetSceneTexturesUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 276 · function

```
void FFXSystem::SetSceneTexturesUniformBuffer(const TUniformBufferRef<FSceneTextureUniformParameters> & InSceneTexturesUniformParams)
```

Выполняет присваивание SceneTexturesUniformParams из InSceneTexturesUniformParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в SceneTexturesUniformParams значение InSceneTexturesUniformParams
```

<a id="sym-1341543"></a>

## FFXSystem::GenerateSortKeys

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 298 · prototype

```
void FFXSystem::GenerateSortKeys(FRHICommandListImmediate & RHICmdList,int32 BatchId,int32 NumElementsInBatch,EGPUSortFlags Flags,FRHIUnorderedAccessView * KeysUAV,FRHIUnorderedAccessView * ValuesUAV)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342238)

Комментарий исходника

```
Generate all the initial keys and values for a GPUSortManager sort batch.
Sort batches are created when GPU sort tasks are registered in AddSortedGPUSimulation().
Each sort task defines constraints about when the initial sort data can generated and
and when the sorted results are needed (see EGPUSortFlags for details).
Currently, for Cascade, all the sort tasks have the EGPUSortFlags::KeyGenAfterPostRenderOpaque flag
and so the callback registered in GPUSortManager->Register() only has the EGPUSortFlags::KeyGenAfterPostRenderOpaque usage.
This garanties that GenerateSortKeys() only gets called after PostRenderOpaque(), which is a constraint required because
cascade renders the GPU emitters after they have been ticked in PostRenderOpaque.
Note that this callback must only initialize the content for the elements that relates to the tasks it has registered in this batch.

@param RHICmdList The command list used to initiate the keys and values on GPU.
@param BatchId The GPUSortManager batch id (regrouping several similar sort tasks).
@param NumElementsInBatch The number of elements grouped in the batch (each element maps to a sort task)
@param Flags Details about the key precision (see EGPUSortFlags::AnyKeyPrecision) and the keygen location (see EGPUSortFlags::AnyKeyGenLocation).
@param KeysUAV The UAV that holds all the initial keys used to sort the values (being the particle indices here). 
@param ValuesUAV The UAV that holds the initial values (particle indices) to be sorted accordingly to the keys.
```

<a id="sym-1341544"></a>

## FFXSystem::InitGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 307 · prototype

```
void FFXSystem::InitGPUSimulation()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342229)

Комментарий исходника

```
Initializes GPU simulation for this system.
```

<a id="sym-1341545"></a>

## FFXSystem::DestroyGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 312 · prototype

```
void FFXSystem::DestroyGPUSimulation()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342230)

Комментарий исходника

```
Destroys any resources allocated for GPU simulation for this system.
```

<a id="sym-1341546"></a>

## FFXSystem::InitGPUResources

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 317 · prototype

```
void FFXSystem::InitGPUResources()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342231)

Комментарий исходника

```
Initializes GPU resources.
```

<a id="sym-1341547"></a>

## FFXSystem::ReleaseGPUResources

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 322 · prototype

```
void FFXSystem::ReleaseGPUResources()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342232)

Комментарий исходника

```
Releases GPU resources.
```

<a id="sym-1341548"></a>

## FFXSystem::AdvanceGPUParticleFrame

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 327 · prototype

```
void FFXSystem::AdvanceGPUParticleFrame(FRHICommandListImmediate & RHICmdList,bool bAllowGPUParticleUpdate)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342239)

Комментарий исходника

```
Prepares GPU particles for simulation and rendering in the next frame.
```

<a id="sym-1341549"></a>

## FFXSystem::UsesGlobalDistanceFieldInternal

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 329 · prototype

```
bool FFXSystem::UsesGlobalDistanceFieldInternal() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342241)

<a id="sym-1341550"></a>

## FFXSystem::UsesDepthBufferInternal

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 330 · prototype

```
bool FFXSystem::UsesDepthBufferInternal() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342242)

<a id="sym-1341551"></a>

## FFXSystem::RequiresEarlyViewUniformBufferInternal

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 331 · prototype

```
bool FFXSystem::RequiresEarlyViewUniformBufferInternal() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342243)

<a id="sym-1341552"></a>

## FFXSystem::RequiresRayTracingSceneInternal

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 332 · prototype

```
bool FFXSystem::RequiresRayTracingSceneInternal() const
```

[Разбор связанной реализации](symbols-1343.md#sym-1342244)

<a id="sym-1341553"></a>

## FFXSystem::UpdateMultiGPUResources

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 337 · prototype

```
void FFXSystem::UpdateMultiGPUResources(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342250)

Комментарий исходника

```
Updates resources used in a multi-GPU context
```

<a id="sym-1341554"></a>

## FFXSystem::SimulateGPUParticles

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 344 · prototype

```
void FFXSystem::SimulateGPUParticles(FRHICommandListImmediate & RHICmdList,EParticleSimulatePhase::Type Phase,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FGlobalDistanceFieldParameterData * GlobalDistanceFieldParameterData)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342245)

Комментарий исходника

```
Update particles simulated on the GPU.
@param Phase				Which emitters are being simulated.
@param CollisionView		View to be used for collision checks.
```

<a id="sym-1341555"></a>

## FFXSystem::VisualizeGPUParticles

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 355 · prototype

```
void FFXSystem::VisualizeGPUParticles(FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342251)

Комментарий исходника

```
Visualizes the current state of GPU particles.
@param Canvas The canvas on which to draw the visualization.
```

<a id="sym-1341556"></a>

## FFXSystem::SimulateGPUParticles_Internal

Source/Runtime/Engine/Private/Particles/FXSystemPrivate.h, строка 360 · prototype

```
void FFXSystem::SimulateGPUParticles_Internal(FRHICommandListImmediate & RHICmdList,EParticleSimulatePhase::Type Phase,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FGlobalDistanceFieldParameterData * GlobalDistanceFieldParameterData,FRHITexture * SceneDepthTexture,FRHITexture * GBufferATexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1341557"></a>

## FFXSystemSet::FFXSystemSet

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 12 · function

```
FFXSystemSet::FFXSystemSet(FGPUSortManager * InGPUSortManager)
```

AST · строки 12–15

```
13 Инициализирует — : GPUSortManager(InGPUSortManager)
14 Пустое тело функции.
```

<a id="sym-1341558"></a>

## FFXSystemSet::GetInterface

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 17 · function

```
FFXSystemInterface * FFXSystemSet::GetInterface(const FName & InName)
```

AST · строки 17–27

```
19 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
21   Если (FFXSystemInterface* FXSystemInterface = FXSystem->GetInterface(InName))
23     Возвращает FXSystemInterface
26 Возвращает nullptr
```

<a id="sym-1341559"></a>

## FFXSystemSet::Tick

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 29 · function

```
void FFXSystemSet::Tick(UWorld * World,float DeltaSeconds)
```

AST · строки 29–35

```
31 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
33   Вызывает FXSystem->Tick(World, DeltaSeconds)
```

<a id="sym-1341560"></a>

## FFXSystemSet::Suspend

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 39 · function

```
void FFXSystemSet::Suspend()
```

AST · строки 39–45

```
41 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
43   Вызывает FXSystem->Suspend()
```

<a id="sym-1341561"></a>

## FFXSystemSet::Resume

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 47 · function

```
void FFXSystemSet::Resume()
```

AST · строки 47–53

```
49 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
51   Вызывает FXSystem->Resume()
```

<a id="sym-1341562"></a>

## FFXSystemSet::DrawDebug

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 57 · function

```
void FFXSystemSet::DrawDebug(FCanvas * Canvas)
```

AST · строки 57–63

```
59 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
61   Вызывает FXSystem->DrawDebug(Canvas)
```

<a id="sym-1341563"></a>

## FFXSystemSet::ShouldDebugDraw_RenderThread

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 65 · function

```
bool FFXSystemSet::ShouldDebugDraw_RenderThread() const
```

AST · строки 65–75

```
67 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
69   Если (FXSystem->ShouldDebugDraw_RenderThread())
71     Возвращает true
74 Возвращает false
```

<a id="sym-1341564"></a>

## FFXSystemSet::DrawDebug_RenderThread

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 77 · function

```
void FFXSystemSet::DrawDebug_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const struct FScreenPassRenderTarget & Output)
```

AST · строки 77–83

```
79 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
81   Вызывает FXSystem->DrawDebug_RenderThread(GraphBuilder, View, Output)
```

<a id="sym-1341565"></a>

## FFXSystemSet::DrawSceneDebug_RenderThread

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 85 · function

```
void FFXSystemSet::DrawSceneDebug_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth)
```

AST · строки 85–91

```
87 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
89   Вызывает FXSystem->DrawSceneDebug_RenderThread(GraphBuilder, View, SceneColor, SceneDepth)
```

<a id="sym-1341566"></a>

## FFXSystemSet::AddVectorField

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 93 · function

```
void FFXSystemSet::AddVectorField(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 93–99

```
95 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
97   Вызывает FXSystem->AddVectorField(VectorFieldComponent)
```

<a id="sym-1341567"></a>

## FFXSystemSet::RemoveVectorField

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 101 · function

```
void FFXSystemSet::RemoveVectorField(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 101–107

```
103 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
105   Вызывает FXSystem->RemoveVectorField(VectorFieldComponent)
```

<a id="sym-1341568"></a>

## FFXSystemSet::UpdateVectorField

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 109 · function

```
void FFXSystemSet::UpdateVectorField(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 109–115

```
111 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
113   Вызывает FXSystem->UpdateVectorField(VectorFieldComponent)
```

<a id="sym-1341569"></a>

## FFXSystemSet::PreInitViews

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 117 · function

```
void FFXSystemSet::PreInitViews(FRDGBuilder & GraphBuilder,bool bAllowGPUParticleUpdate,const TArrayView<const FSceneViewFamily * > & ViewFamilies,const FSceneViewFamily * CurrentFamily)
```

AST · строки 117–123

```
119 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
121   Вызывает FXSystem->PreInitViews(GraphBuilder, bAllowGPUParticleUpdate, ViewFamilies, CurrentFamily)
```

<a id="sym-1341570"></a>

## FFXSystemSet::PostInitViews

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 125 · function

```
void FFXSystemSet::PostInitViews(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,bool bAllowGPUParticleUpdate)
```

AST · строки 125–131

```
127 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
129   Вызывает FXSystem->PostInitViews(GraphBuilder, Views, bAllowGPUParticleUpdate)
```

<a id="sym-1341571"></a>

## FFXSystemSet::UsesGlobalDistanceField

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 133 · function

```
bool FFXSystemSet::UsesGlobalDistanceField() const
```

AST · строки 133–143

```
135 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
137   Если (FXSystem->UsesGlobalDistanceField())
139     Возвращает true
142 Возвращает false
```

<a id="sym-1341572"></a>

## FFXSystemSet::UsesDepthBuffer

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 145 · function

```
bool FFXSystemSet::UsesDepthBuffer() const
```

AST · строки 145–155

```
147 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
149   Если (FXSystem->UsesDepthBuffer())
151     Возвращает true
154 Возвращает false
```

<a id="sym-1341573"></a>

## FFXSystemSet::RequiresEarlyViewUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 157 · function

```
bool FFXSystemSet::RequiresEarlyViewUniformBuffer() const
```

AST · строки 157–167

```
159 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
161   Если (FXSystem->RequiresEarlyViewUniformBuffer())
163     Возвращает true
166 Возвращает false
```

<a id="sym-1341574"></a>

## FFXSystemSet::RequiresRayTracingScene

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 169 · function

```
bool FFXSystemSet::RequiresRayTracingScene() const
```

AST · строки 169–179

```
171 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
173   Если (FXSystem->RequiresRayTracingScene())
175     Возвращает true
178 Возвращает false
```

<a id="sym-1341575"></a>

## FFXSystemSet::PreRender

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 181 · function

```
void FFXSystemSet::PreRender(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleSceneUpdate)
```

AST · строки 181–187

```
183 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
185   Вызывает FXSystem->PreRender(GraphBuilder, Views, SceneUniformBuffer, bAllowGPUParticleSceneUpdate)
```

<a id="sym-1341576"></a>

## FFXSystemSet::SetSceneTexturesUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 189 · function

```
void FFXSystemSet::SetSceneTexturesUniformBuffer(const TUniformBufferRef<FSceneTextureUniformParameters> & InSceneTexturesUniformParams)
```

AST · строки 189–195

```
191 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
193   Вызывает FXSystem->SetSceneTexturesUniformBuffer(InSceneTexturesUniformParams)
```

<a id="sym-1341577"></a>

## FFXSystemSet::PostRenderOpaque

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 197 · function

```
void FFXSystemSet::PostRenderOpaque(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleSceneUpdate)
```

AST · строки 197–203

```
199 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
201   Вызывает FXSystem->PostRenderOpaque(GraphBuilder, Views, SceneUniformBuffer, bAllowGPUParticleSceneUpdate)
```

<a id="sym-1341578"></a>

## FFXSystemSet::OnMarkPendingKill

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 205 · function

```
void FFXSystemSet::OnMarkPendingKill()
```

AST · строки 205–213

```
207 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
209   Вызывает FXSystem->OnMarkPendingKill()
212 Вызывает FFXSystemInterface::OnMarkPendingKill()
```

<a id="sym-1341579"></a>

## FFXSystemSet::DestroyGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 215 · function

```
void FFXSystemSet::DestroyGPUSimulation()
```

AST · строки 215–221

```
217 Перебор — for (const TSharedRef<FFXSystemInterface>& FXSystem : FXSystems)
219   Вызывает FXSystem->DestroyGPUSimulation()
```

<a id="sym-1341580"></a>

## FFXSystemSet::~FFXSystemSet

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 223 · function

```
FFXSystemSet::~FFXSystemSet()
```

Передаёт управление FXSystems.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает FXSystems.Empty()
```

<a id="sym-1341581"></a>

## FFXSystemSet::GetGPUSortManager

Source/Runtime/Engine/Private/Particles/FXSystemSet.cpp, строка 228 · function

```
FGPUSortManager * FFXSystemSet::GetGPUSortManager() const
```

AST · строки 228–231

```
230 Возвращает GPUSortManager
```

<a id="sym-1341582"></a>

## FFXSystemSet::FFXSystemSet

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 23 · prototype

```
FFXSystemSet::FFXSystemSet(FGPUSortManager * InGPUSortManager)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341557)

<a id="sym-1341583"></a>

## FFXSystemSet::GetInterface

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 27 · prototype

```
FFXSystemInterface * FFXSystemSet::GetInterface(const FName & InName)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341558)

<a id="sym-1341584"></a>

## FFXSystemSet::Tick

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 28 · prototype

```
void FFXSystemSet::Tick(UWorld * World,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341559)

<a id="sym-1341585"></a>

## FFXSystemSet::Suspend

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 31 · prototype

```
void FFXSystemSet::Suspend()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341560)

<a id="sym-1341586"></a>

## FFXSystemSet::Resume

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 32 · prototype

```
void FFXSystemSet::Resume()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341561)

<a id="sym-1341587"></a>

## FFXSystemSet::DrawDebug

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 35 · prototype

```
void FFXSystemSet::DrawDebug(FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341562)

<a id="sym-1341588"></a>

## FFXSystemSet::ShouldDebugDraw_RenderThread

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 36 · prototype

```
bool FFXSystemSet::ShouldDebugDraw_RenderThread() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341563)

<a id="sym-1341589"></a>

## FFXSystemSet::DrawDebug_RenderThread

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 37 · prototype

```
void FFXSystemSet::DrawDebug_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const struct FScreenPassRenderTarget & Output)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341564)

<a id="sym-1341590"></a>

## FFXSystemSet::DrawSceneDebug_RenderThread

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 38 · prototype

```
void FFXSystemSet::DrawSceneDebug_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341565)

<a id="sym-1341591"></a>

## FFXSystemSet::AddVectorField

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 39 · prototype

```
void FFXSystemSet::AddVectorField(UVectorFieldComponent * VectorFieldComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341566)

<a id="sym-1341592"></a>

## FFXSystemSet::RemoveVectorField

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 40 · prototype

```
void FFXSystemSet::RemoveVectorField(UVectorFieldComponent * VectorFieldComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341567)

<a id="sym-1341593"></a>

## FFXSystemSet::UpdateVectorField

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 41 · prototype

```
void FFXSystemSet::UpdateVectorField(UVectorFieldComponent * VectorFieldComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341568)

<a id="sym-1341594"></a>

## FFXSystemSet::PreInitViews

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 42 · prototype

```
void FFXSystemSet::PreInitViews(FRDGBuilder & GraphBuilder,bool bAllowGPUParticleUpdate,const TArrayView<const FSceneViewFamily * > & ViewFamilies,const FSceneViewFamily * CurrentFamily)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341569)

<a id="sym-1341595"></a>

## FFXSystemSet::PostInitViews

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 43 · prototype

```
void FFXSystemSet::PostInitViews(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,bool bAllowGPUParticleUpdate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341570)

<a id="sym-1341596"></a>

## FFXSystemSet::UsesGlobalDistanceField

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 44 · prototype

```
bool FFXSystemSet::UsesGlobalDistanceField() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341571)

<a id="sym-1341597"></a>

## FFXSystemSet::UsesDepthBuffer

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 45 · prototype

```
bool FFXSystemSet::UsesDepthBuffer() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341572)

<a id="sym-1341598"></a>

## FFXSystemSet::RequiresEarlyViewUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 46 · prototype

```
bool FFXSystemSet::RequiresEarlyViewUniformBuffer() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341573)

<a id="sym-1341599"></a>

## FFXSystemSet::RequiresRayTracingScene

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 47 · prototype

```
bool FFXSystemSet::RequiresRayTracingScene() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341574)

<a id="sym-1341600"></a>

## FFXSystemSet::PreRender

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 48 · prototype

```
void FFXSystemSet::PreRender(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleSceneUpdate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341575)

<a id="sym-1341601"></a>

## FFXSystemSet::PostRenderOpaque

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 49 · prototype

```
void FFXSystemSet::PostRenderOpaque(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleSceneUpdate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341577)

<a id="sym-1341602"></a>

## FFXSystemSet::OnMarkPendingKill

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 51 · prototype

```
void FFXSystemSet::OnMarkPendingKill()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341578)

<a id="sym-1341603"></a>

## FFXSystemSet::DestroyGPUSimulation

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 52 · prototype

```
void FFXSystemSet::DestroyGPUSimulation()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341579)

<a id="sym-1341604"></a>

## FFXSystemSet::GetGPUSortManager

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 55 · prototype

```
FGPUSortManager * FFXSystemSet::GetGPUSortManager() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341581)

Комментарий исходника

```
Get the shared SortManager, used in the rendering loop to call FGPUSortManager::OnPreRender() and FGPUSortManager::OnPostRenderOpaque()
```

<a id="sym-1341605"></a>

## FFXSystemSet::SetSceneTexturesUniformBuffer

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 57 · prototype

```
void FFXSystemSet::SetSceneTexturesUniformBuffer(const TUniformBufferRef<FSceneTextureUniformParameters> & InSceneTexturesUniformParams)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341576)

<a id="sym-1341606"></a>

## FFXSystemSet::~FFXSystemSet

Source/Runtime/Engine/Private/Particles/FXSystemSet.h, строка 62 · prototype

```
FFXSystemSet::~FFXSystemSet()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341580)

Комментарий исходника

```
By making the destructor protected, an instance must be destroyed via FFXSystemInterface::Destroy.
```

<a id="sym-1341607"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_BeamParticles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341608"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_BeamParticlesRenderCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341609"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_BeamParticlesSpawned)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341610"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_BeamParticlesUpdateCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341611"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_BeamParticlesUpdated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341612"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_BeamParticlesKilled)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341613"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_BeamParticlesTrianglesRendered)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341614"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_BeamSpawnTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341615"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_BeamFillVertexTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341616"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_BeamFillIndexTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341617"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_BeamRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341618"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_BeamTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341619"></a>

## FParticleBeam2EmitterInstance::FParticleBeam2EmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 57 · function

```
FParticleBeam2EmitterInstance::FParticleBeam2EmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 57–93

```
57 Инициализирует — : FParticleEmitterInstance(InComponent) , BeamTypeData(NULL) , BeamModule_Source(NULL) , BeamModule_Target(NULL) , BeamModule_Noise(NULL) , BeamModule_SourceModifier(NULL) , BeamModule_SourceModifier_Offset(-1) , BeamModule_TargetModifier(NULL) , BeamModule_TargetModifier_Offset(-1) , FirstEmission(true) , TickCount(0) , ForceSpawnCount(0) , BeamMethod(0) , BeamCount(0) , SourceActor(NULL) , SourceEmitter(NULL) , TargetActor(NULL) , TargetEmitter(NULL) , VertexCount(0) , TriangleCount(0)
79 Вызывает TextureTiles.Empty()
80 Вызывает UserSetSourceArray.Empty()
81 Вызывает UserSetSourceTangentArray.Empty()
82 Вызывает UserSetSourceStrengthArray.Empty()
83 Вызывает DistanceArray.Empty()
84 Вызывает TargetPointArray.Empty()
85 Вызывает TargetTangentArray.Empty()
86 Вызывает UserSetTargetStrengthArray.Empty()
87 Вызывает TargetPointSourceNames.Empty()
88 Вызывает UserSetTargetArray.Empty()
89 Вызывает UserSetTargetTangentArray.Empty()
90 Вызывает BeamTrianglesPerSheet.Empty()
92 Записывает в bIsBeam значение true
```

<a id="sym-1341620"></a>

## FParticleBeam2EmitterInstance::~FParticleBeam2EmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 96 · function

```
FParticleBeam2EmitterInstance::~FParticleBeam2EmitterInstance()
```

AST · строки 96–110

```
98 Вызывает TextureTiles.Empty()
99 Вызывает UserSetSourceArray.Empty()
100 Вызывает UserSetSourceTangentArray.Empty()
101 Вызывает UserSetSourceStrengthArray.Empty()
102 Вызывает DistanceArray.Empty()
103 Вызывает TargetPointArray.Empty()
104 Вызывает TargetTangentArray.Empty()
105 Вызывает UserSetTargetStrengthArray.Empty()
106 Вызывает TargetPointSourceNames.Empty()
107 Вызывает UserSetTargetArray.Empty()
108 Вызывает UserSetTargetTangentArray.Empty()
109 Вызывает BeamTrianglesPerSheet.Empty()
```

<a id="sym-1341621"></a>

## FParticleBeam2EmitterInstance::SetBeamEndPoint

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 117 · function

```
void FParticleBeam2EmitterInstance::SetBeamEndPoint(FVector NewEndPoint)
```

AST · строки 117–125

```
119 Если (UserSetTargetArray.Num() < 1)
121   Вызывает UserSetTargetArray.AddUninitialized(1)
124 Записывает в UserSetTargetArray[0] значение NewEndPoint
```

<a id="sym-1341622"></a>

## FParticleBeam2EmitterInstance::SetBeamSourcePoint

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 133 · function

```
void FParticleBeam2EmitterInstance::SetBeamSourcePoint(FVector NewSourcePoint,int32 SourceIndex)
```

AST · строки 133–143

```
135 Если (SourceIndex < 0)
136   Завершает вызов без значения
138 Если (UserSetSourceArray.Num() < (SourceIndex + 1))
140   Вызывает UserSetSourceArray.AddUninitialized((SourceIndex + 1) - UserSetSourceArray.Num())
142 Записывает в UserSetSourceArray[SourceIndex] значение NewSourcePoint
```

<a id="sym-1341623"></a>

## FParticleBeam2EmitterInstance::SetBeamSourceTangent

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 151 · function

```
void FParticleBeam2EmitterInstance::SetBeamSourceTangent(FVector NewTangentPoint,int32 SourceIndex)
```

AST · строки 151–161

```
153 Если (SourceIndex < 0)
154   Завершает вызов без значения
156 Если (UserSetSourceTangentArray.Num() < (SourceIndex + 1))
158   Вызывает UserSetSourceTangentArray.AddUninitialized((SourceIndex + 1) - UserSetSourceTangentArray.Num())
160 Записывает в UserSetSourceTangentArray[SourceIndex] значение NewTangentPoint
```

<a id="sym-1341624"></a>

## FParticleBeam2EmitterInstance::SetBeamSourceStrength

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 169 · function

```
void FParticleBeam2EmitterInstance::SetBeamSourceStrength(float NewSourceStrength,int32 SourceIndex)
```

AST · строки 169–179

```
171 Если (SourceIndex < 0)
172   Завершает вызов без значения
174 Если (UserSetSourceStrengthArray.Num() < (SourceIndex + 1))
176   Вызывает UserSetSourceStrengthArray.AddUninitialized((SourceIndex + 1) - UserSetSourceStrengthArray.Num())
178 Записывает в UserSetSourceStrengthArray[SourceIndex] значение NewSourceStrength
```

<a id="sym-1341625"></a>

## FParticleBeam2EmitterInstance::SetBeamTargetPoint

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 187 · function

```
void FParticleBeam2EmitterInstance::SetBeamTargetPoint(FVector NewTargetPoint,int32 TargetIndex)
```

AST · строки 187–197

```
189 Если (TargetIndex < 0)
190   Завершает вызов без значения
192 Если (UserSetTargetArray.Num() < (TargetIndex + 1))
194   Вызывает UserSetTargetArray.AddUninitialized((TargetIndex + 1) - UserSetTargetArray.Num())
196 Записывает в UserSetTargetArray[TargetIndex] значение NewTargetPoint
```

<a id="sym-1341626"></a>

## FParticleBeam2EmitterInstance::SetBeamTargetTangent

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 205 · function

```
void FParticleBeam2EmitterInstance::SetBeamTargetTangent(FVector NewTangentPoint,int32 TargetIndex)
```

AST · строки 205–215

```
207 Если (TargetIndex < 0)
208   Завершает вызов без значения
210 Если (UserSetTargetTangentArray.Num() < (TargetIndex + 1))
212   Вызывает UserSetTargetTangentArray.AddUninitialized((TargetIndex + 1) - UserSetTargetTangentArray.Num())
214 Записывает в UserSetTargetTangentArray[TargetIndex] значение NewTangentPoint
```

<a id="sym-1341627"></a>

## FParticleBeam2EmitterInstance::SetBeamTargetStrength

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 223 · function

```
void FParticleBeam2EmitterInstance::SetBeamTargetStrength(float NewTargetStrength,int32 TargetIndex)
```

AST · строки 223–233

```
225 Если (TargetIndex < 0)
226   Завершает вызов без значения
228 Если (UserSetTargetStrengthArray.Num() < (TargetIndex + 1))
230   Вызывает UserSetTargetStrengthArray.AddUninitialized((TargetIndex + 1) - UserSetTargetStrengthArray.Num())
232 Записывает в UserSetTargetStrengthArray[TargetIndex] значение NewTargetStrength
```

<a id="sym-1341628"></a>

## FParticleBeam2EmitterInstance::GetBeamEndPoint

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 243 · function

```
bool FParticleBeam2EmitterInstance::GetBeamEndPoint(FVector & OutEndPoint) const
```

AST · строки 243–251

```
245 Если (UserSetTargetArray.Num() < 1)
247   Возвращает false
249 Записывает в OutEndPoint значение UserSetTargetArray[0]
250 Возвращает true
```

<a id="sym-1341629"></a>

## FParticleBeam2EmitterInstance::GetBeamSourcePoint

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 262 · function

```
bool FParticleBeam2EmitterInstance::GetBeamSourcePoint(int32 SourceIndex,FVector & OutSourcePoint) const
```

AST · строки 262–271

```
264 Если (SourceIndex < 0 || (UserSetSourceArray.Num() < (SourceIndex + 1)))
266   Возвращает false
269 Записывает в OutSourcePoint значение UserSetSourceArray[SourceIndex]
270 Возвращает true
```

<a id="sym-1341630"></a>

## FParticleBeam2EmitterInstance::GetBeamSourceTangent

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 282 · function

```
bool FParticleBeam2EmitterInstance::GetBeamSourceTangent(int32 SourceIndex,FVector & OutSourcePoint) const
```

AST · строки 282–291

```
284 Если (SourceIndex < 0 || (UserSetSourceTangentArray.Num() < (SourceIndex + 1)))
286   Возвращает false
289 Записывает в OutSourcePoint значение UserSetSourceTangentArray[SourceIndex]
290 Возвращает true
```

<a id="sym-1341631"></a>

## FParticleBeam2EmitterInstance::GetBeamSourceStrength

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 302 · function

```
bool FParticleBeam2EmitterInstance::GetBeamSourceStrength(int32 SourceIndex,float & OutSourceStrength) const
```

AST · строки 302–311

```
304 Если (SourceIndex < 0 || (UserSetSourceStrengthArray.Num() < (SourceIndex + 1)))
306   Возвращает false
309 Записывает в OutSourceStrength значение UserSetSourceStrengthArray[SourceIndex]
310 Возвращает true
```

<a id="sym-1341632"></a>

## FParticleBeam2EmitterInstance::GetBeamTargetPoint

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 322 · function

```
bool FParticleBeam2EmitterInstance::GetBeamTargetPoint(int32 TargetIndex,FVector & OutTargetPoint) const
```

AST · строки 322–331

```
324 Если (TargetIndex < 0 || (UserSetTargetArray.Num() < (TargetIndex + 1)))
326   Возвращает false
329 Записывает в OutTargetPoint значение UserSetTargetArray[TargetIndex]
330 Возвращает true
```

<a id="sym-1341633"></a>

## FParticleBeam2EmitterInstance::GetBeamTargetTangent

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 342 · function

```
bool FParticleBeam2EmitterInstance::GetBeamTargetTangent(int32 TargetIndex,FVector & OutTangentPoint) const
```

AST · строки 342–351

```
344 Если (TargetIndex < 0 || (UserSetTargetTangentArray.Num() < (TargetIndex + 1)))
346   Возвращает false
349 Записывает в OutTangentPoint значение UserSetTargetTangentArray[TargetIndex]
350 Возвращает true
```

<a id="sym-1341634"></a>

## FParticleBeam2EmitterInstance::GetBeamTargetStrength

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 362 · function

```
bool FParticleBeam2EmitterInstance::GetBeamTargetStrength(int32 TargetIndex,float & OutTargetStrength) const
```

AST · строки 362–371

```
364 Если (TargetIndex < 0 || (UserSetTargetStrengthArray.Num() < (TargetIndex + 1)))
366   Возвращает false
369 Записывает в OutTargetStrength значение UserSetTargetStrengthArray[TargetIndex]
370 Возвращает true
```

<a id="sym-1341635"></a>

## FParticleBeam2EmitterInstance::ApplyWorldOffset

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 373 · function

```
void FParticleBeam2EmitterInstance::ApplyWorldOffset(FVector InOffset,bool bWorldShift)
```

AST · строки 373–386

```
375 Вызывает FParticleEmitterInstance::ApplyWorldOffset(InOffset, bWorldShift)
377 Цикл — for (auto It = UserSetSourceArray.CreateIterator(); It; ++It)
379   Обновляет (*It) операцией += с InOffset
382 Цикл — for (auto It = TargetPointArray.CreateIterator(); It; ++It)
384   Обновляет (*It) операцией += с InOffset
```

<a id="sym-1341636"></a>

## FParticleBeam2EmitterInstance::InitParameters

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 389 · function

```
void FParticleBeam2EmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

AST · строки 389–439

```
391 Вызывает FParticleEmitterInstance::InitParameters(InTemplate)
393 Объявляет — UParticleLODLevel* LODLevel = InTemplate->GetLODLevel(0);
394 Вызывает check(LODLevel)
395 Записывает в BeamTypeData значение CastChecked<UParticleModuleTypeDataBeam2>(LODLevel->TypeDataModule)
396 Вызывает check(BeamTypeData)
399 Если (LODLevel->RequiredModule->bUseLocalSpace)
401   Записывает в LODLevel->RequiredModule->bUseLocalSpace значение false
404 Записывает в BeamModule_Source значение NULL
405 Записывает в BeamModule_Target значение NULL
406 Записывает в BeamModule_Noise значение NULL
407 Записывает в BeamModule_SourceModifier значение NULL
408 Записывает в BeamModule_TargetModifier значение NULL
411 Если (BeamTypeData->MaxBeamCount == 0)
413   Записывает в BeamTypeData->MaxBeamCount значение 1
416 Записывает в BeamCount значение BeamTypeData->MaxBeamCount
417 Записывает в FirstEmission значение true
418 Записывает в TickCount значение 0
419 Записывает в ForceSpawnCount значение 0
421 Записывает в BeamMethod значение BeamTypeData->BeamMethod
423 Вызывает TextureTiles.Empty()
424 Вызывает TextureTiles.Add(BeamTypeData->TextureTile)
426 Вызывает UserSetSourceArray.Empty()
427 Вызывает UserSetSourceTangentArray.Empty()
428 Вызывает UserSetSourceStrengthArray.Empty()
429 Вызывает DistanceArray.Empty()
430 Вызывает TargetPointArray.Empty()
431 Вызывает TargetPointSourceNames.Empty()
432 Вызывает UserSetTargetArray.Empty()
433 Вызывает UserSetTargetTangentArray.Empty()
434 Вызывает UserSetTargetStrengthArray.Empty()
437 Вызывает ResolveSource()
438 Вызывает ResolveTarget()
```

<a id="sym-1341637"></a>

## FParticleBeam2EmitterInstance::Init

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 444 · function

```
void FParticleBeam2EmitterInstance::Init()
```

AST · строки 444–463

```
446 Вызывает SCOPE_CYCLE_COUNTER(STAT_BeamEmitterInstance_Init)
449 Вызывает check(SpriteTemplate)
450 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetLODLevel(0);
451 Вызывает check(LODLevel)
452 Записывает в BeamTypeData значение CastChecked<UParticleModuleTypeDataBeam2>(LODLevel->TypeDataModule)
454 Записывает в BeamModule_Source значение BeamTypeData->LOD_BeamModule_Source[0]
455 Записывает в BeamModule_Target значение BeamTypeData->LOD_BeamModule_Target[0]
456 Записывает в BeamModule_Noise значение BeamTypeData->LOD_BeamModule_Noise[0]
457 Записывает в BeamModule_SourceModifier значение BeamTypeData->LOD_BeamModule_SourceModifier[0]
458 Записывает в BeamModule_TargetModifier значение BeamTypeData->LOD_BeamModule_TargetModifier[0]
460 Вызывает FParticleEmitterInstance::Init()
462 Вызывает SetupBeamModifierModulesOffsets()
```

<a id="sym-1341638"></a>

## FParticleBeam2EmitterInstance::Tick

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 471 · function

```
void FParticleBeam2EmitterInstance::Tick(float DeltaTime,bool bSuppressSpawning)
```

AST · строки 471–571

```
473 Вызывает SCOPE_CYCLE_COUNTER(STAT_BeamTickTime)
475 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
476 Вызывает check(LODLevel)
479 Объявляет — float EmitterDelay = Tick_EmitterTimeSetup(DeltaTime, LODLevel);
481 Если (bEnabled)
484   Вызывает KillParticles()
487   Если (!bHaltSpawning && !bHaltSpawningExternal && !bSuppressSpawning && (EmitterTime >= 0.0f))
489     Если ((LODLevel->RequiredModule->EmitterLoops == 0) || (LoopCount < LODLevel->RequiredModule->EmitterLoops) || (SecondsSinceCreation < (EmitterDuration * LODLevel->RequiredModule->EmitterLoops)))
495       Объявляет — float SpawnRate = 0.0f;
497       Записывает в SpawnRate значение LODLevel->SpawnModule->Rate.GetValue(EmitterTime, Component.GetDistributionData())
499       Объявляет — int32 Burst = 0;
500       Объявляет — float BurstTime = GetCurrentBurstRateOffset(DeltaTime, Burst);
501       Обновляет SpawnRate операцией += с BurstTime
507       Объявляет — const float InvDeltaTime = (DeltaTime > 0.0f) ? 1.0f / DeltaTime : 0.0f;
508       Если ((ActiveParticles < BeamCount) && (SpawnRate <= 0.0f))
511         Записывает в SpawnRate значение 1.0f * InvDeltaTime
515       Если ((ActiveParticles < BeamCount) && BeamTypeData->bAlwaysOn)
517         Записывает в Burst значение BeamCount
518         Если (DeltaTime > UE_KINDA_SMALL_NUMBER)
520           Записывает в BurstTime значение Burst * InvDeltaTime
521           Обновляет SpawnRate операцией += с BurstTime
525       Если (SpawnRate > 0.f)
527         Записывает в SpawnFraction значение SpawnBeamParticles(SpawnFraction, SpawnRate, DeltaTime, Burst, BurstTime)
531   Иначе
531     Если (bFakeBurstsWhenSpawningSupressed)
533       Вызывает FakeBursts()
537   Вызывает ResetParticleParameters(DeltaTime)
540   Записывает в CurrentMaterial значение LODLevel->RequiredModule->Material
542   Вызывает Tick_ModuleUpdate(DeltaTime, LODLevel)
543   Вызывает Tick_ModulePostUpdate(DeltaTime, LODLevel)
546   Вызывает UpdateBoundingBox(DeltaTime)
548   Если (!bSuppressSpawning)
551     Записывает в FirstEmission значение false
555   Записывает в IsRenderDataDirty значение 1
558   Операция — TickCount++
560 Иначе
562   Вызывает FakeBursts()
565 Обновляет EmitterTime операцией += с CurrentDelay
568 Записывает в PositionOffsetThisTick значение FVector::ZeroVector
570 Вызывает INC_DWORD_STAT(STAT_BeamParticlesUpdateCalls)
```

<a id="sym-1341639"></a>

## FParticleBeam2EmitterInstance::Tick_ModulePostUpdate

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 579 · function

```
void FParticleBeam2EmitterInstance::Tick_ModulePostUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 579–609

```
581 Если (InCurrentLODLevel->TypeDataModule)
584   Если (BeamModule_Source && BeamModule_Source->bEnabled)
586     Вызывает BeamModule_Source->Update({*this, (int)GetModuleDataOffset(BeamModule_Source), DeltaTime})
588   Если (BeamModule_SourceModifier && BeamModule_SourceModifier->bEnabled)
590     Объявляет — int32 TempOffset = BeamModule_SourceModifier_Offset;
591     Вызывает BeamModule_SourceModifier->Update({*this, TempOffset, DeltaTime})
593   Если (BeamModule_Target && BeamModule_Target->bEnabled)
595     Вызывает BeamModule_Target->Update({*this, (int)GetModuleDataOffset(BeamModule_Target), DeltaTime})
597   Если (BeamModule_TargetModifier && BeamModule_TargetModifier->bEnabled)
599     Объявляет — int32 TempOffset = BeamModule_TargetModifier_Offset;
600     Вызывает BeamModule_TargetModifier->Update({*this, TempOffset, DeltaTime})
602   Если (BeamModule_Noise && BeamModule_Noise->bEnabled)
604     Вызывает BeamModule_Noise->Update({*this, (int)GetModuleDataOffset(BeamModule_Noise), DeltaTime})
607   Вызывает FParticleEmitterInstance::Tick_ModulePostUpdate(DeltaTime, InCurrentLODLevel)
```

<a id="sym-1341640"></a>

## FParticleBeam2EmitterInstance::SetCurrentLODIndex

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 617 · function

```
void FParticleBeam2EmitterInstance::SetCurrentLODIndex(int32 InLODIndex,bool bInFullyProcess)
```

AST · строки 617–628

```
619 Объявляет — bool bDifferent = (InLODIndex != CurrentLODLevelIndex);
620 Вызывает FParticleEmitterInstance::SetCurrentLODIndex(InLODIndex, bInFullyProcess)
623 Записывает в BeamModule_Source значение BeamTypeData->LOD_BeamModule_Source[CurrentLODLevelIndex]
624 Записывает в BeamModule_Target значение BeamTypeData->LOD_BeamModule_Target[CurrentLODLevelIndex]
625 Записывает в BeamModule_Noise значение BeamTypeData->LOD_BeamModule_Noise[CurrentLODLevelIndex]
626 Записывает в BeamModule_SourceModifier значение BeamTypeData->LOD_BeamModule_SourceModifier[CurrentLODLevelIndex]
627 Записывает в BeamModule_TargetModifier значение BeamTypeData->LOD_BeamModule_TargetModifier[CurrentLODLevelIndex]
```

<a id="sym-1341641"></a>

## FParticleBeam2EmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 635 · function

```
void FParticleBeam2EmitterInstance::UpdateBoundingBox(float DeltaTime)
```

AST · строки 635–721

```
637 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleUpdateBounds)
639 Объявляет — const UParticleSystem* Template = Component.GetTemplate();
640 Объявляет — bool bUpdateBox = ((Component.GetIsWarmingUp() == false) && (Template != NULL) && (Template->bUseFixedRelativeBoundingBox == false));
641 Объявляет — float MaxSizeScale = 1.0f;
642 Если (bUpdateBox)
644   Вызывает ParticleBoundingBox.Init()
649   Обновляет ParticleBoundingBox операцией += с Component.GetComponentTransform().GetLocation()
653 Объявляет — FVector NoiseMin(0.0f);
654 Объявляет — FVector NoiseMax(0.0f);
656 Если (BeamModule_Noise)
658   Вызывает BeamModule_Noise->GetNoiseRange(NoiseMin, NoiseMax)
662 Объявляет — FVector Scale = Component.GetComponentTransform().GetScale3D();
664 Объявляет — bool bSkipDoubleSpawnUpdate = !SpriteTemplate->bUseLegacySpawningBehavior;
666 Цикл — for (int32 i=0; i<ActiveParticles; i++)
668   Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * ParticleIndices[i])
670   Объявляет — int32 CurrentOffset = TypeDataOffset;
671   Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
672   Объявляет — FVector* InterpolatedPoints = NULL;
673   Объявляет — float* NoiseRate = NULL;
674   Объявляет — float* NoiseDelta = NULL;
675   Объявляет — FVector* TargetNoisePoints = NULL;
676   Объявляет — FVector* NextNoisePoints = NULL;
677   Объявляет — float* TaperValues = NULL;
678   Объявляет — float* NoiseDistanceScale = NULL;
679   Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
680   Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
682   Объявляет — bool bJustSpawned = (Particle->Flags & STATE_Particle_JustSpawned) != 0;
683   Обновляет Particle->Flags операцией &= с ~STATE_Particle_JustSpawned
685   Вызывает BeamTypeData->GetDataPointers(this, (const uint8*)Particle, CurrentOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
691   Записывает в Particle->OldLocation значение Particle->Location
693   Объявляет — bool bSkipUpdate = bJustSpawned && bSkipDoubleSpawnUpdate;
695   Обновляет Particle->Location операцией += с bSkipUpdate ? FVector::ZeroVector : DeltaTime * (FVector)Particle->Velocity
696   Обновляет Particle->Rotation операцией += с bSkipUpdate ? 0.0f : DeltaTime * Particle->RotationRate
697   Обновляет Particle->OldLocation операцией += с PositionOffsetThisTick
698   Объявляет — FVector Size = (FVector)Particle->Size * Scale;
699   Если (bUpdateBox)
701     Обновляет ParticleBoundingBox операцией += с Particle->Location
702     Обновляет ParticleBoundingBox операцией += с Particle->Location + NoiseMin
703     Обновляет ParticleBoundingBox операцией += с Particle->Location + NoiseMax
704     Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->SourcePoint
705     Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->SourcePoint + NoiseMin
706     Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->SourcePoint + NoiseMax
707     Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->TargetPoint
708     Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->TargetPoint + NoiseMin
709     Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->TargetPoint + NoiseMax
713   Записывает в Particle->Rotation значение FMath::Fmod(Particle->Rotation, 2.f*(float)UE_PI)
714   Записывает в MaxSizeScale значение FMath::Max<float>(MaxSizeScale, Size.GetAbsMax())
716 Если (bUpdateBox)
718   Записывает в ParticleBoundingBox значение ParticleBoundingBox.ExpandBy(MaxSizeScale)
```

<a id="sym-1341642"></a>

## FParticleBeam2EmitterInstance::ForceUpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 726 · function

```
void FParticleBeam2EmitterInstance::ForceUpdateBoundingBox()
```

AST · строки 726–783

```
729 Объявляет — float MaxSizeScale = 1.0f;
730 Вызывает ParticleBoundingBox.Init()
731 Обновляет ParticleBoundingBox операцией += с Component.GetComponentTransform().GetLocation()
733 Объявляет — FVector NoiseMin(0.0f);
734 Объявляет — FVector NoiseMax(0.0f);
736 Если (BeamModule_Noise)
738   Вызывает BeamModule_Noise->GetNoiseRange(NoiseMin, NoiseMax)
742 Объявляет — FVector Scale = Component.GetComponentTransform().GetScale3D();
745 Цикл — for (int32 i=0; i<ActiveParticles; i++)
747   Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * ParticleIndices[i])
749   Объявляет — int32 CurrentOffset = TypeDataOffset;
750   Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
751   Объявляет — FVector* InterpolatedPoints = NULL;
752   Объявляет — float* NoiseRate = NULL;
753   Объявляет — float* NoiseDelta = NULL;
754   Объявляет — FVector* TargetNoisePoints = NULL;
755   Объявляет — FVector* NextNoisePoints = NULL;
756   Объявляет — float* TaperValues = NULL;
757   Объявляет — float* NoiseDistanceScale = NULL;
758   Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
759   Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
761   Вызывает BeamTypeData->GetDataPointers(this, (const uint8*)Particle, CurrentOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
766   Объявляет — FVector Size = (FVector)Particle->Size * Scale;
768   Обновляет ParticleBoundingBox операцией += с Particle->Location
769   Обновляет ParticleBoundingBox операцией += с Particle->Location + NoiseMin
770   Обновляет ParticleBoundingBox операцией += с Particle->Location + NoiseMax
771   Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->SourcePoint
772   Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->SourcePoint + NoiseMin
773   Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->SourcePoint + NoiseMax
774   Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->TargetPoint
775   Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->TargetPoint + NoiseMin
776   Обновляет ParticleBoundingBox операцией += с (FVector)BeamData->TargetPoint + NoiseMax
778   Записывает в MaxSizeScale значение FMath::Max<FVector::FReal>(MaxSizeScale, Size.GetAbsMax())
781 Записывает в ParticleBoundingBox значение ParticleBoundingBox.ExpandBy(MaxSizeScale)
```

<a id="sym-1341643"></a>

## FParticleBeam2EmitterInstance::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 790 · function

```
uint32 FParticleBeam2EmitterInstance::RequiredBytes()
```

AST · строки 790–798

```
792 Объявляет — uint32 uiBytes = FParticleEmitterInstance::RequiredBytes();
795 Обновляет uiBytes операцией += с sizeof(int32)
797 Возвращает uiBytes
```

<a id="sym-1341644"></a>

## FParticleBeam2EmitterInstance::SpawnBeamParticles

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 811 · function

```
float FParticleBeam2EmitterInstance::SpawnBeamParticles(float OldLeftover,float Rate,float DeltaTime,int32 Burst,float BurstTime)
```

AST · строки 811–888

```
813 Вызывает SCOPE_CYCLE_COUNTER(STAT_BeamSpawnTime)
815 Объявляет — float SafetyLeftover = OldLeftover;
816 Объявляет — float NewLeftover = OldLeftover + DeltaTime * Rate;
819 Объявляет — int32 Number = FMath::FloorToInt(NewLeftover);
820 Объявляет — float Increment = 1.f / Rate;
821 Объявляет — float StartTime = DeltaTime + OldLeftover * Increment - Increment;
822 Записывает в NewLeftover значение NewLeftover - Number
825 Если (Number < Burst)
827   Записывает в Number значение Burst
831 Если (BurstTime > UE_KINDA_SMALL_NUMBER)
833   Обновляет NewLeftover операцией -= с BurstTime / Burst
834   Записывает в NewLeftover значение FMath::Clamp<float>(NewLeftover, 0, NewLeftover)
838 Объявляет — bool bNoLivingParticles = false;
839 Если (ActiveParticles == 0)
841   Записывает в bNoLivingParticles значение true
842   Если (Number == 0)
843     Записывает в Number значение 1
847 Если (Number + ActiveParticles > BeamCount)
849   Записывает в Number значение BeamCount - ActiveParticles
853 Объявляет — bool bProcessSpawn = true;
854 Объявляет — int32 NewCount = ActiveParticles + Number;
855 Если (NewCount >= MaxActiveParticles)
857   Если (DeltaTime < 0.25f)
859     Записывает в bProcessSpawn значение Resize(NewCount + FMath::TruncToInt(FMath::Sqrt((float)NewCount)) + 1)
861   Иначе
863     Записывает в bProcessSpawn значение Resize((NewCount + FMath::TruncToInt(FMath::Sqrt((float)NewCount)) + 1), false)
867 Если (bProcessSpawn == true)
869   Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
870   Вызывает check(LODLevel)
873   Вызывает SpawnParticles( Number, StartTime, Increment, Location, FVector::ZeroVector, NULL )
875   Если (ForceSpawnCount > 0)
877     Записывает в ForceSpawnCount значение 0
880   Вызывает INC_DWORD_STAT_BY(STAT_BeamParticles, ActiveParticles)
882   Возвращает NewLeftover
885 Вызывает INC_DWORD_STAT_BY(STAT_BeamParticles, ActiveParticles)
887 Возвращает SafetyLeftover
```

<a id="sym-1341645"></a>

## FParticleBeam2EmitterInstance::PostSpawn

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 897 · function

```
void FParticleBeam2EmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

AST · строки 897–930

```
900 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
901 Если (BeamModule_Source && BeamModule_Source->bEnabled)
903   Вызывает BeamModule_Source->Spawn({*this, (int32)GetModuleDataOffset(BeamModule_Source), SpawnTime, Particle})
905 Если (BeamModule_SourceModifier && BeamModule_SourceModifier->bEnabled)
907   Объявляет — int32 ModifierOffset = BeamModule_SourceModifier_Offset;
908   Вызывает BeamModule_SourceModifier->Spawn({*this, ModifierOffset, SpawnTime, Particle})
910 Если (BeamModule_Target && BeamModule_Target->bEnabled)
912   Вызывает BeamModule_Target->Spawn({*this, (int32)GetModuleDataOffset(BeamModule_Target), SpawnTime, Particle})
914 Если (BeamModule_TargetModifier && BeamModule_TargetModifier->bEnabled)
916   Объявляет — int32 ModifierOffset = BeamModule_TargetModifier_Offset;
917   Вызывает BeamModule_TargetModifier->Spawn({*this, ModifierOffset, SpawnTime, Particle})
919 Если (BeamModule_Noise && BeamModule_Noise->bEnabled)
921   Вызывает BeamModule_Noise->Spawn({*this, (int32)GetModuleDataOffset(BeamModule_Noise), SpawnTime, Particle})
923 Если (LODLevel->TypeDataModule)
926   Вызывает LODLevel->TypeDataModule->Spawn({*this, TypeDataOffset, SpawnTime, Particle})
929 Вызывает FParticleEmitterInstance::PostSpawn( Particle, InterpolationPercentage, SpawnTime )
```

<a id="sym-1341646"></a>

## FParticleBeam2EmitterInstance::KillParticles

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 935 · function

```
void FParticleBeam2EmitterInstance::KillParticles()
```

AST · строки 935–972

```
937 Если (ActiveParticles > 0)
939   Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
940   Вызывает check(LODLevel)
941   Объявляет — FParticleEventInstancePayload* EventPayload = NULL;
942   Если (LODLevel->EventGenerator)
944     Записывает в EventPayload значение (FParticleEventInstancePayload*)GetModuleInstanceData(LODLevel->EventGenerator)
945     Если (EventPayload && (EventPayload->bDeathEventsPresent == false))
947       Записывает в EventPayload значение NULL
953   Цикл — for (int32 i=ActiveParticles-1; i>=0; i--)
955     Объявляет — const int32 CurrentIndex = ParticleIndices[i];
956     Объявляет — const uint8* ParticleBase = ParticleData + CurrentIndex * ParticleStride;
957     Объявляет — FBaseParticle& Particle = *((FBaseParticle*) ParticleBase);
958     Если (Particle.RelativeTime > 1.0f)
960       Если (EventPayload)
962         Вызывает LODLevel->EventGenerator->HandleParticleKilled(this, EventPayload, &Particle)
964       Записывает в ParticleIndices[i] значение ParticleIndices[ActiveParticles-1]
965       Записывает в ParticleIndices[ActiveParticles-1] значение CurrentIndex
966       Операция — ActiveParticles--
968       Вызывает INC_DWORD_STAT(STAT_BeamParticlesKilled)
```

<a id="sym-1341647"></a>

## FParticleBeam2EmitterInstance::SetupBeamModifierModulesOffsets

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 978 · function

```
void FParticleBeam2EmitterInstance::SetupBeamModifierModulesOffsets()
```

AST · строки 978–999

```
980 Вызывает check(BeamTypeData)
982 Если (BeamTypeData->LOD_BeamModule_SourceModifier.Num() > 0)
984   Объявляет — uint32* Offset = SpriteTemplate->ModuleOffsetMap.Find(BeamTypeData->LOD_BeamModule_SourceModifier[0]);
985   Если (Offset != NULL)
987     Записывает в BeamModule_SourceModifier_Offset значение (int32)(*Offset)
991 Если (BeamTypeData->LOD_BeamModule_TargetModifier.Num() > 0)
993   Объявляет — uint32* Offset = SpriteTemplate->ModuleOffsetMap.Find(BeamTypeData->LOD_BeamModule_TargetModifier[0]);
994   Если (Offset != NULL)
996     Записывает в BeamModule_TargetModifier_Offset значение (int32)(*Offset)
```

<a id="sym-1341648"></a>

## FParticleBeam2EmitterInstance::ResolveSource

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1004 · function

```
void FParticleBeam2EmitterInstance::ResolveSource()
```

AST · строки 1004–1047

```
1006 Вызывает check(IsInGameThread())
1007 Если (BeamModule_Source)
1009   Если (BeamModule_Source->SourceName != NAME_None)
1011     Выбор ветви — switch (BeamModule_Source->SourceMethod)
1013       Ветка PEB2STM_Actor
1015         Объявляет — TArrayView<const FParticleSysParam> InstanceParameters = Component.GetInstanceParameters();
1016         Объявляет — FParticleSysParam Param;
1017         Цикл — for (int32 i = 0; i < InstanceParameters.Num(); i++)
1019           Записывает в Param значение InstanceParameters[i]
1020           Если (Param.Name == BeamModule_Source->SourceName)
1022             Записывает в SourceActor значение Param.Actor
1023             Выходит из ближайшего цикла или switch — break;
1027         Выходит из ближайшего цикла или switch — break;
1028       Ветка PEB2STM_Emitter
1029       Ветка PEB2STM_Particle
1030         Если (SourceEmitter == NULL)
1032           Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Component.GetEmitterInstances();
1033           Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
1035             Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
1036             Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == BeamModule_Source->SourceName))
1038               Записывает в SourceEmitter значение pkEmitInst
1039               Выходит из ближайшего цикла или switch — break;
1043         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1341649"></a>

## FParticleBeam2EmitterInstance::ResolveTarget

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1052 · function

```
void FParticleBeam2EmitterInstance::ResolveTarget()
```

AST · строки 1052–1095

```
1054 Вызывает check(IsInGameThread())
1055 Если (BeamModule_Target)
1057   Если (BeamModule_Target->TargetName != NAME_None)
1059     Выбор ветви — switch (BeamModule_Target->TargetMethod)
1061       Ветка PEB2STM_Actor
1063         Объявляет — TArrayView<const FParticleSysParam> InstanceParameters = Component.GetInstanceParameters();
1064         Объявляет — FParticleSysParam Param;
1065         Цикл — for (int32 i = 0; i < InstanceParameters.Num(); i++)
1067           Записывает в Param значение InstanceParameters[i]
1068           Если (Param.Name == BeamModule_Target->TargetName)
1070             Записывает в TargetActor значение Param.Actor
1071             Выходит из ближайшего цикла или switch — break;
1075         Выходит из ближайшего цикла или switch — break;
1076       Ветка PEB2STM_Emitter
1077       Ветка PEB2STM_Particle
1078         Если (TargetEmitter == NULL)
1080           Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Component.GetEmitterInstances();
1081           Цикл — for (int32 ii = 0; ii < EmitterInstances.Num(); ii++)
1083             Объявляет — FParticleEmitterInstance* pkEmitInst = EmitterInstances[ii];
1084             Если (pkEmitInst && (pkEmitInst->SpriteTemplate->EmitterName == BeamModule_Target->TargetName))
1086               Записывает в TargetEmitter значение pkEmitInst
1087               Выходит из ближайшего цикла или switch — break;
1091         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1341650"></a>

## FParticleBeam2EmitterInstance::DetermineVertexAndTriangleCount

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1100 · function

```
void FParticleBeam2EmitterInstance::DetermineVertexAndTriangleCount()
```

AST · строки 1100–1154

```
1103 Объявляет — int32 VerticesToRender = 0;
1104 Объявляет — int32 EmitterTrianglesToRender = 0;
1106 Вызывает check(BeamTypeData)
1107 Объявляет — int32 Sheets = BeamTypeData->Sheets ? BeamTypeData->Sheets : 1;
1109 Вызывает BeamTrianglesPerSheet.Empty(ActiveParticles)
1110 Вызывает BeamTrianglesPerSheet.AddZeroed(ActiveParticles)
1111 Цикл — for (int32 i = 0; i < ActiveParticles; i++)
1113   Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * ParticleIndices[i])
1115   Объявляет — int32 CurrentOffset = TypeDataOffset;
1116   Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
1117   Объявляет — FVector* InterpolatedPoints = NULL;
1118   Объявляет — float* NoiseRate = NULL;
1119   Объявляет — float* NoiseDelta = NULL;
1120   Объявляет — FVector* TargetNoisePoints = NULL;
1121   Объявляет — FVector* NextNoisePoints = NULL;
1122   Объявляет — float* TaperValues = NULL;
1123   Объявляет — float* NoiseDistanceScale = NULL;
1124   Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
1125   Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
1127   Вызывает BeamTypeData->GetDataPointers(this, (const uint8*)Particle, CurrentOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
1132   Записывает в BeamTrianglesPerSheet[i] значение BeamData->TriangleCount
1135   Объявляет — int32 LocalTriangles = 0;
1136   Если (BeamData->TriangleCount > 0)
1138     Если (VerticesToRender > 0)
1140       Обновляет LocalTriangles операцией += с 4
1144     Обновляет LocalTriangles операцией += с BeamData->TriangleCount * Sheets
1145     Обновляет VerticesToRender операцией += с (BeamData->TriangleCount + 2) * Sheets
1147     Обновляет LocalTriangles операцией += с (Sheets - 1) * 4
1148     Обновляет EmitterTrianglesToRender операцией += с LocalTriangles
1152 Записывает в VertexCount значение VerticesToRender
1153 Записывает в TriangleCount значение EmitterTrianglesToRender
```

<a id="sym-1341651"></a>

## FParticleBeam2EmitterInstance::GetDynamicData

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1166 · function

```
FDynamicEmitterDataBase * FParticleBeam2EmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1166–1218

```
1168 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleBeam2EmitterInstance_GetDynamicData)
1170 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
1171 Если (IsDynamicDataRequired(LODLevel) == false || !bEnabled)
1173   Возвращает NULL
1178 Если ((ActiveParticles > FDynamicBeam2EmitterData::MaxBeams) || // TTP #33330 - Max of 2048 beams from a single emitter (ParticleStride > ((FDynamicBeam2EmitterData::MaxInterpolationPoints + 2) * (sizeof(FVector) + sizeof(float))) + (FDynamicBeam2EmitterData::MaxNoiseFrequency * (sizeof(FVector) + sizeof(FVector) + sizeof(float) + sizeof(float))) ) // TTP #33330 - Max of 10k per beam (includes interpolation points, noise, etc.) )
1185   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1186     Если (Component.HasWorld())
1188       Объявляет — FString ErrorMessage = FString::Printf(TEXT("BeamEmitter with too much data: %s"), Component.GetTemplate() ? *Component.GetTemplate()->GetName() : TEXT("No template"));
1191       Объявляет — FColor ErrorColor(255,0,0);
1192       Вызывает GEngine->AddOnScreenDebugMessage((uint64)((PTRINT)this), 5.0f, ErrorColor,ErrorMessage)
1193       Вызывает UE_LOGF(LogParticles, Log, "%ls", *ErrorMessage)
1196   Возвращает NULL
1200 Объявляет — FDynamicBeam2EmitterData* NewEmitterData = new FDynamicBeam2EmitterData(LODLevel->RequiredModule);
1202 Вызывает INC_DWORD_STAT(STAT_DynamicEmitterCount)
1203 Вызывает INC_DWORD_STAT(STAT_DynamicBeamCount)
1204 Вызывает INC_DWORD_STAT_BY(STAT_DynamicEmitterMem, sizeof(FDynamicBeam2EmitterData))
1208 Если ( !FillReplayData( NewEmitterData->Source ) )
1210   Операция — delete NewEmitterData
1211   Возвращает NULL
1215 Вызывает NewEmitterData->Init( bSelected )
1217 Возвращает NewEmitterData
```

<a id="sym-1341652"></a>

## FParticleBeam2EmitterInstance::GetReplayData

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1225 · function

```
FDynamicEmitterReplayDataBase * FParticleBeam2EmitterInstance::GetReplayData()
```

AST · строки 1225–1237

```
1227 Объявляет — FDynamicEmitterReplayDataBase* NewEmitterReplayData = new FDynamicBeam2EmitterReplayData();
1228 Вызывает check( NewEmitterReplayData != NULL )
1230 Если ( !FillReplayData( *NewEmitterReplayData ) )
1232   Операция — delete NewEmitterReplayData
1233   Возвращает NULL
1236 Возвращает NewEmitterReplayData
```

<a id="sym-1341653"></a>

## FParticleBeam2EmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1245 · function

```
void FParticleBeam2EmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

AST · строки 1245–1255

```
1247 Объявляет — int32 Size = sizeof(FParticleBeam2EmitterInstance);
1248 Объявляет — int32 ActiveParticleDataSize = (ParticleData != NULL) ? (ActiveParticles * ParticleStride) : 0;
1249 Объявляет — int32 MaxActiveParticleDataSize = (ParticleData != NULL) ? (MaxActiveParticles * ParticleStride) : 0;
1250 Объявляет — int32 ActiveParticleIndexSize = 0;
1251 Объявляет — int32 MaxActiveParticleIndexSize = 0;
1253 Записывает в OutNum значение ActiveParticleDataSize + ActiveParticleIndexSize + Size
1254 Записывает в OutMax значение MaxActiveParticleDataSize + MaxActiveParticleIndexSize + Size
```

<a id="sym-1341654"></a>

## FParticleBeam2EmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1263 · function

```
void FParticleBeam2EmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1263–1281

```
1265 Если (CumulativeResourceSize.GetResourceSizeMode() == EResourceSizeMode::EstimatedTotal || (Component.GetSceneProxy()))
1267   Объявляет — int32 MaxActiveParticleDataSize = (ParticleData != NULL) ? (MaxActiveParticles * ParticleStride) : 0;
1268   Объявляет — int32 MaxActiveParticleIndexSize = 0;
1270   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(FDynamicBeam2EmitterData))
1271   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticleDataSize)
1272   Если (DynamicParameterDataOffset == 0)
1274     Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticles * sizeof(FParticleBeamTrailVertex))
1276   Иначе
1278     Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticles * sizeof(FParticleBeamTrailVertexDynamicParameter))
```

<a id="sym-1341655"></a>

## FParticleBeam2EmitterInstance::FillReplayData

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1290 · function

```
bool FParticleBeam2EmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

AST · строки 1290–1486

```
1292 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleBeam2EmitterInstance_FillReplayData)
1294 Если (ActiveParticles <= 0)
1296   Возвращает false
1299 Если ( !FParticleEmitterInstance::FillReplayData( OutData ) )
1301   Возвращает false
1305 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
1306 Если ((LODLevel == NULL) || (LODLevel->bEnabled == false))
1308   Возвращает false
1311 Записывает в OutData.eEmitterType значение DET_Beam2
1313 Объявляет — FDynamicBeam2EmitterReplayData* NewReplayData = static_cast< FDynamicBeam2EmitterReplayData* >( &OutData );
1316 Записывает в NewReplayData->MaterialInterface значение GetCurrentMaterial()
1319 Записывает в NewReplayData->bUseLocalSpace значение false
1322 Записывает в NewReplayData->bLockAxis значение false
1324 Вызывает DetermineVertexAndTriangleCount()
1326 Записывает в NewReplayData->UpVectorStepSize значение BeamTypeData->UpVectorStepSize
1327 Вызывает NewReplayData->TrianglesPerSheet.Empty(BeamTrianglesPerSheet.Num())
1328 Вызывает NewReplayData->TrianglesPerSheet.AddZeroed(BeamTrianglesPerSheet.Num())
1329 Цикл — for (int32 BeamIndex = 0; BeamIndex < BeamTrianglesPerSheet.Num(); BeamIndex++)
1331   Записывает в NewReplayData->TrianglesPerSheet[BeamIndex] значение BeamTrianglesPerSheet[BeamIndex]
1335 Объявляет — int32 IgnoredTaperCount = 0;
1336 Вызывает BeamTypeData->GetDataPointerOffsets(this, NULL, TypeDataOffset, NewReplayData->BeamDataOffset, NewReplayData->InterpolatedPointsOffset, NewReplayData->NoiseRateOffset, NewReplayData->NoiseDeltaTimeOffset, NewReplayData->TargetNoisePointsOffset, NewReplayData->NextNoisePointsOffset, IgnoredTaperCount, NewReplayData->TaperValuesOffset, NewReplayData->NoiseDistanceScaleOffset)
1343 Записывает в NewReplayData->VertexCount значение VertexCount
1346 Если (BeamModule_Source)
1348   Записывает в NewReplayData->bUseSource значение true
1350 Иначе
1352   Записывает в NewReplayData->bUseSource значение false
1355 Если (BeamModule_Target)
1357   Записывает в NewReplayData->bUseTarget значение true
1359 Иначе
1361   Записывает в NewReplayData->bUseTarget значение false
1364 Если (BeamModule_Noise)
1366   Записывает в NewReplayData->bLowFreqNoise_Enabled значение BeamModule_Noise->bLowFreq_Enabled
1367   Записывает в NewReplayData->bHighFreqNoise_Enabled значение false
1368   Записывает в NewReplayData->bSmoothNoise_Enabled значение BeamModule_Noise->bSmooth
1371 Иначе
1373   Записывает в NewReplayData->bLowFreqNoise_Enabled значение false
1374   Записывает в NewReplayData->bHighFreqNoise_Enabled значение false
1375   Записывает в NewReplayData->bSmoothNoise_Enabled значение false
1377 Записывает в NewReplayData->Sheets значение (BeamTypeData->Sheets > 0) ? BeamTypeData->Sheets : 1
1378 Записывает в NewReplayData->Sheets значение FMath::Max(NewReplayData->Sheets, 1)
1380 Записывает в NewReplayData->TextureTile значение BeamTypeData->TextureTile
1381 Записывает в NewReplayData->TextureTileDistance значение BeamTypeData->TextureTileDistance
1382 Записывает в NewReplayData->TaperMethod значение BeamTypeData->TaperMethod
1383 Записывает в NewReplayData->InterpolationPoints значение BeamTypeData->InterpolationPoints
1385 Записывает в NewReplayData->NoiseTessellation значение 0
1386 Записывает в NewReplayData->Frequency значение 1
1387 Записывает в NewReplayData->NoiseRangeScale значение 1.0f
1388 Записывает в NewReplayData->NoiseTangentStrength значение 1.0f
1390 Объявляет — int32 TessFactor = 1;
1391 Если ((BeamModule_Noise == NULL) || (BeamModule_Noise->bLowFreq_Enabled == false))
1393   Записывает в TessFactor значение BeamTypeData->InterpolationPoints ? BeamTypeData->InterpolationPoints : 1
1395 Иначе
1397   Записывает в NewReplayData->Frequency значение (BeamModule_Noise->Frequency > 0) ? BeamModule_Noise->Frequency : 1
1398   Записывает в NewReplayData->Frequency значение FMath::Max(NewReplayData->Frequency, 1)
1399   Записывает в NewReplayData->NoiseTessellation значение (BeamModule_Noise->NoiseTessellation > 0) ? BeamModule_Noise->NoiseTessellation : 1
1400   Записывает в NewReplayData->NoiseTangentStrength значение BeamModule_Noise->NoiseTangentStrength.GetValue(EmitterTime)
1401   Если (BeamModule_Noise->bNRScaleEmitterTime)
1403     Записывает в NewReplayData->NoiseRangeScale значение BeamModule_Noise->NoiseRangeScale.GetValue(EmitterTime, Component.GetDistributionData())
1405   Иначе
1410     Записывает в NewReplayData->NoiseRangeScale значение BeamModule_Noise->NoiseRangeScale.GetValue(EmitterTime, Component.GetDistributionData())
1412   Записывает в NewReplayData->NoiseSpeed значение (FVector3f)BeamModule_Noise->NoiseSpeed.GetValue(EmitterTime)
1413   Записывает в NewReplayData->NoiseLockTime значение BeamModule_Noise->NoiseLockTime
1414   Записывает в NewReplayData->NoiseLockRadius значение BeamModule_Noise->NoiseLockRadius
1415   Записывает в NewReplayData->bTargetNoise значение BeamModule_Noise->bTargetNoise
1416   Записывает в NewReplayData->NoiseTension значение BeamModule_Noise->NoiseTension
1419 Объявляет — int32 MaxSegments = ((TessFactor * NewReplayData->Frequency) + 1 + 1);
1422 Записывает в NewReplayData->IndexCount значение 0
1423 Цикл — for (int32 Beam = 0; Beam < ActiveParticles; Beam++)
1425   Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * ParticleIndices[Beam])
1427   Объявляет — int32 CurrentOffset = TypeDataOffset;
1428   Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
1429   Объявляет — FVector* InterpolatedPoints = NULL;
1430   Объявляет — float* NoiseRate = NULL;
1431   Объявляет — float* NoiseDelta = NULL;
1432   Объявляет — FVector* TargetNoisePoints = NULL;
1433   Объявляет — FVector* NextNoisePoints = NULL;
1434   Объявляет — float* TaperValues = NULL;
1435   Объявляет — float* NoiseDistanceScale = NULL;
1436   Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
1437   Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
1439   Вызывает BeamTypeData->GetDataPointers(this, (const uint8*)Particle, CurrentOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
1443   Если (BeamData->TriangleCount > 0)
1445     Если (NewReplayData->IndexCount == 0)
1447       Записывает в NewReplayData->IndexCount значение 2
1449     Обновляет NewReplayData->IndexCount операцией += с BeamData->TriangleCount * NewReplayData->Sheets
1450     Обновляет NewReplayData->IndexCount операцией += с ((NewReplayData->Sheets - 1) * 4)
1451     Если (Beam > 0)
1453       Обновляет NewReplayData->IndexCount операцией += с 4
1458 Если (NewReplayData->IndexCount > 15000)
1460   Записывает в NewReplayData->IndexStride значение sizeof(uint32)
1462 Иначе
1464   Записывает в NewReplayData->IndexStride значение sizeof(uint16)
1470 Объявляет — uint8* PData = NewReplayData->DataContainer.ParticleData;
1471 Цикл — for (int32 i = 0; i < NewReplayData->ActiveParticleCount; i++)
1473   Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
1474   Вызывает FMemory::Memcpy(PData, &Particle, ParticleStride)
1475   Обновляет PData операцией += с ParticleStride
1479 Записывает в NewReplayData->bRenderGeometry значение BeamTypeData->RenderGeometry
1480 Записывает в NewReplayData->bRenderDirectLine значение BeamTypeData->RenderDirectLine
1481 Записывает в NewReplayData->bRenderLines значение BeamTypeData->RenderLines
1482 Записывает в NewReplayData->bRenderTessellation значение BeamTypeData->RenderTessellation
1485 Возвращает true
```

<a id="sym-1341656"></a>

## FParticleBeam2EmitterInstance::GetCurrentMaterial

Source/Runtime/Engine/Private/Particles/ParticleBeam2EmitterInstance.cpp, строка 1488 · function

```
UMaterialInterface * FParticleBeam2EmitterInstance::GetCurrentMaterial()
```

AST · строки 1488–1497

```
1490 Объявляет — UMaterialInterface* RenderMaterial = CurrentMaterial;
1491 Если ((RenderMaterial == NULL) || (RenderMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_BeamTrails) == false))
1493   Записывает в RenderMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
1495 Записывает в CurrentMaterial значение RenderMaterial
1496 Возвращает RenderMaterial
```

<a id="sym-1341657"></a>

## UParticleModuleTypeDataBeam2::UParticleModuleTypeDataBeam2

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 36 · function

```
UParticleModuleTypeDataBeam2::UParticleModuleTypeDataBeam2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–63

```
37 Инициализирует — : Super(ObjectInitializer)
40 Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
48 Объявляет — static FConstructorStatics ConstructorStatics;
50 Записывает в BeamMethod значение PEB2M_Target
51 Записывает в TextureTile значение 1
52 Записывает в TextureTileDistance значение 0.0f
53 Записывает в Sheets значение 1
54 Записывает в Speed значение 10.0f
55 Записывает в InterpolationPoints значение 0
56 Записывает в bAlwaysOn значение false
57 Записывает в BranchParentName значение ConstructorStatics.NAME_None
58 Записывает в TaperMethod значение PEBTM_None
59 Записывает в RenderGeometry значение true
60 Записывает в RenderDirectLine значение false
61 Записывает в RenderLines значение false
62 Записывает в RenderTessellation значение false
```

<a id="sym-1341658"></a>

## UParticleModuleTypeDataBeam2::UParticleModuleTypeDataBeam2::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 43 · function

```
UParticleModuleTypeDataBeam2::UParticleModuleTypeDataBeam2::FConstructorStatics::FConstructorStatics()
```

AST · строки 43–46

```
44 Инициализирует — : NAME_None(TEXT("None"))
45 Пустое тело функции.
```

<a id="sym-1341659"></a>

## UParticleModuleTypeDataBeam2::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 65 · function

```
void UParticleModuleTypeDataBeam2::InitializeDefaults()
```

AST · строки 65–87

```
67 Если (!Distance.IsCreated())
69   Объявляет — UDistributionFloatConstant* DistributionDistance = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionDistance"));
70   Записывает в DistributionDistance->Constant значение 25.0f
71   Записывает в Distance.Distribution значение DistributionDistance
74 Если (!TaperFactor.IsCreated())
76   Объявляет — UDistributionFloatConstant* DistributionTaperFactor = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionTaperFactor"));
77   Записывает в DistributionTaperFactor->Constant значение 1.0f
78   Записывает в TaperFactor.Distribution значение DistributionTaperFactor
81 Если (!TaperScale.IsCreated())
83   Объявляет — UDistributionFloatConstant* DistributionTaperScale = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionTaperScale"));
84   Записывает в DistributionTaperScale->Constant значение 1.0f
85   Записывает в TaperScale.Distribution значение DistributionTaperScale
```

<a id="sym-1341660"></a>

## UParticleModuleTypeDataBeam2::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 89 · function

```
void UParticleModuleTypeDataBeam2::PostInitProperties()
```

AST · строки 89–96

```
91 Вызывает Super::PostInitProperties()
92 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
94   Вызывает InitializeDefaults()
```

<a id="sym-1341661"></a>

## UParticleModuleTypeDataBeam2::Spawn

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 98 · function

```
void UParticleModuleTypeDataBeam2::Spawn(const FSpawnContext & Context)
```

AST · строки 98–203

```
100 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
103 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
104 Вызывает check(Owner->bIsBeam)
107 Операция — SPAWN_INIT
109 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
110 Объявляет — FVector* InterpolatedPoints = NULL;
111 Объявляет — float* NoiseRate = NULL;
112 Объявляет — float* NoiseDelta = NULL;
113 Объявляет — FVector* TargetNoisePoints = NULL;
114 Объявляет — FVector* NextNoisePoints = NULL;
115 Объявляет — float* TaperValues = NULL;
116 Объявляет — float* NoiseDistanceScale = NULL;
117 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
118 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
121 Объявляет — int32 TempOffset = (int32)CurrentOffset;
122 Вызывает GetDataPointers(Owner, (uint8*)ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
126 Записывает в CurrentOffset значение TempOffset
129 Если (BeamInst->BeamModule_Source == NULL)
131   Записывает в BeamData->SourcePoint значение Owner->Component.GetComponentTransform().GetLocation()
132   Записывает в BeamData->SourceTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
133   Записывает в BeamData->SourceStrength значение 1.0f
137 Если ((BeamInst->BeamModule_Target == NULL) && (BeamInst->BeamMethod == PEB2M_Distance))
140   Объявляет — double TotalDistance = Distance.GetValue(Particle.RelativeTime, Context.GetDistributionData());
142   Объявляет — FVector Direction = Context.GetTransform().GetScaledAxis( EAxis::X );
143   Вызывает Direction.Normalize()
145   Записывает в BeamData->TargetPoint значение BeamData->SourcePoint + Direction * TotalDistance
146   Записывает в BeamData->TargetTangent значение -Direction
147   Записывает в BeamData->TargetStrength значение 1.0f
151 Если (SourceModifier != NULL)
154   Вызывает SourceModifier->UpdatePosition(BeamData->SourcePoint)
156   Вызывает SourceModifier->UpdateTangent(BeamData->SourceTangent, BeamInst->BeamModule_SourceModifier ? BeamInst->BeamModule_SourceModifier->bAbsoluteTangent : false)
159   Вызывает SourceModifier->UpdateStrength(BeamData->SourceStrength)
162 Если (TargetModifier != NULL)
165   Вызывает TargetModifier->UpdatePosition(BeamData->TargetPoint)
167   Вызывает TargetModifier->UpdateTangent(BeamData->TargetTangent, BeamInst->BeamModule_TargetModifier ? BeamInst->BeamModule_TargetModifier->bAbsoluteTangent : false)
170   Вызывает TargetModifier->UpdateStrength(BeamData->TargetStrength)
174 Если (TaperMethod != PEBTM_None)
176   Объявляет — int32 TaperCount = 2;
177   Объявляет — int32 TotalSteps = 2;
179   Если (BeamInst->BeamModule_Noise && BeamInst->BeamModule_Noise->bLowFreq_Enabled)
183     Объявляет — int32 Freq = BEAM2_TYPEDATA_FREQUENCY(BeamData->Lock_Max_NumNoisePoints);
184     Записывает в TaperCount значение (Freq + 1) * (BeamInst->BeamModule_Noise->NoiseTessellation ? BeamInst->BeamModule_Noise->NoiseTessellation : 1)
187   Иначе
190     Записывает в TaperCount значение InterpolationPoints ? (InterpolationPoints + 1) : 2
195   Объявляет — float Increment = 1.0f / (float)(TaperCount - 1);
196   Объявляет — float CurrStep;
197   Цикл — for (int32 TaperIndex = 0; TaperIndex < TaperCount; TaperIndex++)
199     Записывает в CurrStep значение TaperIndex * Increment
200     Записывает в TaperValues[TaperIndex] значение TaperFactor.GetValue(CurrStep, Context.GetDistributionData()) * TaperScale.GetValue(CurrStep, Context.GetDistributionData())
```

<a id="sym-1341662"></a>

## UParticleModuleTypeDataBeam2::Update

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 206 · function

```
void UParticleModuleTypeDataBeam2::Update(const FUpdateContext & Context)
```

AST · строки 206–597

```
208 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
209 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
210 Вызывает check(Owner->bIsBeam)
211 Объявляет — UParticleModuleBeamNoise* BeamNoise = BeamInst->BeamModule_Noise;
212 Объявляет — UParticleModuleBeamSource* BeamSource = BeamInst->BeamModule_Source;
213 Объявляет — UParticleModuleBeamTarget* BeamTarget = BeamInst->BeamModule_Target;
214 Объявляет — UParticleModuleBeamModifier* SourceMod = BeamInst->BeamModule_SourceModifier;
215 Объявляет — UParticleModuleBeamModifier* TargetMod = BeamInst->BeamModule_TargetModifier;
218 Объявляет — float LockRadius = 1.0f;
219 Если (BeamTarget)
221   Записывает в LockRadius значение BeamTarget->LockRadius
224 Объявляет — bool bSourceTangentAbsolute = BeamInst->BeamModule_SourceModifier ? BeamInst->BeamModule_SourceModifier->bAbsoluteTangent : false;
225 Объявляет — bool bTargetTangentAbsolute = BeamInst->BeamModule_TargetModifier ? BeamInst->BeamModule_TargetModifier->bAbsoluteTangent : false;
228 Операция — BEGIN_UPDATE_LOOP
230 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
231 Объявляет — FVector* InterpolatedPoints = NULL;
232 Объявляет — float* NoiseRate = NULL;
233 Объявляет — float* NoiseDelta = NULL;
234 Объявляет — FVector* TargetNoisePoints = NULL;
235 Объявляет — FVector* NextNoisePoints = NULL;
236 Объявляет — float* TaperValues = NULL;
237 Объявляет — float* NoiseDistanceScale = NULL;
238 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
239 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
242 Объявляет — int32 TempOffset = (int32)CurrentOffset;
243 Вызывает GetDataPointers(Owner, ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
248 Если (BeamInst->BeamModule_Source == NULL)
250   Записывает в BeamData->SourcePoint значение Owner->Component.GetComponentTransform().GetLocation()
251   Записывает в BeamData->SourceTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
255 Если ((BeamInst->BeamModule_Target == NULL) && (BeamInst->BeamMethod == PEB2M_Distance))
258   Объявляет — double TotalDistance = Distance.GetValue(Particle.RelativeTime, Context.GetDistributionData());
259   Объявляет — FVector Direction = Context.GetTransform().GetScaledAxis( EAxis::X );
260   Вызывает Direction.Normalize()
261   Записывает в BeamData->TargetPoint значение BeamData->SourcePoint + Direction * TotalDistance
262   Записывает в BeamData->TargetTangent значение -Direction
266 Если (SourceModifier != NULL)
269   Вызывает SourceModifier->UpdatePosition(BeamData->SourcePoint)
271   Вызывает SourceModifier->UpdateTangent(BeamData->SourceTangent, bSourceTangentAbsolute)
273   Вызывает SourceModifier->UpdateStrength(BeamData->SourceStrength)
276 Если (TargetModifier != NULL)
279   Вызывает TargetModifier->UpdatePosition(BeamData->TargetPoint)
281   Вызывает TargetModifier->UpdateTangent(BeamData->TargetTangent, bTargetTangentAbsolute)
283   Вызывает TargetModifier->UpdateStrength(BeamData->TargetStrength)
287 Объявляет — int32 InterpolationCount = InterpolationPoints ? InterpolationPoints : 1;
288 Объявляет — bool bLowFreqNoise = (BeamNoise && BeamNoise->bLowFreq_Enabled) ? true : false;
295 Если ((Speed != 0.0f) && (!BEAM2_TYPEDATA_LOCKED(BeamData->Lock_Max_NumNoisePoints)))
298   Если (Particle.Location != BeamData->TargetPoint)
301     Объявляет — FVector Direction = BeamData->TargetPoint - Particle.Location;
302     Вызывает Direction.Normalize()
304     Объявляет — const FVector BeamOffset = Direction * Speed * Context.DeltaTime;
305     Объявляет — FVector Sum = Particle.Location + BeamOffset;
306     Если ((FMath::Abs(Sum.X - BeamData->TargetPoint.X) < LockRadius) && (FMath::Abs(Sum.Y - BeamData->TargetPoint.Y) < LockRadius) && (FMath::Abs(Sum.Z - BeamData->TargetPoint.Z) < LockRadius))
311       Записывает в Particle.Location значение BeamData->TargetPoint
312       Вызывает BEAM2_TYPEDATA_SETLOCKED(BeamData->Lock_Max_NumNoisePoints, 1)
314     Иначе
317       Записывает в Particle.Location значение Sum
321 Иначе
324   Записывает в Particle.Location значение BeamData->TargetPoint
325   Вызывает BEAM2_TYPEDATA_SETLOCKED(BeamData->Lock_Max_NumNoisePoints, 1)
329 Записывает в BeamData->Direction значение BeamData->TargetPoint - BeamData->SourcePoint
330 Объявляет — double FullMagnitude = FMath::Max(BeamData->Direction.Size(), 0.001);
331 Вызывает BeamData->Direction.Normalize()
333 Объявляет — int32 InterpSteps = 0;
335 Если (bLowFreqNoise == false)
338   Если (BEAM2_TYPEDATA_LOCKED(BeamData->Lock_Max_NumNoisePoints))
341     Записывает в BeamData->StepSize значение FullMagnitude / double(InterpolationCount)
342     Записывает в BeamData->Steps значение InterpolationCount
343     Записывает в BeamData->TravelRatio значение 0.0f
345   Иначе
348     Объявляет — FVector TrueDistance = Particle.Location - BeamData->SourcePoint;
349     Объявляет — double TrueMagnitude = TrueDistance.Size();
350     Если (TrueMagnitude > FullMagnitude)
353       Записывает в Particle.Location значение BeamData->TargetPoint
354       Записывает в TrueDistance значение Particle.Location - BeamData->SourcePoint
355       Записывает в TrueMagnitude значение TrueDistance.Size()
356       Вызывает BEAM2_TYPEDATA_SETLOCKED(BeamData->Lock_Max_NumNoisePoints, true)
357       Записывает в BeamData->StepSize значение FullMagnitude / double(InterpolationCount)
358       Записывает в BeamData->Steps значение InterpolationCount
359       Записывает в BeamData->TravelRatio значение 0.0f
361     Иначе
364       Записывает в BeamData->StepSize значение FullMagnitude / double(InterpolationCount)
365       Записывает в BeamData->TravelRatio значение TrueMagnitude / FullMagnitude
366       Записывает в BeamData->Steps значение FMath::FloorToInt(BeamData->TravelRatio * InterpolationCount)
368       Записывает в BeamData->TravelRatio значение (TrueMagnitude - (BeamData->StepSize * double(BeamData->Steps))) / BeamData->StepSize
371   Записывает в InterpSteps значение BeamData->Steps
373 Иначе
376   Записывает в InterpSteps значение InterpolationCount
379   Объявляет — int32 Freq = BEAM2_TYPEDATA_FREQUENCY(BeamData->Lock_Max_NumNoisePoints);
381   Если (BEAM2_TYPEDATA_LOCKED(BeamData->Lock_Max_NumNoisePoints))
384     Если (BeamNoise->FrequencyDistance > 0.0f)
388       Объявляет — int32 Count = FMath::TruncToInt(FullMagnitude / BeamNoise->FrequencyDistance);
389       Записывает в Count значение FMath::Min<int32>(Count, Freq)
390       Записывает в BeamData->StepSize значение FullMagnitude / double(Count + 1)
391       Записывает в BeamData->Steps значение Count
392       Записывает в BeamData->TravelRatio значение 0.0f
393       Если (NoiseDistanceScale != NULL)
395         Объявляет — float Delta = (float)Count / (float)(Freq);
396         Записывает в *NoiseDistanceScale значение BeamNoise->NoiseScale.GetValue(Delta)
399     Иначе
402       Записывает в BeamData->StepSize значение FullMagnitude / double(Freq + 1)
403       Записывает в BeamData->Steps значение Freq
404       Записывает в BeamData->TravelRatio значение 0.0f
405       Если (NoiseDistanceScale != NULL)
407         Записывает в *NoiseDistanceScale значение 1.0f
411   Иначе
414     Объявляет — FVector TrueDistance = Particle.Location - BeamData->SourcePoint;
415     Объявляет — double TrueMagnitude = TrueDistance.Size();
417     Если (BeamNoise->FrequencyDistance > 0.0f)
419       Объявляет — int32 Count = FMath::TruncToInt(FullMagnitude / BeamNoise->FrequencyDistance);
420       Записывает в Count значение FMath::Min<int32>(Count, Freq)
421       Записывает в BeamData->StepSize значение FullMagnitude / double(Count + 1)
423       Записывает в BeamData->TravelRatio значение TrueMagnitude / FullMagnitude
424       Записывает в BeamData->Steps значение FMath::FloorToInt(BeamData->TravelRatio * (Count + 1))
426       Если (BeamData->Steps > Count)
428         Записывает в BeamData->Steps значение Count
431       Если (BeamData->Steps == Count)
433         Записывает в BeamData->TravelRatio значение (TrueMagnitude - (BeamData->StepSize * double(BeamData->Steps))) / (FullMagnitude - (BeamData->StepSize * double(BeamData->Steps)))
437       Иначе
439         Записывает в BeamData->TravelRatio значение (TrueMagnitude - (BeamData->StepSize * double(BeamData->Steps))) / BeamData->StepSize
442       Если (NoiseDistanceScale != NULL)
444         Объявляет — float Delta = (float)Count / (float)(Freq);
445         Записывает в *NoiseDistanceScale значение BeamNoise->NoiseScale.GetValue(Delta)
448     Иначе
452       Записывает в BeamData->StepSize значение FullMagnitude / double(Freq + 1)
454       Записывает в BeamData->TravelRatio значение TrueMagnitude / FullMagnitude
455       Записывает в BeamData->Steps значение FMath::FloorToInt(BeamData->TravelRatio * (Freq + 1))
457       Если (BeamData->Steps > Freq)
459         Записывает в BeamData->Steps значение Freq
462       Если (BeamData->Steps == Freq)
464         Записывает в BeamData->TravelRatio значение (TrueMagnitude - (BeamData->StepSize * double(BeamData->Steps))) / (FullMagnitude - (BeamData->StepSize * double(BeamData->Steps)))
468       Иначе
470         Записывает в BeamData->TravelRatio значение (TrueMagnitude - (BeamData->StepSize * double(BeamData->Steps))) / BeamData->StepSize
474     Если (NoiseDistanceScale != NULL)
476       Записывает в *NoiseDistanceScale значение 1.0f
483 Если (InterpolationPoints > 0)
485   Записывает в BeamData->InterpolationSteps значение InterpSteps
488   Объявляет — FVector SourcePosition;
489   Объявляет — FVector SourceTangent;
490   Объявляет — FVector TargetPosition;
491   Объявляет — FVector TargetTangent;
493   Объявляет — double InvTess = 1.0 / double(InterpolationPoints);
495   Записывает в SourcePosition значение BeamData->SourcePoint
496   Записывает в SourceTangent значение BeamData->SourceTangent
497   Ветка препроцессора — #if defined(_BEAM2_TYPEDATA_NORMAL_TANGENTS_)
498     Вызывает SourceTangent.Normalize()
500   Если (SourceTangent.IsNearlyZero())
502     Записывает в SourceTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
504   Обновляет SourceTangent операцией *= с BeamData->SourceStrength
506   Записывает в TargetPosition значение BeamData->TargetPoint
507   Записывает в TargetTangent значение BeamData->TargetTangent
508   Ветка препроцессора — #if defined(_BEAM2_TYPEDATA_NORMAL_TANGENTS_)
509     Вызывает TargetTangent.Normalize()
511   Если (TargetTangent.IsNearlyZero())
513     Записывает в TargetTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
515   Обновляет TargetTangent операцией *= с BeamData->TargetStrength
518   Объявляет — FVector LastPosition = SourcePosition;
519   Объявляет — int32 ii;
520   Цикл — for (ii = 0; ii < InterpSteps; ii++)
522     Записывает в InterpolatedPoints[ii] значение FMath::CubicInterp( SourcePosition, SourceTangent, TargetPosition, TargetTangent, InvTess * double(ii + 1))
526     Записывает в LastPosition значение InterpolatedPoints[ii]
529   Записывает в BeamData->TriangleCount значение BeamData->Steps * 2
530   Если (BeamData->TravelRatio > UE_KINDA_SMALL_NUMBER)
536   Цикл — for (; ii < InterpSteps; ii++)
538     Записывает в InterpolatedPoints[ii] значение FMath::CubicInterp( SourcePosition, SourceTangent, TargetPosition, TargetTangent, InvTess * double(ii + 1))
544   Если (bLowFreqNoise == true)
547     Объявляет — int32 NoiseTess = BeamNoise->NoiseTessellation ? BeamNoise->NoiseTessellation : 1;
549     Записывает в BeamData->TriangleCount значение BeamData->Steps * NoiseTess * 2
552     Если (BEAM2_TYPEDATA_LOCKED(BeamData->Lock_Max_NumNoisePoints))
555       Обновляет BeamData->TriangleCount операцией += с NoiseTess * 2
557     Иначе
558       Если (BeamData->TravelRatio > UE_KINDA_SMALL_NUMBER)
562         Обновляет BeamData->TriangleCount операцией += с FMath::FloorToInt(BeamData->TravelRatio * NoiseTess) * 2
566 Иначе
568   Записывает в BeamData->InterpolationSteps значение 0
569   Если (bLowFreqNoise == false)
572     Записывает в BeamData->TriangleCount значение 2
574   Иначе
577     Объявляет — int32 NoiseTess = BeamNoise->NoiseTessellation ? BeamNoise->NoiseTessellation : 1;
578     Записывает в BeamData->TriangleCount значение BeamData->Steps * NoiseTess * 2
581     Если (BEAM2_TYPEDATA_LOCKED(BeamData->Lock_Max_NumNoisePoints))
584       Обновляет BeamData->TriangleCount операцией += с NoiseTess * 2
586     Иначе
587       Если (BeamData->TravelRatio > UE_KINDA_SMALL_NUMBER)
596 Операция — END_UPDATE_LOOP
```

<a id="sym-1341663"></a>

## UParticleModuleTypeDataBeam2::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 600 · function

```
uint32 UParticleModuleTypeDataBeam2::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

AST · строки 600–654

```
602 Объявляет — int32 Size = 0;
603 Объявляет — int32 TaperCount = 2;
606 Обновляет Size операцией += с sizeof(FBeam2TypeDataPayload)
609 Если (InterpolationPoints >= 0)
611   Обновляет Size операцией += с sizeof(FVector) * InterpolationPoints
612   Записывает в TaperCount значение InterpolationPoints ? (InterpolationPoints + 1) : 2
616 Объявляет — UParticleModuleBeamNoise* BeamNoise = (LOD_BeamModule_Noise.Num() > 0) ? LOD_BeamModule_Noise[0] : nullptr;
617 Если (BeamNoise)
619   Если (BeamNoise->bLowFreq_Enabled)
622     Объявляет — int32 Frequency = BeamNoise->Frequency + 1;
627     Обновляет Size операцией += с sizeof(float)
628     Обновляет Size операцией += с sizeof(float)
630     Обновляет Size операцией += с sizeof(FVector) * Frequency
631     Если (BeamNoise->bSmooth)
633       Обновляет Size операцией += с sizeof(FVector) * Frequency
638     Записывает в TaperCount значение (Frequency + 1) * (BeamNoise->NoiseTessellation ? BeamNoise->NoiseTessellation : 1)
640     Если (BeamNoise->bApplyNoiseScale)
642       Обновляет Size операцией += с sizeof(float)
648 Если (TaperMethod != PEBTM_None)
650   Обновляет Size операцией += с sizeof(float) * TaperCount
653 Возвращает Size
```

<a id="sym-1341664"></a>

## UParticleModuleTypeDataBeam2::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 657 · function

```
void UParticleModuleTypeDataBeam2::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 657–687

```
659 Вызывает InitializeDefaults()
661 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
662 Если (PropertyThatChanged)
665   Если (PropertyThatChanged->GetFName() == FName("MaxBeamCount"))
667     Записывает в MaxBeamCount значение FMath::Clamp<int32>(MaxBeamCount, 0, FDynamicBeam2EmitterData::MaxBeams)
670   Если (PropertyThatChanged->GetFName() == FName("InterpolationPoints"))
673     Записывает в InterpolationPoints значение FMath::Clamp<int32>(InterpolationPoints, 0, FDynamicBeam2EmitterData::MaxInterpolationPoints)
677   Записывает в UpVectorStepSize значение FMath::Clamp<int32>(UpVectorStepSize, 0, 1)
680 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(GetOuter());
681 Если (PartSys && PropertyThatChanged)
683   Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
686 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1341665"></a>

## UParticleModuleTypeDataBeam2::CreateInstance

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 690 · function

```
FParticleEmitterInstance * UParticleModuleTypeDataBeam2::CreateInstance(UParticleEmitter * InEmitterParent,IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 690–699

```
692 Вызывает SetToSensibleDefaults(InEmitterParent)
693 Объявляет — FParticleEmitterInstance* Instance = new FParticleBeam2EmitterInstance(InComponent);
694 Вызывает check(Instance)
696 Вызывает Instance->InitParameters(InEmitterParent)
698 Возвращает Instance
```

<a id="sym-1341666"></a>

## UParticleModuleTypeDataBeam2::GetVertexFactoryType

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 701 · function

```
const FVertexFactoryType * UParticleModuleTypeDataBeam2::GetVertexFactoryType() const
```

Применяет унарный оператор & к FParticleBeamTrailVertexFactory::StaticType и возвращает результат.

AST · строки 701–704

```
703 Возвращает &FParticleBeamTrailVertexFactory::StaticType
```

<a id="sym-1341667"></a>

## UParticleModuleTypeDataBeam2::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 706 · function

```
void UParticleModuleTypeDataBeam2::CollectPSOPrecacheData(const UParticleEmitter * Emitter,FPSOPrecacheParams & OutParams)
```

AST · строки 706–715

```
708 Объявляет — bool bUsesDynamicParameter = (Emitter->DynamicParameterDataOffset > 0);
710 Объявляет — FPSOPrecacheVertexFactoryData VFData;
711 Записывает в VFData.VertexFactoryType значение &FParticleBeamTrailVertexFactory::StaticType
712 Записывает в VFData.CustomDefaultVertexDeclaration значение FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexDeclaration(bUsesDynamicParameter)
713 Вызывает OutParams.VertexFactoryDataList.Add(VFData)
714 Записывает в OutParams.PrimitiveType значение GetPrimitiveType()
```

<a id="sym-1341668"></a>

## UParticleModuleTypeDataBeam2::CacheModuleInfo

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 717 · function

```
void UParticleModuleTypeDataBeam2::CacheModuleInfo(UParticleEmitter * Emitter)
```

AST · строки 717–825

```
719 Объявляет — int32 LODCount = Emitter->LODLevels.Num();
721 Вызывает LOD_BeamModule_Source.Empty(LODCount)
722 Вызывает LOD_BeamModule_Source.AddZeroed(LODCount)
723 Вызывает LOD_BeamModule_Target.Empty(LODCount)
724 Вызывает LOD_BeamModule_Target.AddZeroed(LODCount)
725 Вызывает LOD_BeamModule_Noise.Empty(LODCount)
726 Вызывает LOD_BeamModule_Noise.AddZeroed(LODCount)
727 Вызывает LOD_BeamModule_SourceModifier.Empty(LODCount)
728 Вызывает LOD_BeamModule_SourceModifier.AddZeroed(LODCount)
729 Вызывает LOD_BeamModule_TargetModifier.Empty(LODCount)
730 Вызывает LOD_BeamModule_TargetModifier.AddZeroed(LODCount)
733 Объявляет — UParticleModuleTypeDataBeam2* LOD_BeamTypeData = nullptr;
735 Цикл — for (int32 LODIdx = 0; LODIdx < LODCount; LODIdx++)
737   Объявляет — UParticleLODLevel* LODLevel = Emitter->GetLODLevel(LODIdx);
738   Вызывает check(LODLevel)
741   Если (LODIdx == 0)
743     Записывает в LOD_BeamTypeData значение CastChecked<UParticleModuleTypeDataBeam2>(LODLevel->TypeDataModule)
744     Вызывает check(LOD_BeamTypeData)
754   Цикл — for (int32 ii = 0; ii < LODLevel->Modules.Num(); ii++)
756     Объявляет — bool bRemove = false;
758     Объявляет — UParticleModule* CheckModule = LODLevel->Modules[ii];
759     Если ((CheckModule->GetModuleType() == EPMT_Beam) && (CheckModule->bEnabled == true))
762       Если (CheckModule->IsA(UParticleModuleBeamSource::StaticClass()))
764         Если (LOD_BeamModule_Source[LODIdx])
766           Вызывает UE_LOGF(LogParticles, Log, "Warning: Multiple beam source modules!")
768         Иначе
770           Записывает в LOD_BeamModule_Source[LODIdx] значение Cast<UParticleModuleBeamSource>(CheckModule)
772         Записывает в bRemove значение true
774       Иначе
774         Если (CheckModule->IsA(UParticleModuleBeamTarget::StaticClass()))
776           Если (LOD_BeamModule_Target[LODIdx])
778             Вызывает UE_LOGF(LogParticles, Log, "Warning: Multiple beam Target modules!")
780           Иначе
782             Записывает в LOD_BeamModule_Target[LODIdx] значение Cast<UParticleModuleBeamTarget>(CheckModule)
784           Записывает в bRemove значение true
786         Иначе
786           Если (CheckModule->IsA(UParticleModuleBeamNoise::StaticClass()))
788             Если (LOD_BeamModule_Noise[LODIdx])
790               Вызывает UE_LOGF(LogParticles, Log, "Warning: Multiple beam Noise modules!")
792             Иначе
794               Записывает в LOD_BeamModule_Noise[LODIdx] значение Cast<UParticleModuleBeamNoise>(CheckModule)
796             Записывает в bRemove значение true
798           Иначе
798             Если (CheckModule->IsA(UParticleModuleBeamModifier::StaticClass()))
800               Объявляет — UParticleModuleBeamModifier* ModifyModule = Cast<UParticleModuleBeamModifier>(CheckModule);
801               Если (ModifyModule->PositionOptions.bModify || ModifyModule->TangentOptions.bModify || ModifyModule->StrengthOptions.bModify)
803                 Если (ModifyModule->ModifierType == PEB2MT_Source)
805                   Записывает в LOD_BeamModule_SourceModifier[LODIdx] значение ModifyModule
806                   Записывает в bRemove значение true
808                 Иначе
808                   Если (ModifyModule->ModifierType == PEB2MT_Target)
810                     Записывает в LOD_BeamModule_TargetModifier[LODIdx] значение ModifyModule
811                     Записывает в bRemove значение true
817       Если (bRemove)
819         Вызывает check(!LODLevel->UpdateModules.Contains(CheckModule))
820         Вызывает check(!LODLevel->SpawnModules.Contains(CheckModule))
```

<a id="sym-1341669"></a>

## UParticleModuleTypeDataBeam2::AddModuleCurvesToEditor

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 828 · function

```
bool UParticleModuleTypeDataBeam2::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

AST · строки 828–843

```
830 Объявляет — bool bNewCurve = false;
831 Ветка препроцессора — #if WITH_EDITORONLY_DATA
835   Объявляет — FCurveEdEntry* CurveA = NULL;
836   Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Distance.Distribution, FString("Distance"), ModuleEditorColor, &CurveA)
837   Вызывает OutCurveEntries.Add( CurveA )
838   Объявляет — FCurveEdEntry* CurveB = NULL;
839   Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(TaperFactor.Distribution, FString("TaperFactor"), ModuleEditorColor, &CurveB)
840   Вызывает OutCurveEntries.Add( CurveB )
842 Возвращает bNewCurve
```

<a id="sym-1341670"></a>

## UParticleModuleTypeDataBeam2::GetDataPointers

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 846 · function

```
void UParticleModuleTypeDataBeam2::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeam2TypeDataPayload * & BeamData,FVector * & InterpolatedPoints,float * & NoiseRate,float * & NoiseDeltaTime,FVector * & TargetNoisePoints,FVector * & NextNoisePoints,float * & TaperValues,float * & NoiseDistanceScale,FBeamParticleModifierPayloadData * & SourceModifier,FBeamParticleModifierPayloadData * & TargetModifier)
```

AST с фрагментами · строки 846–932

```
852 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
853 Вызывает check(Owner->bIsBeam)
854 Объявляет — UParticleModuleBeamNoise* BeamNoise = BeamInst->BeamModule_Noise;
856 Объявляет — int32 TaperCount = 2;
859 Вызывает PARTICLE_ELEMENT(FBeam2TypeDataPayload, Data)
860 Записывает в BeamData значение &Data
862 Если (InterpolationPoints > 0)
865   Вызывает PARTICLE_ELEMENT(FVector, InterpPoints)
866   Записывает в InterpolatedPoints значение &InterpPoints
867   Обновляет CurrentOffset операцией += с sizeof(FVector) * (InterpolationPoints - 1)
868   Записывает в TaperCount значение InterpolationPoints ? (InterpolationPoints + 1) : 2
871 Если (BeamNoise)
873   Если (BeamNoise->bLowFreq_Enabled)
875     Объявляет — int32 Frequency = BeamNoise->Frequency + 1;
879     Фрагмент с неоднозначным синтаксисом — PARTICLE_ELEMENT(float, NoiseRateData)
879     Операция — ;
880     Записывает в NoiseRate значение &NoiseRateData
881     Фрагмент с неоднозначным синтаксисом — PARTICLE_ELEMENT(float, NoiseDeltaTimeData)
881     Операция — ;
882     Записывает в NoiseDeltaTime значение &NoiseDeltaTimeData
885     Вызывает PARTICLE_ELEMENT(FVector, TargetNoiseData)
886     Записывает в TargetNoisePoints значение &TargetNoiseData
887     Обновляет CurrentOffset операцией += с sizeof(FVector) * (Frequency - 1)
889     Если (BeamNoise->bSmooth)
891       Вызывает PARTICLE_ELEMENT(FVector, NextNoiseData)
892       Записывает в NextNoisePoints значение &NextNoiseData
893       Обновляет CurrentOffset операцией += с sizeof(FVector) * (Frequency - 1)
898     Записывает в TaperCount значение (Frequency + 1) * (BeamNoise->NoiseTessellation ? BeamNoise->NoiseTessellation : 1)
900     Если (BeamNoise->bApplyNoiseScale)
902       Фрагмент с неоднозначным синтаксисом — PARTICLE_ELEMENT(float, NoiseDistScale)
902       Операция — ;
903       Записывает в NoiseDistanceScale значение &NoiseDistScale
908 Если (TaperMethod != PEBTM_None)
910   Фрагмент с неоднозначным синтаксисом — PARTICLE_ELEMENT(float, TaperData)
910   Операция — ;
911   Записывает в TaperValues значение &TaperData
912   Обновляет CurrentOffset операцией += с sizeof(float) * (TaperCount - 1)
915 Если (BeamInst->BeamModule_SourceModifier_Offset != -1)
917   Объявляет — int32 TempOffset = CurrentOffset;
918   Записывает в CurrentOffset значение BeamInst->BeamModule_SourceModifier_Offset
919   Вызывает PARTICLE_ELEMENT(FBeamParticleModifierPayloadData, SourceModPayload)
920   Записывает в SourceModifier значение &SourceModPayload
921   Записывает в CurrentOffset значение TempOffset
924 Если (BeamInst->BeamModule_TargetModifier_Offset != -1)
926   Объявляет — int32 TempOffset = CurrentOffset;
927   Записывает в CurrentOffset значение BeamInst->BeamModule_TargetModifier_Offset
928   Вызывает PARTICLE_ELEMENT(FBeamParticleModifierPayloadData, TargetModPayload)
929   Записывает в TargetModifier значение &TargetModPayload
930   Записывает в CurrentOffset значение TempOffset
```

<a id="sym-1341671"></a>

## UParticleModuleTypeDataBeam2::GetDataPointerOffsets

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 935 · function

```
void UParticleModuleTypeDataBeam2::GetDataPointerOffsets(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,int32 & BeamDataOffset,int32 & InterpolatedPointsOffset,int32 & NoiseRateOffset,int32 & NoiseDeltaTimeOffset,int32 & TargetNoisePointsOffset,int32 & NextNoisePointsOffset,int32 & TaperCount,int32 & TaperValuesOffset,int32 & NoiseDistanceScaleOffset)
```

AST · строки 935–1006

```
941 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
942 Вызывает check(Owner->bIsBeam)
943 Объявляет — UParticleModuleBeamNoise* BeamNoise = BeamInst->BeamModule_Noise;
945 Объявляет — int32 LocalOffset = 0;
947 Записывает в NoiseRateOffset значение -1
948 Записывает в NoiseDeltaTimeOffset значение -1
949 Записывает в TargetNoisePointsOffset значение -1
950 Записывает в NextNoisePointsOffset значение -1
951 Записывает в InterpolatedPointsOffset значение -1
952 Записывает в TaperCount значение 2
953 Записывает в TaperValuesOffset значение -1
954 Записывает в NoiseDistanceScaleOffset значение -1
956 Записывает в BeamDataOffset значение CurrentOffset + LocalOffset
957 Обновляет LocalOffset операцией += с sizeof(FBeam2TypeDataPayload)
959 Если (InterpolationPoints > 0)
961   Записывает в InterpolatedPointsOffset значение CurrentOffset + LocalOffset
962   Обновляет LocalOffset операцией += с sizeof(FVector) * InterpolationPoints
963   Записывает в TaperCount значение InterpolationPoints ? (InterpolationPoints + 1) : 2
966 Если (BeamNoise)
968   Если (BeamNoise->bLowFreq_Enabled)
970     Объявляет — int32 Frequency = BeamNoise->Frequency + 1;
974     Записывает в NoiseRateOffset значение CurrentOffset + LocalOffset
975     Обновляет LocalOffset операцией += с sizeof(float)
976     Записывает в NoiseDeltaTimeOffset значение CurrentOffset + LocalOffset
977     Обновляет LocalOffset операцией += с sizeof(float)
980     Записывает в TargetNoisePointsOffset значение CurrentOffset + LocalOffset
981     Обновляет LocalOffset операцией += с sizeof(FVector) * Frequency
983     Если (BeamNoise->bSmooth)
985       Записывает в NextNoisePointsOffset значение CurrentOffset + LocalOffset
986       Обновляет LocalOffset операцией += с sizeof(FVector) * Frequency
991     Записывает в TaperCount значение (Frequency + 1) * (BeamNoise->NoiseTessellation ? BeamNoise->NoiseTessellation : 1)
993     Если (BeamNoise->bApplyNoiseScale)
995       Записывает в NoiseDistanceScaleOffset значение CurrentOffset + LocalOffset
996       Обновляет LocalOffset операцией += с sizeof(float)
1001 Если (TaperMethod != PEBTM_None)
1003   Записывает в TaperValuesOffset значение CurrentOffset + LocalOffset
1004   Обновляет LocalOffset операцией += с sizeof(float) * TaperCount
```

<a id="sym-1341672"></a>

## UParticleModuleTypeDataBeam2::GetNoiseRange

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1015 · function

```
void UParticleModuleTypeDataBeam2::GetNoiseRange(FVector & NoiseMin,FVector & NoiseMax)
```

AST · строки 1015–1019

```
1017 Записывает в NoiseMin значение FVector::ZeroVector
1018 Записывает в NoiseMax значение FVector::ZeroVector
```

<a id="sym-1341673"></a>

## UParticleModuleBeamBase::UParticleModuleBeamBase

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1024 · function

```
UParticleModuleBeamBase::UParticleModuleBeamBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1024–1029

```
1025 Инициализирует — : Super(ObjectInitializer)
1027 Записывает в bSpawnModule значение false
1028 Записывает в bUpdateModule значение false
```

<a id="sym-1341674"></a>

## UParticleModuleBeamModifier::UParticleModuleBeamModifier

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1034 · function

```
UParticleModuleBeamModifier::UParticleModuleBeamModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1034–1038

```
1035 Инициализирует — : Super(ObjectInitializer)
1037 Записывает в ModifierType значение PEB2MT_Source
```

<a id="sym-1341675"></a>

## UParticleModuleBeamModifier::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1040 · function

```
void UParticleModuleBeamModifier::InitializeDefaults()
```

AST · строки 1040–1062

```
1042 Если (!Position.IsCreated())
1044   Объявляет — UDistributionVectorConstant* DistributionPosition = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionPosition"));
1045   Записывает в DistributionPosition->Constant значение FVector(0.0f, 0.0f, 0.0f)
1046   Записывает в Position.Distribution значение DistributionPosition
1049 Если (!Tangent.IsCreated())
1051   Объявляет — UDistributionVectorConstant* DistributionTangent = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionTangent"));
1052   Записывает в DistributionTangent->Constant значение FVector(0.0f, 0.0f, 0.0f)
1053   Записывает в Tangent.Distribution значение DistributionTangent
1056 Если (!Strength.IsCreated())
1058   Объявляет — UDistributionFloatConstant* DistributionStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStrength"));
1059   Записывает в DistributionStrength->Constant значение 0.0f
1060   Записывает в Strength.Distribution значение DistributionStrength
```

<a id="sym-1341676"></a>

## UParticleModuleBeamModifier::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1064 · function

```
void UParticleModuleBeamModifier::PostInitProperties()
```

AST · строки 1064–1081

```
1066 Вызывает Super::PostInitProperties()
1067 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1069   Объявляет — UDistributionVectorConstant* DistributionPosition = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionPosition"));
1070   Записывает в DistributionPosition->Constant значение FVector(0.0f, 0.0f, 0.0f)
1071   Записывает в Position.Distribution значение DistributionPosition
1073   Объявляет — UDistributionVectorConstant* DistributionTangent = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionTangent"));
1074   Записывает в DistributionTangent->Constant значение FVector(0.0f, 0.0f, 0.0f)
1075   Записывает в Tangent.Distribution значение DistributionTangent
1077   Объявляет — UDistributionFloatConstant* DistributionStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionStrength"));
1078   Записывает в DistributionStrength->Constant значение 0.0f
1079   Записывает в Strength.Distribution значение DistributionStrength
```

<a id="sym-1341677"></a>

## UParticleModuleBeamModifier::Spawn

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1083 · function

```
void UParticleModuleBeamModifier::Spawn(const FSpawnContext & Context)
```

AST · строки 1083–1136

```
1085 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1088 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1089 Если (BeamInst == NULL)
1091   Завершает вызов без значения
1093 Вызывает check(Owner->bIsBeam)
1096 Операция — SPAWN_INIT
1098 Объявляет — FBeam2TypeDataPayload* BeamDataPayload = NULL;
1099 Объявляет — FBeamParticleModifierPayloadData* SourceModifierPayload = NULL;
1100 Объявляет — FBeamParticleModifierPayloadData* TargetModifierPayload = NULL;
1103 Объявляет — int32 Offset = Context.Offset;
1104 Вызывает GetDataPointers(Owner, (const uint8*)&Particle, Offset, BeamDataPayload, SourceModifierPayload, TargetModifierPayload)
1106 Объявляет — FBeamParticleModifierPayloadData* ModifierPayload = (ModifierType == PEB2MT_Source) ? SourceModifierPayload : TargetModifierPayload;
1109 Если (ModifierPayload)
1112   Записывает в ModifierPayload->bModifyPosition значение PositionOptions.bModify
1113   Если (PositionOptions.bModify == true)
1115     Записывает в ModifierPayload->Position значение Position.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1116     Записывает в ModifierPayload->bScalePosition значение PositionOptions.bScale
1120   Записывает в ModifierPayload->bModifyTangent значение TangentOptions.bModify
1121   Если (TangentOptions.bModify == true)
1123     Записывает в ModifierPayload->Tangent значение Tangent.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1124     Записывает в ModifierPayload->bScaleTangent значение TangentOptions.bScale
1128   Записывает в ModifierPayload->bModifyStrength значение StrengthOptions.bModify
1129   Если (StrengthOptions.bModify == true)
1131     Записывает в ModifierPayload->Strength значение Strength.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1132     Записывает в ModifierPayload->bScaleStrength значение StrengthOptions.bScale
```

<a id="sym-1341678"></a>

## UParticleModuleBeamModifier::Update

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1138 · function

```
void UParticleModuleBeamModifier::Update(const FUpdateContext & Context)
```

AST · строки 1138–1189

```
1140 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1143 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1144 Если (BeamInst == NULL || !Owner->bIsBeam)
1146   Завершает вызов без значения
1149 Операция — BEGIN_UPDATE_LOOP
1151 Объявляет — FBeam2TypeDataPayload* BeamDataPayload = NULL;
1152 Объявляет — FBeamParticleModifierPayloadData* SourceModifierPayload = NULL;
1153 Объявляет — FBeamParticleModifierPayloadData* TargetModifierPayload = NULL;
1156 Вызывает GetDataPointers(Owner, (const uint8*)&Particle, Offset, BeamDataPayload, SourceModifierPayload, TargetModifierPayload)
1158 Объявляет — FBeamParticleModifierPayloadData* ModifierPayload = (ModifierType == PEB2MT_Source) ? SourceModifierPayload : TargetModifierPayload;
1161 Если (ModifierPayload)
1164   Записывает в ModifierPayload->bModifyPosition значение PositionOptions.bModify
1165   Если ((PositionOptions.bModify == true) && (PositionOptions.bLock == false))
1167     Записывает в ModifierPayload->Position значение Position.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1168     Записывает в ModifierPayload->bScalePosition значение PositionOptions.bScale
1172   Записывает в ModifierPayload->bModifyTangent значение TangentOptions.bModify
1173   Если ((TangentOptions.bModify == true) && (TangentOptions.bLock == false))
1175     Записывает в ModifierPayload->Tangent значение Tangent.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1176     Записывает в ModifierPayload->bScaleTangent значение TangentOptions.bScale
1180   Записывает в ModifierPayload->bModifyStrength значение StrengthOptions.bModify
1181   Если ((StrengthOptions.bModify == true) && (StrengthOptions.bLock == false))
1183     Записывает в ModifierPayload->Strength значение Strength.GetValue(Owner->EmitterTime, Context.GetDistributionData())
1184     Записывает в ModifierPayload->bScaleStrength значение StrengthOptions.bScale
1188 Операция — END_UPDATE_LOOP
```

<a id="sym-1341679"></a>

## UParticleModuleBeamModifier::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1191 · function

```
uint32 UParticleModuleBeamModifier::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

Возвращает результат sizeof с аргументами FBeamParticleModifierPayloadData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1191–1194

```
1193 Возвращает sizeof(FBeamParticleModifierPayloadData)
```

<a id="sym-1341680"></a>

## UParticleModuleBeamModifier::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1197 · function

```
void UParticleModuleBeamModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1197–1201

```
1199 Вызывает InitializeDefaults()
1200 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1341681"></a>

## UParticleModuleBeamModifier::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1204 · function

```
void UParticleModuleBeamModifier::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 1204–1207

```
1205 Пустое тело функции.
```

<a id="sym-1341682"></a>

## UParticleModuleBeamModifier::GetParticleSysParamsUtilized

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1209 · function

```
void UParticleModuleBeamModifier::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

AST · строки 1209–1211

```
1210 Пустое тело функции.
```

<a id="sym-1341683"></a>

## UParticleModuleBeamModifier::GetCurveObjects

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1213 · function

```
void UParticleModuleBeamModifier::GetCurveObjects(TArray<FParticleCurvePair> & OutCurves)
```

AST · строки 1213–1229

```
1215 Объявляет — FParticleCurvePair* NewCurve;
1217 Записывает в NewCurve значение new(OutCurves) FParticleCurvePair
1218 Вызывает check(NewCurve)
1219 Записывает в NewCurve->CurveObject значение Position.Distribution
1220 Записывает в NewCurve->CurveName значение FString("Position")
1221 Записывает в NewCurve значение new(OutCurves) FParticleCurvePair
1222 Вызывает check(NewCurve)
1223 Записывает в NewCurve->CurveObject значение Tangent.Distribution
1224 Записывает в NewCurve->CurveName значение FString("Tangent")
1225 Записывает в NewCurve значение new(OutCurves) FParticleCurvePair
1226 Вызывает check(NewCurve)
1227 Записывает в NewCurve->CurveObject значение Strength.Distribution
1228 Записывает в NewCurve->CurveName значение FString("Strength")
```

<a id="sym-1341684"></a>

## UParticleModuleBeamModifier::AddModuleCurvesToEditor

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1231 · function

```
bool UParticleModuleBeamModifier::AddModuleCurvesToEditor(UInterpCurveEdSetup * EdSetup,TArray<const FCurveEdEntry * > & OutCurveEntries)
```

AST · строки 1231–1246

```
1233 Объявляет — bool bNewCurve = false;
1234 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1235   Объявляет — FCurveEdEntry* CurveA = NULL;
1236   Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Position.Distribution, TEXT("Position"), ModuleEditorColor, &CurveA, false)
1237   Вызывает OutCurveEntries.Add( CurveA )
1238   Объявляет — FCurveEdEntry* CurveB = NULL;
1239   Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Tangent.Distribution, TEXT("Tangent"), ModuleEditorColor, &CurveB, false)
1240   Вызывает OutCurveEntries.Add( CurveB )
1241   Объявляет — FCurveEdEntry* CurveC = NULL;
1242   Обновляет bNewCurve операцией |= с EdSetup->AddCurveToCurrentTab(Strength.Distribution, TEXT("Strength"), ModuleEditorColor, &CurveC, false)
1243   Вызывает OutCurveEntries.Add( CurveC )
1245 Возвращает bNewCurve
```

<a id="sym-1341685"></a>

## UParticleModuleBeamModifier::GetDataPointers

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1248 · function

```
void UParticleModuleBeamModifier::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeam2TypeDataPayload * & BeamDataPayload,FBeamParticleModifierPayloadData * & SourceModifierPayload,FBeamParticleModifierPayloadData * & TargetModifierPayload)
```

AST · строки 1248–1277

```
1254 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1255 Если (BeamInst == NULL || !Owner->bIsBeam)
1257   Завершает вызов без значения
1260 Если (BeamInst->BeamModule_SourceModifier)
1262   Записывает в SourceModifierPayload значение (FBeamParticleModifierPayloadData*)(ParticleBase + BeamInst->BeamModule_SourceModifier_Offset)
1264 Иначе
1266   Записывает в SourceModifierPayload значение NULL
1269 Если (BeamInst->BeamModule_TargetModifier)
1271   Записывает в TargetModifierPayload значение (FBeamParticleModifierPayloadData*)(ParticleBase + BeamInst->BeamModule_TargetModifier_Offset)
1273 Иначе
1275   Записывает в TargetModifierPayload значение NULL
```

<a id="sym-1341686"></a>

## UParticleModuleBeamModifier::GetDataPointerOffsets

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1279 · function

```
void UParticleModuleBeamModifier::GetDataPointerOffsets(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,int32 & BeamDataOffset,int32 & SourceModifierOffset,int32 & TargetModifierOffset)
```

AST · строки 1279–1292

```
1283 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1284 Если (BeamInst == NULL || !Owner->bIsBeam)
1286   Завершает вызов без значения
1289 Записывает в BeamDataOffset значение BeamInst->TypeDataOffset
1290 Записывает в SourceModifierOffset значение BeamInst->BeamModule_SourceModifier_Offset
1291 Записывает в TargetModifierOffset значение BeamInst->BeamModule_TargetModifier_Offset
```

<a id="sym-1341687"></a>

## UParticleModuleBeamNoise::UParticleModuleBeamNoise

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1297 · function

```
UParticleModuleBeamNoise::UParticleModuleBeamNoise(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1297–1309

```
1298 Инициализирует — : Super(ObjectInitializer)
1300 Записывает в Frequency значение 0
1301 Записывает в NoiseLockRadius значение 1.0f
1302 Записывает в bSmooth значение false
1303 Записывает в bNoiseLock значение false
1304 Записывает в bOscillate значение false
1305 Записывает в NoiseLockTime значение 0.0f
1306 Записывает в NoiseTension значение 0.5f
1307 Записывает в NoiseTessellation значение 1
1308 Записывает в bTargetNoise значение false
```

<a id="sym-1341688"></a>

## UParticleModuleBeamNoise::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1311 · function

```
void UParticleModuleBeamNoise::InitializeDefaults()
```

AST · строки 1311–1345

```
1313 Если (!NoiseSpeed.IsCreated())
1315   Объявляет — UDistributionVectorConstant* DistributionNoiseSpeed = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionNoiseSpeed"));
1316   Записывает в DistributionNoiseSpeed->Constant значение FVector(50.0f, 50.0f, 50.0f)
1317   Записывает в NoiseSpeed.Distribution значение DistributionNoiseSpeed
1320 Если (!NoiseRange.IsCreated())
1322   Объявляет — UDistributionVectorConstant* DistributionNoiseRange = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionNoiseRange"));
1323   Записывает в DistributionNoiseRange->Constant значение FVector(50.0f, 50.0f, 50.0f)
1324   Записывает в NoiseRange.Distribution значение DistributionNoiseRange
1327 Если (!NoiseRangeScale.IsCreated())
1329   Объявляет — UDistributionFloatConstant* DistributionNoiseRangeScale = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionNoiseRangeScale"));
1330   Записывает в DistributionNoiseRangeScale->Constant значение 1.0f
1331   Записывает в NoiseRangeScale.Distribution значение DistributionNoiseRangeScale
1334 Если (!NoiseTangentStrength.IsCreated())
1336   Объявляет — UDistributionFloatConstant* DistributionNoiseTangentStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionNoiseTangentStrength"));
1337   Записывает в DistributionNoiseTangentStrength->Constant значение 250.0f
1338   Записывает в NoiseTangentStrength.Distribution значение DistributionNoiseTangentStrength
1341 Если (!NoiseScale.IsCreated())
1343   Записывает в NoiseScale.Distribution значение NewObject<UDistributionFloatConstantCurve>(this, TEXT("DistributionNoiseScale"))
```

<a id="sym-1341689"></a>

## UParticleModuleBeamNoise::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1347 · function

```
void UParticleModuleBeamNoise::PostInitProperties()
```

AST · строки 1347–1370

```
1349 Вызывает Super::PostInitProperties()
1350 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1352   Объявляет — UDistributionVectorConstant* DistributionNoiseSpeed = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionNoiseSpeed"));
1353   Записывает в DistributionNoiseSpeed->Constant значение FVector(50.0f, 50.0f, 50.0f)
1354   Записывает в NoiseSpeed.Distribution значение DistributionNoiseSpeed
1356   Объявляет — UDistributionVectorConstant* DistributionNoiseRange = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionNoiseRange"));
1357   Записывает в DistributionNoiseRange->Constant значение FVector(50.0f, 50.0f, 50.0f)
1358   Записывает в NoiseRange.Distribution значение DistributionNoiseRange
1360   Объявляет — UDistributionFloatConstant* DistributionNoiseRangeScale = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionNoiseRangeScale"));
1361   Записывает в DistributionNoiseRangeScale->Constant значение 1.0f
1362   Записывает в NoiseRangeScale.Distribution значение DistributionNoiseRangeScale
1364   Объявляет — UDistributionFloatConstant* DistributionNoiseTangentStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionNoiseTangentStrength"));
1365   Записывает в DistributionNoiseTangentStrength->Constant значение 250.0f
1366   Записывает в NoiseTangentStrength.Distribution значение DistributionNoiseTangentStrength
1368   Записывает в NoiseScale.Distribution значение NewObject<UDistributionFloatConstantCurve>(this, TEXT("DistributionNoiseScale"))
```

<a id="sym-1341690"></a>

## UParticleModuleBeamNoise::Spawn

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1372 · function

```
void UParticleModuleBeamNoise::Spawn(const FSpawnContext & Context)
```

AST · строки 1372–1460

```
1374 Если (bLowFreq_Enabled == false)
1377   Завершает вызов без значения
1380 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1383 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1384 Если (!BeamInst || !bLowFreq_Enabled || (Frequency == 0) || !Owner->bIsBeam)
1386   Завершает вызов без значения
1389 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
1391 Объявляет — FRandomStream& RandomStream = GetRandomStream(Context);
1393 Операция — SPAWN_INIT
1395 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
1396 Объявляет — FVector* InterpolatedPoints = NULL;
1397 Объявляет — float* NoiseRate = NULL;
1398 Объявляет — float* NoiseDelta = NULL;
1399 Объявляет — FVector* TargetNoisePoints = NULL;
1400 Объявляет — FVector* NextNoisePoints = NULL;
1401 Объявляет — float* TaperValues = NULL;
1402 Объявляет — float* NoiseDistanceScale = NULL;
1403 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
1404 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
1407 Объявляет — int32 TempOffset = BeamInst->TypeDataOffset;
1408 Вызывает BeamTD->GetDataPointers(Owner, (uint8*)ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
1411 Записывает в CurrentOffset значение TempOffset
1414 Вызывает check(TargetNoisePoints)
1415 Если (bSmooth)
1418   Вызывает check(NextNoisePoints)
1422 Объявляет — int32 CalcFreq = Frequency;
1423 Если (Frequency_LowRange > 0)
1425   Записывает в CalcFreq значение FMath::TruncToInt((RandomStream.FRand() * (Frequency - Frequency_LowRange)) + Frequency_LowRange)
1427 Вызывает BEAM2_TYPEDATA_SETFREQUENCY(BeamData->Lock_Max_NumNoisePoints, CalcFreq)
1430 Объявляет — float StepSize = 1.0f / (CalcFreq + 1);
1435 Объявляет — bool bLocalOscillate = false;
1436 Если (NoiseRange.IsUniform())
1438   Записывает в bLocalOscillate значение true
1442 Объявляет — int32 Extreme = -1;
1443 Цикл — for (int32 ii = 0; ii < (CalcFreq + 1); ii++)
1445   Если (bLocalOscillate && bOscillate)
1447     Записывает в Extreme значение -Extreme
1449   Иначе
1451     Записывает в Extreme значение 0
1453   Записывает в TargetNoisePoints[ii] значение NoiseRange.GetValue(StepSize * ii, Context.GetDistributionData(), Extreme)
1454   Если (bSmooth)
1456     Записывает в Extreme значение -Extreme
1457     Записывает в NextNoisePoints[ii] значение NoiseRange.GetValue(StepSize * ii, Context.GetDistributionData(), Extreme)
```

<a id="sym-1341691"></a>

## UParticleModuleBeamNoise::Update

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1462 · function

```
void UParticleModuleBeamNoise::Update(const FUpdateContext & Context)
```

AST · строки 1462–1570

```
1464 Если (bLowFreq_Enabled == false)
1467   Завершает вызов без значения
1470 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1473 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1474 Если (!BeamInst || (Frequency == 0) || !Owner->bIsBeam)
1476   Завершает вызов без значения
1479 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
1481 Объявляет — bool bLocalOscillate = false;
1482 Если (NoiseRange.IsUniform())
1484   Записывает в bLocalOscillate значение true
1487 Объявляет — int32 Extreme = -1;
1489 Операция — BEGIN_UPDATE_LOOP
1491 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
1492 Объявляет — FVector* InterpolatedPoints = NULL;
1493 Объявляет — float* NoiseRate = NULL;
1494 Объявляет — float* NoiseDelta = NULL;
1495 Объявляет — FVector* TargetNoisePoints = NULL;
1496 Объявляет — FVector* NextNoisePoints = NULL;
1497 Объявляет — float* TaperValues = NULL;
1498 Объявляет — float* NoiseDistanceScale = NULL;
1499 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
1500 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
1502 Объявляет — int32 TempOffset = BeamInst->TypeDataOffset;
1503 Вызывает BeamTD->GetDataPointers(Owner, ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
1507 Вызывает check(TargetNoisePoints)
1508 Если (bSmooth)
1510   Вызывает check(NextNoisePoints)
1513 Объявляет — int32 Freq = BEAM2_TYPEDATA_FREQUENCY(BeamData->Lock_Max_NumNoisePoints);
1516 Если (bLocalOscillate && bOscillate)
1518   Записывает в Extreme значение -Extreme
1520 Иначе
1522   Записывает в Extreme значение 0
1524 Если (NoiseLockTime < 0.0f)
1528 Иначе
1530   Объявляет — float StepSize = 1.0f / (Freq + 1);
1533   Если (NoiseLockTime > UE_KINDA_SMALL_NUMBER)
1537     Вызывает check(NoiseRate)
1538     Обновляет *NoiseRate операцией += с Context.DeltaTime
1539     Если (*NoiseRate > NoiseLockTime)
1541       Если (bSmooth)
1543         Цикл — for (int32 ii = 0; ii < (Freq + 1); ii++)
1545           Записывает в NextNoisePoints[ii] значение NoiseRange.GetValue(StepSize * ii, Context.GetDistributionData(), Extreme)
1548       Иначе
1550         Цикл — for (int32 ii = 0; ii < (Freq + 1); ii++)
1552           Записывает в TargetNoisePoints[ii] значение NoiseRange.GetValue(StepSize * ii, Context.GetDistributionData(), Extreme)
1555       Записывает в *NoiseRate значение 0.0f
1557     Записывает в *NoiseDelta значение Context.DeltaTime
1559   Иначе
1561     Цикл — for (int32 ii = 0; ii < (Freq + 1); ii++)
1563       Записывает в TargetNoisePoints[ii] значение NoiseRange.GetValue(StepSize * ii, Context.GetDistributionData(), Extreme)
1569 Операция — END_UPDATE_LOOP
```

<a id="sym-1341692"></a>

## UParticleModuleBeamNoise::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1572 · function

```
void UParticleModuleBeamNoise::SetToSensibleDefaults(UParticleEmitter * Owner)
```

AST · строки 1572–1583

```
1575 Если (NoiseLockTime < 0.0f)
1577   Записывает в bNoiseLock значение true
1579 Иначе
1581   Записывает в bNoiseLock значение false
```

<a id="sym-1341693"></a>

## UParticleModuleBeamNoise::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1586 · function

```
void UParticleModuleBeamNoise::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1586–1620

```
1588 Вызывает InitializeDefaults()
1591 Если (Frequency > FDynamicBeam2EmitterData::MaxNoiseFrequency)
1593   Записывает в Frequency значение FDynamicBeam2EmitterData::MaxNoiseFrequency
1596 Если (Frequency_LowRange > Frequency)
1598   Если (Frequency_LowRange > FDynamicBeam2EmitterData::MaxNoiseFrequency)
1600     Записывает в Frequency_LowRange значение FDynamicBeam2EmitterData::MaxNoiseFrequency
1602   Записывает в Frequency значение Frequency_LowRange
1605 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(GetOuter());
1606 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1607 Если (PartSys && PropertyThatChanged)
1610   Если (PropertyThatChanged->GetFName() == FName("NoiseTessellation"))
1613     Записывает в NoiseTessellation значение FMath::Clamp<int32>(NoiseTessellation, 0, UParticleModuleBeamNoise::MaxNoiseTessellation)
1616   Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
1619 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1341694"></a>

## UParticleModuleBeamNoise::GetNoiseRange

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1623 · function

```
void UParticleModuleBeamNoise::GetNoiseRange(FVector & NoiseMin,FVector & NoiseMax)
```

AST · строки 1623–1635

```
1625 Ветка препроцессора — #ifdef BEAMS_TODO
1626   Вызывает NoiseRange.GetOutRange(NoiseMin, NoiseMax)
1629 Объявляет — float Min, Max;
1631 Вызывает NoiseRange.GetOutRange(Min, Max)
1633 Записывает в NoiseMin.X значение NoiseMin.Y = NoiseMin.Z = Min
1634 Записывает в NoiseMax.X значение NoiseMax.Y = NoiseMax.Z = Max
```

<a id="sym-1341695"></a>

## UParticleModuleBeamSource::UParticleModuleBeamSource

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1640 · function

```
UParticleModuleBeamSource::UParticleModuleBeamSource(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1640–1658

```
1641 Инициализирует — : Super(ObjectInitializer)
1644 Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
1652 Объявляет — static FConstructorStatics ConstructorStatics;
1654 Записывает в SourceMethod значение PEB2STM_Default
1655 Записывает в SourceName значение ConstructorStatics.NAME_None
1656 Записывает в bSourceAbsolute значение false
1657 Записывает в SourceTangentMethod значение PEB2STTM_Direct
```

<a id="sym-1341696"></a>

## UParticleModuleBeamSource::UParticleModuleBeamSource::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1647 · function

```
UParticleModuleBeamSource::UParticleModuleBeamSource::FConstructorStatics::FConstructorStatics()
```

AST · строки 1647–1650

```
1648 Инициализирует — : NAME_None(TEXT("None"))
1649 Пустое тело функции.
```

<a id="sym-1341697"></a>

## UParticleModuleBeamSource::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1661 · function

```
void UParticleModuleBeamSource::InitializeDefaults()
```

AST · строки 1661–1683

```
1663 Если (!Source.IsCreated())
1665   Объявляет — UDistributionVectorConstant* DistributionSource = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionSource"));
1666   Записывает в DistributionSource->Constant значение FVector(50.0f, 50.0f, 50.0f)
1667   Записывает в Source.Distribution значение DistributionSource
1670 Если (!SourceTangent.IsCreated())
1672   Объявляет — UDistributionVectorConstant* DistributionSourceTangent = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionSourceTangent"));
1673   Записывает в DistributionSourceTangent->Constant значение FVector(1.0f, 0.0f, 0.0f)
1674   Записывает в SourceTangent.Distribution значение DistributionSourceTangent
1677 Если (!SourceStrength.IsCreated())
1679   Объявляет — UDistributionFloatConstant* DistributionSourceStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionSourceStrength"));
1680   Записывает в DistributionSourceStrength->Constant значение 25.0f
1681   Записывает в SourceStrength.Distribution значение DistributionSourceStrength
```

<a id="sym-1341698"></a>

## UParticleModuleBeamSource::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1685 · function

```
void UParticleModuleBeamSource::PostInitProperties()
```

AST · строки 1685–1692

```
1687 Вызывает Super::PostInitProperties()
1688 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
1690   Вызывает InitializeDefaults()
```

<a id="sym-1341699"></a>

## UParticleModuleBeamSource::Spawn

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1694 · function

```
void UParticleModuleBeamSource::Spawn(const FSpawnContext & Context)
```

AST · строки 1694–1736

```
1696 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1699 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1700 Если (!BeamInst || !Owner->bIsBeam)
1702   Завершает вызов без значения
1704 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
1706 Операция — SPAWN_INIT
1708 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
1709 Объявляет — FVector* InterpolatedPoints = NULL;
1710 Объявляет — float* NoiseRate = NULL;
1711 Объявляет — float* NoiseDelta = NULL;
1712 Объявляет — FVector* TargetNoisePoints = NULL;
1713 Объявляет — FVector* NextNoisePoints = NULL;
1714 Объявляет — float* TaperValues = NULL;
1715 Объявляет — float* NoiseDistanceScale = NULL;
1716 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
1717 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
1720 Объявляет — int32 TempOffset = BeamInst->TypeDataOffset;
1721 Вызывает BeamInst->BeamTypeData->GetDataPointers(Owner, (uint8*)ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
1726 Объявляет — int32 Offset = Context.Offset;
1727 Вызывает ResolveSourceData(Context, BeamInst, BeamData, (uint8*)ParticleBase, Offset, BeamInst->ActiveParticles, true, SourceModifier)
1730 Записывает в Particle.Location значение BeamData->SourcePoint - BeamInst->PositionOffsetThisTick
1731 Записывает в BeamData->Lock_Max_NumNoisePoints значение 0
1732 Записывает в BeamData->StepSize значение 0.0f
1733 Записывает в BeamData->Steps значение 0
1734 Записывает в BeamData->TravelRatio значение 0.0f
1735 Записывает в BeamData->TriangleCount значение 0
```

<a id="sym-1341700"></a>

## UParticleModuleBeamSource::Update

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1738 · function

```
void UParticleModuleBeamSource::Update(const FUpdateContext & Context)
```

AST · строки 1738–1779

```
1741 Если (bLockSource && bLockSourceTangent && bLockSourceStength)
1743   Завершает вызов без значения
1746 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
1749 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1750 Если (!BeamInst || !Owner->bIsBeam)
1752   Завершает вызов без значения
1754 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
1756 Операция — BEGIN_UPDATE_LOOP
1758 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
1759 Объявляет — FVector* InterpolatedPoints = NULL;
1760 Объявляет — float* NoiseRate = NULL;
1761 Объявляет — float* NoiseDelta = NULL;
1762 Объявляет — FVector* TargetNoisePoints = NULL;
1763 Объявляет — FVector* NextNoisePoints = NULL;
1764 Объявляет — float* TaperValues = NULL;
1765 Объявляет — float* NoiseDistanceScale = NULL;
1766 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
1767 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
1770 Объявляет — int32 TempOffset = BeamInst->TypeDataOffset;
1771 Вызывает BeamTD->GetDataPointers(Owner, ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
1776 Вызывает ResolveSourceData(Context, BeamInst, BeamData, ParticleBase, Offset, i, false, SourceModifier)
1778 Операция — END_UPDATE_LOOP
```

<a id="sym-1341701"></a>

## UParticleModuleBeamSource::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1781 · function

```
uint32 UParticleModuleBeamSource::RequiredBytes(UParticleModuleTypeDataBase * TypeData)
```

AST · строки 1781–1799

```
1783 Объявляет — int32 Size = 0;
1785 Если (SourceMethod == PEB2STM_Particle)
1788   Обновляет Size операцией += с sizeof(FBeamParticleSourceTargetPayloadData)
1791 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = Cast<UParticleModuleTypeDataBeam2>(TypeData);
1792 Если (BeamTD != nullptr && BeamTD->BeamMethod == PEB2M_Branch)
1795   Обновляет Size операцией += с sizeof(FBeamParticleSourceBranchPayloadData)
1798 Возвращает Size
```

<a id="sym-1341702"></a>

## UParticleModuleBeamSource::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1802 · function

```
void UParticleModuleBeamSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1802–1813

```
1804 Вызывает InitializeDefaults()
1806 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(GetOuter());
1807 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1808 Если (PartSys && PropertyThatChanged)
1810   Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
1812 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1341703"></a>

## UParticleModuleBeamSource::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1816 · function

```
void UParticleModuleBeamSource::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 1816–1839

```
1818 Вызывает check(IsInGameThread())
1819 Объявляет — bool bFound = false;
1821 Цикл — for (int32 i = 0; i < PSysComp->InstanceParameters.Num(); i++)
1823   Объявляет — FParticleSysParam* Param = &(PSysComp->InstanceParameters[i]);
1825   Если (Param->Name == SourceName)
1827     Записывает в bFound значение true
1828     Выходит из ближайшего цикла или switch — break;
1832 Если (!bFound)
1834   Объявляет — int32 NewParamIndex = PSysComp->InstanceParameters.AddZeroed();
1835   Записывает в PSysComp->InstanceParameters[NewParamIndex].Name значение SourceName
1836   Записывает в PSysComp->InstanceParameters[NewParamIndex].ParamType значение PSPT_Actor
1837   Записывает в PSysComp->InstanceParameters[NewParamIndex].Actor значение NULL
```

<a id="sym-1341704"></a>

## UParticleModuleBeamSource::GetParticleSysParamsUtilized

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1841 · function

```
void UParticleModuleBeamSource::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

AST · строки 1841–1847

```
1843 Если (SourceMethod == PEB2STM_Actor)
1845   Вызывает ParticleSysParamList.Add(FString::Printf(TEXT("BeamSource : Actor: %s\n"), *(SourceName.ToString())))
```

<a id="sym-1341705"></a>

## UParticleModuleBeamSource::GetDataPointers

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1849 · function

```
void UParticleModuleBeamSource::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeamParticleSourceTargetPayloadData * & ParticleSource,FBeamParticleSourceBranchPayloadData * & BranchSource)
```

AST · строки 1849–1872

```
1854 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
1855 Если (BeamInst && Owner->bIsBeam)
1857   Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
1858   Если (BeamTD)
1860     Если (SourceMethod == PEB2STM_Particle)
1862       Вызывает PARTICLE_ELEMENT(FBeamParticleSourceTargetPayloadData, LocalParticleSource)
1863       Записывает в ParticleSource значение &LocalParticleSource
1865     Если (BeamTD->BeamMethod == PEB2M_Branch)
1867       Вызывает PARTICLE_ELEMENT(FBeamParticleSourceBranchPayloadData, LocalBranchSource)
1868       Записывает в BranchSource значение &LocalBranchSource
```

<a id="sym-1341706"></a>

## UParticleModuleBeamSource::ResolveSourceData

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 1874 · function

```
bool UParticleModuleBeamSource::ResolveSourceData(const FContext & Context,FParticleBeam2EmitterInstance * BeamInst,FBeam2TypeDataPayload * BeamData,const uint8 * ParticleBase,int32 & Offset,int32 ParticleIndex,bool bSpawning,FBeamParticleModifierPayloadData * ModifierData)
```

AST · строки 1874–2127

```
1878 Объявляет — bool bResult = false;
1880 Объявляет — FBaseParticle& Particle = *((FBaseParticle*) ParticleBase);
1882 Объявляет — FBeamParticleSourceBranchPayloadData* BranchSource = NULL;
1883 Объявляет — FBeamParticleSourceTargetPayloadData* ParticleSource = NULL;
1884 Вызывает GetDataPointers(BeamInst, ParticleBase, Offset, ParticleSource, BranchSource)
1886 Если ((bSpawning == true) || (bLockSource == false))
1889   Объявляет — bool bSetSource = false;
1890   Выбор ветви — switch (SourceMethod)
1892     Ветка PEB2STM_UserSet
1894       Если (BeamInst->UserSetSourceArray.Num() > 0)
1896         Если (ParticleIndex >= BeamInst->UserSetSourceArray.Num())
1899           Записывает в BeamData->SourcePoint значение BeamInst->UserSetSourceArray[0]
1901         Иначе
1903           Записывает в BeamData->SourcePoint значение BeamInst->UserSetSourceArray[ParticleIndex]
1905         Записывает в bSetSource значение true
1907       Выходит из ближайшего цикла или switch — break;
1908     Ветка PEB2STM_Emitter
1910       Записывает в BeamData->SourcePoint значение BeamInst->Component.GetComponentTransform().GetLocation()
1911       Записывает в bSetSource значение true
1912       Выходит из ближайшего цикла или switch — break;
1913     Ветка PEB2STM_Particle
1915       Если (BeamInst->BeamTypeData->BeamMethod == PEB2M_Branch || BeamInst->BeamTypeData->BeamMethod == PEB2M_Target)
1919         Если (BeamInst->SourceEmitter == NULL)
1921           Вызывает BeamInst->ResolveSource()
1924         Если (BeamInst->SourceEmitter && BeamInst->SourceEmitter->ParticleIndices)
1926           Объявляет — int32 SourceIndex = LastSelectedParticleIndex;
1928           Если (SourceIndex != -1)
1930             Объявляет — FBaseParticle* SourceParticle = BeamInst->SourceEmitter->GetParticleDirect(SourceIndex);
1931             Если (SourceParticle == NULL || SourceParticle->RelativeTime>1.0f)
1934               Записывает в SourceIndex значение -1
1938           Если (SourceIndex == -1)
1940             Объявляет — int32 Index = 0;
1953             Если (++LastSelectedParticleIndex >= BeamInst->SourceEmitter->ActiveParticles)
1955               Записывает в LastSelectedParticleIndex значение 0
1957             Записывает в Index значение LastSelectedParticleIndex
1964             Если (SourceIndex == BeamInst->SourceEmitter->ParticleIndices[Index])
1966               Записывает в Index значение -1
1969             Записывает в SourceIndex значение (Index != -1) ? BeamInst->SourceEmitter->ParticleIndices[Index] : -1
1972           Объявляет — bool bEncounteredNaNError = false;
1976           Объявляет — IParticleEmitterInstanceOwner& Comp = BeamInst->SourceEmitter->Component;
1977           Объявляет — FBaseParticle* SourceParticle = (SourceIndex >= 0) ? BeamInst->SourceEmitter->GetParticleDirect(SourceIndex) : nullptr;
1978           Если (SourceParticle != nullptr)
1980             Объявляет — const FVector WorldOrigin = BeamInst->SourceEmitter->SimulationToWorld.GetOrigin();
1982             Если (!ensureMsgf(!SourceParticle->Location.ContainsNaN(), TEXT("NaN in SourceParticle Location. Template: %s, Component: %s"), *GetNameSafe(Comp.GetTemplate()), *Comp.GetPathName()) || !ensureMsgf(!SourceParticle->OldLocation.ContainsNaN(), TEXT("NaN in SourceParticle OldLocation. Template: %s, Component: %s"), *GetNameSafe(Comp.GetTemplate()), *Comp.GetPathName()) || !ensureMsgf(!WorldOrigin.ContainsNaN(), TEXT("NaN in WorldOrigin. Template: %s, Component: %s"), *GetNameSafe(Comp.GetTemplate()), *Comp.GetPathName()) )
1988               Записывает в bEncounteredNaNError значение true
1990             Иначе
1992               Записывает в BeamData->SourcePoint значение SourceParticle->Location + WorldOrigin
1993               Записывает в bSetSource значение true
1996           Иначе
1999             Записывает в BeamData->SourcePoint значение Comp.GetComponentTransform().GetLocation()
2000             Записывает в bSetSource значение true
2004             Записывает в SourceIndex значение -1
2009       Выходит из ближайшего цикла или switch — break;
2010     Ветка PEB2STM_Actor
2011       Если (SourceName != NAME_None)
2013         Вызывает BeamInst->ResolveSource()
2015         Если (BeamInst->SourceActor)
2017           Записывает в BeamData->SourcePoint значение BeamInst->SourceActor->ActorToWorld().GetLocation()
2018           Записывает в bSetSource значение true
2021       Выходит из ближайшего цикла или switch — break;
2024   Если (bSetSource == false)
2028     Если (bSourceAbsolute)
2031       Записывает в BeamData->SourcePoint значение Source.GetValue(BeamInst->EmitterTime, Context.GetDistributionData())
2033       Обновляет BeamData->SourcePoint операцией -= с (FVector)BeamInst->Component.GetWorldOriginLocation()
2035     Иначе
2038       Записывает в BeamData->SourcePoint значение Context.GetTransform().TransformPosition( Source.GetValue(BeamInst->EmitterTime, Context.GetDistributionData()))
2044 Если ((bSpawning == true) || (bLockSourceTangent == false))
2047   Объявляет — bool bSetSourceTangent = false;
2048   Выбор ветви — switch (SourceTangentMethod)
2050     Ветка PEB2STTM_Direct
2052       Записывает в BeamData->SourceTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
2053       Записывает в bSetSourceTangent значение true
2054       Выходит из ближайшего цикла или switch — break;
2055     Ветка PEB2STTM_UserSet
2057       Если (BeamInst->UserSetSourceTangentArray.Num() > 0)
2059         Если (ParticleIndex >= BeamInst->UserSetSourceTangentArray.Num())
2062           Записывает в BeamData->SourceTangent значение BeamInst->UserSetSourceTangentArray[0]
2064         Иначе
2066           Записывает в BeamData->SourceTangent значение BeamInst->UserSetSourceTangentArray[ParticleIndex]
2068         Записывает в bSetSourceTangent значение true
2070       Выходит из ближайшего цикла или switch — break;
2071     Ветка PEB2STTM_Distribution
2073       Записывает в BeamData->SourceTangent значение SourceTangent.GetValue(Particle.RelativeTime, Context.GetDistributionData())
2074       Записывает в bSetSourceTangent значение true
2075       Выходит из ближайшего цикла или switch — break;
2076     Ветка PEB2STTM_Emitter
2078       Записывает в BeamData->SourceTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
2079       Записывает в bSetSourceTangent значение true
2080       Выходит из ближайшего цикла или switch — break;
2083   Если (bSetSourceTangent == false)
2087     Записывает в BeamData->SourceTangent значение SourceTangent.GetValue(Particle.RelativeTime, Context.GetDistributionData())
2088     Если (bSourceAbsolute == false)
2091       Записывает в BeamData->SourceTangent значение Context.GetTransform().TransformVector(BeamData->SourceTangent)
2096 Если ((bSpawning == true) || (bLockSourceStength == false))
2099   Объявляет — bool bSetSourceStrength = false;
2100   Если (SourceTangentMethod == PEB2STTM_UserSet)
2102     Если (BeamInst->UserSetSourceStrengthArray.Num() > 0)
2104       Если (ParticleIndex >= BeamInst->UserSetSourceStrengthArray.Num())
2107         Записывает в BeamData->SourceStrength значение BeamInst->UserSetSourceStrengthArray[0]
2109       Иначе
2111         Записывает в BeamData->SourceStrength значение BeamInst->UserSetSourceStrengthArray[ParticleIndex]
2113       Записывает в bSetSourceStrength значение true
2117   Если (!bSetSourceStrength)
2119     Записывает в BeamData->SourceStrength значение SourceStrength.GetValue(Particle.RelativeTime, Context.GetDistributionData())
2124 Записывает в bResult значение true
2126 Возвращает bResult
```

<a id="sym-1341707"></a>

## UParticleModuleBeamTarget::UParticleModuleBeamTarget

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2132 · function

```
UParticleModuleBeamTarget::UParticleModuleBeamTarget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2132–2151

```
2133 Инициализирует — : Super(ObjectInitializer)
2136 Операция — struct FConstructorStatics { FName NAME_None; FConstructorStatics() : NAME_None(TEXT("None")) { } }
2144 Объявляет — static FConstructorStatics ConstructorStatics;
2146 Записывает в TargetMethod значение PEB2STM_Default
2147 Записывает в TargetName значение ConstructorStatics.NAME_None
2148 Записывает в bTargetAbsolute значение false
2149 Записывает в TargetTangentMethod значение PEB2STTM_Direct
2150 Записывает в LockRadius значение 10.0
```

<a id="sym-1341708"></a>

## UParticleModuleBeamTarget::UParticleModuleBeamTarget::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2139 · function

```
UParticleModuleBeamTarget::UParticleModuleBeamTarget::FConstructorStatics::FConstructorStatics()
```

AST · строки 2139–2142

```
2140 Инициализирует — : NAME_None(TEXT("None"))
2141 Пустое тело функции.
```

<a id="sym-1341709"></a>

## UParticleModuleBeamTarget::InitializeDefaults

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2153 · function

```
void UParticleModuleBeamTarget::InitializeDefaults()
```

AST · строки 2153–2175

```
2155 Если (!Target.IsCreated())
2157   Объявляет — UDistributionVectorConstant* DistributionTarget = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionTarget"));
2158   Записывает в DistributionTarget->Constant значение FVector(50.0f, 50.0f, 50.0f)
2159   Записывает в Target.Distribution значение DistributionTarget
2162 Если (!TargetTangent.IsCreated())
2164   Объявляет — UDistributionVectorConstant* DistributionTargetTangent = NewObject<UDistributionVectorConstant>(this, TEXT("DistributionTargetTangent"));
2165   Записывает в DistributionTargetTangent->Constant значение FVector(1.0f, 0.0f, 0.0f)
2166   Записывает в TargetTangent.Distribution значение DistributionTargetTangent
2169 Если (!TargetStrength.IsCreated())
2171   Объявляет — UDistributionFloatConstant* DistributionTargetStrength = NewObject<UDistributionFloatConstant>(this, TEXT("DistributionTargetStrength"));
2172   Записывает в DistributionTargetStrength->Constant значение 25.0
2173   Записывает в TargetStrength.Distribution значение DistributionTargetStrength
```

<a id="sym-1341710"></a>

## UParticleModuleBeamTarget::PostInitProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2177 · function

```
void UParticleModuleBeamTarget::PostInitProperties()
```

AST · строки 2177–2184

```
2179 Вызывает Super::PostInitProperties()
2180 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
2182   Вызывает InitializeDefaults()
```

<a id="sym-1341711"></a>

## UParticleModuleBeamTarget::Spawn

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2186 · function

```
void UParticleModuleBeamTarget::Spawn(const FSpawnContext & Context)
```

AST · строки 2186–2218

```
2188 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2190 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
2191 Если (!BeamInst || !Owner->bIsBeam)
2193   Завершает вызов без значения
2195 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
2197 Операция — SPAWN_INIT
2199 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
2200 Объявляет — FVector* InterpolatedPoints = NULL;
2201 Объявляет — float* NoiseRate = NULL;
2202 Объявляет — float* NoiseDelta = NULL;
2203 Объявляет — FVector* TargetNoisePoints = NULL;
2204 Объявляет — FVector* NextNoisePoints = NULL;
2205 Объявляет — float* TaperValues = NULL;
2206 Объявляет — float* NoiseDistanceScale = NULL;
2207 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
2208 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
2210 Объявляет — int32 TempOffset = BeamInst->TypeDataOffset;
2211 Вызывает BeamInst->BeamTypeData->GetDataPointers(Owner, (uint8*)ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
2214 Записывает в CurrentOffset значение TempOffset
2216 Объявляет — int32 Offset = Context.Offset;
2217 Вызывает ResolveTargetData(Context, BeamInst, BeamData, (uint8*)ParticleBase, Offset, BeamInst->ActiveParticles, true, TargetModifier)
```

<a id="sym-1341712"></a>

## UParticleModuleBeamTarget::Update

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2220 · function

```
void UParticleModuleBeamTarget::Update(const FUpdateContext & Context)
```

AST · строки 2220–2256

```
2222 Если (bLockTarget && bLockTargetTangent && bLockTargetStength)
2224   Завершает вызов без значения
2227 Объявляет — FParticleEmitterInstance* Owner = &Context.Owner;
2228 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
2229 Если (!BeamInst || !Owner->bIsBeam)
2231   Завершает вызов без значения
2233 Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
2235 Операция — BEGIN_UPDATE_LOOP
2237 Объявляет — FBeam2TypeDataPayload* BeamData = NULL;
2238 Объявляет — FVector* InterpolatedPoints = NULL;
2239 Объявляет — float* NoiseRate = NULL;
2240 Объявляет — float* NoiseDelta = NULL;
2241 Объявляет — FVector* TargetNoisePoints = NULL;
2242 Объявляет — FVector* NextNoisePoints = NULL;
2243 Объявляет — float* TaperValues = NULL;
2244 Объявляет — float* NoiseDistanceScale = NULL;
2245 Объявляет — FBeamParticleModifierPayloadData* SourceModifier = NULL;
2246 Объявляет — FBeamParticleModifierPayloadData* TargetModifier = NULL;
2248 Объявляет — int32 TempOffset = BeamInst->TypeDataOffset;
2249 Вызывает BeamTD->GetDataPointers(Owner, ParticleBase, TempOffset, BeamData, InterpolatedPoints, NoiseRate, NoiseDelta, TargetNoisePoints, NextNoisePoints, TaperValues, NoiseDistanceScale, SourceModifier, TargetModifier)
2253 Вызывает ResolveTargetData(Context, BeamInst, BeamData, ParticleBase, Offset, i, false, TargetModifier)
2255 Операция — END_UPDATE_LOOP
```

<a id="sym-1341713"></a>

## UParticleModuleBeamTarget::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2259 · function

```
void UParticleModuleBeamTarget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 2259–2270

```
2261 Вызывает InitializeDefaults()
2263 Объявляет — UParticleSystem* PartSys = CastChecked<UParticleSystem>(GetOuter());
2264 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
2265 Если (PartSys && PropertyThatChanged)
2267   Вызывает PartSys->PostEditChangeProperty(PropertyChangedEvent)
2269 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1341714"></a>

## UParticleModuleBeamTarget::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2273 · function

```
void UParticleModuleBeamTarget::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 2273–2296

```
2275 Вызывает check(IsInGameThread())
2276 Объявляет — bool bFound = false;
2278 Цикл — for (int32 i = 0; i < PSysComp->InstanceParameters.Num(); i++)
2280   Объявляет — FParticleSysParam* Param = &(PSysComp->InstanceParameters[i]);
2282   Если (Param->Name == TargetName)
2284     Записывает в bFound значение true
2285     Выходит из ближайшего цикла или switch — break;
2289 Если (!bFound)
2291   Объявляет — int32 NewParamIndex = PSysComp->InstanceParameters.AddZeroed();
2292   Записывает в PSysComp->InstanceParameters[NewParamIndex].Name значение TargetName
2293   Записывает в PSysComp->InstanceParameters[NewParamIndex].ParamType значение PSPT_Actor
2294   Записывает в PSysComp->InstanceParameters[NewParamIndex].Actor значение NULL
```

<a id="sym-1341715"></a>

## UParticleModuleBeamTarget::GetParticleSysParamsUtilized

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2298 · function

```
void UParticleModuleBeamTarget::GetParticleSysParamsUtilized(TArray<FString> & ParticleSysParamList)
```

AST · строки 2298–2304

```
2300 Если (TargetMethod == PEB2STM_Actor)
2302   Вызывает ParticleSysParamList.Add(FString::Printf(TEXT("BeamTarget : Actor: %s\n"), *(TargetName.ToString())))
```

<a id="sym-1341716"></a>

## UParticleModuleBeamTarget::GetDataPointers

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2306 · function

```
void UParticleModuleBeamTarget::GetDataPointers(FParticleEmitterInstance * Owner,const uint8 * ParticleBase,int32 & CurrentOffset,FBeamParticleSourceTargetPayloadData * & ParticleSource)
```

AST · строки 2306–2322

```
2309 Объявляет — FParticleBeam2EmitterInstance* BeamInst = (FParticleBeam2EmitterInstance*)Owner;
2310 Если (BeamInst && Owner->bIsBeam)
2312   Объявляет — UParticleModuleTypeDataBeam2* BeamTD = BeamInst->BeamTypeData;
2313   Если (BeamTD)
2315     Если (TargetMethod == PEB2STM_Particle)
2317       Вызывает PARTICLE_ELEMENT(FBeamParticleSourceTargetPayloadData, LocalParticleSource)
2318       Записывает в ParticleSource значение &LocalParticleSource
```

<a id="sym-1341717"></a>

## UParticleModuleBeamTarget::ResolveTargetData

Source/Runtime/Engine/Private/Particles/ParticleBeamModules.cpp, строка 2324 · function

```
bool UParticleModuleBeamTarget::ResolveTargetData(const FContext & Context,FParticleBeam2EmitterInstance * BeamInst,FBeam2TypeDataPayload * BeamData,const uint8 * ParticleBase,int32 & CurrentOffset,int32 ParticleIndex,bool bSpawning,FBeamParticleModifierPayloadData * ModifierData)
```

AST · строки 2324–2584

```
2328 Объявляет — bool bResult = false;
2330 Объявляет — FBaseParticle& Particle = *((FBaseParticle*) ParticleBase);
2332 Объявляет — FBeamParticleSourceTargetPayloadData* ParticleSource = NULL;
2333 Вызывает GetDataPointers(BeamInst, ParticleBase, CurrentOffset, ParticleSource)
2335 Если ((bSpawning == true) || (bLockTarget == false))
2338   Объявляет — bool bSetTarget = false;
2340   Если (BeamInst->BeamTypeData->BeamMethod == PEB2M_Distance)
2343     Объявляет — float Distance = BeamInst->BeamTypeData->Distance.GetValue(Particle.RelativeTime, Context.GetDistributionData());
2344     Если (FMath::Abs(Distance) < UE_KINDA_SMALL_NUMBER)
2346       Записывает в Distance значение 0.001f
2348     Объявляет — FVector Direction = Context.GetTransform().GetScaledAxis( EAxis::X );
2349     Вызывает Direction.Normalize()
2350     Записывает в BeamData->TargetPoint значение BeamData->SourcePoint + Direction * Distance
2351     Записывает в bSetTarget значение true
2354   Если (bSetTarget == false)
2356     Выбор ветви — switch (TargetMethod)
2358       Ветка PEB2STM_UserSet
2359         Если (BeamInst->UserSetTargetArray.Num() > 0)
2361           Если (ParticleIndex >= BeamInst->UserSetTargetArray.Num())
2364             Записывает в BeamData->TargetPoint значение BeamInst->UserSetTargetArray[0]
2366           Иначе
2368             Записывает в BeamData->TargetPoint значение BeamInst->UserSetTargetArray[ParticleIndex]
2370           Записывает в bSetTarget значение true
2372         Выходит из ближайшего цикла или switch — break;
2373       Ветка PEB2STM_Emitter
2375         Выходит из ближайшего цикла или switch — break;
2376       Ветка PEB2STM_Particle
2377         Если (BeamInst->BeamTypeData->BeamMethod == PEB2M_Branch || BeamInst->BeamTypeData->BeamMethod == PEB2M_Target)
2381           Если (BeamInst->TargetEmitter == NULL)
2383             Вызывает BeamInst->ResolveTarget()
2386           Если (BeamInst->TargetEmitter)
2388             Объявляет — FVector LocalTargetPosition = FVector::ZeroVector;
2390             Объявляет — int32 TargetIndex = LastSelectedParticleIndex;
2392             Если (BeamInst->TargetEmitter && BeamInst->TargetEmitter->ParticleIndices)
2394               Если (TargetIndex != -1)
2396                 Объявляет — FBaseParticle* TargetParticle = BeamInst->TargetEmitter->GetParticleDirect(TargetIndex);
2397                 Если (TargetParticle == NULL || TargetParticle->RelativeTime>1.0f)
2400                   Записывает в TargetIndex значение -1
2404               Если (TargetIndex == -1)
2406                 Объявляет — int32 Index = 0;
2419                 Если (++LastSelectedParticleIndex >= BeamInst->TargetEmitter->ActiveParticles)
2421                   Записывает в LastSelectedParticleIndex значение 0
2423                 Записывает в Index значение LastSelectedParticleIndex
2430                 Если (TargetIndex == BeamInst->TargetEmitter->ParticleIndices[Index])
2432                   Записывает в Index значение -1
2435                 Записывает в TargetIndex значение (Index != -1) ? BeamInst->TargetEmitter->ParticleIndices[Index] : -1
2438               Объявляет — bool bEncounteredNaNError = false;
2442               Объявляет — IParticleEmitterInstanceOwner& Comp = BeamInst->TargetEmitter->Component;
2443               Объявляет — FBaseParticle* TargetParticle = (TargetIndex >= 0) ? BeamInst->TargetEmitter->GetParticleDirect(TargetIndex) : nullptr;
2444               Если (TargetParticle != nullptr)
2446                 Объявляет — const FVector WorldOrigin = BeamInst->TargetEmitter->SimulationToWorld.GetOrigin();
2448                 Если (!ensureMsgf(!TargetParticle->Location.ContainsNaN(), TEXT("NaN in TargetParticle Location. Template: %s, Component: %s"), *GetNameSafe(Comp.GetTemplate()), *Comp.GetPathName()) || !ensureMsgf(!TargetParticle->OldLocation.ContainsNaN(), TEXT("NaN in TargetParticle OldLocation. Template: %s, Component: %s"), *GetNameSafe(Comp.GetTemplate()), *Comp.GetPathName()) || !ensureMsgf(!WorldOrigin.ContainsNaN(), TEXT("NaN in WorldOrigin. Template: %s, Component: %s"), *GetNameSafe(Comp.GetTemplate()), *Comp.GetPathName()) )
2454                   Записывает в bEncounteredNaNError значение true
2456                 Иначе
2458                   Записывает в LocalTargetPosition значение TargetParticle->Location + WorldOrigin
2461               Иначе
2464                 Записывает в LocalTargetPosition значение BeamInst->TargetEmitter->Component.GetComponentTransform().GetLocation()
2467                 Записывает в TargetIndex значение -1
2471               Записывает в BeamData->TargetPoint значение LocalTargetPosition
2472               Записывает в bSetTarget значение true
2476         Выходит из ближайшего цикла или switch — break;
2477       Ветка PEB2STM_Actor
2478         Если (TargetName != NAME_None)
2480           Вызывает BeamInst->ResolveTarget()
2481           Если (BeamInst->TargetActor)
2483             Записывает в BeamData->TargetPoint значение BeamInst->TargetActor->ActorToWorld().GetLocation()
2484             Записывает в bSetTarget значение true
2487         Выходит из ближайшего цикла или switch — break;
2491   Если (bSetTarget == false)
2493     Если (bTargetAbsolute)
2495       Записывает в BeamData->TargetPoint значение Target.GetValue(BeamInst->EmitterTime, Context.GetDistributionData())
2497       Обновляет BeamData->TargetPoint операцией -= с (FVector)BeamInst->Component.GetWorldOriginLocation()
2499     Иначе
2501       Записывает в BeamData->TargetPoint значение Context.GetTransform().TransformPosition( Target.GetValue(BeamInst->EmitterTime, Context.GetDistributionData()))
2507 Если ((bSpawning == true) || (bLockTargetTangent == false))
2510   Объявляет — bool bSetTargetTangent = false;
2511   Выбор ветви — switch (TargetTangentMethod)
2513     Ветка PEB2STTM_Direct
2514       Записывает в BeamData->TargetTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
2515       Записывает в bSetTargetTangent значение true
2516       Выходит из ближайшего цикла или switch — break;
2517     Ветка PEB2STTM_UserSet
2518       Если (BeamInst->UserSetTargetTangentArray.Num() > 0)
2520         Если (ParticleIndex >= BeamInst->UserSetTargetTangentArray.Num())
2523           Записывает в BeamData->TargetTangent значение BeamInst->UserSetTargetTangentArray[0]
2525         Иначе
2527           Записывает в BeamData->TargetTangent значение BeamInst->UserSetTargetTangentArray[ParticleIndex]
2529         Записывает в bSetTargetTangent значение true
2531       Выходит из ближайшего цикла или switch — break;
2532     Ветка PEB2STTM_Distribution
2533       Записывает в BeamData->TargetTangent значение TargetTangent.GetValue(Particle.RelativeTime, Context.GetDistributionData())
2534       Записывает в bSetTargetTangent значение true
2535       Выходит из ближайшего цикла или switch — break;
2536     Ветка PEB2STTM_Emitter
2537       Записывает в BeamData->TargetTangent значение Context.GetTransform().GetScaledAxis( EAxis::X )
2538       Записывает в bSetTargetTangent значение true
2539       Выходит из ближайшего цикла или switch — break;
2542   Если (bSetTargetTangent == false)
2545     Записывает в BeamData->TargetTangent значение TargetTangent.GetValue(Particle.RelativeTime, Context.GetDistributionData())
2546     Если (bTargetAbsolute == false)
2548       Записывает в BeamData->TargetTangent значение Context.GetTransform().TransformVector(BeamData->TargetTangent)
2553 Если ((bSpawning == true) || (bLockTargetStength == false))
2556   Объявляет — bool bSetTargetStrength = false;
2557   Если (TargetTangentMethod == PEB2STTM_UserSet)
2559     Если (BeamInst->UserSetTargetStrengthArray.Num() > 0)
2561       Если (ParticleIndex >= BeamInst->UserSetTargetStrengthArray.Num())
2564         Записывает в BeamData->TargetStrength значение BeamInst->UserSetTargetStrengthArray[0]
2566       Иначе
2568         Записывает в BeamData->TargetStrength значение BeamInst->UserSetTargetStrengthArray[ParticleIndex]
2570       Записывает в bSetTargetStrength значение true
2574   Если (!bSetTargetStrength)
2576     Записывает в BeamData->TargetStrength значение TargetStrength.GetValue(Particle.RelativeTime, Context.GetDistributionData())
2581 Записывает в bResult значение true
2583 Возвращает bResult
```

<a id="sym-1341718"></a>

## FParticleBeamTrailVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 21 · prototype

```
FParticleBeamTrailVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FParticleBeamTrailVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1341719"></a>

## FParticleBeamTrailVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 23 · function

```
void FParticleBeamTrailVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 23–36

```
34 Объявляет — FParticleBeamTrailVertexFactory* BeamTrailVF = (FParticleBeamTrailVertexFactory*)VertexFactory;
35 Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FParticleBeamTrailUniformParameters>(), BeamTrailVF->GetBeamTrailUniformBuffer() )
```

<a id="sym-1341720"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 39 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FParticleBeamTrailVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1341721"></a>

## FParticleBeamTrailVertexDeclaration::FParticleBeamTrailVertexDeclaration

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 50 · function

```
FParticleBeamTrailVertexDeclaration::FParticleBeamTrailVertexDeclaration(bool bInUsesDynamicParameter)
```

AST · строки 50–53

```
51 Инициализирует — : bUsesDynamicParameter(bInUsesDynamicParameter)
52 Пустое тело функции.
```

<a id="sym-1341722"></a>

## FParticleBeamTrailVertexDeclaration::~FParticleBeamTrailVertexDeclaration

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 54 · function

```
FParticleBeamTrailVertexDeclaration::~FParticleBeamTrailVertexDeclaration()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1341723"></a>

## FParticleBeamTrailVertexDeclaration::FillDeclElements

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 56 · function

```
void FParticleBeamTrailVertexDeclaration::FillDeclElements(FVertexDeclarationElementList & Elements,int32 & Offset)
```

AST · строки 56–77

```
58 Объявляет — uint16 Stride = sizeof(FParticleBeamTrailVertex);
60 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 0, Stride))
61 Обновляет Offset операцией += с sizeof(float) * 4
63 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float3, 1, Stride))
64 Обновляет Offset операцией += с sizeof(float) * 4
66 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 2, Stride))
67 Обновляет Offset операцией += с sizeof(float) * 4
69 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 4, Stride))
70 Обновляет Offset операцией += с sizeof(float) * 4
72 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Float4, 3, Stride))
73 Обновляет Offset операцией += с sizeof(float) * 4
76 Вызывает Elements.Add(FVertexElement(1, 0, VET_Float4, 5, bUsesDynamicParameter ? sizeof(FVector4f) : 0))
```

<a id="sym-1341724"></a>

## FParticleBeamTrailVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 79 · function

```
void FParticleBeamTrailVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 79–89

```
81 Объявляет — FVertexDeclarationElementList Elements;
82 Объявляет — int32 Offset = 0;
83 Вызывает FillDeclElements(Elements, Offset)
88 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1341725"></a>

## FParticleBeamTrailVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 91 · function

```
void FParticleBeamTrailVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1341726"></a>

## GParticleBeamTrailVertexDeclaration

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 101 · prototype

```
TGlobalResource<FParticleBeamTrailVertexDeclaration> GParticleBeamTrailVertexDeclaration(false)
```

Комментарий исходника

```
The simple element vertex declaration.
```

<a id="sym-1341727"></a>

## GParticleBeamTrailVertexDeclarationDynamic

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 102 · prototype

```
TGlobalResource<FParticleBeamTrailVertexDeclaration> GParticleBeamTrailVertexDeclarationDynamic(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1341728"></a>

## FParticleBeamTrailVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 106 · function

```
bool FParticleBeamTrailVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 106–109

```
108 Возвращает Parameters.MaterialParameters.bIsUsedWithBeamTrails || Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-1341729"></a>

## FParticleBeamTrailVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 114 · function

```
void FParticleBeamTrailVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 114–118

```
116 Вызывает FParticleVertexFactoryBase::ModifyCompilationEnvironment(Parameters, OutEnvironment)
117 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_BEAMTRAIL_FACTORY"),TEXT("1"))
```

<a id="sym-1341730"></a>

## FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 123 · function

```
void FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

Передаёт управление GParticleBeamTrailVertexDeclaration.VertexDeclarationRHI->GetInitializer с аргументами Elements. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает GParticleBeamTrailVertexDeclaration.VertexDeclarationRHI->GetInitializer(Elements)
```

<a id="sym-1341731"></a>

## FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexDeclaration

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 128 · function

```
FRHIVertexDeclaration * FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexDeclaration(bool bUsesDynamicParameter)
```

AST · строки 128–131

```
130 Возвращает (bUsesDynamicParameter ? GParticleBeamTrailVertexDeclarationDynamic.VertexDeclarationRHI : GParticleBeamTrailVertexDeclaration.VertexDeclarationRHI)
```

<a id="sym-1341732"></a>

## FParticleBeamTrailVertexFactory::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 136 · function

```
void FParticleBeamTrailVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 136–143

```
138 Вызывает SetDeclaration(bUsesDynamicParameter ? GParticleBeamTrailVertexDeclarationDynamic.VertexDeclarationRHI : GParticleBeamTrailVertexDeclaration.VertexDeclarationRHI)
141 Объявляет — FVertexStream* VertexStream = new(Streams) FVertexStream;
142 Объявляет — FVertexStream* DynamicParameterStream = new(Streams) FVertexStream;
```

<a id="sym-1341733"></a>

## FParticleBeamTrailVertexFactory::SetVertexBuffer

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 145 · function

```
void FParticleBeamTrailVertexFactory::SetVertexBuffer(const FVertexBuffer * InBuffer,uint32 StreamOffset,uint32 Stride)
```

AST · строки 145–152

```
147 Вызывает check(Streams.Num() == 2)
148 Объявляет — FVertexStream& VertexStream = Streams[0];
149 Записывает в VertexStream.VertexBuffer значение InBuffer
150 Записывает в VertexStream.Stride значение Stride
151 Записывает в VertexStream.Offset значение StreamOffset
```

<a id="sym-1341734"></a>

## FParticleBeamTrailVertexFactory::SetDynamicParameterBuffer

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 154 · function

```
void FParticleBeamTrailVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,uint32 StreamOffset,uint32 Stride)
```

AST · строки 154–172

```
156 Вызывает check(Streams.Num() == 2)
157 Объявляет — FVertexStream& DynamicParameterStream = Streams[1];
158 Если (InDynamicParameterBuffer)
160   Записывает в DynamicParameterStream.VertexBuffer значение InDynamicParameterBuffer
161   Вызывает ensure(bUsesDynamicParameter)
162   Записывает в DynamicParameterStream.Stride значение Stride
163   Записывает в DynamicParameterStream.Offset значение StreamOffset
165 Иначе
167   Записывает в DynamicParameterStream.VertexBuffer значение &GNullDynamicParameterVertexBuffer
168   Вызывает ensure(!bUsesDynamicParameter)
169   Записывает в DynamicParameterStream.Stride значение 0
170   Записывает в DynamicParameterStream.Offset значение 0
```

<a id="sym-1341735"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/Particles/ParticleBeamTrailVertexFactory.cpp, строка 176 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FParticleBeamTrailVertexFactory,SF_Vertex,FParticleBeamTrailVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1341736"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 40 · prototype

```
FParticleCurveInjectionParameters, SHADER_PARAMETER(FVector2f,PixelScale)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1341737"></a>

## FParticleCurveInjectionVS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 53 · prototype

```
FParticleCurveInjectionVS::DECLARE_SHADER_TYPE(FParticleCurveInjectionVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1341738"></a>

## FParticleCurveInjectionVS::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 57 · function

```
bool FParticleCurveInjectionVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1341739"></a>

## FParticleCurveInjectionVS::FParticleCurveInjectionVS

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 63 · function

```
FParticleCurveInjectionVS::FParticleCurveInjectionVS()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1341740"></a>

## FParticleCurveInjectionVS::FParticleCurveInjectionVS

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 68 · function

```
FParticleCurveInjectionVS::FParticleCurveInjectionVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 68–71

```
69 Инициализирует — : FGlobalShader(Initializer)
70 Пустое тело функции.
```

<a id="sym-1341741"></a>

## FParticleCurveInjectionVS::SetParameters

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 76 · function

```
void FParticleCurveInjectionVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FVector2D & CurveOffset)
```

AST · строки 76–84

```
78 Объявляет — FParticleCurveInjectionParameters Parameters;
79 Записывает в Parameters.PixelScale.X значение 1.0f / GParticleCurveTextureSizeX
80 Записывает в Parameters.PixelScale.Y значение 1.0f / GParticleCurveTextureSizeY
81 Записывает в Parameters.CurveOffset значение FVector2f(CurveOffset)
82 Объявляет — FParticleCurveInjectionBufferRef UniformBuffer = FParticleCurveInjectionBufferRef::CreateUniformBufferImmediate(Parameters, UniformBuffer_SingleDraw);
83 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FParticleCurveInjectionParameters>(), UniformBuffer)
```

<a id="sym-1341742"></a>

## FParticleCurveInjectionPS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 92 · prototype

```
FParticleCurveInjectionPS::DECLARE_SHADER_TYPE(FParticleCurveInjectionPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1341743"></a>

## FParticleCurveInjectionPS::ShouldCompilePermutation

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 96 · function

```
bool FParticleCurveInjectionPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат SupportsGPUParticles с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SupportsGPUParticles(Parameters.Platform)
```

<a id="sym-1341744"></a>

## FParticleCurveInjectionPS::FParticleCurveInjectionPS

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 102 · function

```
FParticleCurveInjectionPS::FParticleCurveInjectionPS()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-1341745"></a>

## FParticleCurveInjectionPS::FParticleCurveInjectionPS

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 107 · function

```
FParticleCurveInjectionPS::FParticleCurveInjectionPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 107–110

```
108 Инициализирует — : FGlobalShader(Initializer)
109 Пустое тело функции.
```

<a id="sym-1341746"></a>

## FParticleCurveInjectionVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 127 · function

```
void FParticleCurveInjectionVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 127–148

```
129 Объявляет — FVertexDeclarationElementList Elements;
133 Объявляет — int32 Offset = 0;
135 Вызывает Elements.Add(FVertexElement(0, Offset, VET_Color, 0, sizeof(FColor), /*bUseInstanceIndex=*/ true))
136 Обновляет Offset операцией += с sizeof(FColor)
141 Объявляет — int32 Offset = 0;
143 Вызывает Elements.Add(FVertexElement(1, Offset, VET_Float2, 1, sizeof(FVector2f), /*bUseInstanceIndex=*/ false))
144 Обновляет Offset операцией += с sizeof(FVector2f)
147 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1341747"></a>

## FParticleCurveInjectionVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 150 · function

```
void FParticleCurveInjectionVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1341748"></a>

## InjectCurves

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 166 · function

```
void InjectCurves(FRHICommandListImmediate & RHICmdList,FRHITexture * CurveTextureRHI,TArray<FCurveSamples> & InPendingCurves)
```

AST · строки 166–283

```
171 Объявляет — static bool bFirstCall = true;
173 Вызывает check(IsInRenderingThread())
175 Вызывает SCOPED_DRAW_EVENT(RHICmdList, InjectParticleCurves)
177 Объявляет — ERenderTargetLoadAction LoadAction = ERenderTargetLoadAction::ELoad;
179 Если (bFirstCall)
181   Записывает в LoadAction значение ERenderTargetLoadAction::EClear
182   Записывает в bFirstCall значение false
185 Объявляет — FRHIRenderPassInfo RPInfo(CurveTextureRHI, MakeRenderTargetActions(LoadAction, ERenderTargetStoreAction::EStore));
186 Вызывает RHICmdList.Transition(FRHITransitionInfo(CurveTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
187 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("InjectCurves"))
189 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
190 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
192 Вызывает RHICmdList.SetScissorRect(false, 0, 0, 0, 0)
193 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)GParticleCurveTextureSizeX, (float)GParticleCurveTextureSizeY, 1.0f)
194 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
195 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
196 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
199 Объявляет — TShaderMapRef<FParticleCurveInjectionVS> VertexShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
200 Объявляет — TShaderMapRef<FParticleCurveInjectionPS> PixelShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
202 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GParticleCurveInjectionVertexDeclaration.VertexDeclarationRHI
203 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
204 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
205 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
207 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
209 Объявляет — int32 PendingCurveCount = InPendingCurves.Num();
213 Объявляет — int32 TotalSamples = 0;
214 Цикл — for (int32 CurveIndex = 0; CurveIndex < PendingCurveCount; ++CurveIndex)
216   Объявляет — FCurveSamples& Curve = InPendingCurves[CurveIndex];
217   Вызывает check(Curve.Samples)
218   Обновляет TotalSamples операцией += с Curve.TexelAllocation.Size
224 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FColor>(TEXT("ScratchVertexBuffer"), TotalSamples) .AddUsage(EBufferUsageFlags::Volatile) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
230 Объявляет — TRHIBufferInitializer<FColor> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
232 Объявляет — int32 CurrOffset = 0;
234 Цикл — for (int32 CurveIndex = 0; CurveIndex < PendingCurveCount; ++CurveIndex)
236   Объявляет — FCurveSamples& Curve = InPendingCurves[CurveIndex];
239   Объявляет — const int32 SampleCount = Curve.TexelAllocation.Size;
240   Вызывает Initializer.WriteArray(CurrOffset, MakeConstArrayView(Curve.Samples, SampleCount))
241   Вызывает FMemory::Free(Curve.Samples)
242   Записывает в Curve.Samples значение NULL
244   Обновляет CurrOffset операцией += с SampleCount
247 Объявляет — FBufferRHIRef ScratchVertexBufferRHI = Initializer.Finalize();
251 Объявляет — int32 CurrSrcOffset = 0;
252 Цикл — for (int32 CurveIndex = 0; CurveIndex < PendingCurveCount; ++CurveIndex)
254   Объявляет — FCurveSamples& Curve = InPendingCurves[CurveIndex];
255   Объявляет — const int32 SampleCount = Curve.TexelAllocation.Size;
258   Объявляет — FVector2D CurveOffset((float)Curve.TexelAllocation.X / GParticleCurveTextureSizeX, (float)Curve.TexelAllocation.Y / GParticleCurveTextureSizeY);
262   Вызывает RHICmdList.SetStreamSource(0, ScratchVertexBufferRHI, CurrSrcOffset * sizeof(FColor))
264   Вызывает RHICmdList.SetStreamSource(1, GParticleTexCoordVertexBuffer.VertexBufferRHI, 0)
266   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, CurveOffset)
269   Вызывает RHICmdList.DrawIndexedPrimitive( GParticleIndexBuffer.IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ SampleCount )
278   Обновляет CurrSrcOffset операцией += с SampleCount
281 Вызывает RHICmdList.EndRenderPass()
282 Вызывает RHICmdList.Transition(FRHITransitionInfo(CurveTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-1341749"></a>

## FTexelAllocator::FTexelAllocator

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 290 · function

```
FTexelAllocator::FTexelAllocator(const int32 InTextureSizeX,const int32 InTextureSizeY)
```

AST · строки 290–309

```
291 Инициализирует — : BlockPool(NULL) , BlockCount(0) , TextureSizeX(InTextureSizeX) , TextureSizeY(InTextureSizeY) , FreeTexels(InTextureSizeX * InTextureSizeY)
298 Вызывает FreeBlocks.Empty(TextureSizeY)
299 Вызывает FreeBlocks.AddZeroed(TextureSizeY)
300 Цикл — for (int32 RowIndex = 0; RowIndex < TextureSizeY; ++RowIndex)
303   Объявляет — FBlock* NewBlock = GetBlock();
304   Записывает в NewBlock->Next значение NULL
305   Записывает в NewBlock->Begin значение 0
306   Записывает в NewBlock->Size значение TextureSizeX
307   Записывает в FreeBlocks[RowIndex] значение NewBlock
```

<a id="sym-1341750"></a>

## FTexelAllocator::~FTexelAllocator

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 312 · function

```
FTexelAllocator::~FTexelAllocator()
```

AST · строки 312–336

```
315 Цикл — for (int32 RowIndex = 0; RowIndex < TextureSizeY; ++RowIndex)
317   Объявляет — FBlock* Block = FreeBlocks[RowIndex];
318   Цикл с условием — while (Block)
320     Объявляет — FBlock* ThisBlock = Block;
321     Записывает в Block значение Block->Next
322     Вызывает FMemory::Free(ThisBlock)
324   Записывает в FreeBlocks[RowIndex] значение NULL
328 Объявляет — FBlock* Block = BlockPool;
329 Цикл с условием — while (Block)
331   Объявляет — FBlock* ThisBlock = Block;
332   Записывает в Block значение Block->Next
333   Вызывает FMemory::Free(ThisBlock)
335 Записывает в BlockPool значение NULL
```

<a id="sym-1341751"></a>

## FTexelAllocator::Allocate

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 343 · function

```
FTexelAllocation FTexelAllocator::Allocate(int32 Size)
```

AST · строки 343–399

```
345 Вызывает check(Size > 0)
346 Вызывает check(Size <= TextureSizeX)
348 Цикл — for (int32 RowIndex = 0; RowIndex < TextureSizeY; ++RowIndex)
351   Объявляет — FBlock* LastBlock = (FBlock*)&(FreeBlocks[RowIndex]);
352   Объявляет — FBlock* Block = FreeBlocks[RowIndex];
353   Вызывает check(LastBlock->Next == Block)
356   Цикл с условием — while (Block)
358     Если (Block->Size > Size)
360       Объявляет — FTexelAllocation Allocation;
361       Записывает в Allocation.X значение Block->Begin
362       Записывает в Allocation.Y значение RowIndex
363       Записывает в Allocation.Size значение Size
365       Обновляет Block->Begin операцией += с Size
366       Обновляет Block->Size операцией -= с Size
367       Обновляет FreeTexels операцией -= с Size
369       Возвращает Allocation
371     Иначе
371       Если (Block->Size == Size)
373         Объявляет — FTexelAllocation Allocation;
374         Записывает в Allocation.X значение Block->Begin
375         Записывает в Allocation.Y значение RowIndex
376         Записывает в Allocation.Size значение Size
377         Обновляет FreeTexels операцией -= с Size
380         Записывает в LastBlock->Next значение Block->Next
381         Вызывает ReturnBlock(Block)
383         Возвращает Allocation
385       Иначе
387         Записывает в LastBlock значение Block
388         Записывает в Block значение Block->Next
394 Объявляет — FTexelAllocation NullAllocation;
395 Записывает в NullAllocation.X значение TextureSizeX
396 Записывает в NullAllocation.Y значение TextureSizeY
397 Записывает в NullAllocation.Size значение 0
398 Возвращает NullAllocation
```

<a id="sym-1341752"></a>

## FTexelAllocator::Free

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 405 · function

```
void FTexelAllocator::Free(FTexelAllocation Allocation)
```

AST · строки 405–471

```
407 Вызывает check(Allocation.Size > 0)
408 Вызывает check(Allocation.X < TextureSizeX)
409 Вызывает check(Allocation.Y < TextureSizeY)
412 Объявляет — FBlock* LastBlock = (FBlock*)&(FreeBlocks[Allocation.Y]);
413 Объявляет — FBlock* Block = FreeBlocks[Allocation.Y];
414 Вызывает check(LastBlock->Next == Block)
416 Обновляет FreeTexels операцией += с Allocation.Size
418 Если (Block == NULL)
421   Записывает в Block значение GetBlock()
422   Записывает в Block->Next значение NULL
423   Записывает в Block->Begin значение Allocation.X
424   Записывает в Block->Size значение Allocation.Size
425   Записывает в LastBlock->Next значение Block
427 Иначе
430   Объявляет — const uint16 AllocX = Allocation.X;
431   Объявляет — const uint16 AllocSize = Allocation.Size;
432   Цикл с условием — while (Block && AllocX > Block->Begin + Block->Size)
434     Записывает в LastBlock значение Block
435     Записывает в Block значение Block->Next
439   Если (Block && Block->Begin == AllocX + AllocSize)
442     Записывает в Block->Begin значение AllocX
443     Обновляет Block->Size операцией += с AllocSize
445   Иначе
445     Если (Block && Block->Begin + Block->Size == AllocX)
448       Обновляет Block->Size операцией += с AllocSize
451       Записывает в LastBlock значение Block
452       Записывает в Block значение Block->Next
453       Цикл с условием — while (Block && Block->Begin == LastBlock->Begin + LastBlock->Size)
455         Объявляет — FBlock* ThisBlock = Block;
456         Обновляет LastBlock->Size операцией += с Block->Size
457         Записывает в LastBlock->Next значение Block->Next
458         Записывает в Block значение Block->Next
459         Вызывает ReturnBlock(ThisBlock)
462     Иначе
464       Объявляет — FBlock* NewBlock = GetBlock();
465       Записывает в NewBlock->Next значение Block
466       Записывает в NewBlock->Begin значение AllocX
467       Записывает в NewBlock->Size значение AllocSize
468       Записывает в LastBlock->Next значение NewBlock
```

<a id="sym-1341753"></a>

## FTexelAllocator::GetBlock

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 476 · function

```
FTexelAllocator::FBlock * FTexelAllocator::GetBlock()
```

AST · строки 476–487

```
478 Объявляет — FTexelAllocator::FBlock* Block = BlockPool;
479 Если (Block)
481   Записывает в BlockPool значение Block->Next
482   Возвращает Block
484 Операция — BlockCount++
485 Записывает в Block значение (FTexelAllocator::FBlock*)FMemory::Malloc(sizeof(FTexelAllocator::FBlock))
486 Возвращает Block
```

<a id="sym-1341754"></a>

## FTexelAllocator::ReturnBlock

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 492 · function

```
void FTexelAllocator::ReturnBlock(FTexelAllocator::FBlock * Block)
```

AST · строки 492–496

```
494 Записывает в Block->Next значение BlockPool
495 Записывает в BlockPool значение Block
```

<a id="sym-1341755"></a>

## FParticleCurveTexture::FParticleCurveTexture

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 503 · function

```
FParticleCurveTexture::FParticleCurveTexture()
```

AST · строки 503–506

```
504 Инициализирует — : TexelAllocator(GParticleCurveTextureSizeX, GParticleCurveTextureSizeY)
505 Пустое тело функции.
```

<a id="sym-1341756"></a>

## FParticleCurveTexture::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 511 · function

```
void FParticleCurveTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 511–526

```
513 Объявляет — const static FLazyName ClassName(TEXT("FParticleCurveTexture"));
516 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("ParticleCurveTexture")) .SetExtent(GParticleCurveTextureSizeX, GParticleCurveTextureSizeY) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::NoFastClear) .SetFormat(PF_B8G8R8A8) .SetClearValue(FClearValueBinding(FLinearColor::Blue)) .SetInitialState(ERHIAccess::SRVMask) .SetClassName(ClassName);
525 Записывает в CurveTextureRHI значение RHICmdList.CreateTexture(Desc)
```

<a id="sym-1341757"></a>

## FParticleCurveTexture::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 531 · function

```
void FParticleCurveTexture::ReleaseRHI()
```

Передаёт управление CurveTextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает CurveTextureRHI.SafeRelease()
```

<a id="sym-1341758"></a>

## FParticleCurveTexture::AddCurve

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 541 · function

```
FTexelAllocation FParticleCurveTexture::AddCurve(const TArray<FColor> & CurveSamples)
```

AST · строки 541–567

```
543 Вызывает check(IsInGameThread())
544 Вызывает check(CurveSamples.Num() <= GParticleCurveTextureSizeX)
546 Если (FApp::CanEverRender())
548   Если (CurveSamples.Num())
550     Объявляет — FTexelAllocation TexelAllocation = TexelAllocator.Allocate(CurveSamples.Num());
551     Если (TexelAllocation.Size > 0)
553       Вызывает check(TexelAllocation.Size == CurveSamples.Num())
554       Объявляет — FCurveSamples& PendingCurve = PendingCurves.AddDefaulted_GetRef();
555       Записывает в PendingCurve.TexelAllocation значение TexelAllocation
556       Записывает в PendingCurve.Samples значение (FColor*)FMemory::Malloc(TexelAllocation.Size * sizeof(FColor))
557       Вызывает FMemory::Memcpy(PendingCurve.Samples, CurveSamples.GetData(), TexelAllocation.Size * sizeof(FColor))
558       Возвращает TexelAllocation
560     Вызывает UE_LOGF(LogParticles, Warning, "FParticleCurveTexture: Failed to allocate %d texels for a curve (may need to increase the size of GParticleCurveTextureSizeX or GParticleCurveTextureSizeY).", CurveSamples.Num())
562     Возвращает TexelAllocation
566 Возвращает FTexelAllocation()
```

<a id="sym-1341759"></a>

## FParticleCurveTexture::RemoveCurve

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 573 · function

```
void FParticleCurveTexture::RemoveCurve(FTexelAllocation TexelAllocation)
```

AST · строки 573–580

```
575 Вызывает check(IsInGameThread())
576 Если (TexelAllocation.Size > 0)
578   Вызывает TexelAllocator.Free(TexelAllocation)
```

<a id="sym-1341760"></a>

## FParticleCurveTexture::ComputeCurveScaleBias

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 588 · function

```
FVector4f FParticleCurveTexture::ComputeCurveScaleBias(FTexelAllocation TexelAllocation)
```

AST · строки 588–596

```
590 Возвращает FVector4f( ((float)TexelAllocation.X + 0.5f) / (float)GParticleCurveTextureSizeX, ((float)TexelAllocation.Y + 0.5f) / (float)GParticleCurveTextureSizeY, (float)(TexelAllocation.Size - 1) / (float)GParticleCurveTextureSizeX, TexelAllocation.Size > 0 ? 0.0f : 1.0f )
```

<a id="sym-1341761"></a>

## FParticleCurveTexture::SubmitPendingCurves

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 601 · function

```
void FParticleCurveTexture::SubmitPendingCurves()
```

AST · строки 601–620

```
603 Вызывает check(IsInGameThread())
604 Если (PendingCurves.Num())
606   Объявляет — FParticleCurveTexture* ParticleCurveTexture = this;
608   Вызывает ENQUEUE_RENDER_COMMAND(FInjectPendingCurvesCommand)( [ParticleCurveTexture, PendingCurves = PendingCurves](FRHICommandListImmediate& RHICmdList) mutable { InjectCurves( RHICmdList, ParticleCurveTexture->CurveTextureRHI, PendingCurves ); })
618   Вызывает PendingCurves.Reset()
```

<a id="sym-1341762"></a>

## FParticleCurveTexture::SubmitPendingCurves::__anon101d59f80102

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.cpp, строка 610 · function

```
FParticleCurveTexture::SubmitPendingCurves::__anon101d59f80102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 610–616

```
609 Захват лямбды — [ParticleCurveTexture, PendingCurves = PendingCurves]
611 Вызывает InjectCurves( RHICmdList, ParticleCurveTexture->CurveTextureRHI, PendingCurves )
```

<a id="sym-1341763"></a>

## FTexelAllocation::FTexelAllocation

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 31 · function

```
FTexelAllocation::FTexelAllocation()
```

AST · строки 31–36

```
32 Инициализирует — : X(0) , Y(0) , Size(0)
35 Пустое тело функции.
```

<a id="sym-1341764"></a>

## FTexelAllocator::FTexelAllocator

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 47 · prototype

```
FTexelAllocator::FTexelAllocator(const int32 InTextureSizeX,const int32 InTextureSizeY)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341749)

Комментарий исходника

```
Constructor.
```

<a id="sym-1341765"></a>

## FTexelAllocator::~FTexelAllocator

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 50 · prototype

```
FTexelAllocator::~FTexelAllocator()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341750)

Комментарий исходника

```
Destructor.
```

<a id="sym-1341766"></a>

## FTexelAllocator::Allocate

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 57 · prototype

```
FTexelAllocation FTexelAllocator::Allocate(int32 Size)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341751)

Комментарий исходника

```
Allocates the requested number of texels.
@param Size - The number of texels to allocate.
@returns the texel allocation.
```

<a id="sym-1341767"></a>

## FTexelAllocator::Free

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 63 · prototype

```
void FTexelAllocator::Free(FTexelAllocation Allocation)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341752)

Комментарий исходника

```
Frees texels that were previously allocated.
@param Allocation - The texel allocation to free.
```

<a id="sym-1341768"></a>

## FTexelAllocator::GetBlock

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 81 · prototype

```
FBlock * FTexelAllocator::GetBlock()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341753)

Комментарий исходника

```
Retrieves a new block from the pool.
```

<a id="sym-1341769"></a>

## FTexelAllocator::ReturnBlock

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 86 · prototype

```
void FTexelAllocator::ReturnBlock(FBlock * Block)
```

Комментарий исходника

```
Returns a block to the pool.
```

<a id="sym-1341770"></a>

## FParticleCurveTexture::FParticleCurveTexture

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 125 · prototype

```
FParticleCurveTexture::FParticleCurveTexture()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341755)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1341771"></a>

## FParticleCurveTexture::InitRHI

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 130 · prototype

```
void FParticleCurveTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341756)

Комментарий исходника

```
Initialize RHI resources for the curve texture.
```

<a id="sym-1341772"></a>

## FParticleCurveTexture::ReleaseRHI

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 135 · prototype

```
void FParticleCurveTexture::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341757)

Комментарий исходника

```
Releases RHI resources.
```

<a id="sym-1341773"></a>

## FParticleCurveTexture::AddCurve

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 142 · prototype

```
FTexelAllocation FParticleCurveTexture::AddCurve(const TArray<FColor> & CurveSamples)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341758)

Комментарий исходника

```
Adds a curve to the texture.
@param CurveSamples - Samples in the curve.
@returns The texel allocation in the curve texture.
```

<a id="sym-1341774"></a>

## FParticleCurveTexture::RemoveCurve

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 148 · prototype

```
void FParticleCurveTexture::RemoveCurve(FTexelAllocation TexelAllocation)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341759)

Комментарий исходника

```
Frees an area in the texture associated with a curve.
@param TexelAllocation - Frees a texel region allowing other curves to be placed there.
```

<a id="sym-1341775"></a>

## FParticleCurveTexture::ComputeCurveScaleBias

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 156 · prototype

```
FVector4f FParticleCurveTexture::ComputeCurveScaleBias(FTexelAllocation TexelAllocation)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341760)

Комментарий исходника

```
Computes scale and bias to apply in order to sample the curve. The value
should be used as TexCoord.xy = Curve.xy + Curve.zw * t.
@param TexelAllocation - The texel allocation in the texture.
@returns the scale and bias needed to sample the curve.
```

<a id="sym-1341776"></a>

## FParticleCurveTexture::GetCurveTexture

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 161 · function

```
FRHITexture * FParticleCurveTexture::GetCurveTexture()
```

AST · строки 161–161

```
161 Возвращает CurveTextureRHI
```

<a id="sym-1341777"></a>

## FParticleCurveTexture::SubmitPendingCurves

Source/Runtime/Engine/Private/Particles/ParticleCurveTexture.h, строка 166 · prototype

```
void FParticleCurveTexture::SubmitPendingCurves()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341761)

Комментарий исходника

```
Submits pending curves to the GPU.
```

<a id="sym-1341778"></a>

## UParticleEmitter::UParticleEmitter

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 49 · function

```
UParticleEmitter::UParticleEmitter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–76

```
50 Инициализирует — : Super(ObjectInitializer) , SignificanceLevel(EParticleSignificanceLevel::Critical) , bUseLegacySpawningBehavior(false) , bDisabledLODsKeepEmitterAlive(false) , bDisableWhenInsignficant(0) , QualityLevelSpawnRateScale(1.0f) , DetailModeBitmask(PDM_DefaultValue)
59 Операция — struct FConstructorStatics { FName NAME_Particle_Emitter; FConstructorStatics() : NAME_Particle_Emitter(TEXT("Particle Emitter")) { } }
67 Объявляет — static FConstructorStatics ConstructorStatics;
69 Записывает в EmitterName значение ConstructorStatics.NAME_Particle_Emitter
70 Записывает в ConvertedModules значение true
71 Записывает в PeakActiveParticles значение 0
72 Ветка препроцессора — #if WITH_EDITORONLY_DATA
73   Записывает в EmitterEditorColor значение FColor(0, 150, 150, 255)
```

<a id="sym-1341779"></a>

## UParticleEmitter::UParticleEmitter::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 62 · function

```
UParticleEmitter::UParticleEmitter::FConstructorStatics::FConstructorStatics()
```

AST · строки 62–65

```
63 Инициализирует — : NAME_Particle_Emitter(TEXT("Particle Emitter"))
64 Пустое тело функции.
```

<a id="sym-1341780"></a>

## UParticleEmitter::CreateInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 78 · function

```
FParticleEmitterInstance * UParticleEmitter::CreateInstance(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 78–82

```
80 Вызывает UE_LOGF(LogParticles, Fatal,"UParticleEmitter::CreateInstance is pure virtual")
81 Возвращает NULL
```

<a id="sym-1341781"></a>

## UParticleEmitter::UpdateModuleLists

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 84 · function

```
void UParticleEmitter::UpdateModuleLists()
```

AST · строки 84–95

```
86 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
88   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
89   Если (LODLevel)
91     Вызывает LODLevel->UpdateModuleLists()
94 Вызывает Build()
```

<a id="sym-1341782"></a>

## ParticleEmitterHelper_FixupModuleLODErrors

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 109 · function

```
int32 ParticleEmitterHelper_FixupModuleLODErrors(int32 LODIndex,int32 ModuleIndex,const UParticleEmitter * Emitter,UParticleModule * CurrModule)
```

AST · строки 109–210

```
112 Объявляет — int32 Result = 1;
113 Объявляет — bool bIsDirty = false;
115 Объявляет — UObject* ModuleOuter = CurrModule->GetOuter();
116 Объявляет — UObject* EmitterOuter = Emitter->GetOuter();
117 Если (ModuleOuter != EmitterOuter)
120   Вызывает CurrModule->Rename(NULL, EmitterOuter, REN_DoNotDirty)
121   Записывает в bIsDirty значение true
124 Если (CurrModule->LODValidity == 0)
127   Записывает в CurrModule->LODValidity значение (1 << LODIndex)
128   Записывает в bIsDirty значение true
130 Иначе
131   Если (CurrModule->IsUsedInLODLevel(LODIndex) == false)
136     Обновляет CurrModule->LODValidity операцией |= с (1 << LODIndex)
137     Записывает в bIsDirty значение true
140 Если (LODIndex > 0)
142   Объявляет — int32 CheckIndex = LODIndex - 1;
143   Цикл с условием — while (CheckIndex >= 0)
145     Если (CurrModule->IsUsedInLODLevel(CheckIndex))
148       Объявляет — UParticleLODLevel* CheckLODLevel = Emitter->LODLevels[CheckIndex];
150       Если (CurrModule->IsA(UParticleModuleSpawn::StaticClass()))
152         Если (CheckLODLevel->SpawnModule != CurrModule)
155           Обновляет CurrModule->LODValidity операцией &= с ~(1 << CheckIndex)
156           Записывает в bIsDirty значение true
159       Иначе
160         Если (CurrModule->IsA(UParticleModuleRequired::StaticClass()))
162           Если (CheckLODLevel->RequiredModule != CurrModule)
165             Обновляет CurrModule->LODValidity операцией &= с ~(1 << CheckIndex)
166             Записывает в bIsDirty значение true
169         Иначе
170           Если (CurrModule->IsA(UParticleModuleTypeDataBase::StaticClass()))
172             Если (CheckLODLevel->TypeDataModule != CurrModule)
175               Обновляет CurrModule->LODValidity операцией &= с ~(1 << CheckIndex)
176               Записывает в bIsDirty значение true
179           Иначе
181             Если (ModuleIndex >= CheckLODLevel->Modules.Num())
183               Вызывает UE_LOGF(LogParticles, Warning, "\t\tMismatched module count at %2d in %ls", LODIndex, *(Emitter->GetPathName()))
184               Записывает в Result значение -1
186             Иначе
188               Объявляет — UParticleModule* CheckModule = CheckLODLevel->Modules[ModuleIndex];
189               Если (CheckModule != CurrModule)
192                 Обновляет CurrModule->LODValidity операцией &= с ~(1 << CheckIndex)
193                 Записывает в bIsDirty значение true
199     Операция — CheckIndex--
203 Если ((bIsDirty == true) && IsRunningCommandlet())
205   Вызывает CurrModule->MarkPackageDirty()
206   Вызывает Emitter->MarkPackageDirty()
209 Возвращает Result
```

<a id="sym-1341783"></a>

## UParticleEmitter::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 212 · function

```
bool UParticleEmitter::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–215

```
214 Возвращает false
```

<a id="sym-1341784"></a>

## UParticleEmitter::Serialize

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 217 · function

```
void UParticleEmitter::Serialize(FArchive & Ar)
```

AST · строки 217–222

```
219 Вызывает Super::Serialize(Ar)
221 Вызывает Ar.UsingCustomVersion(FParticleSystemCustomVersion::GUID)
```

<a id="sym-1341785"></a>

## UParticleEmitter::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 224 · function

```
void UParticleEmitter::PostLoad()
```

AST с фрагментами · строки 224–388

```
226 Вызывает Super::PostLoad()
228 Объявляет — const int32 PSysVer = GetLinkerCustomVersion(FParticleSystemCustomVersion::GUID);
229 Если (PSysVer < FParticleSystemCustomVersion::FixLegacySpawningBugs)
231   Записывает в bUseLegacySpawningBehavior значение true
234 Если (PSysVer < FParticleSystemCustomVersion::AddEpicDetailMode)
237   Если (DetailModeBitmask & (1 << EParticleDetailMode::PDM_High))
239     Обновляет DetailModeBitmask операцией |= с (1 << EParticleDetailMode::PDM_Epic)
243 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
245   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
246   Если (LODLevel)
248     Вызывает LODLevel->ConditionalPostLoad()
250     Объявляет — FLinkerLoad* LODLevelLinker = LODLevel->GetLinker();
251     Если (LODLevel->SpawnModule == NULL)
254       Объявляет — UParticleSystem* PSys = Cast<UParticleSystem>(GetOuter());
255       Если (PSys)
257         Вызывает UE_LOGF(LogParticles, Warning, "LODLevel %d was not converted to spawn module - forcing: %ls", LODLevel->Level, *(PSys->GetPathName()))
260       Вызывает LODLevel->ConvertToSpawnModule()
263     Вызывает check(LODLevel->SpawnModule)
268 Ветка препроцессора — #if WITH_EDITORONLY_DATA
269   Вызывает UpdateDetailModeDisplayString()
272 Ветка препроцессора — #if WITH_EDITOR
273   Если ((GIsEditor == true) && 1)
275     Записывает в ConvertedModules значение false
276     Записывает в PeakActiveParticles значение 0
279     Объявляет — UObject* EmitterOuter = GetOuter();
280     Объявляет — bool bWarned = false;
281     Цикл — for (int32 LODIndex = 0; (LODIndex < LODLevels.Num()) && !bWarned; LODIndex++)
283       Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
284       Если (LODLevel)
286         Вызывает LODLevel->ConditionalPostLoad()
288         Объявляет — UParticleModule* Module = LODLevel->TypeDataModule;
289         Если (Module)
291           Вызывает Module->ConditionalPostLoad()
293           Объявляет — UObject* OuterObj = Module->GetOuter();
294           Вызывает check(OuterObj)
295           Если (OuterObj != EmitterOuter)
297             Вызывает UE_LOGF(LogParticles, Warning, "UParticleModule %ls has an incorrect outer on %ls... run FixupEmitters on package %ls (%ls)", *(Module->GetPathName()), *(EmitterOuter->GetPathName()), *(OuterObj->GetOutermost()->GetPathName()), *(GetOutermost()->GetPathName()))
302             Вызывает UE_LOGF(LogParticles, Warning, "\tModule Outer..............%ls", *(OuterObj->GetPathName()))
303             Вызывает UE_LOGF(LogParticles, Warning, "\tModule Outermost..........%ls", *(Module->GetOutermost()->GetPathName()))
304             Вызывает UE_LOGF(LogParticles, Warning, "\tEmitter Outer.............%ls", *(EmitterOuter->GetPathName()))
305             Вызывает UE_LOGF(LogParticles, Warning, "\tEmitter Outermost.........%ls", *(GetOutermost()->GetPathName()))
306             Записывает в bWarned значение true
310         Если (!bWarned)
312           Цикл — for (int32 ModuleIndex = 0; (ModuleIndex < LODLevel->Modules.Num()) && !bWarned; ModuleIndex++)
314             Записывает в Module значение LODLevel->Modules[ModuleIndex]
315             Если (Module)
317               Вызывает Module->ConditionalPostLoad()
319               Объявляет — UObject* OuterObj = Module->GetOuter();
320               Вызывает check(OuterObj)
321               Если (OuterObj != EmitterOuter)
323                 Вызывает UE_LOGF(LogParticles, Warning, "UParticleModule %ls has an incorrect outer on %ls... run FixupEmitters on package %ls (%ls)", *(Module->GetPathName()), *(EmitterOuter->GetPathName()), *(OuterObj->GetOutermost()->GetPathName()), *(GetOutermost()->GetPathName()))
328                 Вызывает UE_LOGF(LogParticles, Warning, "\tModule Outer..............%ls", *(OuterObj->GetPathName()))
329                 Вызывает UE_LOGF(LogParticles, Warning, "\tModule Outermost..........%ls", *(Module->GetOutermost()->GetPathName()))
330                 Вызывает UE_LOGF(LogParticles, Warning, "\tEmitter Outer.............%ls", *(EmitterOuter->GetPathName()))
331                 Вызывает UE_LOGF(LogParticles, Warning, "\tEmitter Outermost.........%ls", *(GetOutermost()->GetPathName()))
332                 Записывает в bWarned значение true
340   Фрагмент с неоднозначным синтаксисом — else
343 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
345   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
346   Если (LODLevel)
348     Вызывает LODLevel->ConditionalPostLoad()
354 Записывает в ConvertedModules значение true
358 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
360   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
361   Если (LODLevel)
363     Цикл — for (int32 ModuleIndex = LODLevel->Modules.Num()-1; ModuleIndex >= 0; ModuleIndex--)
365       Объявляет — UParticleModule* ParticleModule = LODLevel->Modules[ModuleIndex];
366       Если ( ParticleModule == NULL )
368         Вызывает LODLevel->Modules.RemoveAt(ModuleIndex)
369         Вызывает MarkPackageDirty()
376 Объявляет — UObject* MyOuter = GetOuter();
377 Объявляет — UParticleSystem* PSysOuter = Cast<UParticleSystem>(MyOuter);
378 Объявляет — bool bRegenDup = false;
379 Если (PSysOuter)
381   Записывает в bRegenDup значение PSysOuter->bRegenerateLODDuplicate
385 Записывает в QualityLevelSpawnRateScale значение FMath::Clamp<float>(QualityLevelSpawnRateScale, 0.0f, 1.0f)
387 Вызывает UpdateModuleLists()
```

<a id="sym-1341786"></a>

## UParticleEmitter::PostEditChangeProperty

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 391 · function

```
void UParticleEmitter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 391–439

```
393 Вызывает check(GIsEditor)
399 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
401   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
402   Если (LODLevel)
404     Записывает в LODLevel->PeakActiveParticles значение 1
408 Вызывает UpdateModuleLists()
410 Цикл — for (TObjectIterator<UParticleSystemComponent> It;It;++It)
412   Если (It->Template)
414     Объявляет — int32 i;
416     Цикл — for (i=0; i<It->Template->Emitters.Num(); i++)
418       Если (It->Template->Emitters[i] == this)
420         Вызывает It->UpdateInstances()
426 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
428 Если (CalculateMaxActiveParticleCount() == false)
434 Записывает в QualityLevelSpawnRateScale значение FMath::Clamp<float>(QualityLevelSpawnRateScale, 0.0f, 1.0f)
436 Ветка препроцессора — #if WITH_EDITORONLY_DATA
437   Вызывает UpdateDetailModeDisplayString()
```

<a id="sym-1341787"></a>

## UParticleEmitter::SetEmitterName

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 442 · function

```
void UParticleEmitter::SetEmitterName(FName Name)
```

Выполняет присваивание EmitterName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–445

```
444 Записывает в EmitterName значение Name
```

<a id="sym-1341788"></a>

## UParticleEmitter::GetEmitterName

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 447 · function

```
FName & UParticleEmitter::GetEmitterName()
```

Границы Ctags · строки 447–450

```
449 Возвращает EmitterName
```

<a id="sym-1341789"></a>

## UParticleEmitter::SetLODCount

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 452 · function

```
void UParticleEmitter::SetLODCount(int32 LODCount)
```

AST · строки 452–455

```
453 Пустое тело функции.
```

<a id="sym-1341790"></a>

## UParticleEmitter::AddEmitterCurvesToEditor

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 457 · function

```
void UParticleEmitter::AddEmitterCurvesToEditor(UInterpCurveEdSetup * EdSetup)
```

AST · строки 457–461

```
459 Вызывает UE_LOGF(LogParticles, Log, "UParticleEmitter::AddEmitterCurvesToEditor> Should no longer be called...")
460 Завершает вызов без значения
```

<a id="sym-1341791"></a>

## UParticleEmitter::RemoveEmitterCurvesFromEditor

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 463 · function

```
void UParticleEmitter::RemoveEmitterCurvesFromEditor(UInterpCurveEdSetup * EdSetup)
```

AST · строки 463–490

```
465 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
467   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
469   Если (LODLevel->TypeDataModule && LODLevel->TypeDataModule->IsDisplayedInCurveEd(EdSetup))
471     Вызывает LODLevel->TypeDataModule->RemoveModuleCurvesFromEditor(EdSetup)
475   Если (LODLevel->SpawnModule && LODLevel->SpawnModule->IsDisplayedInCurveEd(EdSetup))
477     Вызывает LODLevel->SpawnModule->RemoveModuleCurvesFromEditor(EdSetup)
481   Цикл — for (int32 ii = 0; ii < LODLevel->Modules.Num(); ii++)
483     Если (LODLevel->Modules[ii]->IsDisplayedInCurveEd(EdSetup))
486       Вызывает LODLevel->Modules[ii]->RemoveModuleCurvesFromEditor(EdSetup)
```

<a id="sym-1341792"></a>

## UParticleEmitter::ChangeEditorColor

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 492 · function

```
void UParticleEmitter::ChangeEditorColor(FColor & Color,UInterpCurveEdSetup * EdSetup)
```

AST · строки 492–510

```
494 Ветка препроцессора — #if WITH_EDITORONLY_DATA
495   Объявляет — UParticleLODLevel* LODLevel = LODLevels[0];
496   Записывает в EmitterEditorColor значение Color
497   Цикл — for (int32 TabIndex = 0; TabIndex < EdSetup->Tabs.Num(); TabIndex++)
499     Объявляет — FCurveEdTab* Tab = &(EdSetup->Tabs[TabIndex]);
500     Цикл — for (int32 CurveIndex = 0; CurveIndex < Tab->Curves.Num(); CurveIndex++)
502       Объявляет — FCurveEdEntry* Entry = &(Tab->Curves[CurveIndex]);
503       Если (LODLevel->SpawnModule->Rate.Distribution == Entry->CurveObject)
505         Записывает в Entry->CurveColor значение Color
```

<a id="sym-1341793"></a>

## UParticleEmitter::AutoPopulateInstanceProperties

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 512 · function

```
void UParticleEmitter::AutoPopulateInstanceProperties(UParticleSystemComponent * PSysComp)
```

AST · строки 512–530

```
514 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
516   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
517   Цикл — for (int32 ModuleIndex = 0; ModuleIndex < LODLevel->Modules.Num(); ModuleIndex++)
519     Объявляет — UParticleModule* Module = LODLevel->Modules[ModuleIndex];
520     Вызывает LODLevel->SpawnModule->AutoPopulateInstanceProperties(PSysComp)
521     Вызывает LODLevel->RequiredModule->AutoPopulateInstanceProperties(PSysComp)
522     Если (LODLevel->TypeDataModule)
524       Вызывает LODLevel->TypeDataModule->AutoPopulateInstanceProperties(PSysComp)
527     Вызывает Module->AutoPopulateInstanceProperties(PSysComp)
```

<a id="sym-1341794"></a>

## UParticleEmitter::CreateLODLevel

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 533 · function

```
int32 UParticleEmitter::CreateLODLevel(int32 LODLevel,bool bGenerateModuleData)
```

AST · строки 533–675

```
535 Объявляет — int32 LevelIndex = -1;
536 Объявляет — UParticleLODLevel* CreatedLODLevel = NULL;
538 Если (LODLevels.Num() == 0)
540   Записывает в LODLevel значение 0
544 Если ((LODLevel < 0) || (LODLevel > LODLevels.Num()))
546   Возвращает -1
550 Объявляет — UParticleLODLevel* NextHighestLODLevel = NULL;
551 Объявляет — int32 NextHighIndex = -1;
553 Объявляет — UParticleLODLevel* NextLowestLODLevel = NULL;
554 Объявляет — int32 NextLowIndex = -1;
557 Если (LODLevel == 0)
560   Если (LODLevels.Num() > 0)
562     Записывает в NextHighestLODLevel значение LODLevels[0]
563     Записывает в NextHighIndex значение 0
564     Записывает в NextLowestLODLevel значение NextHighestLODLevel
565     Записывает в NextLowIndex значение 0
568 Иначе
569   Если (LODLevel > 0)
571     Записывает в NextHighestLODLevel значение LODLevels[LODLevel - 1]
572     Записывает в NextHighIndex значение LODLevel - 1
573     Если (LODLevel < LODLevels.Num())
575       Записывает в NextLowestLODLevel значение LODLevels[LODLevel]
576       Записывает в NextLowIndex значение LODLevel
582 Если (NextLowestLODLevel)
584   Вызывает NextLowestLODLevel->ConditionalPostLoad()
585   Цикл — for (int32 LowIndex = LODLevels.Num() - 1; LowIndex >= NextLowIndex; LowIndex--)
587     Объявляет — UParticleLODLevel* LowRemapLevel = LODLevels[LowIndex];
588     Если (LowRemapLevel)
590       Вызывает LowRemapLevel->SetLevelIndex(LowIndex + 1)
596 Записывает в CreatedLODLevel значение NewObject<UParticleLODLevel>(this)
597 Вызывает check(CreatedLODLevel)
599 Записывает в CreatedLODLevel->Level значение LODLevel
600 Записывает в CreatedLODLevel->bEnabled значение true
601 Записывает в CreatedLODLevel->ConvertedModules значение true
602 Записывает в CreatedLODLevel->PeakActiveParticles значение 0
605 Если (LODLevels.Num() == 0)
607   Вызывает LODLevels.InsertZeroed(0, 1)
608   Записывает в LODLevels[0] значение CreatedLODLevel
609   Записывает в CreatedLODLevel->Level значение 0
611 Иначе
613   Вызывает LODLevels.InsertZeroed(LODLevel, 1)
614   Записывает в LODLevels[LODLevel] значение CreatedLODLevel
615   Записывает в CreatedLODLevel->Level значение LODLevel
618 Если (NextHighestLODLevel)
620   Вызывает NextHighestLODLevel->ConditionalPostLoad()
623   Если (CreatedLODLevel->GenerateFromLODLevel(NextHighestLODLevel, 100.0, bGenerateModuleData) == false)
625     Вызывает UE_LOGF(LogParticles, Warning, "Failed to generate LOD level %d from level %d", LODLevel, NextHighestLODLevel->Level)
628 Иначе
631   Объявляет — UParticleModuleRequired* RequiredModule = NewObject<UParticleModuleRequired>(GetOuter());
632   Вызывает check(RequiredModule)
633   Вызывает RequiredModule->SetToSensibleDefaults(this)
634   Записывает в CreatedLODLevel->RequiredModule значение RequiredModule
637   Записывает в RequiredModule->bUseLocalSpace значение false
638   Записывает в RequiredModule->bKillOnDeactivate значение false
639   Записывает в RequiredModule->bKillOnCompleted значение false
640   Записывает в RequiredModule->EmitterDuration значение 1.0f
641   Записывает в RequiredModule->EmitterLoops значение 0
642   Записывает в RequiredModule->ParticleBurstMethod значение EPBM_Instant
643   Ветка препроцессора — #if WITH_EDITORONLY_DATA
644     Записывает в RequiredModule->ModuleEditorColor значение FColor::MakeRandomColor()
646   Записывает в RequiredModule->InterpolationMethod значение PSUVIM_None
647   Записывает в RequiredModule->SubImages_Horizontal значение 1
648   Записывает в RequiredModule->SubImages_Vertical значение 1
649   Записывает в RequiredModule->bScaleUV значение false
650   Записывает в RequiredModule->RandomImageTime значение 0.0f
651   Записывает в RequiredModule->RandomImageChanges значение 0
652   Записывает в RequiredModule->bEnabled значение true
654   Записывает в RequiredModule->LODValidity значение (1 << LODLevel)
657   Объявляет — UParticleModuleSpawn* SpawnModule = NewObject<UParticleModuleSpawn>(GetOuter());
658   Вызывает check(SpawnModule)
659   Записывает в CreatedLODLevel->SpawnModule значение SpawnModule
660   Записывает в SpawnModule->LODValidity значение (1 << LODLevel)
661   Объявляет — UDistributionFloatConstant* ConstantSpawn = Cast<UDistributionFloatConstant>(SpawnModule->Rate.Distribution);
662   Записывает в ConstantSpawn->Constant значение 10
663   Записывает в ConstantSpawn->bIsDirty значение true
664   Вызывает SpawnModule->BurstList.Empty()
667   Записывает в CreatedLODLevel->TypeDataModule значение NULL
670 Записывает в LevelIndex значение CreatedLODLevel->Level
672 Вызывает MarkPackageDirty()
674 Возвращает LevelIndex
```

<a id="sym-1341795"></a>

## UParticleEmitter::IsLODLevelValid

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 678 · function

```
bool UParticleEmitter::IsLODLevelValid(int32 LODLevel)
```

AST · строки 678–690

```
680 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
682   Объявляет — UParticleLODLevel* CheckLODLevel = LODLevels[LODIndex];
683   Если (CheckLODLevel->Level == LODLevel)
685     Возвращает true
689 Возвращает false
```

<a id="sym-1341796"></a>

## UParticleEmitter::GetCurrentLODLevel

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 692 · function

```
UParticleLODLevel * UParticleEmitter::GetCurrentLODLevel(FParticleEmitterInstance * Instance)
```

AST · строки 692–711

```
694 Если (!FPlatformProperties::HasEditorOnlyData())
696   Возвращает Instance->CurrentLODLevel
698 Иначе
701   Если (Instance->Component.IsGameWorld() )
703     Возвращает Instance->CurrentLODLevel
705   Иначе
707     Вызывает EditorUpdateCurrentLOD( Instance )
708     Возвращает Instance->CurrentLODLevel
```

<a id="sym-1341797"></a>

## UParticleEmitter::EditorUpdateCurrentLOD

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 713 · function

```
void UParticleEmitter::EditorUpdateCurrentLOD(FParticleEmitterInstance * Instance)
```

AST · строки 713–745

```
715 Ветка препроцессора — #if WITH_EDITORONLY_DATA
716   Объявляет — UParticleLODLevel* CurrentLODLevel = NULL;
717   Объявляет — UParticleLODLevel* Higher = NULL;
719   Объявляет — int32 SetLODLevel = -1;
720   Если (const UParticleSystem* Template = Instance->Component.GetTemplate())
722     Объявляет — int32 DesiredLODLevel = Template->EditorLODSetting;
723     Если (GIsEditor && GEngine->bEnableEditorPSysRealtimeLOD)
725       Записывает в DesiredLODLevel значение Instance->Component.GetCurrentLODIndex()
728     Цикл — for (int32 LevelIndex = 0; LevelIndex < LODLevels.Num(); LevelIndex++)
730       Записывает в Higher значение LODLevels[LevelIndex]
731       Если (Higher && (Higher->Level == DesiredLODLevel))
733         Записывает в SetLODLevel значение LevelIndex
734         Выходит из ближайшего цикла или switch — break;
739   Если (SetLODLevel == -1)
741     Записывает в SetLODLevel значение 0
743   Вызывает Instance->SetCurrentLODIndex(SetLODLevel, false)
```

<a id="sym-1341798"></a>

## UParticleEmitter::GetLODLevel

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 749 · function

```
UParticleLODLevel * UParticleEmitter::GetLODLevel(int32 LODLevel)
```

AST · строки 749–757

```
751 Если (LODLevel >= LODLevels.Num())
753   Возвращает NULL
756 Возвращает LODLevels[LODLevel]
```

<a id="sym-1341799"></a>

## UParticleEmitter::AutogenerateLowestLODLevel

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 760 · function

```
bool UParticleEmitter::AutogenerateLowestLODLevel(bool bDuplicateHighest)
```

AST · строки 760–807

```
763 Если (LODLevels.Num() == 1)
766   Вызывает LODLevels.InsertZeroed(1, 1)
767   Объявляет — UParticleLODLevel* LODLevel = NewObject<UParticleLODLevel>(this);
768   Вызывает check(LODLevel)
769   Записывает в LODLevels[1] значение LODLevel
770   Записывает в LODLevel->Level значение 1
771   Записывает в LODLevel->ConvertedModules значение true
772   Записывает в LODLevel->PeakActiveParticles значение 0
775   Объявляет — UParticleLODLevel* SourceLODLevel = LODLevels[0];
777   Записывает в LODLevel->bEnabled значение SourceLODLevel->bEnabled
779   Объявляет — float Percentage = 10.0f;
780   Если (SourceLODLevel->TypeDataModule)
782     Объявляет — UParticleModuleTypeDataBeam2* Beam2TD = Cast<UParticleModuleTypeDataBeam2>(SourceLODLevel->TypeDataModule);
784     Если (Beam2TD)
787       Записывает в Percentage значение 100.0f
791   Если (bDuplicateHighest == true)
793     Записывает в Percentage значение 100.0f
796   Если (LODLevel->GenerateFromLODLevel(SourceLODLevel, Percentage) == false)
798     Вызывает UE_LOGF(LogParticles, Warning, "Failed to generate LOD level %d from LOD level 0", 1)
799     Возвращает false
802   Вызывает MarkPackageDirty()
803   Возвращает true
806 Возвращает true
```

<a id="sym-1341800"></a>

## UParticleEmitter::CalculateMaxActiveParticleCount

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 810 · function

```
bool UParticleEmitter::CalculateMaxActiveParticleCount()
```

AST · строки 810–865

```
812 Объявляет — int32 CurrMaxAPC = 0;
814 Объявляет — int32 MaxCount = 0;
816 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
818   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
819   Если (LODLevel && LODLevel->bEnabled)
821     Объявляет — bool bForceMaxCount = false;
823     Если ((LODLevel->Level == 0) && (LODLevel->TypeDataModule != NULL))
825       Объявляет — UParticleModuleTypeDataBeam2* BeamTD = Cast<UParticleModuleTypeDataBeam2>(LODLevel->TypeDataModule);
826       Если (BeamTD)
828         Записывает в bForceMaxCount значение true
829         Записывает в MaxCount значение BeamTD->MaxBeamCount + 2
833     Объявляет — int32 LODMaxAPC = LODLevel->CalculateMaxActiveParticleCount();
834     Если (bForceMaxCount == true)
836       Записывает в LODLevel->PeakActiveParticles значение MaxCount
837       Записывает в LODMaxAPC значение MaxCount
840     Если (LODMaxAPC > CurrMaxAPC)
842       Если (LODIndex > 0)
845         Если ((CurrMaxAPC > 0) && (LODMaxAPC / CurrMaxAPC) > 2)
850       Записывает в CurrMaxAPC значение LODMaxAPC
855 Ветка препроцессора — #if WITH_EDITOR
856   Если ((GIsEditor == true) && (CurrMaxAPC > 500))
860     Вызывает UE_LOGF(LogParticles, Warning, "MaxCount = %4d for Emitter %ls (%ls)", CurrMaxAPC, *(GetName()), GetOuter() ? *(GetOuter()->GetPathName()) : TEXT("????"))
864 Возвращает true
```

<a id="sym-1341801"></a>

## UParticleEmitter::GetParametersUtilized

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 868 · function

```
void UParticleEmitter::GetParametersUtilized(TArray<FString> & ParticleSysParamList,TArray<FString> & ParticleParameterList)
```

AST · строки 868–926

```
872 Вызывает ParticleSysParamList.Empty()
873 Вызывает ParticleParameterList.Empty()
875 Объявляет — TArray<UParticleModule*> ProcessedModules;
876 Вызывает ProcessedModules.Empty()
878 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
880   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
881   Если (LODLevel)
883     Объявляет — int32 FindIndex;
885     Вызывает check(LODLevel->RequiredModule)
886     Если (ProcessedModules.Find(LODLevel->RequiredModule, FindIndex) == false)
888       Вызывает LODLevel->RequiredModule->GetParticleSysParamsUtilized(ParticleSysParamList)
889       Вызывает LODLevel->RequiredModule->GetParticleParametersUtilized(ParticleParameterList)
890       Вызывает ProcessedModules.AddUnique(LODLevel->RequiredModule)
893     Вызывает check(LODLevel->SpawnModule)
894     Если (ProcessedModules.Find(LODLevel->SpawnModule, FindIndex) == false)
896       Вызывает LODLevel->SpawnModule->GetParticleSysParamsUtilized(ParticleSysParamList)
897       Вызывает LODLevel->SpawnModule->GetParticleParametersUtilized(ParticleParameterList)
898       Вызывает ProcessedModules.AddUnique(LODLevel->SpawnModule)
901     Если (LODLevel->TypeDataModule)
903       Если (ProcessedModules.Find(LODLevel->TypeDataModule, FindIndex) == false)
905         Вызывает LODLevel->TypeDataModule->GetParticleSysParamsUtilized(ParticleSysParamList)
906         Вызывает LODLevel->TypeDataModule->GetParticleParametersUtilized(ParticleParameterList)
907         Вызывает ProcessedModules.AddUnique(LODLevel->TypeDataModule)
911     Цикл — for (int32 ModuleIndex = 0; ModuleIndex < LODLevel->Modules.Num(); ModuleIndex++)
913       Объявляет — UParticleModule* Module = LODLevel->Modules[ModuleIndex];
914       Если (Module)
916         Если (ProcessedModules.Find(Module, FindIndex) == false)
918           Вызывает Module->GetParticleSysParamsUtilized(ParticleSysParamList)
919           Вызывает Module->GetParticleParametersUtilized(ParticleParameterList)
920           Вызывает ProcessedModules.AddUnique(Module)
```

<a id="sym-1341802"></a>

## UParticleEmitter::Build

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 929 · function

```
void UParticleEmitter::Build()
```

AST · строки 929–957

```
931 Объявляет — const int32 LODCount = LODLevels.Num();
932 Если ( LODCount > 0 )
934   Объявляет — UParticleLODLevel* HighLODLevel = LODLevels[0];
935   Вызывает check(HighLODLevel)
936   Если (HighLODLevel->TypeDataModule != nullptr)
938     Если (HighLODLevel->TypeDataModule->RequiresBuild())
940       Объявляет — FParticleEmitterBuildInfo EmitterBuildInfo;
941       Ветка препроцессора — #if WITH_EDITOR
942         Если (!GetOutermost()->bIsCookedForEditor)
944           Вызывает HighLODLevel->CompileModules( EmitterBuildInfo )
947       Вызывает HighLODLevel->TypeDataModule->Build( EmitterBuildInfo )
951     Вызывает HighLODLevel->TypeDataModule->CacheModuleInfo(this)
955   Вызывает CacheEmitterModuleInfo()
```

<a id="sym-1341803"></a>

## UParticleEmitter::CacheEmitterModuleInfo

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 959 · function

```
void UParticleEmitter::CacheEmitterModuleInfo()
```

AST · строки 959–1126

```
966 Записывает в bRequiresLoopNotification значение false
967 Записывает в bAxisLockEnabled значение false
968 Записывает в bMeshRotationActive значение false
969 Записывает в LockAxisFlags значение EPAL_NONE
970 Вызывает ModuleOffsetMap.Empty()
971 Вызывает ModuleInstanceOffsetMap.Empty()
972 Вызывает ModuleRandomSeedInstanceOffsetMap.Empty()
973 Вызывает ModulesNeedingInstanceData.Empty()
974 Вызывает ModulesNeedingRandomSeedInstanceData.Empty()
975 Вызывает MeshMaterials.Empty()
976 Записывает в DynamicParameterDataOffset значение 0
977 Записывает в LightDataOffset значение 0
978 Записывает в LightVolumetricScatteringIntensity значение 0
979 Записывает в CameraPayloadOffset значение 0
980 Записывает в ParticleSize значение sizeof(FBaseParticle)
981 Записывает в ReqInstanceBytes значение 0
982 Записывает в PivotOffset значение FVector2D(-0.5f, -0.5f)
983 Записывает в TypeDataOffset значение 0
984 Записывает в TypeDataInstanceOffset значение -1
985 Записывает в SubUVAnimation значение nullptr
987 Объявляет — UParticleLODLevel* HighLODLevel = GetLODLevel(0);
988 Вызывает check(HighLODLevel)
990 Объявляет — UParticleModuleTypeDataBase* HighTypeData = HighLODLevel->TypeDataModule;
991 Если (HighTypeData)
993   Объявляет — int32 ReqBytes = HighTypeData->RequiredBytes(static_cast<UParticleModuleTypeDataBase*>(nullptr));
994   Если (ReqBytes)
996     Записывает в TypeDataOffset значение ParticleSize
997     Обновляет ParticleSize операцией += с ReqBytes
1000   Объявляет — int32 TempInstanceBytes = HighTypeData->RequiredBytesPerInstance();
1001   Если (TempInstanceBytes)
1003     Записывает в TypeDataInstanceOffset значение ReqInstanceBytes
1004     Обновляет ReqInstanceBytes операцией += с TempInstanceBytes
1009 Объявляет — UParticleModuleRequired* RequiredModule = HighLODLevel->RequiredModule;
1010 Вызывает check(RequiredModule)
1012 Записывает в bMeshRotationActive значение (RequiredModule->ScreenAlignment == PSA_Velocity || RequiredModule->ScreenAlignment == PSA_AwayFromCenter)
1016 Цикл — for (int32 ModuleIdx = 0; ModuleIdx < HighLODLevel->Modules.Num(); ModuleIdx++)
1018   Объявляет — UParticleModule* ParticleModule = HighLODLevel->Modules[ModuleIdx];
1019   Вызывает check(ParticleModule)
1022   Обновляет bRequiresLoopNotification операцией |= с (ParticleModule->bEnabled && ParticleModule->RequiresLoopingNotification())
1024   Если (ParticleModule->IsA(UParticleModuleTypeDataBase::StaticClass()) == false)
1026     Объявляет — int32 ReqBytes = ParticleModule->RequiredBytes(HighTypeData);
1027     Если (ReqBytes)
1029       Вызывает ModuleOffsetMap.Add(ParticleModule, ParticleSize)
1030       Если (ParticleModule->IsA(UParticleModuleParameterDynamic::StaticClass()) && (DynamicParameterDataOffset == 0))
1032         Записывает в DynamicParameterDataOffset значение ParticleSize
1034       Если (ParticleModule->IsA(UParticleModuleLight::StaticClass()) && (LightDataOffset == 0))
1036         Объявляет — UParticleModuleLight* ParticleModuleLight = Cast<UParticleModuleLight>(ParticleModule);
1037         Записывает в LightVolumetricScatteringIntensity значение ParticleModuleLight->VolumetricScatteringIntensity
1038         Записывает в LightDataOffset значение ParticleSize
1040       Если (ParticleModule->IsA(UParticleModuleCameraOffset::StaticClass()) && (CameraPayloadOffset == 0))
1042         Записывает в CameraPayloadOffset значение ParticleSize
1044       Обновляет ParticleSize операцией += с ReqBytes
1047     Объявляет — int32 TempInstanceBytes = ParticleModule->RequiredBytesPerInstance();
1048     Если (TempInstanceBytes > 0)
1051       Вызывает ModuleInstanceOffsetMap.Add(ParticleModule, ReqInstanceBytes)
1053       Вызывает ModulesNeedingInstanceData.Add(ParticleModule)
1057       Цикл — for (int32 LODIdx = 1; LODIdx < LODLevels.Num(); LODIdx++)
1059         Объявляет — UParticleLODLevel* CurLODLevel = LODLevels[LODIdx];
1060         Вызывает ModuleInstanceOffsetMap.Add(CurLODLevel->Modules[ModuleIdx], ReqInstanceBytes)
1062       Обновляет ReqInstanceBytes операцией += с TempInstanceBytes
1066     Если (FApp::bUseFixedSeed || ParticleModule->bSupportsRandomSeed)
1069       Вызывает ModuleRandomSeedInstanceOffsetMap.Add(ParticleModule, ReqInstanceBytes)
1071       Вызывает ModulesNeedingRandomSeedInstanceData.Add(ParticleModule)
1075       Цикл — for (int32 LODIdx = 1; LODIdx < LODLevels.Num(); LODIdx++)
1077         Объявляет — UParticleLODLevel* CurLODLevel = LODLevels[LODIdx];
1078         Вызывает ModuleRandomSeedInstanceOffsetMap.Add(CurLODLevel->Modules[ModuleIdx], ReqInstanceBytes)
1081       Обновляет ReqInstanceBytes операцией += с sizeof(FParticleRandomSeedInstancePayload)
1085   Если (ParticleModule->IsA(UParticleModuleOrientationAxisLock::StaticClass()))
1087     Объявляет — UParticleModuleOrientationAxisLock* Module_AxisLock = CastChecked<UParticleModuleOrientationAxisLock>(ParticleModule);
1088     Записывает в bAxisLockEnabled значение Module_AxisLock->bEnabled
1089     Записывает в LockAxisFlags значение Module_AxisLock->LockAxisFlags
1091   Иначе
1091     Если (ParticleModule->IsA(UParticleModulePivotOffset::StaticClass()))
1093       Обновляет PivotOffset операцией += с Cast<UParticleModulePivotOffset>(ParticleModule)->PivotOffset
1095     Иначе
1095       Если (ParticleModule->IsA(UParticleModuleMeshMaterial::StaticClass()))
1097         Объявляет — UParticleModuleMeshMaterial* MeshMaterialModule = CastChecked<UParticleModuleMeshMaterial>(ParticleModule);
1098         Если (MeshMaterialModule->bEnabled)
1100           Записывает в MeshMaterials значение MeshMaterialModule->MeshMaterials
1103       Иначе
1103         Если (ParticleModule->IsA(UParticleModuleSubUV::StaticClass()))
1105           Объявляет — USubUVAnimation* ModuleSubUVAnimation = Cast<UParticleModuleSubUV>(ParticleModule)->Animation;
1106           Записывает в SubUVAnimation значение ModuleSubUVAnimation && ModuleSubUVAnimation->SubUVTexture && ModuleSubUVAnimation->IsBoundingGeometryValid() ? ModuleSubUVAnimation : NULL
1112         Иначе
1112           Если ( !FPlatformProperties::RequiresCookedData() )
1114             Если (ParticleModule->IsA(UParticleModuleLocationBoneSocket::StaticClass()))
1116               Вызывает UParticleModuleLocationBoneSocket::ValidateLODLevels(this, ModuleIdx)
1121   Если (!bMeshRotationActive && ParticleModule->TouchesMeshRotation())
1123     Записывает в bMeshRotationActive значение true
```

<a id="sym-1341804"></a>

## UParticleEmitter::GetQualityLevelSpawnRateMult

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1128 · function

```
float UParticleEmitter::GetQualityLevelSpawnRateMult()
```

AST · строки 1128–1135

```
1130 Объявляет — int32 EffectsQuality = Scalability::GetEffectsQualityDirect(IsInGameThread() || IsInParallelGameThread());
1131 Объявляет — int32 ReferenceLevel = CVarQLSpawnRateReferenceLevel.GetValueOnAnyThread(true);
1132 Объявляет — float Level = (ReferenceLevel - EffectsQuality);
1133 Объявляет — float Q = FMath::Pow(QualityLevelSpawnRateScale, Level);
1134 Возвращает FMath::Min(1.0f, Q)
```

<a id="sym-1341805"></a>

## UParticleEmitter::HasAnyEnabledLODs

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1137 · function

```
bool UParticleEmitter::HasAnyEnabledLODs() const
```

AST · строки 1137–1148

```
1139 Перебор — for (UParticleLODLevel* LodLevel : LODLevels)
1141   Если (LodLevel && LodLevel->bEnabled)
1143     Возвращает true
1147 Возвращает false
```

<a id="sym-1341806"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1152 · prototype

```
DEFINE_STAT(STAT_EmittersStatGroupTester)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341807"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1153 · prototype

```
DEFINE_STAT(STAT_EmittersRTStatGroupTester)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341808"></a>

## UParticleEmitter::CreateStatID

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1155 · function

```
void UParticleEmitter::CreateStatID() const
```

AST · строки 1155–1165

```
1157 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UParticleEmitterCreateStatID)
1159 Объявляет — UObject* Outer = GetOuter();
1160 Объявляет — FName OuterName = Outer ? Outer->GetFName() : NAME_None;
1161 Объявляет — FString LongName;
1162 Записывает в LongName значение FString("Emitter") / OuterName.ToString() / EmitterName.ToString()
1163 Записывает в StatID значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_Emitters>(LongName)
1164 Записывает в StatIDRT значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_EmittersRT>(LongName / TEXT("RT"))
```

<a id="sym-1341809"></a>

## UParticleEmitter::IsSignificant

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1168 · function

```
bool UParticleEmitter::IsSignificant(EParticleSignificanceLevel RequiredSignificance)
```

AST · строки 1168–1173

```
1170 Объявляет — UParticleSystem* PSysOuter = CastChecked<UParticleSystem>(GetOuter());
1171 Объявляет — EParticleSignificanceLevel Significance = FMath::Min(PSysOuter->MaxSignificanceLevel, SignificanceLevel);
1172 Возвращает Significance >= RequiredSignificance
```

<a id="sym-1341810"></a>

## UParticleSpriteEmitter::UParticleSpriteEmitter

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1178 · function

```
UParticleSpriteEmitter::UParticleSpriteEmitter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1178–1181

```
1179 Инициализирует — : Super(ObjectInitializer)
1180 Пустое тело функции.
```

<a id="sym-1341811"></a>

## UParticleSpriteEmitter::PostLoad

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1184 · function

```
void UParticleSpriteEmitter::PostLoad()
```

AST · строки 1184–1204

```
1186 Вызывает Super::PostLoad()
1189 Цикл — for (int32 LODIndex = 0; LODIndex < LODLevels.Num(); LODIndex++)
1191   Объявляет — UParticleLODLevel* LODLevel = LODLevels[LODIndex];
1192   Если (LODLevel)
1194     Объявляет — UParticleModuleRequired* RequiredModule = LODLevel->RequiredModule;
1195     Если (RequiredModule)
1197       Если (RequiredModule->Material)
1199         Вызывает RequiredModule->Material->ConditionalPostLoad()
```

<a id="sym-1341812"></a>

## UParticleSpriteEmitter::CreateInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1206 · function

```
FParticleEmitterInstance * UParticleSpriteEmitter::CreateInstance(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 1206–1239

```
1209 Если ((bCookedOut == true) || (LODLevels.Num() == 0))
1211   Возвращает NULL
1214 Объявляет — FParticleEmitterInstance* Instance = 0;
1216 Объявляет — UParticleLODLevel* LODLevel = GetLODLevel(0);
1217 Вызывает check(LODLevel)
1219 Если (LODLevel->TypeDataModule)
1222   Записывает в Instance значение LODLevel->TypeDataModule->CreateInstance(this, InComponent)
1224 Иначе
1226   Записывает в Instance значение new FParticleSpriteEmitterInstance(InComponent)
1227   Вызывает check(Instance)
1228   Вызывает Instance->InitParameters(this)
1231 Если (Instance)
1233   Записывает в Instance->CurrentLODLevelIndex значение 0
1234   Записывает в Instance->CurrentLODLevel значение LODLevels[Instance->CurrentLODLevelIndex]
1235   Вызывает Instance->Init()
1238 Возвращает Instance
```

<a id="sym-1341813"></a>

## UParticleSpriteEmitter::SetToSensibleDefaults

Source/Runtime/Engine/Private/Particles/ParticleEmitter.cpp, строка 1241 · function

```
void UParticleSpriteEmitter::SetToSensibleDefaults()
```

AST · строки 1241–1336

```
1243 Ветка препроцессора — #if WITH_EDITOR
1244   Вызывает PreEditChange(NULL)
1247 Объявляет — UParticleLODLevel* LODLevel = LODLevels[0];
1250 Записывает в LODLevel->SpawnModule->LODValidity значение 1
1251 Объявляет — UDistributionFloatConstant* SpawnRateDist = Cast<UDistributionFloatConstant>(LODLevel->SpawnModule->Rate.Distribution);
1252 Если (SpawnRateDist)
1254   Записывает в SpawnRateDist->Constant значение 20.f
1260 Объявляет — UParticleModuleLifetime* LifetimeModule = NewObject<UParticleModuleLifetime>(GetOuter());
1261 Объявляет — UDistributionFloatUniform* LifetimeDist = Cast<UDistributionFloatUniform>(LifetimeModule->Lifetime.Distribution);
1262 Если (LifetimeDist)
1264   Записывает в LifetimeDist->Min значение 1.0f
1265   Записывает в LifetimeDist->Max значение 1.0f
1266   Записывает в LifetimeDist->bIsDirty значение true
1268 Записывает в LifetimeModule->LODValidity значение 1
1269 Вызывает LODLevel->Modules.Add(LifetimeModule)
1272 Объявляет — UParticleModuleSize* SizeModule = NewObject<UParticleModuleSize>(GetOuter());
1273 Объявляет — UDistributionVectorUniform* SizeDist = Cast<UDistributionVectorUniform>(SizeModule->StartSize.Distribution);
1274 Если (SizeDist)
1276   Записывает в SizeDist->Min значение FVector(25.f, 25.f, 25.f)
1277   Записывает в SizeDist->Max значение FVector(25.f, 25.f, 25.f)
1278   Записывает в SizeDist->bIsDirty значение true
1280 Записывает в SizeModule->LODValidity значение 1
1281 Вызывает LODLevel->Modules.Add(SizeModule)
1284 Объявляет — UParticleModuleVelocity* VelModule = NewObject<UParticleModuleVelocity>(GetOuter());
1285 Объявляет — UDistributionVectorUniform* VelDist = Cast<UDistributionVectorUniform>(VelModule->StartVelocity.Distribution);
1286 Если (VelDist)
1288   Записывает в VelDist->Min значение FVector(-10.f, -10.f, 50.f)
1289   Записывает в VelDist->Max значение FVector(10.f, 10.f, 100.f)
1290   Записывает в VelDist->bIsDirty значение true
1292 Записывает в VelModule->LODValidity значение 1
1293 Вызывает LODLevel->Modules.Add(VelModule)
1296 Объявляет — UParticleModuleColorOverLife* ColorModule = NewObject<UParticleModuleColorOverLife>(GetOuter());
1297 Объявляет — UDistributionVectorConstantCurve* ColorCurveDist = Cast<UDistributionVectorConstantCurve>(ColorModule->ColorOverLife.Distribution);
1298 Если (ColorCurveDist)
1301   Цикл — for (int32 Key = 0; Key < 2; Key++)
1303     Объявляет — int32 KeyIndex = ColorCurveDist->CreateNewKey(Key * 1.0f);
1304     Цикл — for (int32 SubIndex = 0; SubIndex < 3; SubIndex++)
1306       Вызывает ColorCurveDist->SetKeyOut(SubIndex, KeyIndex, 1.0f)
1309   Записывает в ColorCurveDist->bIsDirty значение true
1311 Записывает в ColorModule->AlphaOverLife.Distribution значение NewObject<UDistributionFloatConstantCurve>(ColorModule)
1312 Объявляет — UDistributionFloatConstantCurve* AlphaCurveDist = Cast<UDistributionFloatConstantCurve>(ColorModule->AlphaOverLife.Distribution);
1313 Если (AlphaCurveDist)
1316   Цикл — for (int32 Key = 0; Key < 2; Key++)
1318     Объявляет — int32 KeyIndex = AlphaCurveDist->CreateNewKey(Key * 1.0f);
1319     Если (Key == 0)
1321       Вызывает AlphaCurveDist->SetKeyOut(0, KeyIndex, 1.0f)
1323     Иначе
1325       Вызывает AlphaCurveDist->SetKeyOut(0, KeyIndex, 0.0f)
1328   Записывает в AlphaCurveDist->bIsDirty значение true
1330 Записывает в ColorModule->LODValidity значение 1
1331 Вызывает LODLevel->Modules.Add(ColorModule)
1333 Ветка препроцессора — #if WITH_EDITOR
1334   Вызывает PostEditChange()
```

<a id="sym-1341814"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 51 · prototype

```
DEFINE_STAT(STAT_ParticleDrawCalls)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341815"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 52 · prototype

```
DEFINE_STAT(STAT_SpriteParticles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341816"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 53 · prototype

```
DEFINE_STAT(STAT_SpriteParticlesSpawned)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341817"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 54 · prototype

```
DEFINE_STAT(STAT_SpriteParticlesUpdated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341818"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 55 · prototype

```
DEFINE_STAT(STAT_SpriteParticlesKilled)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341819"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 56 · prototype

```
DEFINE_STAT(STAT_SortingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341820"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 57 · prototype

```
DEFINE_STAT(STAT_SpriteRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341821"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 58 · prototype

```
DEFINE_STAT(STAT_SpriteTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341822"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_SpriteSpawnTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341823"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_PSysCompTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341824"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_ParticlePoolTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341825"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 62 · prototype

```
DEFINE_STAT(STAT_ParticleComputeTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341826"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_ParticleFinalizeTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341827"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 64 · prototype

```
DEFINE_STAT(STAT_GTSTallTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341828"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 65 · prototype

```
DEFINE_STAT(STAT_ParticleRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341829"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 66 · prototype

```
DEFINE_STAT(STAT_ParticlePackingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341830"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 67 · prototype

```
DEFINE_STAT(STAT_ParticleSetTemplateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341831"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 68 · prototype

```
DEFINE_STAT(STAT_ParticleInitializeTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341832"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 69 · prototype

```
DEFINE_STAT(STAT_ParticleActivateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341833"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 70 · prototype

```
DEFINE_STAT(STAT_ParticleUpdateBounds)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341834"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 71 · prototype

```
DEFINE_STAT(STAT_ParticleAsyncTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341835"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 72 · prototype

```
DEFINE_STAT(STAT_ParticleAsyncWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341836"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 78 · prototype

```
DEFINE_STAT(STAT_MeshParticles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341837"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 79 · prototype

```
DEFINE_STAT(STAT_MeshRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341838"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 80 · prototype

```
DEFINE_STAT(STAT_MeshTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341839"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 82 · prototype

```
DEFINE_STAT(STAT_MeshParticlePolys)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341840"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 86 · prototype

```
DEFINE_STAT(STAT_GPUSpriteParticles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341841"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 87 · prototype

```
DEFINE_STAT(STAT_GPUSpritesSpawned)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341842"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 88 · prototype

```
DEFINE_STAT(STAT_SortedGPUParticles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341843"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 89 · prototype

```
DEFINE_STAT(STAT_SortedGPUEmitters)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341844"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 90 · prototype

```
DEFINE_STAT(STAT_FreeGPUTiles)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341845"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 91 · prototype

```
DEFINE_STAT(STAT_GPUParticleMisc3)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341846"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 92 · prototype

```
DEFINE_STAT(STAT_GPUParticleMisc2)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341847"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 93 · prototype

```
DEFINE_STAT(STAT_GPUParticleMisc1)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341848"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 94 · prototype

```
DEFINE_STAT(STAT_GPUParticleBuildSimCmdsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341849"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 95 · prototype

```
DEFINE_STAT(STAT_GPUParticleTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341850"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 96 · prototype

```
DEFINE_STAT(STAT_GPUSpriteRenderingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341851"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 97 · prototype

```
DEFINE_STAT(STAT_GPUSpritePreRenderTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341852"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 98 · prototype

```
DEFINE_STAT(STAT_GPUSpriteSpawnTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341853"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 99 · prototype

```
DEFINE_STAT(STAT_GPUSpriteTickTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341854"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 100 · prototype

```
DEFINE_STAT(STAT_GPUSingleIterationEmitters)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341855"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 101 · prototype

```
DEFINE_STAT(STAT_GPUMultiIterationsEmitters)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341856"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 102 · prototype

```
DEFINE_STAT(STAT_GPUParticlesInjectionTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341857"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 103 · prototype

```
DEFINE_STAT(STAT_GPUParticlesSimulationCommands)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341858"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 107 · prototype

```
DEFINE_STAT(STAT_GTParticleData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341859"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 108 · prototype

```
DEFINE_STAT(STAT_DynamicSpriteGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341860"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 109 · prototype

```
DEFINE_STAT(STAT_DynamicSubUVGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341861"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 110 · prototype

```
DEFINE_STAT(STAT_DynamicMeshGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341862"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 111 · prototype

```
DEFINE_STAT(STAT_DynamicBeamGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341863"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 112 · prototype

```
DEFINE_STAT(STAT_DynamicRibbonGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341864"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 113 · prototype

```
DEFINE_STAT(STAT_DynamicAnimTrailGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341865"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 114 · prototype

```
DEFINE_STAT(STAT_DynamicUntrackedGTMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341866"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 116 · prototype

```
DEFINE_STAT(STAT_RTParticleData)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341867"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 117 · prototype

```
DEFINE_STAT(STAT_GTParticleData_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341868"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 118 · prototype

```
DEFINE_STAT(STAT_RTParticleData_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341869"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 119 · prototype

```
DEFINE_STAT(STAT_RTParticleData_Largest)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341870"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 120 · prototype

```
DEFINE_STAT(STAT_RTParticleData_Largest_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341871"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 121 · prototype

```
DEFINE_STAT(STAT_DynamicPSysCompMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341872"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 122 · prototype

```
DEFINE_STAT(STAT_DynamicPSysCompMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341873"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 123 · prototype

```
DEFINE_STAT(STAT_DynamicPSysCompCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341874"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 124 · prototype

```
DEFINE_STAT(STAT_DynamicPSysCompCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341875"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 125 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterMem)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341876"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 126 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341877"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 127 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341878"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 128 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341879"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 129 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterGTMem_Waste)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341880"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 130 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterGTMem_Waste_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341881"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 131 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterGTMem_Largest)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341882"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 132 · prototype

```
DEFINE_STAT(STAT_DynamicEmitterGTMem_Largest_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341883"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 133 · prototype

```
DEFINE_STAT(STAT_DynamicSpriteCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341884"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 134 · prototype

```
DEFINE_STAT(STAT_DynamicSpriteCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341885"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 135 · prototype

```
DEFINE_STAT(STAT_DynamicSpriteGTMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341886"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 136 · prototype

```
DEFINE_STAT(STAT_DynamicSubUVCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341887"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 137 · prototype

```
DEFINE_STAT(STAT_DynamicSubUVCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341888"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 138 · prototype

```
DEFINE_STAT(STAT_DynamicSubUVGTMem_Max)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341889"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 139 · prototype

```
DEFINE_STAT(STAT_DynamicMeshCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341890"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 140 · prototype

```
DEFINE_STAT(STAT_DynamicMeshCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341891"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 141 · prototype

```
DEFINE_STAT(STAT_DynamicMeshGTMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341892"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 142 · prototype

```
DEFINE_STAT(STAT_DynamicBeamCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341893"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 143 · prototype

```
DEFINE_STAT(STAT_DynamicBeamCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341894"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 144 · prototype

```
DEFINE_STAT(STAT_DynamicBeamGTMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341895"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 145 · prototype

```
DEFINE_STAT(STAT_DynamicRibbonCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341896"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 146 · prototype

```
DEFINE_STAT(STAT_DynamicRibbonCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341897"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 147 · prototype

```
DEFINE_STAT(STAT_DynamicRibbonGTMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341898"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 148 · prototype

```
DEFINE_STAT(STAT_DynamicAnimTrailCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341899"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 149 · prototype

```
DEFINE_STAT(STAT_DynamicAnimTrailCount_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341900"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 150 · prototype

```
DEFINE_STAT(STAT_DynamicAnimTrailGTMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341901"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 151 · prototype

```
DEFINE_STAT(STAT_DynamicUntrackedGTMem_MAX)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1341902"></a>

## FFastPoolFreePool::FFastPoolFreePool

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 187 · function

```
FFastPoolFreePool::FFastPoolFreePool()
```

AST · строки 187–187

```
187 Инициализирует — : LastUsedTime(0.0)
187 Пустое тело функции.
```

<a id="sym-1341903"></a>

## FastParticleSmallBlockAlloc

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 202 · function

```
void * FastParticleSmallBlockAlloc(size_t AllocSize)
```

AST · строки 202–232

```
204 Если (GEnableFastPools)
206   Объявляет — FScopeLock S(&GFastPoolsCriticalSection);
208   Объявляет — FFastPoolFreePool* Allocations = GFastPoolFreedAllocations.Find(AllocSize);
209   Если ( Allocations && Allocations->FreeAllocations.Num() )
211     Объявляет — void* Result = Allocations->FreeAllocations[0];
212     Вызывает Allocations->FreeAllocations.RemoveAtSwap(0, EAllowShrinking::No)
213     Записывает в Allocations->LastUsedTime значение FPlatformTime::Seconds()
214     Обновляет GFreePoolSizeBytes операцией -= с AllocSize
215     Ветка препроцессора — #if FASTPARTICLEALLOC_CHECKSIZE
216       Объявляет — FScopeLock Q(&GFastPoolSizeMapCriticalSection);
217       Вызывает GFastPoolSizeMap.Add(Result, AllocSize)
219     Возвращает Result
224 Ветка препроцессора — #if FASTPARTICLEALLOC_CHECKSIZE
225   Объявляет — FScopeLock S(&GFastPoolSizeMapCriticalSection);
226   Объявляет — void *Result = FMemory::Malloc(AllocSize);
227   Вызывает GFastPoolSizeMap.Add(Result, AllocSize)
228   Возвращает Result
229   Ветка препроцессора — #else
230     Возвращает FMemory::Malloc(AllocSize)
```

<a id="sym-1341904"></a>

## FastParticleSmallBlockFree

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 234 · function

```
void FastParticleSmallBlockFree(void * RawMemory,size_t AllocSize)
```

AST · строки 234–290

```
236 Ветка препроцессора — #if FASTPARTICLEALLOC_CHECKSIZE
238   Объявляет — FScopeLock S(&GFastPoolSizeMapCriticalSection);
239   Объявляет — int32* AllocatedSize = GFastPoolSizeMap.Find(RawMemory);
240   Вызывает GFastPoolSizeMap.Remove(RawMemory)
241   Вызывает check(AllocatedSize)
242   Если (AllocatedSize)
244     Вызывает check(*AllocatedSize == AllocSize)
248 Если (GEnableFastPools)
250   Объявляет — FScopeLock S(&GFastPoolsCriticalSection);
251   Объявляет — FFastPoolFreePool& Allocations = GFastPoolFreedAllocations.FindOrAdd(AllocSize);
252   Вызывает Allocations.FreeAllocations.Add(RawMemory)
253   Обновляет GFreePoolSizeBytes операцией += с AllocSize
255   Если ( GFreePoolSizeBytes > GMaxFreePoolSizeBytes )
258     Объявляет — FFastPoolFreePool* OldestPool = nullptr;
259     Объявляет — int32 OldestPoolAllocSize = 0;
260     Перебор — for ( auto& PoolItr : GFastPoolFreedAllocations )
262       Объявляет — FFastPoolFreePool& Pool = PoolItr.Value;
263       Если ( Pool.FreeAllocations.Num() )
265         Если ( OldestPool == nullptr )
267           Записывает в OldestPoolAllocSize значение PoolItr.Key
268           Записывает в OldestPool значение &Pool
270         Иначе
272           Если (OldestPool->LastUsedTime > Pool.LastUsedTime)
274             Записывает в OldestPoolAllocSize значение PoolItr.Key
275             Записывает в OldestPool значение &Pool
280     Вызывает check( OldestPool )
281     Вызывает check( OldestPoolAllocSize != 0 )
282     Объявляет — void* OldAllocation = OldestPool->FreeAllocations[0];
283     Вызывает OldestPool->FreeAllocations.RemoveAtSwap(0, EAllowShrinking::No)
284     Обновляет GFreePoolSizeBytes операцией -= с OldestPoolAllocSize
285     Вызывает FMemory::Free(OldAllocation)
287   Завершает вызов без значения
289 Вызывает FMemory::Free(RawMemory)
```

<a id="sym-1341905"></a>

## FastParticleSmallBlockAlloc

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 294 · function

```
void * FastParticleSmallBlockAlloc(size_t AllocSize)
```

Возвращает результат FMemory::Malloc с аргументами AllocSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает FMemory::Malloc(AllocSize)
```

<a id="sym-1341906"></a>

## FastParticleSmallBlockFree

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 299 · function

```
void FastParticleSmallBlockFree(void * RawMemory,size_t AllocSize)
```

Передаёт управление FMemory::Free с аргументами RawMemory. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает FMemory::Free(RawMemory)
```

<a id="sym-1341907"></a>

## FParticleDataContainer::Alloc

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 308 · function

```
void FParticleDataContainer::Alloc(int32 InParticleDataNumBytes,int32 InParticleIndicesNumShorts)
```

AST · строки 308–319

```
310 Вызывает check(InParticleDataNumBytes > 0 && ParticleIndicesNumShorts >= 0 && InParticleDataNumBytes % sizeof(uint16) == 0)
312 Записывает в ParticleDataNumBytes значение InParticleDataNumBytes
313 Записывает в ParticleIndicesNumShorts значение InParticleIndicesNumShorts
315 Записывает в MemBlockSize значение ParticleDataNumBytes + ParticleIndicesNumShorts * sizeof(uint16)
317 Записывает в ParticleData значение (uint8*)FastParticleSmallBlockAlloc(MemBlockSize)
318 Записывает в ParticleIndices значение (uint16*)(ParticleData + ParticleDataNumBytes)
```

<a id="sym-1341908"></a>

## FParticleDataContainer::Free

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 321 · function

```
void FParticleDataContainer::Free()
```

AST · строки 321–333

```
323 Если (ParticleData)
325   Вызывает check(MemBlockSize > 0)
326   Вызывает FastParticleSmallBlockFree(ParticleData, MemBlockSize)
328 Записывает в MemBlockSize значение 0
329 Записывает в ParticleDataNumBytes значение 0
330 Записывает в ParticleIndicesNumShorts значение 0
331 Записывает в ParticleData значение nullptr
332 Записывает в ParticleIndices значение nullptr
```

<a id="sym-1341909"></a>

## FParticleEmitterBuildInfo::FParticleEmitterBuildInfo

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 340 · function

```
FParticleEmitterBuildInfo::FParticleEmitterBuildInfo()
```

AST · строки 340–389

```
341 Инициализирует — : RequiredModule(NULL) , SpawnModule(NULL) , SpawnPerUnitModule(NULL) , MaxSize(1.0f, 1.0f) , SizeScaleBySpeed(FVector2D::ZeroVector) , MaxSizeScaleBySpeed(1.0f, 1.0f) , bEnableCollision(false) , CollisionResponse(EParticleCollisionResponse::Bounce) , CollisionMode(EParticleCollisionMode::SceneDepth) , CollisionRadiusScale(1.0f) , CollisionRadiusBias(0.0f) , CollisionRandomSpread(0.0f) , CollisionRandomDistribution(1.0f) , Friction(0.0f) , PointAttractorPosition(FVector::ZeroVector) , PointAttractorRadius(0.0f) , GlobalVectorFieldScale(0.0f) , GlobalVectorFieldTightness(-1) , LocalVectorField(NULL) , LocalVectorFieldTransform(FTransform::Identity) , LocalVectorFieldIntensity(0.0f) , LocalVectorFieldTightness(0.0f) , LocalVectorFieldMinInitialRotation(FVector::ZeroVector) , LocalVectorFieldMaxInitialRotation(FVector::ZeroVector) , LocalVectorFieldRotationRate(FVector::ZeroVector) , ConstantAcceleration(0.0f) , MaxLifetime(1.0f) , MaxRotationRate(1.0f) , EstimatedMaxActiveParticleCount(0) , ScreenAlignment(PSA_Square) , PivotOffset(-0.5,-0.5) , bLocalVectorFieldIgnoreComponentTransform(false) , bLocalVectorFieldTileX(false) , bLocalVectorFieldTileY(false) , bLocalVectorFieldTileZ(false) , bLocalVectorFieldUseFixDT(false) , bUseVelocityForMotionBlur(0) , bRemoveHMDRoll(0) , MinFacingCameraBlendDistance(0.0f) , MaxFacingCameraBlendDistance(0.0f)
382 Вызывает DragScale.InitializeWithConstant(1.0f)
383 Вызывает VectorFieldScale.InitializeWithConstant(1.0f)
384 Вызывает VectorFieldScaleOverLife.InitializeWithConstant(1.0f)
385 Ветка препроцессора — #if WITH_EDITOR
386   Вызывает DynamicColorScale.Initialize()
387   Вызывает DynamicAlphaScale.Initialize()
```

<a id="sym-1341910"></a>

## FParticleEmitterInstance::FParticleEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 398 · function

```
FParticleEmitterInstance::FParticleEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 398–449

```
398 Инициализирует — : SpriteTemplate(NULL) , Component(InComponent) , CurrentLODLevel(NULL) , CurrentLODLevelIndex(0) , TypeDataOffset(0) , TypeDataInstanceOffset(-1) , SubUVDataOffset(0) , DynamicParameterDataOffset(0) , LightDataOffset(0) , LightVolumetricScatteringIntensity(0) , OrbitModuleOffset(0) , CameraPayloadOffset(0) , PayloadOffset(0) , bEnabled(1) , bKillOnDeactivate(0) , bKillOnCompleted(0) , bHaltSpawning(0) , bHaltSpawningExternal(0) , bRequiresLoopNotification(0) , bIgnoreComponentScale(0) , bIsBeam(0) , bAxisLockEnabled(0) , bFakeBurstsWhenSpawningSupressed(0) , LockAxisFlags(EPAL_NONE) , SortMode(PSORTMODE_None) , ParticleData(NULL) , ParticleIndices(NULL) , InstanceData(NULL) , InstancePayloadSize(0) , ParticleSize(0) , ParticleStride(0) , ActiveParticles(0) , ParticleCounter(0) , MaxActiveParticles(0) , SpawnFraction(0.0f) , SecondsSinceCreation(0.0f) , EmitterTime(0.0f) , LoopCount(0) , IsRenderDataDirty(0) , EmitterDuration(0.0f) , TrianglesToRender(0) , MaxVertexIndex(0) , CurrentMaterial(NULL) #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , EventCount(0) , MaxEventCount(0) #endif //#if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , PositionOffsetThisTick(0) , PivotOffset(-0.5f,-0.5f)
448 Пустое тело функции.
```

<a id="sym-1341911"></a>

## FParticleEmitterInstance::~FParticleEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 452 · function

```
FParticleEmitterInstance::~FParticleEmitterInstance()
```

AST · строки 452–468

```
454 Цикл — for (int32 i = 0; i < HighQualityLights.Num(); ++i)
456   Объявляет — UPointLightComponent* PointLightComponent = HighQualityLights[i];
458   Вызывает PointLightComponent->Modify()
459   Вызывает PointLightComponent->DestroyComponent(false)
462 Вызывает HighQualityLights.Reset()
464 Вызывает FMemory::Free(ParticleData)
465 Вызывает FMemory::Free(ParticleIndices)
466 Вызывает FMemory::Free(InstanceData)
467 Вызывает BurstFired.Empty()
```

<a id="sym-1341912"></a>

## FParticleEmitterInstance::PreDestructorCall

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 471 · function

```
void FParticleEmitterInstance::PreDestructorCall()
```

AST · строки 471–476

```
474 Объявляет — int32 TotalMem = (MaxActiveParticles * ParticleStride) + (MaxActiveParticles * sizeof(uint16));
475 Вызывает DEC_DWORD_STAT_BY(STAT_GTParticleData, TotalMem)
```

<a id="sym-1341913"></a>

## FParticleEmitterInstance::InitParameters

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 479 · function

```
void FParticleEmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

AST · строки 479–485

```
481 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleEmitterInstance_InitParameters)
483 Записывает в SpriteTemplate значение InTemplate
484 Вызывает SetupEmitterDuration()
```

<a id="sym-1341914"></a>

## FParticleEmitterInstance::Init

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 490 · function

```
void FParticleEmitterInstance::Init()
```

AST · строки 490–679

```
492 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleEmitterInstance_Init)
494 Вызывает check(SpriteTemplate != nullptr)
497 Объявляет — UParticleLODLevel* HighLODLevel = SpriteTemplate->LODLevels[0];
500 Вызывает check(HighLODLevel->RequiredModule)
501 Записывает в CurrentMaterial значение HighLODLevel->RequiredModule->Material
504 Объявляет — bool bNeedsInit = (ParticleSize == 0);
506 Если (bNeedsInit)
508   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleEmitterInstance_InitSize)
511   Записывает в bRequiresLoopNotification значение SpriteTemplate->bRequiresLoopNotification
512   Записывает в bAxisLockEnabled значение SpriteTemplate->bAxisLockEnabled
513   Записывает в LockAxisFlags значение SpriteTemplate->LockAxisFlags
514   Записывает в DynamicParameterDataOffset значение SpriteTemplate->DynamicParameterDataOffset
515   Записывает в LightDataOffset значение SpriteTemplate->LightDataOffset
516   Записывает в LightVolumetricScatteringIntensity значение SpriteTemplate->LightVolumetricScatteringIntensity
517   Записывает в CameraPayloadOffset значение SpriteTemplate->CameraPayloadOffset
518   Записывает в ParticleSize значение SpriteTemplate->ParticleSize
519   Записывает в PivotOffset значение SpriteTemplate->PivotOffset
520   Записывает в TypeDataOffset значение SpriteTemplate->TypeDataOffset
521   Записывает в TypeDataInstanceOffset значение SpriteTemplate->TypeDataInstanceOffset
523   Если ((InstanceData == NULL) || (SpriteTemplate->ReqInstanceBytes > InstancePayloadSize))
525     Записывает в InstanceData значение (uint8*)(FMemory::Realloc(InstanceData, SpriteTemplate->ReqInstanceBytes))
526     Записывает в InstancePayloadSize значение SpriteTemplate->ReqInstanceBytes
529   Вызывает FMemory::Memzero(InstanceData, InstancePayloadSize)
531   Перебор — for (UParticleModule* ParticleModule : SpriteTemplate->ModulesNeedingInstanceData)
533     Вызывает check(ParticleModule)
534     Объявляет — uint8* PrepInstData = GetModuleInstanceData(ParticleModule);
535     Вызывает check(PrepInstData != nullptr)
536     Вызывает ParticleModule->PrepPerInstanceBlock(this, (void*)PrepInstData)
539   Перебор — for (UParticleModule* ParticleModule : SpriteTemplate->ModulesNeedingRandomSeedInstanceData)
541     Вызывает check(ParticleModule)
542     Объявляет — FParticleRandomSeedInstancePayload* SeedInstancePayload = GetModuleRandomSeedInstanceData(ParticleModule);
543     Вызывает check(SeedInstancePayload != nullptr)
544     Объявляет — FParticleRandomSeedInfo* RandomSeedInfo = ParticleModule->GetRandomSeedInfo();
545     Вызывает ParticleModule->PrepRandomSeedInstancePayload(this, SeedInstancePayload, RandomSeedInfo ? *RandomSeedInfo : FParticleRandomSeedInfo())
549   Записывает в PayloadOffset значение ParticleSize
552   Обновляет ParticleSize операцией += с RequiredBytes()
555   Записывает в ParticleSize значение Align(ParticleSize, 16)
558   Записывает в ParticleStride значение CalculateParticleStride(ParticleSize)
562 Вызывает SetMeshMaterials(SpriteTemplate->MeshMaterials)
565 Записывает в SpawnFraction значение 0
566 Записывает в SecondsSinceCreation значение 0
567 Записывает в EmitterTime значение 0
568 Записывает в ParticleCounter значение 0
570 Вызывает UpdateTransforms()
571 Записывает в Location значение Component.GetComponentTransform().GetLocation()
572 Записывает в OldLocation значение Location
574 Записывает в TrianglesToRender значение 0
575 Записывает в MaxVertexIndex значение 0
577 Если (ParticleData == NULL)
579   Записывает в MaxActiveParticles значение 0
580   Записывает в ActiveParticles значение 0
583 Вызывает ParticleBoundingBox.Init()
584 Если (HighLODLevel->RequiredModule->RandomImageChanges == 0)
586   Записывает в HighLODLevel->RequiredModule->RandomImageTime значение 1.0f
588 Иначе
590   Записывает в HighLODLevel->RequiredModule->RandomImageTime значение 0.99f / (HighLODLevel->RequiredModule->RandomImageChanges + 1)
594 Если (bNeedsInit && Component.IsGameWorld() == true && // Only presize if any particles will be spawned SpriteTemplate->QualityLevelSpawnRateScale > 0)
599   Если ((HighLODLevel->PeakActiveParticles > 0) || (SpriteTemplate->InitialAllocationCount > 0))
603     Если (SpriteTemplate->InitialAllocationCount > 0)
605       Вызывает Resize(FMath::Min( SpriteTemplate->InitialAllocationCount, 100 ))
607     Иначе
609       Вызывает Resize(FMath::Min( HighLODLevel->PeakActiveParticles, 100 ))
612   Иначе
615     Вызывает Resize(10)
619 Записывает в LoopCount значение 0
621 Если (bNeedsInit)
625   Записывает в bKillOnDeactivate значение HighLODLevel->RequiredModule->bKillOnDeactivate
626   Записывает в bKillOnCompleted значение HighLODLevel->RequiredModule->bKillOnCompleted
629   Записывает в SortMode значение HighLODLevel->RequiredModule->SortMode
632   Если (BurstFired.Num() < SpriteTemplate->LODLevels.Num())
634     Вызывает BurstFired.AddZeroed(SpriteTemplate->LODLevels.Num() - BurstFired.Num())
637   Цикл — for (int32 LODIndex = 0; LODIndex < SpriteTemplate->LODLevels.Num(); LODIndex++)
639     Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->LODLevels[LODIndex];
640     Вызывает check(LODLevel)
641     Объявляет — FLODBurstFired& LocalBurstFired = BurstFired[LODIndex];
642     Если (LocalBurstFired.Fired.Num() < LODLevel->SpawnModule->BurstList.Num())
644       Вызывает LocalBurstFired.Fired.AddZeroed(LODLevel->SpawnModule->BurstList.Num() - LocalBurstFired.Fired.Num())
649 Вызывает ResetBurstList()
651 Ветка препроцессора — #if WITH_EDITORONLY_DATA
653   Перебор — for (auto CurrModule : HighLODLevel->Modules)
655     Если (CurrModule->IsA(UParticleModuleSubUV::StaticClass()))
657       Объявляет — UParticleModuleSubUV* SubUVModule = (UParticleModuleSubUV*)CurrModule;
659       Если (SubUVModule->Animation)
661         Записывает в HighLODLevel->RequiredModule->AlphaThreshold значение SubUVModule->Animation->AlphaThreshold
662         Записывает в HighLODLevel->RequiredModule->BoundingMode значение SubUVModule->Animation->BoundingMode
663         Записывает в HighLODLevel->RequiredModule->OpacitySourceMode значение SubUVModule->Animation->OpacitySourceMode
664         Записывает в HighLODLevel->RequiredModule->CutoutTexture значение SubUVModule->Animation->SubUVTexture
666         Записывает в SubUVModule->Animation значение nullptr
668         Вызывает HighLODLevel->RequiredModule->CacheDerivedData()
669         Вызывает HighLODLevel->RequiredModule->InitBoundingGeometryBuffer()
676 Записывает в IsRenderDataDirty значение 1
678 Записывает в bEmitterIsDone значение false
```

<a id="sym-1341915"></a>

## FParticleEmitterInstance::UpdateTransforms

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 681 · function

```
void FParticleEmitterInstance::UpdateTransforms()
```

AST · строки 681–711

```
685 Вызывает check(SpriteTemplate != NULL)
687 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
688 Объявляет — FMatrix ComponentToWorld = Component.GetComponentToWorld().ToMatrixNoScale();
689 Объявляет — FMatrix EmitterToComponent = FRotationTranslationMatrix( LODLevel->RequiredModule->EmitterRotation, LODLevel->RequiredModule->EmitterOrigin );
694 Если (LODLevel->RequiredModule->bUseLocalSpace)
696   Записывает в EmitterToSimulation значение EmitterToComponent
697   Записывает в SimulationToWorld значение ComponentToWorld
698   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
699     Если (SimulationToWorld.ContainsNaN())
701       Вызывает logOrEnsureNanError(TEXT("FParticleEmitterInstance::UpdateTransforms() - SimulationToWorld contains NaN!"))
702       Записывает в SimulationToWorld значение FMatrix::Identity
706 Иначе
708   Записывает в EmitterToSimulation значение EmitterToComponent * ComponentToWorld
709   Записывает в SimulationToWorld значение FMatrix::Identity
```

<a id="sym-1341916"></a>

## FParticleEmitterInstance::Resize

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 720 · function

```
bool FParticleEmitterInstance::Resize(int32 NewMaxActiveParticles,bool bSetMaxActiveCount)
```

AST · строки 720–799

```
722 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleEmitterInstance_Resize)
724 Если (GEngine->MaxParticleResize > 0)
726   Если ((NewMaxActiveParticles < 0) || (NewMaxActiveParticles > GEngine->MaxParticleResize))
728     Если ((NewMaxActiveParticles < 0) || (NewMaxActiveParticles > GEngine->MaxParticleResizeWarn))
730       Вызывает UE_LOGF(LogParticles, Warning, "Emitter::Resize> Invalid NewMaxActive (%d) for Emitter in PSys %ls", NewMaxActiveParticles, Component.GetTemplate() ? *(Component.GetTemplate()->GetPathName()) : *(Component.GetName()))
736     Возвращает false
740 Если (NewMaxActiveParticles > MaxActiveParticles)
745   Ветка препроцессора — #if STATS
748     Объявляет — int32 OldMem = (MaxActiveParticles * ParticleStride) + (MaxActiveParticles * sizeof(uint16));
749     Объявляет — int32 NewMem = (NewMaxActiveParticles * ParticleStride) + (NewMaxActiveParticles * sizeof(uint16));
750     Вызывает DEC_DWORD_STAT_BY(STAT_GTParticleData, OldMem)
751     Вызывает INC_DWORD_STAT_BY(STAT_GTParticleData, NewMem)
756   Записывает в ParticleData значение (uint8*) FMemory::Realloc(ParticleData, ParticleStride * NewMaxActiveParticles)
757   Вызывает check(ParticleData)
760   Если (ParticleIndices == NULL)
763     Записывает в MaxActiveParticles значение 0
765   Записывает в ParticleIndices значение (uint16*) FMemory::Realloc(ParticleIndices, sizeof(uint16) * (NewMaxActiveParticles + 1))
769   Цикл — for (int32 i=MaxActiveParticles; i<NewMaxActiveParticles; i++)
771     Записывает в ParticleIndices[i] значение i
775   Записывает в MaxActiveParticles значение NewMaxActiveParticles
778 Ветка препроцессора — #if STATS
780   Объявляет — int32 WastedMem = ((MaxActiveParticles * ParticleStride) + (MaxActiveParticles * sizeof(uint16))) - ((ActiveParticles * ParticleStride) + (ActiveParticles * sizeof(uint16)));
783   Вызывает INC_DWORD_STAT_BY(STAT_DynamicEmitterGTMem_Waste,WastedMem)
788 Если (bSetMaxActiveCount)
790   Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetLODLevel(0);
791   Вызывает check(LODLevel)
792   Если (MaxActiveParticles > LODLevel->PeakActiveParticles)
794     Записывает в LODLevel->PeakActiveParticles значение MaxActiveParticles
798 Возвращает true
```

<a id="sym-1341917"></a>

## FParticleEmitterInstance::Tick

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 807 · function

```
void FParticleEmitterInstance::Tick(float DeltaTime,bool bSuppressSpawning)
```

AST · строки 807–871

```
809 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpriteTickTime)
811 Вызывает check(SpriteTemplate)
812 Вызывает check(SpriteTemplate->LODLevels.Num() > 0)
815 Объявляет — bool bFirstTime = (SecondsSinceCreation > 0.0f) ? false : true;
818 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
821 Объявляет — float EmitterDelay = Tick_EmitterTimeSetup(DeltaTime, LODLevel);
823 Если (bEnabled)
826   Вызывает KillParticles()
829   Вызывает ResetParticleParameters(DeltaTime)
832   Записывает в CurrentMaterial значение LODLevel->RequiredModule->Material
833   Вызывает Tick_ModuleUpdate(DeltaTime, LODLevel)
836   Записывает в SpawnFraction значение Tick_SpawnParticles(DeltaTime, LODLevel, bSuppressSpawning, bFirstTime)
839   Вызывает Tick_ModulePostUpdate(DeltaTime, LODLevel)
841   Если (ActiveParticles > 0)
844     Вызывает UpdateOrbitData(DeltaTime)
846     Вызывает UpdateBoundingBox(DeltaTime)
849   Вызывает Tick_ModuleFinalUpdate(DeltaTime, LODLevel)
851   Вызывает CheckEmitterFinished()
854   Записывает в IsRenderDataDirty значение 1
856 Иначе
858   Вызывает FakeBursts()
862 Обновляет EmitterTime операцией += с EmitterDelay
865 Записывает в LastDeltaTime значение DeltaTime
868 Записывает в PositionOffsetThisTick значение FVector::ZeroVector
870 Вызывает INC_DWORD_STAT_BY(STAT_SpriteParticles, ActiveParticles)
```

<a id="sym-1341918"></a>

## FParticleEmitterInstance::CheckEmitterFinished

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 881 · function

```
void FParticleEmitterInstance::CheckEmitterFinished()
```

AST · строки 881–914

```
884 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
888 Если (this->ActiveParticles == 0)
890   Объявляет — UParticleModuleSpawn *SpawnModule = LODLevel->SpawnModule;
891   Вызывает check(SpawnModule)
893   Объявляет — FParticleBurst *LastBurst = nullptr;
894   Если (SpawnModule->BurstList.Num())
896     Записывает в LastBurst значение &SpawnModule->BurstList.Last()
899   Если (!LastBurst || LastBurst->Time < this->EmitterTime)
901     Объявляет — const UParticleModuleRequired* RequiredModule = LODLevel->RequiredModule;
902     Вызывает check(RequiredModule)
904     Если (HasCompleted() || (SpawnModule->GetMaximumSpawnRate() == 0 && RequiredModule->EmitterDuration == 0 && RequiredModule->EmitterLoops == 0) )
910       Записывает в bEmitterIsDone значение true
```

<a id="sym-1341919"></a>

## FParticleEmitterInstance::Tick_EmitterTimeSetup

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 925 · function

```
float FParticleEmitterInstance::Tick_EmitterTimeSetup(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 925–1024

```
928 Если (Component.GetJustRegistered())
930   Записывает в Location значение Component.GetComponentTransform().GetLocation()
931   Записывает в OldLocation значение Location
933 Иначе
936   Записывает в OldLocation значение Location
937   Записывает в Location значение Component.GetComponentTransform().GetLocation()
940 Вызывает UpdateTransforms()
941 Обновляет SecondsSinceCreation операцией += с DeltaTime
944 Объявляет — bool bLooped = false;
945 Если (InCurrentLODLevel->RequiredModule->bUseLegacyEmitterTime == false)
947   Обновляет EmitterTime операцией += с DeltaTime
948   Записывает в bLooped значение (EmitterDuration > 0.0f) && (EmitterTime >= EmitterDuration)
950 Иначе
952   Записывает в EmitterTime значение SecondsSinceCreation
953   Если (EmitterDuration > UE_KINDA_SMALL_NUMBER)
955     Записывает в EmitterTime значение FMath::Fmod(SecondsSinceCreation, EmitterDuration)
956     Записывает в bLooped значение ((SecondsSinceCreation - (EmitterDuration * LoopCount)) >= EmitterDuration)
961 Объявляет — float EmitterDelay = CurrentDelay;
964 Если (bLooped)
966   Операция — LoopCount++
967   Вызывает ResetBurstList()
968   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
970     Если (EventCount > MaxEventCount)
972       Записывает в MaxEventCount значение EventCount
974     Записывает в EventCount значение 0
977   Если (InCurrentLODLevel->RequiredModule->bUseLegacyEmitterTime == false)
979     Обновляет EmitterTime операцией -= с EmitterDuration
982   Если ((InCurrentLODLevel->RequiredModule->bDurationRecalcEachLoop == true) || ((InCurrentLODLevel->RequiredModule->bDelayFirstLoopOnly == true) && (LoopCount == 1)) )
986     Вызывает SetupEmitterDuration()
989   Если (bRequiresLoopNotification == true)
991     Цикл — for (int32 ModuleIdx = -3; ModuleIdx < InCurrentLODLevel->Modules.Num(); ModuleIdx++)
993       Объявляет — int32 ModuleFetchIdx;
994       Выбор ветви — switch (ModuleIdx)
996         Ветка -3
996           Записывает в ModuleFetchIdx значение INDEX_REQUIREDMODULE
996           Выходит из ближайшего цикла или switch — break;
997         Ветка -2
997           Записывает в ModuleFetchIdx значение INDEX_SPAWNMODULE
997           Выходит из ближайшего цикла или switch — break;
998         Ветка -1
998           Записывает в ModuleFetchIdx значение INDEX_TYPEDATAMODULE
998           Выходит из ближайшего цикла или switch — break;
999         Ветка default
999           Записывает в ModuleFetchIdx значение ModuleIdx
999           Выходит из ближайшего цикла или switch — break;
1002       Объявляет — UParticleModule* Module = InCurrentLODLevel->GetModuleAtIndex(ModuleFetchIdx);
1003       Если (Module != NULL)
1005         Если (Module->RequiresLoopingNotification() == true)
1007           Вызывает Module->EmitterLoopingNotify(this)
1015 Если ((InCurrentLODLevel->RequiredModule->bDelayFirstLoopOnly == true) && (LoopCount > 0))
1017   Записывает в EmitterDelay значение 0
1021 Обновляет EmitterTime операцией -= с EmitterDelay
1023 Возвращает EmitterDelay
```

<a id="sym-1341920"></a>

## FParticleEmitterInstance::Tick_SpawnParticles

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1036 · function

```
float FParticleEmitterInstance::Tick_SpawnParticles(float DeltaTime,UParticleLODLevel * InCurrentLODLevel,bool bSuppressSpawning,bool bFirstTime)
```

AST · строки 1036–1057

```
1038 Если (!bHaltSpawning && !bHaltSpawningExternal && !bSuppressSpawning && (EmitterTime >= 0.0f))
1042   Если ((InCurrentLODLevel->RequiredModule->EmitterLoops == 0) || (LoopCount < InCurrentLODLevel->RequiredModule->EmitterLoops) || (SecondsSinceCreation < (EmitterDuration * InCurrentLODLevel->RequiredModule->EmitterLoops)) || bFirstTime)
1047     Записывает в bFirstTime значение false
1048     Записывает в SpawnFraction значение Spawn(DeltaTime)
1051 Иначе
1051   Если (bFakeBurstsWhenSpawningSupressed)
1053     Вызывает FakeBursts()
1056 Возвращает SpawnFraction
```

<a id="sym-1341921"></a>

## FParticleEmitterInstance::Tick_ModuleUpdate

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1065 · function

```
void FParticleEmitterInstance::Tick_ModuleUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 1065–1077

```
1067 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1068 Вызывает check(HighestLODLevel)
1069 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < InCurrentLODLevel->UpdateModules.Num(); ModuleIndex++)
1071   Объявляет — UParticleModule* CurrentModule = InCurrentLODLevel->UpdateModules[ModuleIndex];
1072   Если (CurrentModule && CurrentModule->bEnabled && CurrentModule->bUpdateModule)
1074     Вызывает CurrentModule->Update({ *this, (int32)GetModuleDataOffset(HighestLODLevel->UpdateModules[ModuleIndex]), DeltaTime })
```

<a id="sym-1341922"></a>

## FParticleEmitterInstance::Tick_ModulePostUpdate

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1085 · function

```
void FParticleEmitterInstance::Tick_ModulePostUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 1085–1092

```
1088 Если (InCurrentLODLevel->TypeDataModule)
1090   Вызывает InCurrentLODLevel->TypeDataModule->Update({ *this, TypeDataOffset, DeltaTime })
```

<a id="sym-1341923"></a>

## FParticleEmitterInstance::Tick_ModuleFinalUpdate

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1100 · function

```
void FParticleEmitterInstance::Tick_ModuleFinalUpdate(float DeltaTime,UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 1100–1118

```
1102 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1103 Вызывает check(HighestLODLevel)
1104 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < InCurrentLODLevel->UpdateModules.Num(); ModuleIndex++)
1106   Объявляет — UParticleModule* CurrentModule = InCurrentLODLevel->UpdateModules[ModuleIndex];
1107   Если (CurrentModule && CurrentModule->bEnabled && CurrentModule->bFinalUpdateModule)
1109     Вызывает CurrentModule->FinalUpdate({ *this, (int32)GetModuleDataOffset(HighestLODLevel->UpdateModules[ModuleIndex]), DeltaTime })
1114 Если (InCurrentLODLevel->TypeDataModule && InCurrentLODLevel->TypeDataModule->bEnabled && InCurrentLODLevel->TypeDataModule->bFinalUpdateModule)
1116   Вызывает InCurrentLODLevel->TypeDataModule->FinalUpdate({ *this, (int32)GetModuleDataOffset(HighestLODLevel->TypeDataModule), DeltaTime })
```

<a id="sym-1341924"></a>

## FParticleEmitterInstance::SetCurrentLODIndex

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1126 · function

```
void FParticleEmitterInstance::SetCurrentLODIndex(int32 InLODIndex,bool bInFullyProcess)
```

AST · строки 1126–1194

```
1128 Если (SpriteTemplate != NULL)
1130   Записывает в CurrentLODLevelIndex значение InLODIndex
1132   Если (SpriteTemplate->LODLevels.Num() > CurrentLODLevelIndex)
1134     Записывает в CurrentLODLevel значение SpriteTemplate->LODLevels[CurrentLODLevelIndex]
1137   Иначе
1139     Записывает в CurrentLODLevelIndex значение 0
1140     Записывает в CurrentLODLevel значение SpriteTemplate->LODLevels[CurrentLODLevelIndex]
1142   Записывает в EmitterDuration значение EmitterDurations[CurrentLODLevelIndex]
1144   Вызывает check(CurrentLODLevel)
1145   Вызывает check(CurrentLODLevel->RequiredModule)
1147   Если (bInFullyProcess == true)
1149     Записывает в bKillOnCompleted значение CurrentLODLevel->RequiredModule->bKillOnCompleted
1150     Записывает в bKillOnDeactivate значение CurrentLODLevel->RequiredModule->bKillOnDeactivate
1153     Объявляет — UParticleModuleSpawn* SpawnModule = CurrentLODLevel->SpawnModule;
1154     Объявляет — FLODBurstFired* LocalBurstFired = NULL;
1156     Если (CurrentLODLevelIndex + 1 > BurstFired.Num())
1159       Вызывает BurstFired.AddZeroed(CurrentLODLevelIndex - BurstFired.Num() + 1)
1161     Записывает в LocalBurstFired значение &(BurstFired[CurrentLODLevelIndex])
1163     Если (LocalBurstFired->Fired.Num() < SpawnModule->BurstList.Num())
1165       Вызывает LocalBurstFired->Fired.AddZeroed(SpawnModule->BurstList.Num() - LocalBurstFired->Fired.Num())
1168     Цикл — for (int32 BurstIndex = 0; BurstIndex < SpawnModule->BurstList.Num(); BurstIndex++)
1170       Если (CurrentLODLevel->RequiredModule->EmitterDelay + SpawnModule->BurstList[BurstIndex].Time < EmitterTime)
1172         Записывает в LocalBurstFired->Fired[BurstIndex] значение true
1177   Если ((Component.IsGameWorld() == true) && (CurrentLODLevel->bEnabled == false))
1180     Вызывает KillParticlesForced()
1183 Иначе
1188   Ветка препроцессора — #if defined(_PSYSCOMP_DEBUG_INVALID_EMITTER_INSTANCE_TEMPLATES_)
1190     Вызывает UE_LOGF(LogParticles, Warning, "Template of emitter instance %d (%ls) a ParticleSystemComponent (%ls) was NULL: %ls", i, *GetName(), *Template->GetName(), *this->GetFullName())
```

<a id="sym-1341925"></a>

## FParticleEmitterInstance::Rewind

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1199 · function

```
void FParticleEmitterInstance::Rewind()
```

AST · строки 1199–1214

```
1201 Если (Component.HasWorld())
1203   Вызывает UE_LOGF(LogParticles,Verbose, "FParticleEmitterInstance::Rewind @ %fs %ls", Component.GetWorldTimeSeconds(), (SpriteTemplate != NULL && SpriteTemplate->GetOuter() != NULL) ? *SpriteTemplate->GetOuter()->GetName() : TEXT("NULL"))
1208 Записывает в SecondsSinceCreation значение 0
1209 Записывает в EmitterTime значение 0
1210 Записывает в LoopCount значение 0
1211 Записывает в ParticleCounter значение 0
1212 Записывает в bEnabled значение 1
1213 Вызывает ResetBurstList()
```

<a id="sym-1341926"></a>

## FParticleEmitterInstance::GetBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1221 · function

```
FBox FParticleEmitterInstance::GetBoundingBox()
```

AST · строки 1221–1224

```
1223 Возвращает ParticleBoundingBox
```

<a id="sym-1341927"></a>

## FParticleEmitterInstance::GetOrbitPayloadOffset

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1226 · function

```
int32 FParticleEmitterInstance::GetOrbitPayloadOffset()
```

AST · строки 1226–1247

```
1228 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1230 Объявляет — int32 OrbitOffsetValue = -1;
1231 Если (LODLevel->OrbitModules.Num() > 0)
1233   Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1234   Вызывает check(HighestLODLevel)
1236   Объявляет — UParticleModuleOrbit* OrbitModule = HighestLODLevel->OrbitModules[LODLevel->OrbitModules.Num() - 1];
1237   Если (OrbitModule)
1239     Объявляет — uint32* OrbitOffsetIndex = SpriteTemplate->ModuleOffsetMap.Find(OrbitModule);
1240     Если (OrbitOffsetIndex)
1242       Записывает в OrbitOffsetValue значение *OrbitOffsetIndex
1246 Возвращает OrbitOffsetValue
```

<a id="sym-1341928"></a>

## FParticleEmitterInstance::GetParticleLocationWithOrbitOffset

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1249 · function

```
FVector FParticleEmitterInstance::GetParticleLocationWithOrbitOffset(FBaseParticle * Particle)
```

AST · строки 1249–1263

```
1251 Объявляет — int32 OrbitOffsetValue = GetOrbitPayloadOffset();
1252 Если (OrbitOffsetValue == -1)
1254   Возвращает Particle->Location
1256 Иначе
1258   Объявляет — int32 CurrentOffset = OrbitOffsetValue;
1259   Объявляет — const uint8* ParticleBase = (const uint8*)Particle;
1260   Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
1261   Возвращает Particle->Location + FVector(OrbitPayload.Offset)
```

<a id="sym-1341929"></a>

## FParticleEmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1270 · function

```
void FParticleEmitterInstance::UpdateBoundingBox(float DeltaTime)
```

AST · строки 1270–1411

```
1272 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleUpdateBounds)
1274 Объявляет — const UParticleSystem* Template = Component.GetTemplate();
1275 Объявляет — bool bUpdateBox = ((Component.GetIsWarmingUp() == false) && (Template != NULL) && (Template->bUseFixedRelativeBoundingBox == false));
1278 Объявляет — FVector Scale = Component.GetComponentTransform().GetScale3D();
1280 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1282 Объявляет — FVector NewLocation;
1283 Объявляет — float NewRotation;
1284 Если (bUpdateBox)
1286   Вызывает ParticleBoundingBox.Init()
1288 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1289 Вызывает check(HighestLODLevel)
1291 Объявляет — FVector ParticlePivotOffset(-0.5f,-0.5f,0.0f);
1292 Если ( bUpdateBox )
1294   Объявляет — uint32 NumModules = HighestLODLevel->Modules.Num();
1295   Цикл — for( uint32 i = 0; i < NumModules; ++i )
1297     Объявляет — UParticleModulePivotOffset* Module = Cast<UParticleModulePivotOffset>(HighestLODLevel->Modules[i]);
1298     Если ( Module )
1300       Объявляет — FVector2D PivotOff = Module->PivotOffset;
1301       Обновляет ParticlePivotOffset операцией += с FVector(PivotOff.X, PivotOff.Y, 0.0f)
1302       Выходит из ближайшего цикла или switch — break;
1308 Объявляет — int32 OrbitOffsetValue = GetOrbitPayloadOffset();
1311 Объявляет — FVector MinVal(HALF_WORLD_MAX);
1312 Объявляет — FVector MaxVal(-HALF_WORLD_MAX);
1314 Объявляет — const bool bUseLocalSpace = LODLevel->RequiredModule->bUseLocalSpace;
1316 Объявляет — const FMatrix ComponentToWorld = bUseLocalSpace ? Component.GetComponentToWorld().ToMatrixWithScale() : FMatrix::Identity;
1320 Объявляет — bool bSkipDoubleSpawnUpdate = !SpriteTemplate->bUseLegacySpawningBehavior;
1321 Цикл — for (int32 i=0; i<ActiveParticles; i++)
1323   Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
1327   Записывает в Particle.OldLocation значение Particle.Location
1329   Объявляет — bool bJustSpawned = (Particle.Flags & STATE_Particle_JustSpawned) != 0;
1330   Обновляет Particle.Flags операцией &= с ~STATE_Particle_JustSpawned
1333   Объявляет — bool bSkipUpdate = bJustSpawned && bSkipDoubleSpawnUpdate;
1335   Если ((Particle.Flags & STATE_Particle_Freeze) == 0 && !bSkipUpdate)
1337     Если ((Particle.Flags & STATE_Particle_FreezeTranslation) == 0)
1339       Записывает в NewLocation значение Particle.Location + FVector(DeltaTime * Particle.Velocity)
1341     Иначе
1343       Записывает в NewLocation значение Particle.Location
1345     Если ((Particle.Flags & STATE_Particle_FreezeRotation) == 0)
1347       Записывает в NewRotation значение (DeltaTime * Particle.RotationRate) + Particle.Rotation
1349     Иначе
1351       Записывает в NewRotation значение Particle.Rotation
1354   Иначе
1356     Записывает в NewLocation значение Particle.Location
1357     Записывает в NewRotation значение Particle.Rotation
1360   Объявляет — FVector::FReal LocalMax(0.0f);
1362   Если (bUpdateBox)
1364     Если (OrbitOffsetValue == -1)
1366       Записывает в LocalMax значение (FVector(Particle.Size) * Scale).GetAbsMax()
1368     Иначе
1370       Объявляет — int32 CurrentOffset = OrbitOffsetValue;
1371       Объявляет — const uint8* ParticleBase = (const uint8*)&Particle;
1372       Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
1373       Записывает в LocalMax значение OrbitPayload.Offset.GetAbsMax()
1376     Обновляет LocalMax операцией += с (FVector(Particle.Size) * ParticlePivotOffset).GetAbsMax()
1379   Обновляет NewLocation операцией += с PositionOffsetThisTick
1380   Обновляет Particle.OldLocation операцией += с PositionOffsetThisTick
1382   Записывает в Particle.Location значение NewLocation
1383   Записывает в Particle.Rotation значение FMath::Fmod(NewRotation, 2.f*(float)UE_PI)
1385   Если (bUpdateBox)
1387     Объявляет — FVector PositionForBounds = NewLocation;
1389     Если (bUseLocalSpace)
1392       Записывает в PositionForBounds значение ComponentToWorld.TransformPosition(NewLocation)
1397     Записывает в MinVal[0] значение FMath::Min(MinVal[0], PositionForBounds.X - LocalMax)
1398     Записывает в MaxVal[0] значение FMath::Max(MaxVal[0], PositionForBounds.X + LocalMax)
1399     Записывает в MinVal[1] значение FMath::Min(MinVal[1], PositionForBounds.Y - LocalMax)
1400     Записывает в MaxVal[1] значение FMath::Max(MaxVal[1], PositionForBounds.Y + LocalMax)
1401     Записывает в MinVal[2] значение FMath::Min(MinVal[2], PositionForBounds.Z - LocalMax)
1402     Записывает в MaxVal[2] значение FMath::Max(MaxVal[2], PositionForBounds.Z + LocalMax)
1406 Если (bUpdateBox)
1408   Записывает в ParticleBoundingBox значение FBox(MinVal, MaxVal)
```

<a id="sym-1341930"></a>

## FParticleEmitterInstance::ForceUpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1416 · function

```
void FParticleEmitterInstance::ForceUpdateBoundingBox()
```

AST · строки 1416–1479

```
1420 Объявляет — FVector Scale = Component.GetComponentTransform().GetScale3D();
1422 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1423 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1424 Вызывает check(HighestLODLevel)
1426 Вызывает ParticleBoundingBox.Init()
1429 Объявляет — int32 OrbitOffsetValue = GetOrbitPayloadOffset();
1431 Объявляет — const bool bUseLocalSpace = LODLevel->RequiredModule->bUseLocalSpace;
1433 Объявляет — const FMatrix ComponentToWorld = bUseLocalSpace ? Component.GetComponentToWorld().ToMatrixWithScale() : FMatrix::Identity;
1438 Объявляет — FVector MinVal(HALF_WORLD_MAX);
1439 Объявляет — FVector MaxVal(-HALF_WORLD_MAX);
1441 Цикл — for (int32 i=0; i<ActiveParticles; i++)
1443   Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
1445   Объявляет — FVector::FReal LocalMax(0.0f);
1447   Если (OrbitOffsetValue == -1)
1449     Записывает в LocalMax значение (FVector(Particle.Size) * Scale).GetAbsMax()
1451   Иначе
1453     Объявляет — int32 CurrentOffset = OrbitOffsetValue;
1454     Объявляет — const uint8* ParticleBase = (const uint8*)&Particle;
1455     Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
1456     Записывает в LocalMax значение OrbitPayload.Offset.GetAbsMax()
1459   Объявляет — FVector PositionForBounds = Particle.Location;
1461   Если (bUseLocalSpace)
1464     Записывает в PositionForBounds значение ComponentToWorld.TransformPosition(Particle.Location)
1469   Записывает в MinVal[0] значение FMath::Min(MinVal[0], PositionForBounds.X - LocalMax)
1470   Записывает в MaxVal[0] значение FMath::Max(MaxVal[0], PositionForBounds.X + LocalMax)
1471   Записывает в MinVal[1] значение FMath::Min(MinVal[1], PositionForBounds.Y - LocalMax)
1472   Записывает в MaxVal[1] значение FMath::Max(MaxVal[1], PositionForBounds.Y + LocalMax)
1473   Записывает в MinVal[2] значение FMath::Min(MinVal[2], PositionForBounds.Z - LocalMax)
1474   Записывает в MaxVal[2] значение FMath::Max(MaxVal[2], PositionForBounds.Z + LocalMax)
1477 Записывает в ParticleBoundingBox значение FBox(MinVal, MaxVal)
```

<a id="sym-1341931"></a>

## FParticleEmitterInstance::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1486 · function

```
uint32 FParticleEmitterInstance::RequiredBytes()
```

AST · строки 1486–1528

```
1489 Объявляет — uint32 uiBytes = 0;
1490 Объявляет — bool bHasSubUV = false;
1491 Цикл — for (int32 LODIndex = 0; (LODIndex < SpriteTemplate->LODLevels.Num()) && !bHasSubUV; LODIndex++)
1494   Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetLODLevel(LODIndex);
1496   Если (LODLevel)
1498     Объявляет — EParticleSubUVInterpMethod InterpolationMethod = (EParticleSubUVInterpMethod)LODLevel->RequiredModule->InterpolationMethod;
1499     Если (LODIndex > 0)
1501       Если ((InterpolationMethod != PSUVIM_None) && (bHasSubUV == false))
1503         Вызывает UE_LOGF(LogParticles, Warning, "Emitter w/ mismatched SubUV settings: %ls", Component.GetTemplate() ? *(Component.GetTemplate()->GetPathName()) : *(Component.GetPathName()))
1507       Если ((InterpolationMethod == PSUVIM_None) && (bHasSubUV == true))
1509         Вызывает UE_LOGF(LogParticles, Warning, "Emitter w/ mismatched SubUV settings: %ls", Component.GetTemplate() ? *(Component.GetTemplate()->GetPathName()) : *(Component.GetPathName()))
1514     Если (InterpolationMethod != PSUVIM_None)
1516       Записывает в bHasSubUV значение true
1521 Если (bHasSubUV)
1523   Записывает в SubUVDataOffset значение PayloadOffset
1524   Записывает в uiBytes значение sizeof(FFullSubUVPayload)
1527 Возвращает uiBytes
```

<a id="sym-1341932"></a>

## FParticleEmitterInstance::GetModuleDataOffset

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1530 · function

```
uint32 FParticleEmitterInstance::GetModuleDataOffset(UParticleModule * Module)
```

AST · строки 1530–1536

```
1532 Вызывает check(SpriteTemplate)
1534 Объявляет — uint32* Offset = SpriteTemplate->ModuleOffsetMap.Find(Module);
1535 Возвращает (Offset != nullptr) ? *Offset : 0
```

<a id="sym-1341933"></a>

## FParticleEmitterInstance::GetModuleInstanceData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1538 · function

```
uint8 * FParticleEmitterInstance::GetModuleInstanceData(UParticleModule * Module)
```

AST · строки 1538–1551

```
1541 Если (InstanceData)
1543   Объявляет — uint32* Offset = SpriteTemplate->ModuleInstanceOffsetMap.Find(Module);
1544   Если (Offset)
1546     Вызывает check(*Offset < (uint32)InstancePayloadSize)
1547     Возвращает &(InstanceData[*Offset])
1550 Возвращает NULL
```

<a id="sym-1341934"></a>

## FParticleEmitterInstance::GetModuleRandomSeedInstanceData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1554 · function

```
FParticleRandomSeedInstancePayload * FParticleEmitterInstance::GetModuleRandomSeedInstanceData(UParticleModule * Module)
```

AST · строки 1554–1567

```
1557 Если (InstanceData)
1559   Объявляет — uint32* Offset = SpriteTemplate->ModuleRandomSeedInstanceOffsetMap.Find(Module);
1560   Если (Offset)
1562     Вызывает check(*Offset < (uint32)InstancePayloadSize)
1563     Возвращает (FParticleRandomSeedInstancePayload*)&(InstanceData[*Offset])
1566 Возвращает NULL
```

<a id="sym-1341935"></a>

## FParticleEmitterInstance::GetTypeDataModuleInstanceData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1574 · function

```
uint8 * FParticleEmitterInstance::GetTypeDataModuleInstanceData()
```

AST · строки 1574–1581

```
1576 Если (InstanceData && (TypeDataInstanceOffset != -1))
1578   Возвращает &(InstanceData[TypeDataInstanceOffset])
1580 Возвращает NULL
```

<a id="sym-1341936"></a>

## FParticleEmitterInstance::CalculateParticleStride

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1590 · function

```
uint32 FParticleEmitterInstance::CalculateParticleStride(uint32 InParticleSize)
```

AST · строки 1590–1593

```
1592 Возвращает InParticleSize
```

<a id="sym-1341937"></a>

## FParticleEmitterInstance::ResetBurstList

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1598 · function

```
void FParticleEmitterInstance::ResetBurstList()
```

AST · строки 1598–1610

```
1602 Цикл — for (int32 BurstIndex = 0; BurstIndex < BurstFired.Num(); BurstIndex++)
1604   Объявляет — FLODBurstFired& CurrBurstFired = BurstFired[BurstIndex];
1605   Цикл — for (int32 FiredIndex = 0; FiredIndex < CurrBurstFired.Fired.Num(); FiredIndex++)
1607     Записывает в CurrBurstFired.Fired[FiredIndex] значение false
```

<a id="sym-1341938"></a>

## FParticleEmitterInstance::GetCurrentBurstRateOffset

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1620 · function

```
float FParticleEmitterInstance::GetCurrentBurstRateOffset(float & DeltaTime,int32 & Burst)
```

AST · строки 1620–1670

```
1622 Объявляет — float SpawnRateInc = 0.0f;
1625 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1626 Если (LODLevel->SpawnModule->BurstList.Num() > 0)
1628   Объявляет — FRandomStream& RandomStream = LODLevel->SpawnModule->GetRandomStream({*this});
1631   Цикл — for (int32 BurstIdx = 0; BurstIdx < LODLevel->SpawnModule->BurstList.Num(); BurstIdx++)
1633     Объявляет — FParticleBurst* BurstEntry = &(LODLevel->SpawnModule->BurstList[BurstIdx]);
1635     Если (BurstEntry && LODLevel->Level < BurstFired.Num())
1637       Объявляет — FLODBurstFired& LocalBurstFired = BurstFired[LODLevel->Level];
1638       Если (BurstIdx < LocalBurstFired.Fired.Num())
1640         Если (LocalBurstFired.Fired[BurstIdx] == false)
1643           Если (EmitterTime >= BurstEntry->Time)
1646             Если (DeltaTime < 0.00001f)
1648               Записывает в DeltaTime значение 0.00001f
1651             Объявляет — int32 Count = BurstEntry->Count;
1652             Если (BurstEntry->CountLow > -1)
1654               Записывает в Count значение RandomStream.RandRange(BurstEntry->CountLow, BurstEntry->Count)
1657             Объявляет — float Scale = LODLevel->SpawnModule->BurstScale.GetValue(EmitterTime, Component.GetDistributionData());
1658             Записывает в Count значение FMath::CeilToInt(Count * Scale)
1659             Обновляет SpawnRateInc операцией += с Count / DeltaTime
1660             Обновляет Burst операцией += с Count
1661             Записывает в LocalBurstFired.Fired[BurstIdx] значение true
1669 Возвращает SpawnRateInc
```

<a id="sym-1341939"></a>

## FParticleEmitterInstance::ResetParticleParameters

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1675 · function

```
void FParticleEmitterInstance::ResetParticleParameters(float DeltaTime)
```

AST · строки 1675–1730

```
1677 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1678 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1679 Вызывает check(HighestLODLevel)
1682 Объявляет — TArray<int32, TInlineAllocator<8>> OrbitOffsets;
1683 Объявляет — int32 OrbitCount = LODLevel->OrbitModules.Num();
1684 Цикл — for (int32 OrbitIndex = 0; OrbitIndex < OrbitCount; OrbitIndex++)
1686   Объявляет — UParticleModuleOrbit* OrbitModule = HighestLODLevel->OrbitModules[OrbitIndex];
1687   Если (OrbitModule)
1689     Объявляет — uint32* OrbitOffset = SpriteTemplate->ModuleOffsetMap.Find(OrbitModule);
1690     Если (OrbitOffset)
1692       Вызывает OrbitOffsets.Add(*OrbitOffset)
1697 Объявляет — bool bSkipDoubleSpawnUpdate = !SpriteTemplate->bUseLegacySpawningBehavior;
1698 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < ActiveParticles; ParticleIndex++)
1700   Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[ParticleIndex])
1701   Записывает в Particle.Velocity значение Particle.BaseVelocity
1702   Записывает в Particle.Size значение GetParticleBaseSize(Particle)
1703   Записывает в Particle.RotationRate значение Particle.BaseRotationRate
1704   Записывает в Particle.Color значение Particle.BaseColor
1706   Объявляет — bool bJustSpawned = (Particle.Flags & STATE_Particle_JustSpawned) != 0;
1709   Объявляет — bool bSkipUpdate = bJustSpawned && bSkipDoubleSpawnUpdate;
1711   Обновляет Particle.RelativeTime операцией += с bSkipUpdate ? 0.0f : Particle.OneOverMaxLifetime * DeltaTime
1713   Если (CameraPayloadOffset > 0)
1715     Объявляет — int32 CurrentOffset = CameraPayloadOffset;
1716     Объявляет — const uint8* ParticleBase = (const uint8*)&Particle;
1717     Вызывает PARTICLE_ELEMENT(FCameraOffsetParticlePayload, CameraOffsetPayload)
1718     Записывает в CameraOffsetPayload.Offset значение CameraOffsetPayload.BaseOffset
1720   Цикл — for (int32 OrbitIndex = 0; OrbitIndex < OrbitOffsets.Num(); OrbitIndex++)
1722     Объявляет — int32 CurrentOffset = OrbitOffsets[OrbitIndex];
1723     Объявляет — const uint8* ParticleBase = (const uint8*)&Particle;
1724     Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
1725     Записывает в OrbitPayload.PreviousOffset значение OrbitPayload.Offset
1726     Записывает в OrbitPayload.Offset значение OrbitPayload.BaseOffset
1727     Записывает в OrbitPayload.RotationRate значение OrbitPayload.BaseRotationRate
```

<a id="sym-1341940"></a>

## FParticleEmitterInstance::CalculateOrbitOffset

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1735 · function

```
void FParticleEmitterInstance::CalculateOrbitOffset(FOrbitChainModuleInstancePayload & Payload,FVector & AccumOffset,FVector & AccumRotation,FVector & AccumRotationRate,float DeltaTime,FVector & Result,FMatrix & RotationMat)
```

AST · строки 1735–1766

```
1739 Обновляет AccumRotation операцией += с AccumRotationRate * DeltaTime
1740 Записывает в Payload.Rotation значение FVector3f(AccumRotation)
1741 Если (AccumRotation.IsNearlyZero() == false)
1743   Объявляет — FVector RotRot = RotationMat.TransformVector(AccumRotation);
1744   Объявляет — FVector ScaledRotation = RotRot * 360.0f;
1745   Объявляет — FRotator Rotator = FRotator::MakeFromEuler(ScaledRotation);
1746   Объявляет — FMatrix RotMat = FRotationMatrix(Rotator);
1748   Обновляет RotationMat операцией *= с RotMat
1750   Записывает в Result значение RotationMat.TransformPosition(AccumOffset)
1752 Иначе
1754   Записывает в Result значение AccumOffset
1757 Записывает в AccumOffset.X значение 0.0f
1757 Операция — ;
1758 Записывает в AccumOffset.Y значение 0.0f
1758 Операция — ;
1759 Записывает в AccumOffset.Z значение 0.0f
1759 Операция — ;
1760 Записывает в AccumRotation.X значение 0.0f
1760 Операция — ;
1761 Записывает в AccumRotation.Y значение 0.0f
1761 Операция — ;
1762 Записывает в AccumRotation.Z значение 0.0f
1762 Операция — ;
1763 Записывает в AccumRotationRate.X значение 0.0f
1763 Операция — ;
1764 Записывает в AccumRotationRate.Y значение 0.0f
1764 Операция — ;
1765 Записывает в AccumRotationRate.Z значение 0.0f
1765 Операция — ;
```

<a id="sym-1341941"></a>

## FParticleEmitterInstance::UpdateOrbitData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1768 · function

```
void FParticleEmitterInstance::UpdateOrbitData(float DeltaTime)
```

AST · строки 1768–1908

```
1770 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1771 Объявляет — int32 ModuleCount = LODLevel->OrbitModules.Num();
1772 Если (ModuleCount > 0)
1774   Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1775   Вызывает check(HighestLODLevel)
1777   Объявляет — TArray<FVector, TInlineAllocator<8>> Offsets;
1778   Вызывает Offsets.AddZeroed(ModuleCount + 1)
1780   Объявляет — TArray<int32, TInlineAllocator<8>> ModuleOffsets;
1781   Вызывает ModuleOffsets.AddZeroed(ModuleCount + 1)
1782   Цикл — for (int32 ModOffIndex = 0; ModOffIndex < ModuleCount; ModOffIndex++)
1784     Объявляет — UParticleModuleOrbit* HighestOrbitModule = HighestLODLevel->OrbitModules[ModOffIndex];
1785     Вызывает check(HighestOrbitModule)
1787     Записывает в ModuleOffsets[ModOffIndex] значение GetModuleDataOffset(HighestOrbitModule)
1790   Цикл — for(int32 i=ActiveParticles-1; i>=0; i--)
1792     Объявляет — int32 OffsetIndex = 0;
1793     Объявляет — const int32 CurrentIndex = ParticleIndices[i];
1794     Объявляет — const uint8* ParticleBase = ParticleData + CurrentIndex * ParticleStride;
1795     Объявляет — FBaseParticle& Particle = *((FBaseParticle*) ParticleBase);
1796     Если ((Particle.Flags & STATE_Particle_Freeze) == 0)
1798       Объявляет — FVector AccumulatedOffset(0.0f);
1799       Объявляет — FVector AccumulatedRotation(0.0f);
1800       Объявляет — FVector AccumulatedRotationRate(0.0f);
1802       Объявляет — FOrbitChainModuleInstancePayload* LocalOrbitPayload = NULL;
1803       Объявляет — FOrbitChainModuleInstancePayload* PrevOrbitPayload = NULL;
1804       Объявляет — uint8 PrevOrbitChainMode = 0;
1805       Объявляет — FMatrix AccumRotMatrix;
1806       Вызывает AccumRotMatrix.SetIdentity()
1808       Объявляет — int32 CurrentAccumCount = 0;
1810       Цикл — for (int32 OrbitIndex = 0; OrbitIndex < ModuleCount; OrbitIndex++)
1812         Объявляет — int32 CurrentOffset = ModuleOffsets[OrbitIndex];
1813         Объявляет — UParticleModuleOrbit* OrbitModule = LODLevel->OrbitModules[OrbitIndex];
1814         Вызывает check(OrbitModule)
1816         Если (CurrentOffset == 0)
1818           Переходит к следующей итерации — continue;
1821         Вызывает PARTICLE_ELEMENT(FOrbitChainModuleInstancePayload, OrbitPayload)
1824         Объявляет — bool bCalculateOffset = false;
1825         Если (OrbitIndex == (ModuleCount - 1))
1827           Записывает в LocalOrbitPayload значение &OrbitPayload
1828           Записывает в bCalculateOffset значение true
1832         Если (OrbitModule->ChainMode == EOChainMode_Add)
1834           Если (OrbitModule->bEnabled == true)
1836             Обновляет AccumulatedOffset операцией += с FVector(OrbitPayload.Offset)
1837             Обновляет AccumulatedRotation операцией += с FVector(OrbitPayload.Rotation)
1838             Обновляет AccumulatedRotationRate операцией += с FVector(OrbitPayload.RotationRate)
1841         Иначе
1842           Если (OrbitModule->ChainMode == EOChainMode_Scale)
1844             Если (OrbitModule->bEnabled == true)
1846               Обновляет AccumulatedOffset операцией *= с FVector(OrbitPayload.Offset)
1847               Обновляет AccumulatedRotation операцией *= с FVector(OrbitPayload.Rotation)
1848               Обновляет AccumulatedRotationRate операцией *= с FVector(OrbitPayload.RotationRate)
1851           Иначе
1852             Если (OrbitModule->ChainMode == EOChainMode_Link)
1854               Если ((OrbitIndex > 0) && (PrevOrbitChainMode == EOChainMode_Link))
1857                 Объявляет — FVector ResultOffset;
1858                 Вызывает CalculateOrbitOffset(*PrevOrbitPayload, AccumulatedOffset, AccumulatedRotation, AccumulatedRotationRate, DeltaTime, ResultOffset, AccumRotMatrix)
1861                 Если (OrbitModule->bEnabled == false)
1863                   Записывает в AccumulatedOffset значение FVector::ZeroVector
1864                   Записывает в AccumulatedRotation значение FVector::ZeroVector
1865                   Записывает в AccumulatedRotationRate значение FVector::ZeroVector
1867                 Записывает в Offsets[OffsetIndex++] значение ResultOffset
1870               Если (OrbitModule->bEnabled == true)
1872                 Записывает в AccumulatedOffset значение FVector(OrbitPayload.Offset)
1873                 Записывает в AccumulatedRotation значение FVector(OrbitPayload.Rotation)
1874                 Записывает в AccumulatedRotationRate значение FVector(OrbitPayload.RotationRate)
1878         Если (bCalculateOffset == true)
1881           Объявляет — FVector ResultOffset;
1882           Вызывает CalculateOrbitOffset(OrbitPayload, AccumulatedOffset, AccumulatedRotation, AccumulatedRotationRate, DeltaTime, ResultOffset, AccumRotMatrix)
1885           Записывает в Offsets[OffsetIndex++] значение ResultOffset
1888         Если (OrbitModule->bEnabled)
1890           Записывает в PrevOrbitPayload значение &OrbitPayload
1891           Записывает в PrevOrbitChainMode значение OrbitModule->ChainMode
1895       Если (LocalOrbitPayload != NULL)
1897         Записывает в LocalOrbitPayload->Offset значение FVector3f::ZeroVector
1898         Цикл — for (int32 AccumIndex = 0; AccumIndex < OffsetIndex; AccumIndex++)
1900           Обновляет LocalOrbitPayload->Offset операцией += с FVector3f(Offsets[AccumIndex])
1903         Вызывает FMemory::Memzero(Offsets.GetData(), sizeof(FVector) * (ModuleCount + 1))
```

<a id="sym-1341942"></a>

## FParticleEmitterInstance::ParticlePrefetch

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1910 · function

```
void FParticleEmitterInstance::ParticlePrefetch()
```

AST · строки 1910–1916

```
1912 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < ActiveParticles; ParticleIndex++)
1914   Вызывает PARTICLE_INSTANCE_PREFETCH(this, ParticleIndex)
```

<a id="sym-1341943"></a>

## FParticleEmitterInstance::CheckSpawnCount

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1918 · function

```
void FParticleEmitterInstance::CheckSpawnCount(int32 InNewCount,int32 InMaxCount)
```

AST · строки 1918–1955

```
1920 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1922   Если (Component.HasWorldSettings())
1924     Объявляет — const int32 SizeScalar = sizeof(FParticleSpriteVertex);
1926     Объявляет — int32 MyIndex = -1;
1927     Объявляет — TArrayView<FParticleEmitterInstance*> EmitterInstances = Component.GetEmitterInstances();
1928     Цикл — for (int32 CheckIdx = 0; CheckIdx < EmitterInstances.Num(); CheckIdx++)
1930       Если (EmitterInstances[CheckIdx] == this)
1932         Записывает в MyIndex значение CheckIdx
1933         Выходит из ближайшего цикла или switch — break;
1937     Объявляет — FString ErrorMessage = FString::Printf(TEXT("Emitter %2d spawn vertices: %10d (%8.3f kB of verts), clamp to %10d (%8.3f kB) - spawned %4d: %s"), MyIndex, InNewCount, (float)(InNewCount * 4 * SizeScalar) / 1024.0f, InMaxCount, (float)(InMaxCount * 4 * SizeScalar) / 1024.0f, InNewCount - ActiveParticles, Component.GetTemplate() ? *Component.GetTemplate()->GetPathName() : TEXT("No template"));
1946     Объявляет — FColor ErrorColor(255,255,0);
1947     Если (GEngine->OnScreenDebugMessageExists((uint64)(0x8000000 | (PTRINT)this)) == false)
1949       Вызывает UE_LOGF(LogParticles, Log, "%ls", *ErrorMessage)
1951     Вызывает GEngine->AddOnScreenDebugMessage((uint64)(0x8000000 | (PTRINT)this), 5.0f, ErrorColor,ErrorMessage)
```

<a id="sym-1341944"></a>

## FParticleEmitterInstance::Spawn

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 1964 · function

```
float FParticleEmitterInstance::Spawn(float DeltaTime)
```

AST · строки 1964–2111

```
1966 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpriteSpawnTime)
1967 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
1971 Объявляет — float SpawnRate = 0.0f;
1972 Объявляет — int32 SpawnCount = 0;
1973 Объявляет — int32 BurstCount = 0;
1974 Объявляет — float SpawnRateDivisor = 0.0f;
1975 Объявляет — float OldLeftover = SpawnFraction;
1977 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
1979 Объявляет — bool bProcessSpawnRate = true;
1980 Объявляет — bool bProcessBurstList = true;
1983 Если (SpriteTemplate->QualityLevelSpawnRateScale > 0.0f)
1986   Цикл — for (int32 SpawnModIndex = 0; SpawnModIndex < LODLevel->SpawningModules.Num(); SpawnModIndex++)
1988     Объявляет — UParticleModuleSpawnBase* SpawnModule = LODLevel->SpawningModules[SpawnModIndex];
1989     Если (SpawnModule && SpawnModule->bEnabled)
1991       Объявляет — UParticleModule* OffsetModule = HighestLODLevel->SpawningModules[SpawnModIndex];
1992       Объявляет — uint32 Offset = GetModuleDataOffset(OffsetModule);
1995       Объявляет — int32 Number = 0;
1996       Объявляет — float Rate = 0.0f;
1997       Если (SpawnModule->GetSpawnAmount({*this}, Offset, OldLeftover, DeltaTime, Number, Rate) == false)
1999         Записывает в bProcessSpawnRate значение false
2002       Записывает в Number значение FMath::Max<int32>(0, Number)
2003       Записывает в Rate значение FMath::Max<float>(0.0f, Rate)
2005       Обновляет SpawnCount операцией += с Number
2006       Обновляет SpawnRate операцией += с Rate
2008       Объявляет — int32 BurstNumber = 0;
2009       Если (SpawnModule->GetBurstCount(this, Offset, OldLeftover, DeltaTime, BurstNumber) == false)
2011         Записывает в bProcessBurstList значение false
2014       Обновляет BurstCount операцией += с BurstNumber
2019   Если (bProcessSpawnRate)
2021     Объявляет — float RateScale = LODLevel->SpawnModule->RateScale.GetValue(EmitterTime, Component.GetDistributionData()) * LODLevel->SpawnModule->GetGlobalRateScale();
2022     Обновляет SpawnRate операцией += с LODLevel->SpawnModule->Rate.GetValue(EmitterTime, Component.GetDistributionData()) * RateScale
2023     Записывает в SpawnRate значение FMath::Max<float>(0.0f, SpawnRate)
2027   Если (bProcessBurstList)
2029     Объявляет — int32 Burst = 0;
2030     Объявляет — float BurstTime = GetCurrentBurstRateOffset(DeltaTime, Burst);
2031     Обновляет BurstCount операцией += с Burst
2034   Объявляет — float QualityMult = SpriteTemplate->GetQualityLevelSpawnRateMult();
2035   Записывает в SpawnRate значение FMath::Max<float>(0.0f, SpawnRate * QualityMult)
2036   Записывает в BurstCount значение FMath::CeilToInt(BurstCount * QualityMult)
2038 Иначе
2041   Записывает в SpawnRate значение 0.0f
2042   Записывает в SpawnCount значение 0
2043   Записывает в BurstCount значение 0
2047 Если ((SpawnRate > 0.f) || (BurstCount > 0))
2049   Объявляет — float SafetyLeftover = OldLeftover;
2051   Объявляет — float NewLeftover = OldLeftover + DeltaTime * SpawnRate;
2052   Объявляет — int32 Number = FMath::FloorToInt(NewLeftover);
2053   Объявляет — float Increment = (SpawnRate > 0.0f) ? (1.f / SpawnRate) : 0.0f;
2054   Объявляет — float StartTime = DeltaTime + OldLeftover * Increment - Increment;
2055   Записывает в NewLeftover значение NewLeftover - Number
2058   Объявляет — bool bProcessSpawn = true;
2059   Объявляет — int32 NewCount = ActiveParticles + Number + BurstCount;
2061   Если (NewCount > FXConsoleVariables::MaxCPUParticlesPerEmitter)
2063     Объявляет — int32 MaxNewParticles = FXConsoleVariables::MaxCPUParticlesPerEmitter - ActiveParticles;
2064     Записывает в BurstCount значение FMath::Min(MaxNewParticles, BurstCount)
2065     Обновляет MaxNewParticles операцией -= с BurstCount
2066     Записывает в Number значение FMath::Min(MaxNewParticles, Number)
2067     Записывает в NewCount значение ActiveParticles + Number + BurstCount
2070   Объявляет — float BurstIncrement = SpriteTemplate->bUseLegacySpawningBehavior ? (BurstCount > 0.0f) ? (1.f / BurstCount) : 0.0f : 0.0f;
2071   Объявляет — float BurstStartTime = SpriteTemplate->bUseLegacySpawningBehavior ? DeltaTime * BurstIncrement : 0.0f;
2073   Если (NewCount >= MaxActiveParticles)
2075     Если (DeltaTime < PeakActiveParticleUpdateDelta)
2077       Записывает в bProcessSpawn значение Resize(NewCount + FMath::TruncToInt(FMath::Sqrt(FMath::Sqrt((float)NewCount)) + 1))
2079     Иначе
2081       Записывает в bProcessSpawn значение Resize((NewCount + FMath::TruncToInt(FMath::Sqrt(FMath::Sqrt((float)NewCount)) + 1)), false)
2085   Если (bProcessSpawn == true)
2087     Объявляет — FParticleEventInstancePayload* EventPayload = NULL;
2088     Если (LODLevel->EventGenerator)
2090       Записывает в EventPayload значение (FParticleEventInstancePayload*)GetModuleInstanceData(LODLevel->EventGenerator)
2091       Если (EventPayload && !EventPayload->bSpawnEventsPresent && !EventPayload->bBurstEventsPresent)
2093         Записывает в EventPayload значение NULL
2097     Объявляет — const FVector InitialLocation = EmitterToSimulation.GetOrigin();
2100     Вызывает SpawnParticles( Number, StartTime, Increment, InitialLocation, FVector::ZeroVector, EventPayload )
2103     Вызывает SpawnParticles(BurstCount, BurstStartTime, BurstIncrement, InitialLocation, FVector::ZeroVector, EventPayload)
2105     Возвращает NewLeftover
2107   Возвращает SafetyLeftover
2110 Возвращает SpawnFraction
```

<a id="sym-1341945"></a>

## FParticleEmitterInstance::FixupParticleIndices

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2116 · function

```
void FParticleEmitterInstance::FixupParticleIndices()
```

AST · строки 2116–2155

```
2119 Объявляет — TBitArray<> UsedIndices(false, MaxActiveParticles);
2121 Цикл — for (int32 i = 0; i < ActiveParticles; ++i)
2123   Объявляет — const uint16 UsedIndex = ParticleIndices[i];
2124   Если (UsedIndex < MaxActiveParticles && UsedIndices[UsedIndex] == 0)
2126     Записывает в UsedIndices[UsedIndex] значение 1
2128   Иначе
2130     Если (i != ActiveParticles - 1)
2133       Записывает в ParticleIndices[i] значение ParticleIndices[ActiveParticles - 1]
2136     Операция — --ActiveParticles
2139     Операция — --i
2143 Цикл — for (int32 i = ActiveParticles; i < MaxActiveParticles; ++i)
2145   Объявляет — const int32 FreeIndex = UsedIndices.FindAndSetFirstZeroBit();
2146   Если (ensure(FreeIndex != INDEX_NONE))
2148     Записывает в ParticleIndices[i] значение (uint16)FreeIndex
2150   Иначе
2152     Записывает в ParticleIndices[i] значение (uint16)i
```

<a id="sym-1341946"></a>

## FParticleEmitterInstance::SpawnParticles

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2166 · function

```
void FParticleEmitterInstance::SpawnParticles(int32 Count,float StartTime,float Increment,const FVector & InitialLocation,const FVector & InitialVelocity,struct FParticleEventInstancePayload * EventPayload)
```

AST · строки 2166–2271

```
2168 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2170 Вызывает check(ActiveParticles <= MaxActiveParticles)
2171 Вызывает check(LODLevel->EventGenerator != NULL || EventPayload == NULL)
2174 Вызывает ensure( ActiveParticles + Count <= MaxActiveParticles )
2175 Записывает в Count значение FMath::Min<int32>(Count, MaxActiveParticles - ActiveParticles)
2177 Если (EventPayload && EventPayload->bBurstEventsPresent && Count > 0)
2179   Вызывает LODLevel->EventGenerator->HandleParticleBurst(this, EventPayload, Count)
2182 Объявляет — auto SpawnInternal = [&](bool bLegacySpawnBehavior) { UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0]; float SpawnTime = StartTime; float Interp = 1.0f; const float InterpIncrement = (Count > 0 && Increment > 0.0f) ? (1.0f / (float)Count) : 0.0f; for (int32 i = 0; i < Count; i++) { // Workaround to released data. if (!ensure(ParticleData && ParticleIndices)) { static bool bErrorReported = false; if (!bErrorReported) { UE_LOGF(LogParticles, Error, "Detected null particles. Template : %ls, Component %ls", *GetNameSafe(Component.IsValidLowLevel() ? Component.GetTemplate() : nullptr), *Component.GetFullName()); bErrorReported = true; } ActiveParticles = 0; Count = 0; continue; } // Workaround to corrupted indices. uint16 NextFreeIndex = ParticleIndices[ActiveParticles]; if (!ensure(NextFreeIndex < MaxActiveParticles)) { UE_LOGF(LogParticles, Error, "Detected corrupted particle indices. Template : %ls, Component %ls", *GetNameSafe(Component.IsValidLowLevel() ? Component.GetTemplate() : nullptr), *Component.GetFullName()); FixupParticleIndices(); NextFreeIndex = ParticleIndices[ActiveParticles]; } DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * NextFreeIndex); const uint32 CurrentParticleIndex = ActiveParticles++; if (bLegacySpawnBehavior) { StartTime -= Increment; Interp -= InterpIncrement; } PreSpawn(Particle, InitialLocation, InitialVelocity); for (int32 ModuleIndex = 0; ModuleIndex < LODLevel->SpawnModules.Num(); ModuleIndex++) { UParticleModule* SpawnModule = LODLevel->SpawnModules[ModuleIndex]; if (SpawnModule->bEnabled) { UParticleModule* OffsetModule = HighestLODLevel->SpawnModules[ModuleIndex]; SpawnModule->Spawn({ *this, (int32)GetModuleDataOffset(OffsetModule), SpawnTime, Particle }); ensureMsgf(!Particle->Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *GetNameSafe(Component.GetTemplate()), *Component.GetPathName()); } } PostSpawn(Particle, Interp, SpawnTime); // Spawn modules may set a relative time greater than 1.0f to indicate that a particle should not be spawned. We kill these particles. if (Particle->RelativeTime > 1.0f) { KillParticle(CurrentParticleIndex); // Process next particle continue; } if (EventPayload) { if (EventPayload->bSpawnEventsPresent) { LODLevel->EventGenerator->HandleParticleSpawned(this, EventPayload, Particle); } } if (!bLegacySpawnBehavior) { SpawnTime -= Increment; Interp -= InterpIncrement; } INC_DWORD_STAT(STAT_SpriteParticlesSpawned); } };
2263 Если (SpriteTemplate->bUseLegacySpawningBehavior)
2265   Вызывает SpawnInternal(true)
2267 Иначе
2269   Вызывает SpawnInternal(false)
```

<a id="sym-1341947"></a>

## FParticleEmitterInstance::SpawnParticles::__anonbb28edc40102

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2183 · function

```
FParticleEmitterInstance::SpawnParticles::__anonbb28edc40102(bool bLegacySpawnBehavior)
```

Лямбда AST · строки 2183–2261

```
2182 Захват лямбды — [&]
2184 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
2185 Объявляет — float SpawnTime = StartTime;
2186 Объявляет — float Interp = 1.0f;
2187 Объявляет — const float InterpIncrement = (Count > 0 && Increment > 0.0f) ? (1.0f / (float)Count) : 0.0f;
2188 Цикл — for (int32 i = 0; i < Count; i++)
2191   Если (!ensure(ParticleData && ParticleIndices))
2193     Объявляет — static bool bErrorReported = false;
2194     Если (!bErrorReported)
2196       Вызывает UE_LOGF(LogParticles, Error, "Detected null particles. Template : %ls, Component %ls", *GetNameSafe(Component.IsValidLowLevel() ? Component.GetTemplate() : nullptr), *Component.GetFullName())
2197       Записывает в bErrorReported значение true
2199     Записывает в ActiveParticles значение 0
2200     Записывает в Count значение 0
2201     Переходит к следующей итерации — continue;
2205   Объявляет — uint16 NextFreeIndex = ParticleIndices[ActiveParticles];
2206   Если (!ensure(NextFreeIndex < MaxActiveParticles))
2208     Вызывает UE_LOGF(LogParticles, Error, "Detected corrupted particle indices. Template : %ls, Component %ls", *GetNameSafe(Component.IsValidLowLevel() ? Component.GetTemplate() : nullptr), *Component.GetFullName())
2209     Вызывает FixupParticleIndices()
2210     Записывает в NextFreeIndex значение ParticleIndices[ActiveParticles]
2213   Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * NextFreeIndex)
2214   Объявляет — const uint32 CurrentParticleIndex = ActiveParticles++;
2216   Если (bLegacySpawnBehavior)
2218     Обновляет StartTime операцией -= с Increment
2219     Обновляет Interp операцией -= с InterpIncrement
2222   Вызывает PreSpawn(Particle, InitialLocation, InitialVelocity)
2223   Цикл — for (int32 ModuleIndex = 0; ModuleIndex < LODLevel->SpawnModules.Num(); ModuleIndex++)
2225     Объявляет — UParticleModule* SpawnModule = LODLevel->SpawnModules[ModuleIndex];
2226     Если (SpawnModule->bEnabled)
2228       Объявляет — UParticleModule* OffsetModule = HighestLODLevel->SpawnModules[ModuleIndex];
2229       Вызывает SpawnModule->Spawn({ *this, (int32)GetModuleDataOffset(OffsetModule), SpawnTime, Particle })
2231       Вызывает ensureMsgf(!Particle->Location.ContainsNaN(), TEXT("NaN in Particle Location. Template: %s, Component: %s"), *GetNameSafe(Component.GetTemplate()), *Component.GetPathName())
2234   Вызывает PostSpawn(Particle, Interp, SpawnTime)
2237   Если (Particle->RelativeTime > 1.0f)
2239     Вызывает KillParticle(CurrentParticleIndex)
2242     Переходит к следующей итерации — continue;
2245   Если (EventPayload)
2247     Если (EventPayload->bSpawnEventsPresent)
2249       Вызывает LODLevel->EventGenerator->HandleParticleSpawned(this, EventPayload, Particle)
2253   Если (!bLegacySpawnBehavior)
2255     Обновляет SpawnTime операцией -= с Increment
2256     Обновляет Interp операцией -= с InterpIncrement
2259   Вызывает INC_DWORD_STAT(STAT_SpriteParticlesSpawned)
```

<a id="sym-1341948"></a>

## FParticleEmitterInstance::GetCurrentLODLevelChecked

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2273 · function

```
UParticleLODLevel * FParticleEmitterInstance::GetCurrentLODLevelChecked()
```

AST · строки 2273–2280

```
2275 Вызывает check(SpriteTemplate != NULL)
2276 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
2277 Вызывает check(LODLevel != NULL)
2278 Вызывает check(LODLevel->RequiredModule != NULL)
2279 Возвращает LODLevel
```

<a id="sym-1341949"></a>

## FParticleEmitterInstance::ForceSpawn

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2292 · function

```
void FParticleEmitterInstance::ForceSpawn(float DeltaTime,int32 InSpawnCount,int32 InBurstCount,FVector & InLocation,FVector & InVelocity)
```

AST · строки 2292–2347

```
2295 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2299 Объявляет — int32 SpawnCount = InSpawnCount;
2300 Объявляет — int32 BurstCount = InBurstCount;
2301 Объявляет — float SpawnRateDivisor = 0.0f;
2302 Объявляет — float OldLeftover = 0.0f;
2304 Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
2306 Объявляет — bool bProcessSpawnRate = true;
2307 Объявляет — bool bProcessBurstList = true;
2310 Если ((SpawnCount > 0) || (BurstCount > 0))
2312   Объявляет — int32 Number = SpawnCount;
2313   Объявляет — float Increment = (SpawnCount > 0) ? (DeltaTime / SpawnCount) : 0;
2314   Объявляет — float StartTime = DeltaTime;
2317   Объявляет — bool bProcessSpawn = true;
2318   Объявляет — int32 NewCount = ActiveParticles + Number + BurstCount;
2319   Если (NewCount >= MaxActiveParticles)
2321     Если (DeltaTime < PeakActiveParticleUpdateDelta)
2323       Записывает в bProcessSpawn значение Resize(NewCount + FMath::TruncToInt(FMath::Sqrt(FMath::Sqrt((float)NewCount)) + 1))
2325     Иначе
2327       Записывает в bProcessSpawn значение Resize((NewCount + FMath::TruncToInt(FMath::Sqrt(FMath::Sqrt((float)NewCount)) + 1)), false)
2331   Если (bProcessSpawn == true)
2336     Объявляет — const bool bUseLocalSpace = LODLevel->RequiredModule->bUseLocalSpace;
2337     Объявляет — FVector SpawnLocation = bUseLocalSpace ? FVector::ZeroVector : InLocation;
2338     Объявляет — FVector SpawnVelocity = bUseLocalSpace ? FVector::ZeroVector : InVelocity;
2341     Вызывает SpawnParticles( Number, StartTime, Increment, InLocation, InVelocity, NULL /*EventPayload*/ )
2344     Вызывает SpawnParticles( BurstCount, StartTime, 0.0f, InLocation, InVelocity, NULL /*EventPayload*/ )
```

<a id="sym-1341950"></a>

## FParticleEmitterInstance::PreSpawn

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2356 · function

```
void FParticleEmitterInstance::PreSpawn(FBaseParticle * Particle,const FVector & InitialLocation,const FVector & InitialVelocity)
```

AST · строки 2356–2373

```
2358 Вызывает check(Particle)
2360 Вызывает check(ParticleSize > 0)
2363 Вызывает FMemory::Memzero(Particle, ParticleSize)
2366 Записывает в Particle->Location значение InitialLocation
2367 Записывает в Particle->BaseVelocity значение FVector3f(InitialVelocity)
2368 Записывает в Particle->Velocity значение FVector3f(InitialVelocity)
2372 Обновляет Particle->Location операцией -= с PositionOffsetThisTick
```

<a id="sym-1341951"></a>

## FParticleEmitterInstance::HasCompleted

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2380 · function

```
bool FParticleEmitterInstance::HasCompleted()
```

AST · строки 2380–2403

```
2383 Если (SpriteTemplate == NULL)
2385   Возвращает true
2389 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2390 Если ((LODLevel->RequiredModule->EmitterLoops == 0) || (SecondsSinceCreation < (EmitterDuration * LODLevel->RequiredModule->EmitterLoops)))
2393   Возвращает false
2397 Если (ActiveParticles > 0)
2399   Возвращает false
2402 Возвращает true
```

<a id="sym-1341952"></a>

## FParticleEmitterInstance::PostSpawn

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2412 · function

```
void FParticleEmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

AST · строки 2412–2431

```
2415 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2416 Если (LODLevel->RequiredModule->bUseLocalSpace == false)
2418   Если (FVector::DistSquared(OldLocation, Location) > 1.f)
2420     Обновляет Particle->Location операцией += с InterpolationPercentage * (OldLocation - Location)
2425 Записывает в Particle->OldLocation значение Particle->Location
2426 Обновляет Particle->Location операцией += с SpawnTime * FVector(Particle->Velocity)
2429 Обновляет Particle->Flags операцией |= с ((ParticleCounter++) & STATE_CounterMask)
2430 Обновляет Particle->Flags операцией |= с STATE_Particle_JustSpawned
```

<a id="sym-1341953"></a>

## FParticleEmitterInstance::KillParticles

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2436 · function

```
void FParticleEmitterInstance::KillParticles()
```

AST · строки 2436–2488

```
2438 Если (ActiveParticles > 0)
2440   Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2441   Объявляет — FParticleEventInstancePayload* EventPayload = NULL;
2442   Если (LODLevel->EventGenerator)
2444     Записывает в EventPayload значение (FParticleEventInstancePayload*)GetModuleInstanceData(LODLevel->EventGenerator)
2445     Если (EventPayload && (EventPayload->bDeathEventsPresent == false))
2447       Записывает в EventPayload значение NULL
2451   Объявляет — bool bFoundCorruptIndices = false;
2454   Цикл — for (int32 i=ActiveParticles-1; i>=0; i--)
2456     Объявляет — const int32 CurrentIndex = ParticleIndices[i];
2457     Если (ensure(CurrentIndex < MaxActiveParticles))
2459       Объявляет — const uint8* ParticleBase = ParticleData + CurrentIndex * ParticleStride;
2460       Объявляет — FBaseParticle& Particle = *((FBaseParticle*)ParticleBase);
2462       Если (Particle.RelativeTime > 1.0f)
2464         Если (EventPayload)
2466           Вызывает LODLevel->EventGenerator->HandleParticleKilled(this, EventPayload, &Particle)
2469         Записывает в ParticleIndices[i] значение ParticleIndices[ActiveParticles-1]
2470         Записывает в ParticleIndices[ActiveParticles-1] значение CurrentIndex
2471         Операция — ActiveParticles--
2473         Вызывает INC_DWORD_STAT(STAT_SpriteParticlesKilled)
2476     Иначе
2478       Записывает в bFoundCorruptIndices значение true
2482   Если (bFoundCorruptIndices)
2484     Вызывает UE_LOGF(LogParticles, Error, "Detected corrupted particle indices. Template : %ls, Component %ls", *GetNameSafe(Component.IsValidLowLevel() ? Component.GetTemplate() : nullptr), *Component.GetFullName())
2485     Вызывает FixupParticleIndices()
```

<a id="sym-1341954"></a>

## FParticleEmitterInstance::KillParticle

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2495 · function

```
void FParticleEmitterInstance::KillParticle(int32 Index)
```

AST · строки 2495–2530

```
2497 Если (Index < ActiveParticles)
2499   Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2500   Объявляет — FParticleEventInstancePayload* EventPayload = NULL;
2501   Если (LODLevel->EventGenerator)
2503     Записывает в EventPayload значение (FParticleEventInstancePayload*)GetModuleInstanceData(LODLevel->EventGenerator)
2504     Если (EventPayload && (EventPayload->bDeathEventsPresent == false))
2506       Записывает в EventPayload значение NULL
2510   Объявляет — int32 KillIndex = ParticleIndices[Index];
2513   Если (EventPayload)
2515     Объявляет — const uint8* ParticleBase = ParticleData + KillIndex * ParticleStride;
2516     Объявляет — FBaseParticle& Particle = *((FBaseParticle*) ParticleBase);
2517     Вызывает LODLevel->EventGenerator->HandleParticleKilled(this, EventPayload, &Particle)
2521   Цикл — for (int32 i=Index; i < ActiveParticles - 1; i++)
2523     Записывает в ParticleIndices[i] значение ParticleIndices[i+1]
2525   Записывает в ParticleIndices[ActiveParticles-1] значение KillIndex
2526   Операция — ActiveParticles--
2528   Вызывает INC_DWORD_STAT(STAT_SpriteParticlesKilled)
```

<a id="sym-1341955"></a>

## FParticleEmitterInstance::FakeBursts

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2532 · function

```
void FParticleEmitterInstance::FakeBursts()
```

AST · строки 2532–2555

```
2534 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2535 Если (LODLevel->SpawnModule->BurstList.Num() > 0)
2538   Цикл — for (int32 BurstIdx = 0; BurstIdx < LODLevel->SpawnModule->BurstList.Num(); BurstIdx++)
2540     Объявляет — FParticleBurst* BurstEntry = &(LODLevel->SpawnModule->BurstList[BurstIdx]);
2542     Если (LODLevel->Level < BurstFired.Num())
2544       Объявляет — FLODBurstFired& LocalBurstFired = BurstFired[LODLevel->Level];
2545       Если (BurstIdx < LocalBurstFired.Fired.Num())
2547         Если (EmitterTime >= BurstEntry->Time)
2549           Записывает в LocalBurstFired.Fired[BurstIdx] значение true
```

<a id="sym-1341956"></a>

## FParticleEmitterInstance::KillParticlesForced

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2562 · function

```
void FParticleEmitterInstance::KillParticlesForced(bool bFireEvents)
```

AST · строки 2562–2598

```
2564 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2565 Объявляет — FParticleEventInstancePayload* EventPayload = NULL;
2566 Если (bFireEvents == true)
2568   Если (LODLevel->EventGenerator)
2570     Записывает в EventPayload значение (FParticleEventInstancePayload*)GetModuleInstanceData(LODLevel->EventGenerator)
2571     Если (EventPayload && (EventPayload->bDeathEventsPresent == false))
2573       Записывает в EventPayload значение NULL
2580 Цикл — for (int32 KillIdx = ActiveParticles - 1; KillIdx >= 0; KillIdx--)
2582   Объявляет — const int32 CurrentIndex = ParticleIndices[KillIdx];
2584   Если (EventPayload)
2586     Объявляет — const uint8* ParticleBase = ParticleData + CurrentIndex * ParticleStride;
2587     Объявляет — FBaseParticle& Particle = *((FBaseParticle*) ParticleBase);
2588     Вызывает LODLevel->EventGenerator->HandleParticleKilled(this, EventPayload, &Particle)
2590   Записывает в ParticleIndices[KillIdx] значение ParticleIndices[ActiveParticles - 1]
2591   Записывает в ParticleIndices[ActiveParticles - 1] значение CurrentIndex
2592   Операция — ActiveParticles--
2594   Вызывает INC_DWORD_STAT(STAT_SpriteParticlesKilled)
2597 Записывает в ParticleCounter значение 0
```

<a id="sym-1341957"></a>

## FParticleEmitterInstance::GetParticle

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2607 · function

```
FBaseParticle * FParticleEmitterInstance::GetParticle(int32 Index)
```

AST · строки 2607–2618

```
2610 Если ((Index >= ActiveParticles) || (Index < 0))
2612   Возвращает NULL
2616 Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * ParticleIndices[Index])
2617 Возвращает Particle
```

<a id="sym-1341958"></a>

## FParticleEmitterInstance::GetParticleDirect

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2620 · function

```
FBaseParticle * FParticleEmitterInstance::GetParticleDirect(int32 InDirectIndex)
```

AST · строки 2620–2628

```
2622 Если ((ActiveParticles > 0) && (InDirectIndex < MaxActiveParticles))
2624   Вызывает DECLARE_PARTICLE_PTR(Particle, ParticleData + ParticleStride * InDirectIndex)
2625   Возвращает Particle
2627 Возвращает NULL
```

<a id="sym-1341959"></a>

## FParticleEmitterInstance::SetupEmitterDuration

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2633 · function

```
void FParticleEmitterInstance::SetupEmitterDuration()
```

AST · строки 2633–2687

```
2636 Если (SpriteTemplate == NULL)
2638   Завершает вызов без значения
2642 Объявляет — int32 EDCount = EmitterDurations.Num();
2643 Если ((EDCount == 0) || (EDCount != SpriteTemplate->LODLevels.Num()))
2645   Вызывает EmitterDurations.Empty()
2646   Вызывает EmitterDurations.InsertUninitialized(0, SpriteTemplate->LODLevels.Num())
2650 Цикл — for (int32 LODIndex = 0; LODIndex < SpriteTemplate->LODLevels.Num(); LODIndex++)
2652   Объявляет — UParticleLODLevel* TempLOD = SpriteTemplate->LODLevels[LODIndex];
2653   Объявляет — UParticleModuleRequired* RequiredModule = TempLOD->RequiredModule;
2655   Объявляет — FRandomStream& RandomStream = RequiredModule->GetRandomStream({*this});
2657   Записывает в CurrentDelay значение RequiredModule->EmitterDelay + Component.GetEmitterDelay()
2658   Если (RequiredModule->bEmitterDelayUseRange)
2660     Объявляет — const float Rand = RandomStream.FRand();
2661     Записывает в CurrentDelay значение RequiredModule->EmitterDelayLow + ((RequiredModule->EmitterDelay - RequiredModule->EmitterDelayLow) * Rand) + Component.GetEmitterDelay()
2666   Если (RequiredModule->bEmitterDurationUseRange)
2668     Объявляет — const float Rand = RandomStream.FRand();
2669     Объявляет — const float Duration = RequiredModule->EmitterDurationLow + ((RequiredModule->EmitterDuration - RequiredModule->EmitterDurationLow) * Rand);
2671     Записывает в EmitterDurations[TempLOD->Level] значение Duration + CurrentDelay
2673   Иначе
2675     Записывает в EmitterDurations[TempLOD->Level] значение RequiredModule->EmitterDuration + CurrentDelay
2678   Если ((LoopCount == 1) && (RequiredModule->bDelayFirstLoopOnly == true) && ((RequiredModule->EmitterLoops == 0) || (RequiredModule->EmitterLoops > 1)))
2681     Обновляет EmitterDurations[TempLOD->Level] операцией -= с CurrentDelay
2686 Записывает в EmitterDuration значение EmitterDurations[CurrentLODLevelIndex]
```

<a id="sym-1341960"></a>

## FParticleEmitterInstance::IsDynamicDataRequired

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2694 · function

```
bool FParticleEmitterInstance::IsDynamicDataRequired(UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 2694–2709

```
2696 Если ((ActiveParticles <= 0) || (SpriteTemplate && (SpriteTemplate->EmitterRenderMode == ERM_None)))
2699   Возвращает false
2702 Если ((InCurrentLODLevel == NULL) || (InCurrentLODLevel->bEnabled == false) || ((InCurrentLODLevel->RequiredModule->bUseMaxDrawCount == true) && (InCurrentLODLevel->RequiredModule->MaxDrawCount == 0)))
2705   Возвращает false
2708 Возвращает true
```

<a id="sym-1341961"></a>

## FParticleEmitterInstance::ProcessParticleEvents

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2714 · function

```
void FParticleEmitterInstance::ProcessParticleEvents(float DeltaTime,bool bSuppressSpawning)
```

AST · строки 2714–2772

```
2716 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2717 Если (LODLevel->EventReceiverModules.Num() > 0)
2719   Объявляет — TArrayView<FParticleEventSpawnData> SpawnEvents = Component.GetSpawnEvents();
2720   Объявляет — TArrayView<FParticleEventDeathData> DeathEvents = Component.GetDeathEvents();
2721   Объявляет — TArrayView<FParticleEventCollideData> CollisionEvents = Component.GetCollisionEvents();
2722   Объявляет — TArrayView<FParticleEventBurstData> BurstEvents = Component.GetBurstEvents();
2723   Объявляет — TArrayView<FParticleEventKismetData> KismetEvents = Component.GetKismetEvents();
2725   Цикл — for (int32 EventModIndex = 0; EventModIndex < LODLevel->EventReceiverModules.Num(); EventModIndex++)
2727     Объявляет — int32 EventIndex;
2728     Объявляет — UParticleModuleEventReceiverBase* EventRcvr = LODLevel->EventReceiverModules[EventModIndex];
2729     Вызывает check(EventRcvr)
2731     Если (EventRcvr->WillProcessParticleEvent(EPET_Spawn) && (SpawnEvents.Num() > 0))
2733       Цикл — for (EventIndex = 0; EventIndex < SpawnEvents.Num(); EventIndex++)
2735         Вызывает EventRcvr->ProcessParticleEvent(this, SpawnEvents[EventIndex], DeltaTime)
2739     Если (EventRcvr->WillProcessParticleEvent(EPET_Death) && (DeathEvents.Num() > 0))
2741       Цикл — for (EventIndex = 0; EventIndex < DeathEvents.Num(); EventIndex++)
2743         Вызывает EventRcvr->ProcessParticleEvent(this, DeathEvents[EventIndex], DeltaTime)
2747     Если (EventRcvr->WillProcessParticleEvent(EPET_Collision) && (CollisionEvents.Num() > 0))
2749       Цикл — for (EventIndex = 0; EventIndex < CollisionEvents.Num(); EventIndex++)
2751         Вызывает EventRcvr->ProcessParticleEvent(this, CollisionEvents[EventIndex], DeltaTime)
2755     Если (EventRcvr->WillProcessParticleEvent(EPET_Burst) && (BurstEvents.Num() > 0))
2757       Цикл — for (EventIndex = 0; EventIndex < BurstEvents.Num(); EventIndex++)
2759         Вызывает EventRcvr->ProcessParticleEvent(this, BurstEvents[EventIndex], DeltaTime)
2763     Если (EventRcvr->WillProcessParticleEvent(EPET_Blueprint) && (KismetEvents.Num() > 0))
2765       Цикл — for (EventIndex = 0; EventIndex < KismetEvents.Num(); EventIndex++)
2767         Вызывает EventRcvr->ProcessParticleEvent(this, KismetEvents[EventIndex], DeltaTime)
```

<a id="sym-1341962"></a>

## FParticleEmitterInstance::FillReplayData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2782 · function

```
bool FParticleEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

AST · строки 2782–2894

```
2784 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleEmitterInstance_FillReplayData)
2789 Если (!SpriteTemplate)
2791   Возвращает false
2796 Если (ActiveParticles <= 0 || !bEnabled)
2798   Возвращает false
2801 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
2802 Если ((LODLevel == NULL) || (LODLevel->bEnabled == false))
2804   Возвращает false
2808 Вызывает check(MaxActiveParticles >= ActiveParticles)
2811 Записывает в OutData.eEmitterType значение DET_Unknown
2813 Записывает в OutData.ActiveParticleCount значение ActiveParticles
2814 Записывает в OutData.ParticleStride значение ParticleStride
2815 Записывает в OutData.SortMode значение SortMode
2818 Записывает в OutData.Scale значение FVector3f::OneVector
2819 Записывает в OutData.Scale значение FVector3f(Component.GetComponentTransform().GetScale3D())
2821 Объявляет — int32 ParticleMemSize = MaxActiveParticles * ParticleStride;
2825 Вызывает OutData.DataContainer.Alloc(ParticleMemSize, MaxActiveParticles)
2826 Вызывает INC_DWORD_STAT_BY(STAT_RTParticleData, OutData.DataContainer.MemBlockSize)
2828 Вызывает FMemory::BigBlockMemcpy(OutData.DataContainer.ParticleData, ParticleData, ParticleMemSize)
2829 Вызывает FMemory::Memcpy(OutData.DataContainer.ParticleIndices, ParticleIndices, OutData.DataContainer.ParticleIndicesNumShorts * sizeof(uint16))
2833 Объявляет — FDynamicSpriteEmitterReplayDataBase* NewReplayData = static_cast< FDynamicSpriteEmitterReplayDataBase* >( &OutData );
2836 Записывает в NewReplayData->RequiredModule значение LODLevel->RequiredModule->CreateRendererResource()
2837 Записывает в NewReplayData->MaterialInterface значение NULL
2838 Записывает в NewReplayData->InvDeltaSeconds значение (LastDeltaTime > UE_KINDA_SMALL_NUMBER) ? (1.0f / LastDeltaTime) : 0.0f
2839 Записывает в NewReplayData->LWCTile значение LODLevel->RequiredModule->bUseLocalSpace ? FVector3f::Zero() : Component.GetLWCTile()
2841 Записывает в NewReplayData->MaxDrawCount значение (LODLevel->RequiredModule->bUseMaxDrawCount == true) ? LODLevel->RequiredModule->MaxDrawCount : -1
2843 Записывает в NewReplayData->ScreenAlignment значение LODLevel->RequiredModule->ScreenAlignment
2844 Записывает в NewReplayData->bUseLocalSpace значение LODLevel->RequiredModule->bUseLocalSpace
2845 Записывает в NewReplayData->EmitterRenderMode значение SpriteTemplate->EmitterRenderMode
2846 Записывает в NewReplayData->DynamicParameterDataOffset значение DynamicParameterDataOffset
2847 Записывает в NewReplayData->LightDataOffset значение LightDataOffset
2848 Записывает в NewReplayData->LightVolumetricScatteringIntensity значение LightVolumetricScatteringIntensity
2849 Записывает в NewReplayData->CameraPayloadOffset значение CameraPayloadOffset
2851 Записывает в NewReplayData->SubUVDataOffset значение SubUVDataOffset
2852 Записывает в NewReplayData->SubImages_Horizontal значение LODLevel->RequiredModule->SubImages_Horizontal
2853 Записывает в NewReplayData->SubImages_Vertical значение LODLevel->RequiredModule->SubImages_Vertical
2855 Записывает в NewReplayData->MacroUVOverride.bOverride значение LODLevel->RequiredModule->bOverrideSystemMacroUV
2856 Записывает в NewReplayData->MacroUVOverride.Radius значение LODLevel->RequiredModule->MacroUVRadius
2857 Записывает в NewReplayData->MacroUVOverride.Position значение FVector3f(LODLevel->RequiredModule->MacroUVPosition)
2859 Записывает в NewReplayData->bLockAxis значение false
2860 Если (bAxisLockEnabled == true)
2862   Записывает в NewReplayData->LockAxisFlag значение LockAxisFlags
2863   Если (LockAxisFlags != EPAL_NONE)
2865     Записывает в NewReplayData->bLockAxis значение true
2870 Если (LODLevel->OrbitModules.Num() > 0)
2872   Объявляет — UParticleLODLevel* HighestLODLevel = SpriteTemplate->LODLevels[0];
2873   Объявляет — UParticleModuleOrbit* LastOrbit = HighestLODLevel->OrbitModules[LODLevel->OrbitModules.Num() - 1];
2874   Вызывает check(LastOrbit)
2876   Объявляет — uint32* LastOrbitOffset = SpriteTemplate->ModuleOffsetMap.Find(LastOrbit);
2877   Записывает в NewReplayData->OrbitModuleOffset значение *LastOrbitOffset
2880 Записывает в NewReplayData->EmitterNormalsMode значение LODLevel->RequiredModule->EmitterNormalsMode
2881 Записывает в NewReplayData->NormalsSphereCenter значение (FVector3f)LODLevel->RequiredModule->NormalsSphereCenter
2882 Записывает в NewReplayData->NormalsCylinderDirection значение (FVector3f)LODLevel->RequiredModule->NormalsCylinderDirection
2884 Записывает в NewReplayData->PivotOffset значение FVector2f(PivotOffset)
2886 Записывает в NewReplayData->bUseVelocityForMotionBlur значение LODLevel->RequiredModule->ShouldUseVelocityForMotionBlur()
2887 Записывает в NewReplayData->bRemoveHMDRoll значение LODLevel->RequiredModule->bRemoveHMDRoll
2888 Записывает в NewReplayData->MinFacingCameraBlendDistance значение LODLevel->RequiredModule->MinFacingCameraBlendDistance
2889 Записывает в NewReplayData->MaxFacingCameraBlendDistance значение LODLevel->RequiredModule->MaxFacingCameraBlendDistance
2893 Возвращает true
```

<a id="sym-1341963"></a>

## FParticleEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2897 · function

```
void FParticleEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 2897–2900

```
2899 Возвращает GatherMaterialRelevance(OutMaterialRelevance, LODLevel, GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1341964"></a>

## FParticleEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2908 · function

```
void FParticleEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,EShaderPlatform InShaderPlatform) const
```

AST · строки 2908–2924

```
2911 Если (CurrentMaterial)
2913   Обновляет (*OutMaterialRelevance) операцией |= с CurrentMaterial->GetRelevance_Concurrent(InShaderPlatform)
2915 Иначе
2915   Если (LODLevel->RequiredModule->Material)
2917     Обновляет (*OutMaterialRelevance) операцией |= с LODLevel->RequiredModule->Material->GetRelevance_Concurrent(InShaderPlatform)
2919   Иначе
2921     Вызывает check( UMaterial::GetDefaultMaterial(MD_Surface) )
2922     Обновляет (*OutMaterialRelevance) операцией |= с UMaterial::GetDefaultMaterial(MD_Surface)->GetRelevance_Concurrent(InShaderPlatform)
```

<a id="sym-1341965"></a>

## FParticleEmitterInstance::ApplyWorldOffset

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2928 · function

```
void FParticleEmitterInstance::ApplyWorldOffset(FVector InOffset,bool bWorldShift)
```

AST · строки 2928–2940

```
2930 Вызывает UpdateTransforms()
2932 Обновляет Location операцией += с InOffset
2933 Обновляет OldLocation операцией += с InOffset
2935 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2936 Если (!LODLevel->RequiredModule->bUseLocalSpace)
2938   Записывает в PositionOffsetThisTick значение InOffset
```

<a id="sym-1341966"></a>

## FParticleEmitterInstance::Tick_MaterialOverrides

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2942 · function

```
void FParticleEmitterInstance::Tick_MaterialOverrides(int32 EmitterIndex)
```

AST · строки 2942–2985

```
2944 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
2945 Объявляет — TArrayView<TObjectPtr<UMaterialInterface>> EmitterMaterials = Component.GetEmitterMaterials();
2947 Объявляет — bool bOverridden = false;
2948 Если ( LODLevel && LODLevel->RequiredModule && Component.GetTemplate() )
2950   Объявляет — TArray<FName>& NamedOverrides = LODLevel->RequiredModule->NamedMaterialOverrides;
2951   Объявляет — const TArray<FNamedEmitterMaterial>& Slots = Component.GetTemplate()->NamedMaterialSlots;
2952   Если (NamedOverrides.Num() > 0)
2956     Цикл — for (int32 CheckIdx = 0; CheckIdx < Slots.Num(); ++CheckIdx)
2958       Если (NamedOverrides[0] == Slots[CheckIdx].Name)
2961         Записывает в CurrentMaterial значение Slots[CheckIdx].Material
2962         Если (EmitterMaterials.IsValidIndex(CheckIdx) && nullptr != EmitterMaterials[CheckIdx])
2965           Записывает в CurrentMaterial значение EmitterMaterials[CheckIdx]
2968         Записывает в bOverridden значение true
2969         Выходит из ближайшего цикла или switch — break;
2975 Если (bOverridden == false)
2977   Если (EmitterMaterials.IsValidIndex(EmitterIndex))
2979     Если (EmitterMaterials[EmitterIndex])
2981       Записывает в CurrentMaterial значение EmitterMaterials[EmitterIndex]
```

<a id="sym-1341967"></a>

## FParticleEmitterInstance::UseLocalSpace

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2987 · function

```
bool FParticleEmitterInstance::UseLocalSpace()
```

AST · строки 2987–2991

```
2989 Объявляет — const UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2990 Возвращает LODLevel->RequiredModule->bUseLocalSpace
```

<a id="sym-1341968"></a>

## FParticleEmitterInstance::GetScreenAlignmentAndScale

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 2993 · function

```
void FParticleEmitterInstance::GetScreenAlignmentAndScale(int32 & OutScreenAlign,FVector & OutScale)
```

AST · строки 2993–3000

```
2995 Объявляет — const UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
2996 Записывает в OutScreenAlign значение (int32)LODLevel->RequiredModule->ScreenAlignment
2998 Записывает в OutScale значение FVector(1.0f, 1.0f, 1.0f)
2999 Записывает в OutScale значение Component.GetComponentTransform().GetScale3D()
```

<a id="sym-1341969"></a>

## FParticleSpriteEmitterInstance::FParticleSpriteEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3010 · function

```
FParticleSpriteEmitterInstance::FParticleSpriteEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 3010–3013

```
3010 Инициализирует — : FParticleEmitterInstance(InComponent)
3012 Пустое тело функции.
```

<a id="sym-1341970"></a>

## FParticleSpriteEmitterInstance::~FParticleSpriteEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3016 · function

```
FParticleSpriteEmitterInstance::~FParticleSpriteEmitterInstance()
```

AST · строки 3016–3018

```
3017 Пустое тело функции.
```

<a id="sym-1341971"></a>

## FParticleSpriteEmitterInstance::GetDynamicData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3030 · function

```
FDynamicEmitterDataBase * FParticleSpriteEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 3030–3060

```
3032 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleSpriteEmitterInstance_GetDynamicData)
3035 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
3036 Если (IsDynamicDataRequired(LODLevel) == false || !bEnabled)
3038   Возвращает NULL
3042 Объявляет — FDynamicSpriteEmitterData* NewEmitterData = new FDynamicSpriteEmitterData(LODLevel->RequiredModule);
3044 Вызывает INC_DWORD_STAT(STAT_DynamicEmitterCount)
3045 Вызывает INC_DWORD_STAT(STAT_DynamicSpriteCount)
3046 Вызывает INC_DWORD_STAT_BY(STAT_DynamicEmitterMem, sizeof(FDynamicSpriteEmitterData))
3050 Если ( !FillReplayData( NewEmitterData->Source ) )
3052   Операция — delete NewEmitterData
3053   Возвращает NULL
3057 Вызывает NewEmitterData->Init( bSelected )
3059 Возвращает NewEmitterData
```

<a id="sym-1341972"></a>

## FParticleSpriteEmitterInstance::GetReplayData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3067 · function

```
FDynamicEmitterReplayDataBase * FParticleSpriteEmitterInstance::GetReplayData()
```

AST · строки 3067–3084

```
3069 Если (ActiveParticles <= 0 || !bEnabled)
3071   Возвращает NULL
3074 Объявляет — FDynamicEmitterReplayDataBase* NewEmitterReplayData = new FDynamicSpriteEmitterReplayData();
3075 Вызывает check( NewEmitterReplayData != NULL )
3077 Если ( !FillReplayData( *NewEmitterReplayData ) )
3079   Операция — delete NewEmitterReplayData
3080   Возвращает NULL
3083 Возвращает NewEmitterReplayData
```

<a id="sym-1341973"></a>

## FParticleSpriteEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3092 · function

```
void FParticleSpriteEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

AST · строки 3092–3102

```
3094 Объявляет — int32 Size = sizeof(FParticleSpriteEmitterInstance);
3095 Объявляет — int32 ActiveParticleDataSize = (ParticleData != NULL) ? (ActiveParticles * ParticleStride) : 0;
3096 Объявляет — int32 MaxActiveParticleDataSize = (ParticleData != NULL) ? (MaxActiveParticles * ParticleStride) : 0;
3097 Объявляет — int32 ActiveParticleIndexSize = (ParticleIndices != NULL) ? (ActiveParticles * sizeof(uint16)) : 0;
3098 Объявляет — int32 MaxActiveParticleIndexSize = (ParticleIndices != NULL) ? (MaxActiveParticles * sizeof(uint16)) : 0;
3100 Записывает в OutNum значение ActiveParticleDataSize + ActiveParticleIndexSize + Size
3101 Записывает в OutMax значение MaxActiveParticleDataSize + MaxActiveParticleIndexSize + Size
```

<a id="sym-1341974"></a>

## FParticleSpriteEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3110 · function

```
void FParticleSpriteEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 3110–3128

```
3112 Если (CumulativeResourceSize.GetResourceSizeMode() == EResourceSizeMode::EstimatedTotal || (Component.GetSceneProxy()))
3114   Объявляет — int32 MaxActiveParticleDataSize = (ParticleData != NULL) ? (MaxActiveParticles * ParticleStride) : 0;
3115   Объявляет — int32 MaxActiveParticleIndexSize = (ParticleIndices != NULL) ? (MaxActiveParticles * sizeof(uint16)) : 0;
3117   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(FDynamicSpriteEmitterData))
3118   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticleDataSize)
3119   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticleIndexSize)
3120   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticles * sizeof(FParticleSpriteVertex))
3123   Если (DynamicParameterDataOffset > 0)
3125     Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticles * sizeof(FParticleVertexDynamicParameter))
```

<a id="sym-1341975"></a>

## FParticleSpriteEmitterInstance::FillReplayData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3137 · function

```
bool FParticleSpriteEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

AST · строки 3137–3161

```
3139 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleSpriteEmitterInstance_FillReplayData)
3141 Если (ActiveParticles <= 0)
3143   Возвращает false
3147 Если ( !FParticleEmitterInstance::FillReplayData( OutData ) )
3149   Возвращает false
3152 Записывает в OutData.eEmitterType значение DET_Sprite
3154 Объявляет — FDynamicSpriteEmitterReplayData* NewReplayData = static_cast< FDynamicSpriteEmitterReplayData* >( &OutData );
3158 Записывает в NewReplayData->MaterialInterface значение GetCurrentMaterial()
3160 Возвращает true
```

<a id="sym-1341976"></a>

## FParticleEmitterInstance::GetCurrentMaterial

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3163 · function

```
UMaterialInterface * FParticleEmitterInstance::GetCurrentMaterial()
```

AST · строки 3163–3172

```
3165 Объявляет — UMaterialInterface* RenderMaterial = CurrentMaterial;
3166 Если ((RenderMaterial == NULL) || (RenderMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_ParticleSprites) == false))
3168   Записывает в RenderMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
3170 Записывает в CurrentMaterial значение RenderMaterial
3171 Возвращает RenderMaterial
```

<a id="sym-1341977"></a>

## FParticleMeshEmitterInstance::FParticleMeshEmitterInstance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3182 · function

```
FParticleMeshEmitterInstance::FParticleMeshEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 3182–3189

```
3182 Инициализирует — : FParticleEmitterInstance(InComponent) , MeshTypeData(NULL) , MeshRotationActive(false) , MeshRotationOffset(0) , MeshMotionBlurOffset(0)
3188 Пустое тело функции.
```

<a id="sym-1341978"></a>

## FParticleMeshEmitterInstance::InitParameters

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3192 · function

```
void FParticleMeshEmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

AST · строки 3192–3206

```
3194 Вызывает SCOPE_CYCLE_COUNTER(STAT_MeshEmitterInstance_InitParameters)
3196 Вызывает FParticleEmitterInstance::InitParameters(InTemplate)
3199 Объявляет — UParticleLODLevel* LODLevel = InTemplate->GetLODLevel(0);
3200 Вызывает check(LODLevel)
3201 Записывает в MeshTypeData значение CastChecked<UParticleModuleTypeDataMesh>(LODLevel->TypeDataModule)
3202 Вызывает check(MeshTypeData)
3205 Записывает в MeshRotationActive значение InTemplate->bMeshRotationActive
```

<a id="sym-1341979"></a>

## FParticleMeshEmitterInstance::Init

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3211 · function

```
void FParticleMeshEmitterInstance::Init()
```

AST · строки 3211–3216

```
3213 Вызывает SCOPE_CYCLE_COUNTER(STAT_MeshEmitterInstance_Init)
3215 Вызывает FParticleEmitterInstance::Init()
```

<a id="sym-1341980"></a>

## FParticleMeshEmitterInstance::Resize

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3225 · function

```
bool FParticleMeshEmitterInstance::Resize(int32 NewMaxActiveParticles,bool bSetMaxActiveCount)
```

AST · строки 3225–3244

```
3227 Объявляет — int32 OldMaxActiveParticles = MaxActiveParticles;
3228 Если (FParticleEmitterInstance::Resize(NewMaxActiveParticles, bSetMaxActiveCount) == true)
3230   Если (MeshRotationActive)
3232     Цикл — for (int32 i = OldMaxActiveParticles; i < NewMaxActiveParticles; i++)
3234       Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
3235       Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
3236       Записывает в PayloadData->RotationRateBase значение FVector3f::ZeroVector
3240   Возвращает true
3243 Возвращает false
```

<a id="sym-1341981"></a>

## FParticleMeshEmitterInstance::Tick

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3252 · function

```
void FParticleMeshEmitterInstance::Tick(float DeltaTime,bool bSuppressSpawning)
```

AST · строки 3252–3374

```
3254 Вызывает SCOPE_CYCLE_COUNTER(STAT_MeshTickTime)
3256 Если (bEnabled && MeshMotionBlurOffset)
3258   Цикл — for (int32 i = 0; i < ActiveParticles; i++)
3260     Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
3262     Объявляет — FMeshRotationPayloadData* RotationPayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
3263     Объявляет — FMeshMotionBlurPayloadData* MotionBlurPayloadData = (FMeshMotionBlurPayloadData*)((uint8*)&Particle + MeshMotionBlurOffset);
3265     Записывает в MotionBlurPayloadData->BaseParticlePrevRotation значение Particle.Rotation
3266     Записывает в MotionBlurPayloadData->BaseParticlePrevVelocity значение Particle.Velocity
3267     Записывает в MotionBlurPayloadData->BaseParticlePrevSize значение Particle.Size
3268     Записывает в MotionBlurPayloadData->PayloadPrevRotation значение RotationPayloadData->Rotation
3270     Если (CameraPayloadOffset)
3272       Объявляет — const FCameraOffsetParticlePayload* CameraPayload = (const FCameraOffsetParticlePayload*)((const uint8*)&Particle + CameraPayloadOffset);
3273       Записывает в MotionBlurPayloadData->PayloadPrevCameraOffset значение CameraPayload->Offset
3275     Иначе
3277       Записывает в MotionBlurPayloadData->PayloadPrevCameraOffset значение 0.0f
3280     Если (OrbitModuleOffset)
3282       Объявляет — const FOrbitChainModuleInstancePayload* OrbitPayload = (const FOrbitChainModuleInstancePayload*)((const uint8*)&Particle + OrbitModuleOffset);
3283       Записывает в MotionBlurPayloadData->PayloadPrevOrbitOffset значение OrbitPayload->Offset
3285     Иначе
3287       Записывает в MotionBlurPayloadData->PayloadPrevOrbitOffset значение FVector3f::ZeroVector
3292 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
3294 Если (MeshRotationActive && bEnabled)
3297   Цикл — for (int32 i = 0; i < ActiveParticles; i++)
3299     Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
3300     Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
3301     Записывает в PayloadData->RotationRate значение PayloadData->RotationRateBase
3302     Если (LODLevel->RequiredModule->ScreenAlignment == PSA_Velocity || LODLevel->RequiredModule->ScreenAlignment == PSA_AwayFromCenter)
3306       Объявляет — FVector NewDirection = (FVector)Particle.Velocity;
3308       Если (LODLevel->RequiredModule->ScreenAlignment == PSA_Velocity)
3311         Если (LODLevel->RequiredModule->bOrbitModuleAffectsVelocityAlignment && LODLevel->OrbitModules.Num() > 0)
3314           Объявляет — UParticleModuleOrbit* LastOrbit = SpriteTemplate->LODLevels[0]->OrbitModules[LODLevel->OrbitModules.Num() - 1];
3315           Вызывает check(LastOrbit)
3317           Объявляет — uint32 SpriteOrbitModuleOffset = *SpriteTemplate->ModuleOffsetMap.Find(LastOrbit);
3318           Если (SpriteOrbitModuleOffset != 0)
3320             Объявляет — const FOrbitChainModuleInstancePayload &OrbitPayload = *(FOrbitChainModuleInstancePayload*)((uint8*)&Particle + SpriteOrbitModuleOffset);
3323             Объявляет — const FVector NewPos = Particle.Location + (FVector)OrbitPayload.Offset;
3325             Объявляет — const FVector OldPos = Particle.OldLocation + (FVector)OrbitPayload.PreviousOffset;
3327             Записывает в NewDirection значение NewPos - OldPos
3331       Иначе
3331         Если (LODLevel->RequiredModule->ScreenAlignment == PSA_AwayFromCenter)
3333           Записывает в NewDirection значение Particle.Location
3336       Вызывает NewDirection.Normalize()
3337       Объявляет — FVector OldDirection(1.0f, 0.0f, 0.0f);
3339       Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(OldDirection, NewDirection);
3340       Объявляет — FVector3f Euler(Rotation.Euler());
3341       Записывает в PayloadData->Rotation значение PayloadData->InitRotation + Euler
3342       Обновляет PayloadData->Rotation операцией += с PayloadData->CurContinuousRotation
3344     Иначе
3346       Если ((Particle.Flags & STATE_Particle_FreezeRotation) == 0)
3348         Записывает в PayloadData->Rotation значение PayloadData->InitRotation + PayloadData->CurContinuousRotation
3356 Вызывает FParticleEmitterInstance::Tick(DeltaTime, bSuppressSpawning)
3358 Если (MeshRotationActive && bEnabled)
3363   Цикл — for (int32 i = 0; i < ActiveParticles; i++)
3365     Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
3366     Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)&Particle + MeshRotationOffset);
3367     Обновляет PayloadData->CurContinuousRotation операцией += с DeltaTime * PayloadData->RotationRate
3372 Вызывает DEC_DWORD_STAT_BY(STAT_SpriteParticles, ActiveParticles)
3373 Вызывает INC_DWORD_STAT_BY(STAT_MeshParticles, ActiveParticles)
```

<a id="sym-1341982"></a>

## FParticleMeshEmitterInstance::Tick_MaterialOverrides

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3376 · function

```
void FParticleMeshEmitterInstance::Tick_MaterialOverrides(int32 EmitterIndex)
```

AST · строки 3376–3427

```
3381 Объявляет — TArrayView<TObjectPtr<UMaterialInterface>> EmitterMaterials = Component.GetEmitterMaterials();
3385 Если (EmitterMaterials.IsValidIndex(EmitterIndex))
3387   Если (EmitterMaterials[EmitterIndex])
3389     Перебор — for (UMaterialInterface *& CurMat : CurrentMaterials)
3391       Записывает в CurMat значение EmitterMaterials[EmitterIndex]
3396 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
3397 Объявляет — bool bOverridden = false;
3398 Если (LODLevel && LODLevel->RequiredModule && Component.GetTemplate())
3400   Объявляет — TArray<FName>& NamedOverrides = LODLevel->RequiredModule->NamedMaterialOverrides;
3401   Объявляет — const TArray<FNamedEmitterMaterial>& Slots = Component.GetTemplate()->NamedMaterialSlots;
3402   Если (NamedOverrides.Num() > 0)
3404     Вызывает CurrentMaterials.SetNumZeroed(NamedOverrides.Num())
3405     Цикл — for (int32 MaterialIdx = 0; MaterialIdx < NamedOverrides.Num(); ++MaterialIdx)
3408       Цикл — for (int32 CheckIdx = 0; CheckIdx < Slots.Num(); ++CheckIdx)
3410         Если (NamedOverrides[MaterialIdx] == Slots[CheckIdx].Name)
3413           Записывает в CurrentMaterials[MaterialIdx] значение Slots[CheckIdx].Material
3414           Если (EmitterMaterials.IsValidIndex(CheckIdx) && nullptr != EmitterMaterials[CheckIdx])
3417             Записывает в CurrentMaterials[MaterialIdx] значение EmitterMaterials[CheckIdx]
3420           Записывает в bOverridden значение true
3421           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1341983"></a>

## FParticleMeshEmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3434 · function

```
void FParticleMeshEmitterInstance::UpdateBoundingBox(float DeltaTime)
```

AST · строки 3434–3564

```
3436 Вызывает SCOPE_CYCLE_COUNTER(STAT_ParticleUpdateBounds)
3439 Если (ActiveParticles > 0)
3441   Объявляет — const UParticleSystem* Template = Component.GetTemplate();
3442   Объявляет — bool bUpdateBox = ((Component.GetIsWarmingUp() == false) && (Template != NULL) && (Template->bUseFixedRelativeBoundingBox == false));
3445   Объявляет — FVector Scale = Component.GetComponentTransform().GetScale3D();
3448   Объявляет — FBoxSphereBounds MeshBound;
3449   Если (Component.GetIsWarmingUp() == false)
3451     Если (MeshTypeData->Mesh)
3453       Записывает в MeshBound значение MeshTypeData->Mesh->GetBounds()
3455     Иначе
3458       Записывает в MeshBound значение FBoxSphereBounds(FVector(0, 0, 0), FVector(0, 0, 0), 0)
3461   Иначе
3464     Вызывает FMemory::Memzero(&MeshBound, sizeof(FBoxSphereBounds))
3467   Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
3469   Объявляет — const bool bUseLocalSpace = LODLevel->RequiredModule->bUseLocalSpace;
3471   Объявляет — const FMatrix ComponentToWorld = bUseLocalSpace ? Component.GetComponentToWorld().ToMatrixWithScale() : FMatrix::Identity;
3475   Объявляет — FVector NewLocation;
3476   Объявляет — float NewRotation;
3477   Если (bUpdateBox)
3479     Вызывает ParticleBoundingBox.Init()
3483   Объявляет — FVector MinVal(HALF_WORLD_MAX);
3484   Объявляет — FVector MaxVal(-HALF_WORLD_MAX);
3486   Вызывает FPlatformMisc::Prefetch(ParticleData, ParticleStride * ParticleIndices[0])
3487   Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[0] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
3489   Объявляет — bool bSkipDoubleSpawnUpdate = !SpriteTemplate->bUseLegacySpawningBehavior;
3490   Цикл — for (int32 i=0; i<ActiveParticles; i++)
3492     Вызывает DECLARE_PARTICLE(Particle, ParticleData + ParticleStride * ParticleIndices[i])
3493     Вызывает FPlatformMisc::Prefetch(ParticleData, ParticleStride * ParticleIndices[i+1])
3494     Вызывает FPlatformMisc::Prefetch(ParticleData, (ParticleIndices[i+1] * ParticleStride) + PLATFORM_CACHE_LINE_SIZE)
3497     Записывает в Particle.OldLocation значение Particle.Location
3499     Объявляет — bool bJustSpawned = (Particle.Flags & STATE_Particle_JustSpawned) != 0;
3500     Обновляет Particle.Flags операцией &= с ~STATE_Particle_JustSpawned
3503     Объявляет — bool bSkipUpdate = bJustSpawned && bSkipDoubleSpawnUpdate;
3505     Если ((Particle.Flags & STATE_Particle_Freeze) == 0 && !bSkipUpdate)
3507       Если ((Particle.Flags & STATE_Particle_FreezeTranslation) == 0)
3509         Записывает в NewLocation значение Particle.Location + DeltaTime * (FVector)Particle.Velocity
3511       Иначе
3513         Записывает в NewLocation значение Particle.Location
3515       Если ((Particle.Flags & STATE_Particle_FreezeRotation) == 0)
3517         Записывает в NewRotation значение Particle.Rotation + DeltaTime * Particle.RotationRate
3519       Иначе
3521         Записывает в NewRotation значение Particle.Rotation
3524     Иначе
3527       Записывает в NewLocation значение Particle.Location
3528       Записывает в NewRotation значение Particle.Rotation
3531     Объявляет — FVector LocalExtent = MeshBound.GetBox().GetExtent() * (FVector)Particle.Size * Scale;
3533     Обновляет NewLocation операцией += с PositionOffsetThisTick
3534     Обновляет Particle.OldLocation операцией += с PositionOffsetThisTick
3537     Записывает в Particle.Rotation значение FMath::Fmod(NewRotation, 2.f*(float)UE_PI)
3538     Записывает в Particle.Location значение NewLocation
3540     Если (bUpdateBox)
3542       Объявляет — FVector PositionForBounds = NewLocation;
3544       Если (bUseLocalSpace)
3547         Записывает в PositionForBounds значение ComponentToWorld.TransformPosition(NewLocation)
3550       Записывает в MinVal[0] значение FMath::Min(MinVal[0], PositionForBounds.X - LocalExtent.X)
3551       Записывает в MaxVal[0] значение FMath::Max(MaxVal[0], PositionForBounds.X + LocalExtent.X)
3552       Записывает в MinVal[1] значение FMath::Min(MinVal[1], PositionForBounds.Y - LocalExtent.Y)
3553       Записывает в MaxVal[1] значение FMath::Max(MaxVal[1], PositionForBounds.Y + LocalExtent.Y)
3554       Записывает в MinVal[2] значение FMath::Min(MinVal[2], PositionForBounds.Z - LocalExtent.Z)
3555       Записывает в MaxVal[2] значение FMath::Max(MaxVal[2], PositionForBounds.Z + LocalExtent.Z)
3559   Если (bUpdateBox)
3561     Записывает в ParticleBoundingBox значение FBox(MinVal, MaxVal)
```

<a id="sym-1341984"></a>

## FParticleMeshEmitterInstance::RequiredBytes

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3571 · function

```
uint32 FParticleMeshEmitterInstance::RequiredBytes()
```

AST · строки 3571–3589

```
3573 Объявляет — uint32 uiBytes = FParticleEmitterInstance::RequiredBytes();
3575 Записывает в MeshRotationOffset значение PayloadOffset + uiBytes
3576 Обновляет uiBytes операцией += с sizeof(FMeshRotationPayloadData)
3578 Если (MeshTypeData)
3580   Объявляет — const auto* MeshTD = static_cast<const UParticleModuleTypeDataMesh*>(MeshTypeData);
3581   Если (MeshTypeData->IsMotionBlurEnabled())
3583     Записывает в MeshMotionBlurOffset значение PayloadOffset + uiBytes
3584     Обновляет uiBytes операцией += с sizeof(FMeshMotionBlurPayloadData)
3588 Возвращает uiBytes
```

<a id="sym-1341985"></a>

## FParticleMeshEmitterInstance::PostSpawn

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3598 · function

```
void FParticleMeshEmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

AST · строки 3598–3659

```
3600 Вызывает FParticleEmitterInstance::PostSpawn(Particle, InterpolationPercentage, SpawnTime)
3601 Объявляет — UParticleLODLevel* LODLevel = GetCurrentLODLevelChecked();
3603 Объявляет — FMeshRotationPayloadData* PayloadData = (FMeshRotationPayloadData*)((uint8*)Particle + MeshRotationOffset);
3605 Если (LODLevel->RequiredModule->ScreenAlignment == PSA_Velocity || LODLevel->RequiredModule->ScreenAlignment == PSA_AwayFromCenter)
3609   Объявляет — FVector NewDirection(Particle->Velocity);
3610   Если (LODLevel->RequiredModule->ScreenAlignment == PSA_AwayFromCenter)
3612     Записывает в NewDirection значение Particle->Location
3615   Вызывает NewDirection.Normalize()
3616   Объявляет — FVector OldDirection(1.0f, 0.0f, 0.0f);
3618   Объявляет — FQuat Rotation = FQuat::FindBetweenNormals(OldDirection, NewDirection);
3619   Объявляет — FVector Euler = Rotation.Euler();
3621   Обновляет PayloadData->Rotation.X операцией += с Euler.X
3622   Обновляет PayloadData->Rotation.Y операцией += с Euler.Y
3623   Обновляет PayloadData->Rotation.Z операцией += с Euler.Z
3626 Объявляет — FVector InitialOrient = MeshTypeData->RollPitchYawRange.GetValue(SpawnTime, 0, 0, &MeshTypeData->RandomStream);
3627 Записывает в PayloadData->InitialOrientation значение (FVector3f)InitialOrient
3629 Если (MeshMotionBlurOffset)
3631   Объявляет — FMeshRotationPayloadData* RotationPayloadData = (FMeshRotationPayloadData*)((uint8*)Particle + MeshRotationOffset);
3632   Объявляет — FMeshMotionBlurPayloadData* MotionBlurPayloadData = (FMeshMotionBlurPayloadData*)((uint8*)Particle + MeshMotionBlurOffset);
3634   Записывает в MotionBlurPayloadData->BaseParticlePrevRotation значение Particle->Rotation
3635   Записывает в MotionBlurPayloadData->BaseParticlePrevVelocity значение Particle->Velocity
3636   Записывает в MotionBlurPayloadData->BaseParticlePrevSize значение Particle->Size
3637   Записывает в MotionBlurPayloadData->PayloadPrevRotation значение RotationPayloadData->Rotation
3639   Если (CameraPayloadOffset)
3641     Объявляет — const FCameraOffsetParticlePayload* CameraPayload = (const FCameraOffsetParticlePayload*)((const uint8*)Particle + CameraPayloadOffset);
3642     Записывает в MotionBlurPayloadData->PayloadPrevCameraOffset значение CameraPayload->Offset
3644   Иначе
3646     Записывает в MotionBlurPayloadData->PayloadPrevCameraOffset значение 0.0f
3649   Если (OrbitModuleOffset)
3651     Объявляет — const FOrbitChainModuleInstancePayload* OrbitPayload = (const FOrbitChainModuleInstancePayload*)((const uint8*)Particle + OrbitModuleOffset);
3652     Записывает в MotionBlurPayloadData->PayloadPrevOrbitOffset значение OrbitPayload->Offset
3654   Иначе
3656     Записывает в MotionBlurPayloadData->PayloadPrevOrbitOffset значение FVector3f::ZeroVector
```

<a id="sym-1341986"></a>

## FParticleMeshEmitterInstance::IsDynamicDataRequired

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3661 · function

```
bool FParticleMeshEmitterInstance::IsDynamicDataRequired(UParticleLODLevel * InCurrentLODLevel)
```

AST · строки 3661–3666

```
3663 Возвращает MeshTypeData->Mesh != NULL && MeshTypeData->Mesh->HasValidRenderData(false) && FParticleEmitterInstance::IsDynamicDataRequired(InCurrentLODLevel)
```

<a id="sym-1341987"></a>

## FParticleMeshEmitterInstance::GetDynamicData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3676 · function

```
FDynamicEmitterDataBase * FParticleMeshEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 3676–3714

```
3678 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleMeshEmitterInstance_GetDynamicData)
3681 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
3682 Если (IsDynamicDataRequired(LODLevel) == false || !bEnabled)
3684   Возвращает NULL
3688 Объявляет — FDynamicMeshEmitterData* NewEmitterData = new FDynamicMeshEmitterData(LODLevel->RequiredModule);
3690 Вызывает INC_DWORD_STAT(STAT_DynamicEmitterCount)
3691 Вызывает INC_DWORD_STAT(STAT_DynamicMeshCount)
3692 Вызывает INC_DWORD_STAT_BY(STAT_DynamicEmitterMem, sizeof(FDynamicMeshEmitterData))
3696 Если ( !FillReplayData( NewEmitterData->Source ) )
3698   Операция — delete NewEmitterData
3699   Возвращает NULL
3704 Вызывает NewEmitterData->Init( bSelected, this, MeshTypeData->Mesh, MeshTypeData->bUseStaticMeshLODs, MeshTypeData->LODSizeScale, InFeatureLevel )
3713 Возвращает NewEmitterData
```

<a id="sym-1341988"></a>

## FParticleMeshEmitterInstance::GetReplayData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3721 · function

```
FDynamicEmitterReplayDataBase * FParticleMeshEmitterInstance::GetReplayData()
```

AST · строки 3721–3738

```
3723 Если (ActiveParticles <= 0 || !bEnabled)
3725   Возвращает NULL
3728 Объявляет — FDynamicEmitterReplayDataBase* NewEmitterReplayData = new FDynamicMeshEmitterReplayData();
3729 Вызывает check( NewEmitterReplayData != NULL )
3731 Если ( !FillReplayData( *NewEmitterReplayData ) )
3733   Операция — delete NewEmitterReplayData
3734   Возвращает NULL
3737 Возвращает NewEmitterReplayData
```

<a id="sym-1341989"></a>

## FParticleMeshEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3746 · function

```
void FParticleMeshEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

AST · строки 3746–3756

```
3748 Объявляет — int32 Size = sizeof(FParticleMeshEmitterInstance);
3749 Объявляет — int32 ActiveParticleDataSize = (ParticleData != NULL) ? (ActiveParticles * ParticleStride) : 0;
3750 Объявляет — int32 MaxActiveParticleDataSize = (ParticleData != NULL) ? (MaxActiveParticles * ParticleStride) : 0;
3751 Объявляет — int32 ActiveParticleIndexSize = (ParticleIndices != NULL) ? (ActiveParticles * sizeof(uint16)) : 0;
3752 Объявляет — int32 MaxActiveParticleIndexSize = (ParticleIndices != NULL) ? (MaxActiveParticles * sizeof(uint16)) : 0;
3754 Записывает в OutNum значение ActiveParticleDataSize + ActiveParticleIndexSize + Size
3755 Записывает в OutMax значение MaxActiveParticleDataSize + MaxActiveParticleIndexSize + Size
```

<a id="sym-1341990"></a>

## FParticleMeshEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3764 · function

```
void FParticleMeshEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 3764–3775

```
3766 Если (CumulativeResourceSize.GetResourceSizeMode() == EResourceSizeMode::EstimatedTotal || (Component.GetSceneProxy()))
3768   Объявляет — int32 MaxActiveParticleDataSize = (ParticleData != NULL) ? (MaxActiveParticles * ParticleStride) : 0;
3769   Объявляет — int32 MaxActiveParticleIndexSize = (ParticleIndices != NULL) ? (MaxActiveParticles * sizeof(uint16)) : 0;
3771   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(FDynamicMeshEmitterData))
3772   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticleDataSize)
3773   Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MaxActiveParticleIndexSize)
```

<a id="sym-1341991"></a>

## FParticleMeshEmitterInstance::SetMeshMaterials

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3780 · function

```
void FParticleMeshEmitterInstance::SetMeshMaterials(const TArray<UMaterialInterface * > & InMaterials)
```

AST · строки 3780–3787

```
3782 Ветка препроцессора — #if !WITH_STATE_STREAM
3783   Вызывает check(IsInGameThread())
3786 Записывает в CurrentMaterials значение InMaterials
```

<a id="sym-1341992"></a>

## FParticleMeshEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3790 · function

```
void FParticleMeshEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 3790–3793

```
3792 Возвращает GatherMaterialRelevance(OutMaterialRelevance, LODLevel, GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1341993"></a>

## FParticleMeshEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3801 · function

```
void FParticleMeshEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,EShaderPlatform InShaderPlatform) const
```

AST · строки 3801–3809

```
3803 Объявляет — TArray<UMaterialInterface*,TInlineAllocator<2> > Materials;
3804 Вызывает GetMeshMaterials(Materials, LODLevel, true)
3805 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Materials.Num(); ++MaterialIndex)
3807   Обновляет (*OutMaterialRelevance) операцией |= с Materials[MaterialIndex]->GetRelevance_Concurrent(InShaderPlatform)
```

<a id="sym-1341994"></a>

## FParticleMeshEmitterInstance::GetMeshMaterials

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3812 · function

```
void FParticleMeshEmitterInstance::GetMeshMaterials(TArray<UMaterialInterface *,TInlineAllocator<2>> & OutMaterials,const UParticleLODLevel * LODLevel,ERHIFeatureLevel::Type InFeatureLevel,bool bLogWarnings) const
```

Передаёт управление GetMeshMaterials с аргументами OutMaterials, LODLevel, bLogWarnings. Сам вызов записан как отдельная инструкция.

AST · строки 3812–3820

```
3819 Вызывает GetMeshMaterials(OutMaterials, LODLevel, bLogWarnings)
```

<a id="sym-1341995"></a>

## FParticleMeshEmitterInstance::GetMeshMaterials

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3822 · function

```
void FParticleMeshEmitterInstance::GetMeshMaterials(TArray<UMaterialInterface *,TInlineAllocator<2>> & OutMaterials,const UParticleLODLevel * LODLevel,bool bLogWarnings) const
```

AST · строки 3822–3881

```
3828 Если (MeshTypeData && MeshTypeData->Mesh)
3830   Объявляет — const FStaticMeshLODResources& LODModel = MeshTypeData->Mesh->GetRenderData()->LODResources[0];
3833   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
3835     Объявляет — UMaterialInterface* Material = NULL;
3837     Если (SectionIndex < CurrentMaterials.Num())
3839       Записывает в Material значение CurrentMaterials[SectionIndex]
3843     Если (Material == NULL)
3845       Цикл — for (int32 ModuleIndex = 0; ModuleIndex < LODLevel->Modules.Num(); ModuleIndex++)
3847         Объявляет — UParticleModuleMeshMaterial* MeshMatModule = Cast<UParticleModuleMeshMaterial>(LODLevel->Modules[ModuleIndex]);
3848         Если (MeshMatModule && MeshMatModule->bEnabled)
3850           Если (SectionIndex < MeshMatModule->MeshMaterials.Num())
3852             Записывает в Material значение MeshMatModule->MeshMaterials[SectionIndex]
3853             Выходит из ближайшего цикла или switch — break;
3860     Если (Material == NULL && MeshTypeData->bOverrideMaterial == true)
3862       Записывает в Material значение CurrentMaterial ? CurrentMaterial : ToRawPtr(LODLevel->RequiredModule->Material)
3866     Если (Material == NULL)
3868       Записывает в Material значение MeshTypeData->Mesh->GetMaterial(LODModel.Sections[SectionIndex].MaterialIndex)
3872     Если (Material == NULL)
3874       Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
3877     Вызывает check( Material )
3878     Вызывает OutMaterials.Add(Material)
```

<a id="sym-1341996"></a>

## FParticleMeshEmitterInstance::FillReplayData

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3890 · function

```
bool FParticleMeshEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

AST · строки 3890–3979

```
3892 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ParticleMeshEmitterInstance_FillReplayData)
3895 Если ( !FParticleEmitterInstance::FillReplayData( OutData ) )
3897   Возвращает false
3901 Объявляет — UParticleLODLevel* LODLevel = SpriteTemplate->GetCurrentLODLevel(this);
3902 Если ((LODLevel == NULL) || (LODLevel->bEnabled == false))
3904   Возвращает false
3907 Записывает в OutData.eEmitterType значение DET_Mesh
3909 Объявляет — FDynamicMeshEmitterReplayData* NewReplayData = static_cast< FDynamicMeshEmitterReplayData* >( &OutData );
3913 Записывает в NewReplayData->MaterialInterface значение nullptr
3914 Записывает в NewReplayData->bScaleUV значение LODLevel->RequiredModule->bScaleUV
3915 Записывает в NewReplayData->SubUVInterpMethod значение LODLevel->RequiredModule->InterpolationMethod
3916 Записывает в NewReplayData->SubUVDataOffset значение SubUVDataOffset
3917 Записывает в NewReplayData->SubImages_Horizontal значение LODLevel->RequiredModule->SubImages_Horizontal
3918 Записывает в NewReplayData->SubImages_Vertical значение LODLevel->RequiredModule->SubImages_Vertical
3919 Записывает в NewReplayData->MeshRotationOffset значение MeshRotationOffset
3920 Записывает в NewReplayData->MeshMotionBlurOffset значение MeshMotionBlurOffset
3921 Записывает в NewReplayData->bMeshRotationActive значение MeshRotationActive
3922 Записывает в NewReplayData->MeshAlignment значение MeshTypeData->MeshAlignment
3926 Записывает в NewReplayData->Scale значение FVector3f::OneVector
3928 Вызывает check(SpriteTemplate)
3929 Объявляет — UParticleLODLevel* LODLevel2 = SpriteTemplate->GetCurrentLODLevel(this);
3930 Вызывает check(LODLevel2)
3931 Вызывает check(LODLevel2->RequiredModule)
3933 Если (LODLevel2->RequiredModule->bUseLocalSpace == false)
3935   Если (!bIgnoreComponentScale)
3937     Записывает в NewReplayData->Scale значение (FVector3f)Component.GetComponentTransform().GetScale3D()
3943 Если (MeshTypeData->AxisLockOption == EPAL_NONE)
3945   Если (bAxisLockEnabled)
3947     Записывает в NewReplayData->LockAxisFlag значение LockAxisFlags
3948     Если (LockAxisFlags != EPAL_NONE)
3950       Записывает в NewReplayData->bLockAxis значение true
3951       Выбор ветви — switch (LockAxisFlags)
3953         Ветка EPAL_X
3954           Записывает в NewReplayData->LockedAxis значение FVector3f(1,0,0)
3955           Выходит из ближайшего цикла или switch — break;
3956         Ветка EPAL_Y
3957           Записывает в NewReplayData->LockedAxis значение FVector3f(0,1,0)
3958           Выходит из ближайшего цикла или switch — break;
3959         Ветка EPAL_NEGATIVE_X
3960           Записывает в NewReplayData->LockedAxis значение FVector3f(-1,0,0)
3961           Выходит из ближайшего цикла или switch — break;
3962         Ветка EPAL_NEGATIVE_Y
3963           Записывает в NewReplayData->LockedAxis значение FVector3f(0,-1,0)
3964           Выходит из ближайшего цикла или switch — break;
3965         Ветка EPAL_NEGATIVE_Z
3966           Записывает в NewReplayData->LockedAxis значение FVector3f(0,0,-1)
3967           Выходит из ближайшего цикла или switch — break;
3968         Ветка EPAL_Z
3969         Ветка EPAL_NONE
3970         Ветка default
3971           Записывает в NewReplayData->LockedAxis значение FVector3f(0,0,1)
3972           Выходит из ближайшего цикла или switch — break;
3978 Возвращает true
```

<a id="sym-1341997"></a>

## FDynamicEmitterDataBase::operator new

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3982 · function

```
void * FDynamicEmitterDataBase::operator new(size_t AllocSize)
```

Возвращает результат FastParticleSmallBlockAlloc с аргументами AllocSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3982–3985

```
3984 Возвращает FastParticleSmallBlockAlloc(AllocSize)
```

<a id="sym-1341998"></a>

## FDynamicEmitterDataBase::operator delete

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3987 · function

```
void FDynamicEmitterDataBase::operator delete(void * RawMemory,size_t AllocSize)
```

Передаёт управление FastParticleSmallBlockFree с аргументами RawMemory, AllocSize. Сам вызов записан как отдельная инструкция.

AST · строки 3987–3990

```
3989 Вызывает FastParticleSmallBlockFree(RawMemory, AllocSize)
```

<a id="sym-1341999"></a>

## FParticleDynamicData::operator new

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3992 · function

```
void * FParticleDynamicData::operator new(size_t AllocSize)
```

Возвращает результат FMemory::Malloc с аргументами AllocSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3992–3995

```
3994 Возвращает FMemory::Malloc(AllocSize)
```

<a id="sym-1342000"></a>

## FParticleDynamicData::operator delete

Source/Runtime/Engine/Private/Particles/ParticleEmitterInstances.cpp, строка 3997 · function

```
void FParticleDynamicData::operator delete(void * RawMemory,size_t AllocSize)
```

Передаёт управление FMemory::Free с аргументами RawMemory. Сам вызов записан как отдельная инструкция.

AST · строки 3997–4000

```
3999 Вызывает FMemory::Free(RawMemory)
```

